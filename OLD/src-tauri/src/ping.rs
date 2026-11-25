//! ICMP echo ("ping") for the Ping widget.
//!
//! Uses `IcmpSendEcho2` from iphlpapi, the documented way to ping on Windows
//! without admin rights (raw sockets would need elevation). Each call sends a
//! single echo: the page sets the pace (about one per second, only while the
//! widget is visible) and keeps the history, so nothing runs here when nobody
//! is looking at the result.

use std::collections::HashMap;
use std::net::{Ipv4Addr, SocketAddr, ToSocketAddrs};
use std::sync::OnceLock;
use std::time::{Duration, Instant};

use parking_lot::Mutex;
use serde::Serialize;
use windows::Win32::NetworkManagement::IpHelper::{
    GetBestRoute, ICMP_ECHO_REPLY, IcmpCloseHandle, IcmpCreateFile, IcmpSendEcho2, MIB_IPFORWARDROW,
};

/// A reply slower than this counts as lost: a game would stutter anyway.
const TIMEOUT_MS: u32 = 1000;
/// Same size as `ping.exe` sends, so the numbers compare with what people know.
const PAYLOAD: [u8; 32] = *b"Glint latency check, 32 bytes..!";
/// Names and the gateway are looked up again after this, not on every echo:
/// a DNS query per second would cost more than the ping itself.
const RESOLVE_TTL: Duration = Duration::from_secs(60);
/// Windows wants room for one reply, the echoed data, an 8-byte ICMP error and
/// an IO_STATUS_BLOCK. Kept in u64s so the reply struct is aligned.
const REPLY_WORDS: usize = (size_of::<ICMP_ECHO_REPLY>() + PAYLOAD.len() + 8 + 16).div_ceil(8) + 1;

#[derive(Serialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct PingReply {
    /// The address actually pinged, shown so a wrong host is easy to spot.
    address: String,
    /// Round trip in ms, or `None` when the echo was lost (timeout, unreachable).
    rtt: Option<u32>,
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

fn send(raw: &str) -> Result<PingReply, String> {
    let target = parse_target(raw)?;
    let ip = resolve(&target)?;
    Ok(PingReply {
        address: ip.to_string(),
        rtt: echo(ip)?,
    })
}

#[tauri::command]
pub async fn ping_send(target: String) -> Result<PingReply, String> {
    tauri::async_runtime::spawn_blocking(move || send(&target))
        .await
        .map_err(|e| e.to_string())?
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn targets() {
        assert_eq!(parse_target("gateway"), Ok(Target::Gateway));
        assert_eq!(
            parse_target(" 1.1.1.1 "),
            Ok(Target::Host("1.1.1.1".into()))
        );
        assert_eq!(
            parse_target("Game-Server.example.COM."),
            Ok(Target::Host("game-server.example.com".into()))
        );
        for bad in [
            "",
            "a b",
            "http://x.com",
            "x..com",
            "-x.com",
            "x.com/path",
            "a;b",
            "[::1]",
        ] {
            assert!(parse_target(bad).is_err(), "{bad:?} should be refused");
        }
        assert!(parse_target(&"a.".repeat(130)).is_err());
    }

    #[test]
    fn wire_order() {
        let ip = Ipv4Addr::new(192, 168, 1, 254);
        assert_eq!(from_wire(to_wire(ip)), ip);
        assert_eq!(to_wire(ip).to_ne_bytes(), [192, 168, 1, 254]);
    }

    #[test]
    fn loopback_answers() {
        // Real API call: loopback always answers, with or without a network.
        let reply = send("127.0.0.1").expect("ICMP should work without admin rights");
        assert_eq!(reply.address, "127.0.0.1");
        assert!(reply.rtt.is_some_and(|ms| ms < TIMEOUT_MS));
    }
}
