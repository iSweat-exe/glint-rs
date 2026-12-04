// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! Finds Hue bridges on the LAN with mDNS (RFC 6762), the way Signify
//! documents: bridges announce the `_hue._tcp.local` service. Glint sends one
//! question to the mDNS group from an ordinary port, so bridges answer it
//! directly ("legacy unicast", RFC 6762 §6.7); nothing listens on port 5353
//! and nothing is sent outside the LAN (no cloud discovery).

use std::net::{Ipv4Addr, SocketAddr, UdpSocket};
use std::time::{Duration, Instant};

const SERVICE: &str = "_hue._tcp.local";
const GROUP: (Ipv4Addr, u16) = (Ipv4Addr::new(224, 0, 0, 251), 5353);
const LISTEN: Duration = Duration::from_millis(2500);

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Bridge {
    pub ip: String,
    /// Lowercase bridge ID from the announcement, when given.
    pub bridge_id: Option<String>,
    pub name: String,
}

/// The question: PTR records for `_hue._tcp.local`.
pub fn query() -> Vec<u8> {
    let mut p = vec![0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0];
    for label in SERVICE.split('.') {
        p.push(label.len() as u8);
        p.extend_from_slice(label.as_bytes());
    }
    p.extend_from_slice(&[0, 0, 12, 0, 1]);
    p
}

fn u16_at(p: &[u8], i: usize) -> Option<u16> {
    Some(u16::from_be_bytes([*p.get(i)?, *p.get(i + 1)?]))
}

/// Reads a (possibly compressed) name at `pos`; returns it and where the
/// record continues.
fn read_name(p: &[u8], mut pos: usize) -> Option<(String, usize)> {
    let mut labels: Vec<String> = Vec::new();
    let mut end = None;
    for _ in 0..64 {
        let len = *p.get(pos)? as usize;
        if len == 0 {
            return Some((labels.join("."), end.unwrap_or(pos + 1)));
        }
        if len & 0xc0 == 0xc0 {
            let target = (u16_at(p, pos)? & 0x3fff) as usize;
            end.get_or_insert(pos + 2);
            pos = target;
            continue;
        }
        let label = p.get(pos + 1..pos + 1 + len)?;
        labels.push(String::from_utf8_lossy(label).into_owned());
        pos += 1 + len;
    }
    None
}

/// What one answer says about a bridge. `from`: who sent it.
pub fn parse(p: &[u8], from: Ipv4Addr) -> Option<Bridge> {
    let (qd, an, ns, ar) = (u16_at(p, 4)?, u16_at(p, 6)?, u16_at(p, 8)?, u16_at(p, 10)?);
    let mut pos = 12;
    for _ in 0..qd {
        pos = read_name(p, pos)?.1 + 4;
    }
    let (mut hue, mut name, mut id, mut ip) = (false, None, None, None);
    for _ in 0..(an as usize + ns as usize + ar as usize) {
        let (owner, next) = read_name(p, pos)?;
        let kind = u16_at(p, next)?;
        let len = u16_at(p, next + 8)? as usize;
        let data = next + 10;
        let rdata = p.get(data..data + len)?;
        let is_service = |n: &str| {
            n.eq_ignore_ascii_case(SERVICE)
                || n.to_ascii_lowercase().ends_with(&format!(".{SERVICE}"))
        };
        match kind {
            // PTR: the service → "Hue Bridge - 23A4B5._hue._tcp.local"
            12 if owner.eq_ignore_ascii_case(SERVICE) => {
                hue = true;
                if let Some((instance, _)) = read_name(p, data) {
                    name = instance.split('.').next().map(str::to_string);
                }
            }
            // TXT: "bridgeid=001788fffe23a4b5", "modelid=BSB002"
            16 if is_service(&owner) => {
                hue = true;
                let mut i = 0;
                while i < rdata.len() {
                    let n = rdata[i] as usize;
                    let entry =
                        String::from_utf8_lossy(rdata.get(i + 1..i + 1 + n).unwrap_or_default());
                    if let Some(v) = entry.strip_prefix("bridgeid=")
                        && v.len() == 16
                        && v.chars().all(|c| c.is_ascii_hexdigit())
                    {
                        id = Some(v.to_ascii_lowercase());
                    }
                    i += 1 + n;
                }
            }
            // A: the bridge's address.
            1 if len == 4 => ip = Some(Ipv4Addr::new(rdata[0], rdata[1], rdata[2], rdata[3])),
            _ => {}
        }
        pos = data + len;
    }
    if !hue {
        return None;
    }
    // The address it announces, if local; else the one it answered from.
    let ip = ip
        .filter(|a| a.is_private() || a.is_link_local())
        .unwrap_or(from);
    if !(ip.is_private() || ip.is_link_local()) {
        return None;
    }
    Some(Bridge {
        ip: ip.to_string(),
        bridge_id: id,
        name: name.unwrap_or_else(|| "Hue Bridge".into()),
    })
}

/// Asks the LAN and collects answers for a couple of seconds.
pub fn discover() -> Result<Vec<Bridge>, String> {
    let socket = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, 0)).map_err(|e| e.to_string())?;
    socket
        .set_multicast_ttl_v4(255)
        .map_err(|e| e.to_string())?;
    socket
        .set_read_timeout(Some(Duration::from_millis(250)))
        .map_err(|e| e.to_string())?;
    let q = query();
    socket
        .send_to(&q, GROUP)
        .map_err(|e| format!("Couldn't search the network ({e})"))?;
    let start = Instant::now();
    let mut resent = false;
    let mut found: Vec<Bridge> = Vec::new();
    let mut buf = [0u8; 4096];
    while start.elapsed() < LISTEN {
        // One more question halfway, in case the first was lost (Wi-Fi drops multicast).
        if !resent && start.elapsed() > LISTEN / 2 {
            let _ = socket.send_to(&q, GROUP);
            resent = true;
        }
        match socket.recv_from(&mut buf) {
            Ok((n, SocketAddr::V4(from))) => {
                if let Some(b) = parse(&buf[..n], *from.ip())
                    && !found.iter().any(|f| f.ip == b.ip)
                {
                    found.push(b);
                }
            }
            Ok(_) => {}
            Err(e)
                if matches!(
                    e.kind(),
                    std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut
                ) => {}
            Err(e) => {
                log::debug!("mdns: {e}");
            }
        }
    }
    Ok(found)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn name(out: &mut Vec<u8>, n: &str) {
        for l in n.split('.') {
            out.push(l.len() as u8);
            out.extend_from_slice(l.as_bytes());
        }
        out.push(0);
    }

    fn record(out: &mut Vec<u8>, owner: &[u8], kind: u16, rdata: &[u8]) {
        out.extend_from_slice(owner);
        out.extend_from_slice(&kind.to_be_bytes());
        out.extend_from_slice(&[0x80, 0x01, 0, 0, 0x11, 0x94]);
        out.extend_from_slice(&(rdata.len() as u16).to_be_bytes());
        out.extend_from_slice(rdata);
    }

    /// The shape of a bridge's answer: PTR in answers; TXT, SRV and A in
    /// additionals, with compression pointers, like a BSB002 sends.
    fn answer(a: [u8; 4]) -> Vec<u8> {
        let mut p = vec![0, 0, 0x84, 0, 0, 0, 0, 1, 0, 0, 0, 3];
        let service_at = p.len() as u8;
        let mut service = vec![];
        name(&mut service, SERVICE);
        let mut instance = vec![];
        let label = "Hue Bridge - 23A4B5";
        instance.push(label.len() as u8);
        instance.extend_from_slice(label.as_bytes());
        instance.extend_from_slice(&[0xc0, service_at]);
        // PTR: the service name in full; its rdata (the instance) starts
        // after the owner and the 10 bytes of type, class, TTL and length.
        let instance_at = (p.len() + service.len() + 10) as u8;
        record(&mut p, &service, 12, &instance);
        let txt: Vec<u8> = ["bridgeid=001788fffe23a4b5", "modelid=BSB002"]
            .iter()
            .flat_map(|s| std::iter::once(s.len() as u8).chain(s.bytes()))
            .collect();
        record(&mut p, &[0xc0, instance_at], 16, &txt);
        let mut srv = vec![0, 0, 0, 0, 0x01, 0xbb];
        name(&mut srv, "001788fffe23a4b5.local");
        record(&mut p, &[0xc0, instance_at], 33, &srv);
        let mut host = vec![];
        name(&mut host, "001788fffe23a4b5.local");
        record(&mut p, &host, 1, &a);
        p
    }

    #[test]
    fn asks_for_the_hue_service() {
        let q = query();
        assert_eq!(&q[..12], &[0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0]);
        assert_eq!(read_name(&q, 12).unwrap(), (SERVICE.to_string(), 12 + 17));
        assert_eq!(&q[q.len() - 4..], &[0, 12, 0, 1]);
    }

    #[test]
    fn reads_a_bridge_answer() {
        let b = parse(&answer([192, 168, 1, 30]), Ipv4Addr::new(192, 168, 1, 30)).unwrap();
        assert_eq!(
            b,
            Bridge {
                ip: "192.168.1.30".into(),
                bridge_id: Some("001788fffe23a4b5".into()),
                name: "Hue Bridge - 23A4B5".into()
            }
        );
    }

    #[test]
    fn ignores_public_addresses_and_other_services() {
        assert!(parse(&answer([8, 8, 8, 8]), Ipv4Addr::new(8, 8, 8, 8)).is_none());
        // A public A record falls back to the (private) sender.
        assert_eq!(
            parse(&answer([8, 8, 8, 8]), Ipv4Addr::new(10, 0, 0, 7))
                .unwrap()
                .ip,
            "10.0.0.7"
        );
        let mut other = vec![0, 0, 0x84, 0, 0, 0, 0, 1, 0, 0, 0, 0];
        name(&mut other, "_googlecast._tcp.local");
        let mut rdata = vec![];
        name(&mut rdata, "tv._googlecast._tcp.local");
        let owner = other[12..].to_vec();
        other.truncate(12);
        record(&mut other, &owner, 12, &rdata);
        assert!(parse(&other, Ipv4Addr::new(192, 168, 1, 40)).is_none());
    }

    #[test]
    fn survives_garbage() {
        assert!(parse(&[], Ipv4Addr::new(192, 168, 1, 1)).is_none());
        assert!(
            parse(
                &[0, 0, 0x84, 0, 0, 0, 0, 5, 0, 0, 0, 0, 0xc0, 12],
                Ipv4Addr::new(192, 168, 1, 1)
            )
            .is_none(),
            "pointer loop"
        );
        let mut cut = answer([192, 168, 1, 30]);
        cut.truncate(cut.len() - 3);
        assert!(parse(&cut, Ipv4Addr::new(192, 168, 1, 30)).is_none());
    }
}
