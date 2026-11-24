//! Who the smart-home widget may talk to, and how.
//!
//! Every request goes to the local network only: a Hue bridge at a private
//! IPv4 address, or Home Assistant at an address that is (or resolves only to)
//! a private, link-local or loopback address, or a local name (`.local`,
//! `.lan`, `.home.arpa`, a bare host name). The page never picks the address
//! of a request: Rust reads it from the saved connection.
//!
//! Requests go through a `Transport`, so the Home Assistant and Hue code can
//! be tested against recorded answers without a real device.

use std::collections::HashMap;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, ToSocketAddrs};
use std::sync::mpsc;
use std::sync::{LazyLock, OnceLock};
use std::time::Duration;

use parking_lot::Mutex;
use windows::Foundation::Uri;
use windows::Security::Cryptography::Certificates::ChainValidationResult;
use windows::Storage::Streams::UnicodeEncoding;
use windows::Web::Http::Filters::{
    HttpBaseProtocolFilter, HttpCacheReadBehavior, HttpCacheWriteBehavior,
    HttpServerCustomValidationRequestedEventArgs,
};
use windows::Web::Http::{HttpClient, HttpMethod, HttpRequestMessage, HttpStringContent};
use windows::core::{HSTRING, h};
use windows_future::AsyncOperationWithProgressCompletedHandler;

/// A device on the LAN answers in well under a second; one that is off or
/// gone would otherwise keep the request open for the TCP timeout (~21 s).
const TIMEOUT: Duration = Duration::from_secs(6);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Method {
    Get,
    Post,
    Put,
}

#[derive(Debug)]
pub struct Req {
    pub method: Method,
    pub url: String,
    pub headers: Vec<(&'static str, String)>,
    pub body: Option<String>,
}

impl Req {
    pub fn new(method: Method, url: String) -> Self {
        Self {
            method,
            url,
            headers: Vec::new(),
            body: None,
        }
    }

    pub fn header(mut self, name: &'static str, value: String) -> Self {
        self.headers.push((name, value));
        self
    }

    pub fn json(mut self, body: String) -> Self {
        self.body = Some(body);
        self
    }
}

#[derive(Debug)]
pub struct Resp {
    pub status: u16,
    pub body: String,
}

/// Sends requests. `resolve` is part of it so tests can fake DNS too.
pub trait Transport {
    fn send(&self, req: &Req) -> Result<Resp, String>;

    fn resolve(&self, host: &str, port: u16) -> Vec<IpAddr> {
        (host, port)
            .to_socket_addrs()
            .map(|a| a.map(|s| s.ip()).collect())
            .unwrap_or_default()
    }

    /// Hue pairing: trust the first certificate `host` shows from now on.
    fn begin_pairing(&self, host: &str) {
        pin_learn(host);
    }

    /// The certificate fingerprint learned while pairing with `host`.
    fn learned(&self, host: &str) -> Option<String> {
        pin_learned(host)
    }
}

// ---------------------------------------------------------------- addresses

/// Private (RFC 1918), link-local, loopback, or IPv6 unique-local.
pub fn is_local_ip(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(v4) => is_local_v4(v4),
        IpAddr::V6(v6) => {
            if let Some(v4) = v6.to_ipv4_mapped() {
                return is_local_v4(v4);
            }
            let first = v6.segments()[0];
            v6 == Ipv6Addr::LOCALHOST || (first & 0xfe00) == 0xfc00 || (first & 0xffc0) == 0xfe80
        }
    }
}

fn is_local_v4(ip: Ipv4Addr) -> bool {
    ip.is_private() || ip.is_link_local() || ip.is_loopback()
}

/// A name that only means something on the home network.
fn is_local_name(host: &str) -> bool {
    let h = host.trim_end_matches('.').to_ascii_lowercase();
    let label = |s: &str| {
        !s.is_empty() && s.len() <= 63 && s.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
    };
    if h.is_empty() || !h.split('.').all(label) {
        return false;
    }
    !h.contains('.')
        || [
            ".local",
            ".lan",
            ".home.arpa",
            ".internal",
            ".localdomain",
            ".home",
        ]
        .iter()
        .any(|s| h.ends_with(s))
}

/// The base of a Home Assistant address, as `scheme://host[:port]`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Base {
    pub scheme: &'static str,
    pub host: String,
    pub port: u16,
}

impl Base {
    pub fn url(&self) -> String {
        let default = if self.scheme == "https" { 443 } else { 80 };
        let host = if self.host.contains(':') {
            format!("[{}]", self.host)
        } else {
            self.host.clone()
        };
        if self.port == default {
            format!("{}://{host}", self.scheme)
        } else {
            format!("{}://{host}:{}", self.scheme, self.port)
        }
    }
}

/// Parses what the user typed ("homeassistant.local:8123",
/// "http://192.168.1.20:8123/") into a base address. It does not check that
/// the host is local: `check_local` does, at every request.
pub fn parse_base(input: &str) -> Result<Base, String> {
    let s = input.trim();
    let bad = || {
        "Enter the address you open Home Assistant at, like http://homeassistant.local:8123"
            .to_string()
    };
    let (scheme, rest) = if let Some(r) = s.strip_prefix("http://") {
        ("http", r)
    } else if let Some(r) = s.strip_prefix("https://") {
        ("https", r)
    } else if s.contains("://") {
        return Err(bad());
    } else {
        ("http", s)
    };
    let (authority, path) = rest.split_once('/').unwrap_or((rest, ""));
    if !path.trim_end_matches('/').is_empty() || authority.contains('@') || authority.is_empty() {
        return Err(bad());
    }
    let default = if scheme == "https" { 443 } else { 80 };
    let (host, port) = if let Some(v6) = authority.strip_prefix('[') {
        let (h, after) = v6.split_once(']').ok_or_else(bad)?;
        let port = match after.strip_prefix(':') {
            Some(p) => p.parse().map_err(|_| bad())?,
            None if after.is_empty() => default,
            None => return Err(bad()),
        };
        h.parse::<Ipv6Addr>().map_err(|_| bad())?;
        (h.to_string(), port)
    } else {
        match authority.rsplit_once(':') {
            Some((h, p)) => (h.to_string(), p.parse().map_err(|_| bad())?),
            None => (authority.to_string(), default),
        }
    };
    let host = host.to_ascii_lowercase();
    let is_ip = host.parse::<IpAddr>().is_ok();
    let name_ok = host.split('.').all(|l| {
        !l.is_empty() && l.len() <= 63 && l.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
    });
    if port == 0 || !(is_ip || name_ok) {
        return Err(bad());
    }
    Ok(Base { scheme, host, port })
}

/// Refuses any host that is not on the local network. Names outside the
/// local suffixes are allowed only when every address they resolve to is
/// local (a home domain served by the router's DNS).
pub fn check_local(t: &dyn Transport, base: &Base) -> Result<(), String> {
    let refused = || {
        format!(
            "{} is not on your local network. Glint only talks to Home Assistant on your LAN.",
            base.host
        )
    };
    if let Ok(ip) = base.host.parse::<IpAddr>() {
        return if is_local_ip(ip) {
            Ok(())
        } else {
            Err(refused())
        };
    }
    if is_local_name(&base.host) {
        return Ok(());
    }
    let ips = t.resolve(&base.host, base.port);
    if ips.is_empty() {
        return Err(format!("Can't find {} on your network", base.host));
    }
    if ips.iter().all(|ip| is_local_ip(*ip)) {
        Ok(())
    } else {
        Err(refused())
    }
}

/// A Hue bridge address: a private IPv4 address, nothing else.
pub fn parse_bridge_ip(input: &str) -> Result<Ipv4Addr, String> {
    let ip: Ipv4Addr = input
        .trim()
        .parse()
        .map_err(|_| "Enter the bridge's IP address, like 192.168.1.30".to_string())?;
    if ip.is_private() || ip.is_link_local() {
        Ok(ip)
    } else {
        Err(format!("{ip} is not a local address"))
    }
}

// ---------------------------------------------------------------- Hue certificate pinning

/// The certificate Glint accepts from each bridge, by IP.
///
/// Hue bridges serve HTTPS with a certificate Windows can't verify: older
/// firmware signs it itself, newer firmware has it signed by Signify's own
/// root, which is not in the Windows store. Both carry the bridge ID, not
/// the IP Glint connects to. So Windows' usual checks would refuse every
/// bridge, and turning them off would accept anyone on the network.
///
/// Instead Glint pins the certificate: while pairing (the user is pressing
/// the bridge's button, on their own network) it remembers the SHA-256 of
/// the certificate the bridge shows, saves it with the key, and from then on
/// only talks to a server showing exactly that certificate. The check runs
/// during the TLS handshake, before the key is sent.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Pin {
    /// Accept only this fingerprint (hex SHA-256).
    Expect(String),
    /// Pairing: accept the first certificate seen, then only that one.
    Learn(Option<String>),
}

static PINS: LazyLock<Mutex<HashMap<String, Pin>>> = LazyLock::new(|| Mutex::new(HashMap::new()));
/// Hosts whose certificate did not match, for a plain error message.
static MISMATCH: LazyLock<Mutex<Vec<String>>> = LazyLock::new(|| Mutex::new(Vec::new()));

pub fn pin_expect(host: &str, fingerprint: &str) {
    PINS.lock().insert(
        host.to_string(),
        Pin::Expect(fingerprint.to_ascii_lowercase()),
    );
}

pub fn pin_learn(host: &str) {
    PINS.lock().insert(host.to_string(), Pin::Learn(None));
}

pub fn pin_learned(host: &str) -> Option<String> {
    match PINS.lock().get(host) {
        Some(Pin::Learn(Some(fp))) | Some(Pin::Expect(fp)) => Some(fp.clone()),
        _ => None,
    }
}

pub fn pin_forget(host: &str) {
    PINS.lock().remove(host);
}

/// Whether a certificate with `fp` is accepted from `host` (updates a pin
/// that is learning). Unknown hosts are refused: the lax client is only for
/// bridges Glint is pairing with or has paired with.
pub fn pin_decide(pins: &mut HashMap<String, Pin>, host: &str, fp: &str) -> bool {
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

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn on_hue_handshake(
    args: &HttpServerCustomValidationRequestedEventArgs,
) -> windows::core::Result<()> {
    let host = args.RequestMessage()?.RequestUri()?.Host()?.to_string();
    let fp = hex(&args
        .ServerCertificate()?
        .GetHashValueWithAlgorithm(h!("SHA256"))?);
    if !pin_decide(&mut PINS.lock(), &host, &fp) {
        log::warn!("hue: certificate of {host} does not match the paired bridge");
        let mut m = MISMATCH.lock();
        if !m.contains(&host) {
            m.push(host);
        }
        args.Reject()?;
    }
    Ok(())
}

fn new_filter() -> windows::core::Result<HttpBaseProtocolFilter> {
    let filter = HttpBaseProtocolFilter::new()?;
    let cache = filter.CacheControl()?;
    cache.SetReadBehavior(HttpCacheReadBehavior::NoCache)?;
    cache.SetWriteBehavior(HttpCacheWriteBehavior::NoCache)?;
    // A redirect could carry the token or key to another host.
    filter.SetAllowAutoRedirect(false)?;
    filter.SetAllowUI(false)?;
    Ok(filter)
}

/// Home Assistant: Windows' normal certificate checks (HTTPS needs a
/// certificate Windows trusts; plain HTTP on the LAN is what most setups use).
fn ha_client() -> Result<HttpClient, String> {
    static CLIENT: OnceLock<HttpClient> = OnceLock::new();
    if let Some(c) = CLIENT.get() {
        return Ok(c.clone());
    }
    let client = new_filter()
        .and_then(|f| HttpClient::Create(&f))
        .map_err(|e| e.to_string())?;
    Ok(CLIENT.get_or_init(|| client).clone())
}

/// Hue bridges: the errors their certificate always raises are ignored, and
/// the pinned fingerprint is checked instead (see `Pin`).
fn hue_client() -> Result<HttpClient, String> {
    static CLIENT: OnceLock<HttpClient> = OnceLock::new();
    if let Some(c) = CLIENT.get() {
        return Ok(c.clone());
    }
    let make = || -> windows::core::Result<HttpClient> {
        use windows::Foundation::TypedEventHandler;
        let filter = new_filter()?;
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
                Some(a) => on_hue_handshake(a),
                None => Ok(()),
            },
        ))?;
        HttpClient::Create(&filter)
    };
    let client = make().map_err(|e| e.to_string())?;
    Ok(CLIENT.get_or_init(|| client).clone())
}

/// The real network, through Windows' HTTP client.
pub struct Net {
    pub hue: bool,
}

impl Transport for Net {
    fn send(&self, req: &Req) -> Result<Resp, String> {
        let client = if self.hue {
            hue_client()?
        } else {
            ha_client()?
        };
        let uri = Uri::CreateUri(&HSTRING::from(req.url.as_str())).map_err(|e| e.to_string())?;
        let host = uri.Host().map(|h| h.to_string()).unwrap_or_default();
        let method = match req.method {
            Method::Get => HttpMethod::Get(),
            Method::Post => HttpMethod::Post(),
            Method::Put => HttpMethod::Put(),
        }
        .map_err(|e| e.to_string())?;
        let msg = HttpRequestMessage::Create(&method, &uri).map_err(|e| e.to_string())?;
        let headers = msg.Headers().map_err(|e| e.to_string())?;
        let _ = headers.TryAppendWithoutValidation(h!("Accept"), h!("application/json"));
        for (k, v) in &req.headers {
            let _ =
                headers.TryAppendWithoutValidation(&HSTRING::from(*k), &HSTRING::from(v.as_str()));
        }
        if let Some(body) = &req.body {
            let c = HttpStringContent::CreateFromStringWithEncodingAndMediaType(
                &HSTRING::from(body.as_str()),
                UnicodeEncoding::Utf8,
                h!("application/json"),
            )
            .map_err(|e| e.to_string())?;
            msg.SetContent(&c).map_err(|e| e.to_string())?;
        }
        if self.hue {
            MISMATCH.lock().retain(|h| *h != host);
        }
        let op = client.SendRequestAsync(&msg).map_err(|e| e.to_string())?;
        let (tx, rx) = mpsc::channel();
        op.SetCompleted(&AsyncOperationWithProgressCompletedHandler::new(
            move |_, _| {
                let _ = tx.send(());
                Ok(())
            },
        ))
        .map_err(|e| e.to_string())?;
        if rx.recv_timeout(TIMEOUT).is_err() {
            let _ = op.Cancel();
            return Err(format!("{host} did not answer"));
        }
        let res = op.GetResults().map_err(|e| {
            if self.hue && MISMATCH.lock().contains(&host) {
                "certificate changed".to_string()
            } else {
                log::debug!("home request to {host}: {e}");
                format!("can't reach {host}")
            }
        })?;
        let status = res.StatusCode().map_err(|e| e.to_string())?.0 as u16;
        let body = res
            .Content()
            .and_then(|c| c.ReadAsStringAsync())
            .map_err(|e| e.to_string())?
            .get()
            .map_err(|e| e.to_string())?
            .to_string();
        Ok(Resp { status, body })
    }
}

#[cfg(test)]
pub mod fake {
    //! A transport that answers from recorded responses and keeps what was sent.

    use super::*;
    use std::cell::RefCell;

    /// A request the fake received: method, url, headers, body.
    pub type Sent = (Method, String, Vec<(&'static str, String)>, Option<String>);

    #[derive(Default)]
    pub struct Fake {
        /// (method, url) → (status, body)
        pub answers: HashMap<(Method, String), (u16, String)>,
        pub sent: RefCell<Vec<Sent>>,
        pub dns: HashMap<String, Vec<IpAddr>>,
        /// What the bridge's certificate hashes to, for pairing.
        pub fingerprint: Option<String>,
        pub pairing: RefCell<Vec<String>>,
    }

    impl Fake {
        pub fn on(mut self, method: Method, url: &str, status: u16, body: &str) -> Self {
            self.answers
                .insert((method, url.to_string()), (status, body.to_string()));
            self
        }
    }

    impl Transport for Fake {
        fn send(&self, req: &Req) -> Result<Resp, String> {
            self.sent.borrow_mut().push((
                req.method,
                req.url.clone(),
                req.headers.clone(),
                req.body.clone(),
            ));
            match self.answers.get(&(req.method, req.url.clone())) {
                Some((status, body)) => Ok(Resp {
                    status: *status,
                    body: body.clone(),
                }),
                None => Err("can't reach host".into()),
            }
        }

        fn resolve(&self, host: &str, _port: u16) -> Vec<IpAddr> {
            self.dns.get(host).cloned().unwrap_or_default()
        }

        fn begin_pairing(&self, host: &str) {
            self.pairing.borrow_mut().push(host.to_string());
        }

        fn learned(&self, _host: &str) -> Option<String> {
            self.fingerprint.clone()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::fake::Fake;
    use super::*;

    #[test]
    fn local_addresses() {
        for ip in [
            "192.168.1.2",
            "10.0.0.1",
            "172.16.4.4",
            "169.254.1.1",
            "127.0.0.1",
            "::1",
            "fd00::5",
            "fe80::1",
            "::ffff:192.168.0.9",
        ] {
            assert!(is_local_ip(ip.parse().unwrap()), "{ip}");
        }
        for ip in [
            "8.8.8.8",
            "172.32.0.1",
            "100.64.0.1",
            "2001:4860::8888",
            "::ffff:8.8.8.8",
        ] {
            assert!(!is_local_ip(ip.parse().unwrap()), "{ip}");
        }
    }

    #[test]
    fn parses_what_users_type() {
        let b = parse_base("homeassistant.local:8123").unwrap();
        assert_eq!(
            b,
            Base {
                scheme: "http",
                host: "homeassistant.local".into(),
                port: 8123
            }
        );
        assert_eq!(b.url(), "http://homeassistant.local:8123");
        assert_eq!(
            parse_base("https://HA.lan/").unwrap().url(),
            "https://ha.lan"
        );
        assert_eq!(
            parse_base("http://[fd00::2]:8123").unwrap().url(),
            "http://[fd00::2]:8123"
        );
        for bad in [
            "",
            "ftp://x",
            "http://user@ha.local",
            "http://ha.local/lovelace",
            "http://ha.local:99999",
            "http://ha local",
        ] {
            assert!(parse_base(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn only_local_hosts_pass() {
        let mut t = Fake::default();
        t.dns.insert(
            "ha.example.com".into(),
            vec!["192.168.1.20".parse().unwrap()],
        );
        t.dns
            .insert("example.com".into(), vec!["93.184.216.34".parse().unwrap()]);
        t.dns.insert(
            "mixed.example.com".into(),
            vec![
                "192.168.1.20".parse().unwrap(),
                "93.184.216.34".parse().unwrap(),
            ],
        );
        let ok = |s: &str| check_local(&t, &parse_base(s).unwrap()).is_ok();
        assert!(ok("http://192.168.1.20:8123"));
        assert!(ok("http://homeassistant.local:8123"));
        assert!(ok("http://homeassistant:8123"));
        assert!(ok("https://ha.example.com"));
        assert!(!ok("http://8.8.8.8"));
        assert!(!ok("https://example.com"));
        assert!(!ok("https://mixed.example.com"));
        assert!(!ok("https://unknown.example.com"));
    }

    #[test]
    fn bridge_ip_must_be_private() {
        assert!(parse_bridge_ip(" 192.168.1.30 ").is_ok());
        assert!(parse_bridge_ip("8.8.8.8").is_err());
        assert!(parse_bridge_ip("bridge.local").is_err());
    }

    #[test]
    fn pins_learn_once_then_hold() {
        let mut pins = HashMap::new();
        assert!(
            !pin_decide(&mut pins, "192.168.1.30", "aa"),
            "unknown hosts are refused"
        );
        pins.insert("192.168.1.30".into(), Pin::Learn(None));
        assert!(pin_decide(&mut pins, "192.168.1.30", "AA"));
        assert!(pin_decide(&mut pins, "192.168.1.30", "aa"));
        assert!(
            !pin_decide(&mut pins, "192.168.1.30", "bb"),
            "a second certificate while pairing is refused"
        );
        pins.insert("192.168.1.30".into(), Pin::Expect("cc".into()));
        assert!(pin_decide(&mut pins, "192.168.1.30", "CC"));
        assert!(!pin_decide(&mut pins, "192.168.1.30", "aa"));
    }
}
