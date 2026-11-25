// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! HTTP requests through Windows' own client (`Windows.Web.Http`): its
//! proxies and certificates, no dependency (OLD/src-tauri/src/web.rs,
//! online.rs). Blocking: called from the services' threads.

use std::sync::OnceLock;
use std::time::{Duration, Instant};

use windows::Foundation::Uri;
use windows::Storage::Streams::{DataReader, UnicodeEncoding};
use windows::Web::Http::Filters::{
    HttpBaseProtocolFilter, HttpCacheReadBehavior, HttpCacheWriteBehavior,
};
use windows::Web::Http::{HttpClient, HttpMethod, HttpRequestMessage, HttpStringContent};
use windows::core::HSTRING;

use crate::winrt::wait;

/// A generic name: nothing in a request tells who sends it.
const AGENT: &str = "Glint/0.1";
const TIMEOUT: Duration = Duration::from_secs(25);

pub struct Request {
    post: bool,
    url: String,
    headers: Vec<(&'static str, String)>,
    /// The text and its media type.
    body: Option<(String, &'static str)>,
    timeout: Duration,
    redirect: bool,
}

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

pub fn get(url: impl Into<String>) -> Request {
    Request {
        post: false,
        url: url.into(),
        headers: Vec::new(),
        body: None,
        timeout: TIMEOUT,
        redirect: true,
    }
}

pub fn post(url: impl Into<String>) -> Request {
    Request {
        post: true,
        ..get(url)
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

    pub fn timeout(mut self, timeout: Duration) -> Self {
        self.timeout = timeout;
        self
    }

    /// The answer, whatever its status.
    pub fn send(self) -> Result<Response, String> {
        let text = |e: windows::core::Error| e.message();
        let uri = Uri::CreateUri(&HSTRING::from(&self.url)).map_err(text)?;
        let method = if self.post {
            HttpMethod::Post()
        } else {
            HttpMethod::Get()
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
        let answer = client(self.redirect)?
            .SendRequestAsync(&message)
            .map_err(text)?;
        let answer = wait(&answer, left()).map_err(|e| format!("request failed: {e}"))?;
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
