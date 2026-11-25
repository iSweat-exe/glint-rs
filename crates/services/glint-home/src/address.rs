// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! What Home Assistant's address may be: the local network only. A private,
//! link-local or loopback address, a local name (`.local`, `.lan`, a bare
//! host name), or a name that resolves only to such addresses.

use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, ToSocketAddrs};

/// Private (RFC 1918), link-local, loopback, or IPv6 unique-local.
fn is_local_ip(ip: IpAddr) -> bool {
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
pub(crate) struct Base {
    scheme: &'static str,
    host: String,
    port: u16,
}

impl Base {
    pub(crate) fn url(&self) -> String {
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
pub(crate) fn parse(input: &str) -> Result<Base, String> {
    let s = input.trim();
    let bad =
        || "enter the address of Home Assistant, like http://homeassistant.local:8123".to_string();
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

/// Refuses any host that is not on the local network.
pub(crate) fn check_local(base: &Base) -> Result<(), String> {
    check(base, |host, port| {
        (host, port)
            .to_socket_addrs()
            .map(|a| a.map(|s| s.ip()).collect())
            .unwrap_or_default()
    })
}

fn check(base: &Base, resolve: impl Fn(&str, u16) -> Vec<IpAddr>) -> Result<(), String> {
    let refused = || format!("{} is not on your local network", base.host);
    if let Ok(ip) = base.host.parse::<IpAddr>() {
        return is_local_ip(ip).then_some(()).ok_or_else(refused);
    }
    if is_local_name(&base.host) {
        return Ok(());
    }
    let ips = resolve(&base.host, base.port);
    if ips.is_empty() {
        return Err(format!("cannot find {} on your network", base.host));
    }
    ips.iter()
        .all(|ip| is_local_ip(*ip))
        .then_some(())
        .ok_or_else(refused)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_users_type_is_understood() {
        for (typed, url) in [
            (
                "homeassistant.local:8123",
                "http://homeassistant.local:8123",
            ),
            (" http://192.168.1.20:8123/ ", "http://192.168.1.20:8123"),
            ("https://ha.home.arpa", "https://ha.home.arpa"),
            ("[fe80::1]:8123", "http://[fe80::1]:8123"),
        ] {
            assert_eq!(parse(typed).unwrap().url(), url);
        }
        for bad in ["", "ftp://x", "http://a/b", "user@host", "host:0", "ho st"] {
            assert!(parse(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn only_local_hosts_pass() {
        let ok = |a: &str, ips: &[&str]| {
            let ips: Vec<IpAddr> = ips.iter().map(|i| i.parse().unwrap()).collect();
            check(&parse(a).unwrap(), |_, _| ips.clone()).is_ok()
        };
        for a in [
            "192.168.1.2",
            "10.0.0.1",
            "127.0.0.1",
            "homeassistant.local",
            "nas",
        ] {
            assert!(ok(a, &[]), "{a}");
        }
        assert!(!ok("8.8.8.8", &[]));
        assert!(ok("ha.example.org", &["192.168.1.2"]));
        assert!(!ok("ha.example.org", &["192.168.1.2", "1.1.1.1"]));
        assert!(!ok("ha.example.org", &[]));
    }
}
