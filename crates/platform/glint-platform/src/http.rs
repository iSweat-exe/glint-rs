// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! HTTP requests through Windows' own client (`Windows.Web.Http`): its
//! proxies and certificates, no dependency (OLD/src-tauri/src/web.rs,
//! online.rs). Blocking: called from the services' threads.

use std::collections::HashMap;
use std::sync::{LazyLock, Mutex, OnceLock};
use std::time::{Duration, Instant};

use windows::Foundation::{TypedEventHandler, Uri};
use windows::Security::Cryptography::Certificates::ChainValidationResult;
use windows::Storage::Streams::{DataReader, UnicodeEncoding};
use windows::Web::Http::Filters::{
    HttpBaseProtocolFilter, HttpCacheReadBehavior, HttpCacheWriteBehavior,
    HttpServerCustomValidationRequestedEventArgs,
};
use windows::Web::Http::{
    HttpClient, HttpMethod, HttpProgress, HttpRequestMessage, HttpStringContent,
};
use windows::core::{HSTRING, h};

use windows_future::AsyncOperationProgressHandler;

use crate::winrt::wait;

/// A generic name: nothing in a request tells who sends it.
const AGENT: &str = "Glint/0.1";
const TIMEOUT: Duration = Duration::from_secs(25);
/// What `send` answers when a pinned certificate no longer matches.
pub const CERTIFICATE_CHANGED: &str = "certificate changed";

#[derive(Clone, Copy, PartialEq, Eq)]
enum Method {
    Get,
    Post,
    Put,
}

pub struct Request {
    method: Method,
    url: String,
    headers: Vec<(&'static str, String)>,
    /// The text and its media type.
    body: Option<(String, &'static str)>,
    timeout: Duration,
    redirect: bool,
    /// The server shows a certificate Windows cannot verify (a Hue bridge):
    /// only the one pinned for its host is accepted (see `pin`).
    pinned: bool,
    /// Told the bytes received so far, and the total when the server says.
    progress: Option<Progress>,
}

type Progress = std::sync::Arc<dyn Fn(u64, Option<u64>) + Send + Sync>;

pub struct Response {
    pub status: u16,
    pub body: Vec<u8>,
}

impl Response {
    pub fn text(&self) -> String {
        String::from_utf8_lossy(&self.body).into_owned()
    }
}

/// The app's clients (following redirects or not): each has its own
/// connections, they are meant to be reused. Nothing is cached: every caller
/// wants fresh data.
fn client(redirect: bool) -> Result<HttpClient, String> {
    static CLIENTS: [OnceLock<HttpClient>; 2] = [OnceLock::new(), OnceLock::new()];
    let shared = &CLIENTS[usize::from(redirect)];
    if let Some(c) = shared.get() {
        return Ok(c.clone());
    }
    let make = || -> windows::core::Result<HttpClient> {
        let filter = HttpBaseProtocolFilter::new()?;
        // A failure is an error, not a Windows dialog asking for a password.
        filter.SetAllowUI(false)?;
        filter.SetAllowAutoRedirect(redirect)?;
        let cache = filter.CacheControl()?;
        cache.SetReadBehavior(HttpCacheReadBehavior::NoCache)?;
        cache.SetWriteBehavior(HttpCacheWriteBehavior::NoCache)?;
        HttpClient::Create(&filter)
    };
    let client = make().map_err(|e| e.message())?;
    Ok(shared.get_or_init(|| client).clone())
}

/// The client for servers with a pinned certificate: the errors their
/// certificate always raises are ignored, and the pin is checked instead,
/// during the TLS handshake (before anything secret is sent). Never follows
/// a redirect.
fn pinned_client() -> Result<HttpClient, String> {
    static CLIENT: OnceLock<HttpClient> = OnceLock::new();
    if let Some(c) = CLIENT.get() {
        return Ok(c.clone());
    }
    let make = || -> windows::core::Result<HttpClient> {
        let filter = HttpBaseProtocolFilter::new()?;
        filter.SetAllowUI(false)?;
        filter.SetAllowAutoRedirect(false)?;
        let cache = filter.CacheControl()?;
        cache.SetReadBehavior(HttpCacheReadBehavior::NoCache)?;
        cache.SetWriteBehavior(HttpCacheWriteBehavior::NoCache)?;
        let ignore = filter.IgnorableServerCertificateErrors()?;
        for e in [
            ChainValidationResult::Untrusted,
            ChainValidationResult::InvalidName,
            ChainValidationResult::IncompleteChain,
            ChainValidationResult::Expired,
        ] {
            ignore.Append(e)?;
        }
        filter.ServerCustomValidationRequested(&TypedEventHandler::new(
            |_, args: windows::core::Ref<HttpServerCustomValidationRequestedEventArgs>| match args
                .as_ref()
            {
                Some(a) => pin::on_handshake(a),
                None => Ok(()),
            },
        ))?;
        HttpClient::Create(&filter)
    };
    let client = make().map_err(|e| e.message())?;
    Ok(CLIENT.get_or_init(|| client).clone())
}

pub fn get(url: impl Into<String>) -> Request {
    Request {
        method: Method::Get,
        url: url.into(),
        headers: Vec::new(),
        body: None,
        timeout: TIMEOUT,
        redirect: true,
        pinned: false,
        progress: None,
    }
}

pub fn post(url: impl Into<String>) -> Request {
    Request {
        method: Method::Post,
        ..get(url)
    }
}

pub fn put(url: impl Into<String>) -> Request {
    Request {
        method: Method::Put,
        ..get(url)
    }
}

/// The certificate accepted from each host (a Hue bridge).
///
/// Bridges serve HTTPS with a certificate Windows cannot verify: older
/// firmware signs it itself, newer firmware has it signed by Signify's own
/// root, which is not in the Windows store. Both carry the bridge ID, not
/// the address Glint connects to. Windows' checks would refuse every bridge,
/// and turning them off would accept anyone on the network. So Glint pins:
/// while pairing (the user is pressing the bridge's button, on their own
/// network) it remembers the SHA-256 of the certificate shown, saves it with
/// the key, and from then on talks only to a server showing that one.
pub mod pin {
    use super::*;

    #[derive(Clone, Debug, PartialEq, Eq)]
    enum Pin {
        /// Accept only this fingerprint (hex SHA-256).
        Expect(String),
        /// Pairing: accept the first certificate seen, then only that one.
        Learn(Option<String>),
    }

    static PINS: LazyLock<Mutex<HashMap<String, Pin>>> =
        LazyLock::new(|| Mutex::new(HashMap::new()));
    /// Hosts whose certificate did not match, for a plain error message.
    static MISMATCH: LazyLock<Mutex<Vec<String>>> = LazyLock::new(|| Mutex::new(Vec::new()));

    fn pins() -> std::sync::MutexGuard<'static, HashMap<String, Pin>> {
        PINS.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn mismatches() -> std::sync::MutexGuard<'static, Vec<String>> {
        MISMATCH.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Accepts only `fingerprint` from `host`.
    pub fn expect(host: &str, fingerprint: &str) {
        pins().insert(
            host.to_string(),
            Pin::Expect(fingerprint.to_ascii_lowercase()),
        );
    }

    /// Trusts the first certificate `host` shows, from now on.
    pub fn learn(host: &str) {
        pins().insert(host.to_string(), Pin::Learn(None));
    }

    /// The fingerprint learned while pairing with `host`.
    pub fn learned(host: &str) -> Option<String> {
        match pins().get(host) {
            Some(Pin::Learn(Some(fp))) | Some(Pin::Expect(fp)) => Some(fp.clone()),
            _ => None,
        }
    }

    pub fn forget(host: &str) {
        pins().remove(host);
    }

    /// The last request to `host` was refused for its certificate.
    pub fn mismatched(host: &str) -> bool {
        mismatches().iter().any(|h| h == host)
    }

    pub(super) fn clear_mismatch(host: &str) {
        mismatches().retain(|h| h != host);
    }

    /// Whether a certificate with `fp` is accepted from `host` (updates a pin
    /// that is learning). Unknown hosts are refused: the lax client is only
    /// for bridges Glint is pairing with or has paired with.
    fn decide(pins: &mut HashMap<String, Pin>, host: &str, fp: &str) -> bool {
        match pins.get_mut(host) {
            Some(Pin::Expect(want)) => want.eq_ignore_ascii_case(fp),
            Some(Pin::Learn(seen @ None)) => {
                *seen = Some(fp.to_ascii_lowercase());
                true
            }
            Some(Pin::Learn(Some(want))) => want.eq_ignore_ascii_case(fp),
            None => false,
        }
    }

    pub(super) fn on_handshake(
        args: &HttpServerCustomValidationRequestedEventArgs,
    ) -> windows::core::Result<()> {
        let host = args.RequestMessage()?.RequestUri()?.Host()?.to_string();
        let hash = args
            .ServerCertificate()?
            .GetHashValueWithAlgorithm(h!("SHA256"))?;
        let fp: String = hash.iter().map(|b| format!("{b:02x}")).collect();
        if !decide(&mut pins(), &host, &fp) {
            log::warn!("pinned certificate of {host} does not match");
            let mut m = mismatches();
            if !m.contains(&host) {
                m.push(host);
            }
            args.Reject()?;
        }
        Ok(())
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn pairing_trusts_the_first_certificate_only() {
            let mut p = HashMap::from([("1.2.3.4".to_string(), Pin::Learn(None))]);
            assert!(decide(&mut p, "1.2.3.4", "AB"));
            assert!(decide(&mut p, "1.2.3.4", "ab"));
            assert!(!decide(&mut p, "1.2.3.4", "cd"));
        }

        #[test]
        fn unknown_hosts_are_refused() {
            assert!(!decide(&mut HashMap::new(), "1.2.3.4", "ab"));
        }

        #[test]
        fn a_pin_is_exact() {
            let mut p = HashMap::from([("h".to_string(), Pin::Expect("ab".into()))]);
            assert!(decide(&mut p, "h", "AB"));
            assert!(!decide(&mut p, "h", "ac"));
        }
    }
}

impl Request {
    pub fn header(mut self, name: &'static str, value: impl Into<String>) -> Self {
        self.headers.push((name, value.into()));
        self
    }

    pub fn bearer(self, token: &str) -> Self {
        self.header("Authorization", format!("Bearer {token}"))
    }

    pub fn json(mut self, body: String) -> Self {
        self.body = Some((body, "application/json"));
        self
    }

    pub fn form(mut self, body: String) -> Self {
        self.body = Some((body, "application/x-www-form-urlencoded"));
        self
    }

    /// The answer may not send elsewhere (what it carries is secret).
    pub fn no_redirect(mut self) -> Self {
        self.redirect = false;
        self
    }

    /// For a device whose certificate is pinned (`pin`): its host must have
    /// been given a pin first.
    pub fn pinned(mut self) -> Self {
        self.pinned = true;
        self.redirect = false;
        self
    }

    /// Calls `f` with the bytes received so far and the total (a download).
    pub fn on_progress(mut self, f: impl Fn(u64, Option<u64>) + Send + Sync + 'static) -> Self {
        self.progress = Some(std::sync::Arc::new(f));
        self
    }

    pub fn timeout(mut self, timeout: Duration) -> Self {
        self.timeout = timeout;
        self
    }

    /// The answer, whatever its status.
    pub fn send(self) -> Result<Response, String> {
        let text = |e: windows::core::Error| e.message();
        let uri = Uri::CreateUri(&HSTRING::from(&self.url)).map_err(text)?;
        let host = uri.Host().map(|h| h.to_string()).unwrap_or_default();
        let method = match self.method {
            Method::Get => HttpMethod::Get(),
            Method::Post => HttpMethod::Post(),
            Method::Put => HttpMethod::Put(),
        }
        .map_err(text)?;
        let message = HttpRequestMessage::Create(&method, &uri).map_err(text)?;
        let headers = message.Headers().map_err(text)?;
        let set = |k: &str, v: &str| {
            let _ = headers.TryAppendWithoutValidation(&HSTRING::from(k), &HSTRING::from(v));
        };
        set("User-Agent", AGENT);
        // Not `deflate`: Windows fails on the zlib form some servers send
        // (Open-Meteo), with an error (0x80072F8F) that reads as a TLS one.
        set("Accept-Encoding", "gzip");
        for (k, v) in &self.headers {
            set(k, v);
        }
        if let Some((body, media)) = &self.body {
            let content = HttpStringContent::CreateFromStringWithEncodingAndMediaType(
                &HSTRING::from(body),
                UnicodeEncoding::Utf8,
                &HSTRING::from(*media),
            )
            .map_err(text)?;
            message.SetContent(&content).map_err(text)?;
        }
        let until = Instant::now() + self.timeout;
        let left = || until.saturating_duration_since(Instant::now());
        let client = if self.pinned {
            pin::clear_mismatch(&host);
            pinned_client()?
        } else {
            client(self.redirect)?
        };
        let answer = client.SendRequestAsync(&message).map_err(text)?;
        if let Some(f) = self.progress.clone() {
            answer
                .SetProgress(&AsyncOperationProgressHandler::new(
                    move |_, p: windows::core::Ref<HttpProgress>| {
                        if let Some(p) = p.as_ref() {
                            let total = p.TotalBytesToReceive.as_ref().and_then(|t| t.Value().ok());
                            f(p.BytesReceived, total);
                        }
                        Ok(())
                    },
                ))
                .map_err(text)?;
        }
        let answer = wait(&answer, left()).map_err(|e| {
            if self.pinned && pin::mismatched(&host) {
                CERTIFICATE_CHANGED.to_string()
            } else {
                format!("request failed: {e}")
            }
        })?;
        let status = answer.StatusCode().map_err(text)?.0 as u16;
        let buffer = answer
            .Content()
            .and_then(|c| c.ReadAsBufferAsync())
            .map_err(text)?;
        let buffer = wait(&buffer, left()).map_err(|e| format!("request failed: {e}"))?;
        let mut body = vec![0u8; buffer.Length().map_err(text)? as usize];
        DataReader::FromBuffer(&buffer)
            .and_then(|r| r.ReadBytes(&mut body))
            .map_err(text)?;
        Ok(Response { status, body })
    }

    /// The answer's body; another status than 2xx is an error.
    pub fn bytes(self) -> Result<Vec<u8>, String> {
        let r = self.send()?;
        match r.status {
            200..=299 => Ok(r.body),
            401 | 403 => Err("the key was refused".into()),
            404 => Err("not found".into()),
            429 => Err("rate limited, try later".into()),
            s => Err(format!("error {s}")),
        }
    }

    pub fn text(self) -> Result<String, String> {
        String::from_utf8(self.bytes()?).map_err(|_| "unexpected answer".into())
    }
}

/// A value in a URL's query.
pub fn encode(s: &str) -> String {
    s.bytes()
        .map(|b| {
            if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) {
                (b as char).to_string()
            } else {
                format!("%{b:02X}")
            }
        })
        .collect()
}

/// "calendar.google.com" from a URL, for logs that must not carry the URL.
pub fn host_of(url: &str) -> String {
    url.split("://")
        .nth(1)
        .unwrap_or(url)
        .split(['/', '?', '#'])
        .next()
        .unwrap_or("")
        .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Asks the servers Glint uses: `cargo test -p glint-platform http -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn live() {
        for url in [
            "https://www.bing.com/",
            "https://api.open-meteo.com/v1/forecast?latitude=48.85&longitude=2.35",
            "https://osu.ppy.sh/",
            "https://eu.posthog.com/",
            "https://api.anthropic.com/",
            "https://calendar.google.com/",
        ] {
            println!("{url} {:?}", get(url).send().map(|r| r.status));
        }
    }

    #[test]
    fn queries_are_encoded() {
        assert_eq!(encode("a b&é"), "a%20b%26%C3%A9");
    }

    #[test]
    fn hosts_only() {
        assert_eq!(
            host_of("https://p01-caldav.icloud.com/published/2/ABC?x=1"),
            "p01-caldav.icloud.com"
        );
    }
}
