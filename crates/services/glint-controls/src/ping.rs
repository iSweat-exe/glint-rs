// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! The round trip to a host, once a second while a widget shows it
//! (`IcmpSendEcho2`: ping without administrator rights).

use std::collections::{HashMap, VecDeque};
use std::net::{Ipv4Addr, SocketAddr, ToSocketAddrs};
use std::sync::OnceLock;
use std::time::{Duration, Instant};

use glint_core::polls::{Polls, Reading};
use parking_lot::Mutex;
use windows::Win32::NetworkManagement::IpHelper::{
    GetBestRoute, ICMP_ECHO_REPLY, IcmpCloseHandle, IcmpCreateFile, IcmpSendEcho2, MIB_IPFORWARDROW,
};

/// A reply slower than this counts as lost: a game would stutter anyway.
const TIMEOUT_MS: u32 = 1000;
/// As much as `ping.exe` sends.
const PAYLOAD: [u8; 32] = *b"Glint latency check, 32 bytes..!";
/// Names and the gateway are looked up again after this.
const RESOLVE_TTL: Duration = Duration::from_secs(60);
/// Room for one reply, the echoed data, an ICMP error and an IO_STATUS_BLOCK,
/// in u64s so that the reply is aligned.
const REPLY_WORDS: usize = (size_of::<ICMP_ECHO_REPLY>() + PAYLOAD.len() + 8 + 16).div_ceil(8) + 1;
/// The samples kept: the last minute.
const KEPT: usize = 60;

/// The pings of one target.
#[derive(Clone, Debug, PartialEq)]
pub struct Pings {
    pub address: String,
    /// Ms, the newest last; none: lost.
    pub samples: Vec<Option<u32>>,
    /// Counts the echoes.
    pub sent: u64,
}

static PINGS: Polls<Pings> = Polls::new("ping", Duration::from_secs(1), ping);

/// The last pings of a target: "gateway" or a host.
pub fn pings(target: &str) -> Reading<Pings> {
    PINGS.get(target)
}

fn ping(raw: &str) -> Result<Pings, String> {
    static HISTORY: Mutex<Option<HashMap<String, (VecDeque<Option<u32>>, u64, Instant)>>> =
        Mutex::new(None);
    let target = parse_target(raw)?;
    let ip = resolve(&target)?;
    let rtt = echo(ip)?;
    let mut all = HISTORY.lock();
    let now = Instant::now();
    let h = all
        .get_or_insert_default()
        .entry(raw.to_string())
        .or_insert_with(|| (VecDeque::new(), 0, now));
    // Not shown for a while: a new history.
    if h.2.elapsed() > Duration::from_secs(15) {
        h.0.clear();
    }
    h.0.push_back(rtt);
    if h.0.len() > KEPT {
        h.0.pop_front();
    }
    h.1 += 1;
    h.2 = now;
    Ok(Pings {
        address: ip.to_string(),
        samples: h.0.iter().copied().collect(),
        sent: h.1,
    })
}

#[derive(Debug, PartialEq)]
enum Target {
    /// The router: the next hop of the default route.
    Gateway,
    /// An IPv4 address or a host name.
    Host(String),
}

/// The page sends "gateway" or a host; anything that isn't a plain name or
/// address is refused before it reaches the resolver.
fn parse_target(raw: &str) -> Result<Target, String> {
    let t = raw.trim().trim_end_matches('.').to_ascii_lowercase();
    if t == "gateway" {
        return Ok(Target::Gateway);
    }
    let ok = !t.is_empty()
        && t.len() <= 253
        && t.split('.').all(|label| {
            !label.is_empty()
                && label.len() <= 63
                && !label.starts_with('-')
                && !label.ends_with('-')
                && label.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
        });
    if ok {
        Ok(Target::Host(t))
    } else {
        Err("invalid host".into())
    }
}

/// IPv4 addresses are passed to iphlpapi in network byte order, which is
/// simply the octets as they sit in memory.
fn to_wire(ip: Ipv4Addr) -> u32 {
    u32::from_ne_bytes(ip.octets())
}

fn from_wire(v: u32) -> Ipv4Addr {
    Ipv4Addr::from(v.to_ne_bytes())
}

fn gateway() -> Result<Ipv4Addr, String> {
    let mut row = MIB_IPFORWARDROW::default();
    // The route Windows would use to reach the internet; its next hop is the router.
    let code = unsafe { GetBestRoute(to_wire(Ipv4Addr::new(1, 1, 1, 1)), None, &mut row) };
    let hop = from_wire(row.dwForwardNextHop);
    if code != 0 || hop.is_unspecified() {
        return Err("no gateway".into());
    }
    Ok(hop)
}

fn lookup(host: &str) -> Result<Ipv4Addr, String> {
    if let Ok(ip) = host.parse::<Ipv4Addr>() {
        return Ok(ip);
    }
    // IcmpSendEcho2 is IPv4 only, so the first IPv4 answer is the one we use.
    (host, 0)
        .to_socket_addrs()
        .map_err(|_| "host not found".to_string())?
        .find_map(|a| match a {
            SocketAddr::V4(v4) => Some(*v4.ip()),
            SocketAddr::V6(_) => None,
        })
        .ok_or_else(|| "host has no IPv4 address".into())
}

fn resolve(target: &Target) -> Result<Ipv4Addr, String> {
    static CACHE: OnceLock<Mutex<HashMap<String, (Ipv4Addr, Instant)>>> = OnceLock::new();
    let key = match target {
        Target::Gateway => "gateway",
        Target::Host(h) => h.as_str(),
    };
    let cache = CACHE.get_or_init(Default::default);
    if let Some((ip, at)) = cache.lock().get(key)
        && at.elapsed() < RESOLVE_TTL
    {
        return Ok(*ip);
    }
    let ip = match target {
        Target::Gateway => gateway()?,
        Target::Host(h) => lookup(h)?,
    };
    let mut c = cache.lock();
    // A handful of targets at most; drop stale ones instead of growing forever.
    c.retain(|_, (_, at)| at.elapsed() < RESOLVE_TTL);
    c.insert(key.to_string(), (ip, Instant::now()));
    Ok(ip)
}

/// One echo. `Ok(None)` is a lost packet, `Err` means we couldn't even try.
fn echo(ip: Ipv4Addr) -> Result<Option<u32>, String> {
    let handle = unsafe { IcmpCreateFile() }.map_err(|e| format!("ICMP unavailable: {e}"))?;
    let mut reply = [0u64; REPLY_WORDS];
    // No event and no APC routine: the call waits for the reply or the timeout.
    let count = unsafe {
        IcmpSendEcho2(
            handle,
            None,
            None,
            None,
            to_wire(ip),
            PAYLOAD.as_ptr().cast(),
            PAYLOAD.len() as u16,
            None,
            reply.as_mut_ptr().cast(),
            size_of_val(&reply) as u32,
            TIMEOUT_MS,
        )
    };
    let _ = unsafe { IcmpCloseHandle(handle) };
    if count == 0 {
        // Timed out, or the network said unreachable: both are a lost echo.
        return Ok(None);
    }
    // SAFETY: Windows wrote at least one ICMP_ECHO_REPLY at the start of the
    // buffer, which is large enough and 8-byte aligned.
    let r = unsafe { &*(reply.as_ptr() as *const ICMP_ECHO_REPLY) };
    // 0 is IP_SUCCESS; anything else (TTL expired, unreachable...) is a loss.
    Ok((r.Status == 0).then_some(r.RoundTripTime))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_names_and_addresses_are_pinged() {
        assert_eq!(parse_target("gateway"), Ok(Target::Gateway));
        assert_eq!(
            parse_target(" Example.COM. "),
            Ok(Target::Host("example.com".into()))
        );
        for bad in ["", "a b", "-x.com", "a..b", "http://x", "x;y"] {
            assert!(parse_target(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn addresses_survive_the_wire() {
        let ip = Ipv4Addr::new(192, 168, 1, 254);
        assert_eq!(from_wire(to_wire(ip)), ip);
    }
}
