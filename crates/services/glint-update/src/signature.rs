// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! The signature of an installer (minisign, the key and the signatures as
//! Tauri's updater writes them: the whole minisign file, in base64).

use minisign_verify::{PublicKey, Signature};

/// Standard base64, padded or not; whitespace ignored.
fn base64(text: &str) -> Option<Vec<u8>> {
    let mut out = Vec::with_capacity(text.len() * 3 / 4);
    let (mut acc, mut bits) = (0u32, 0u32);
    for c in text.bytes() {
        let v = match c {
            b'A'..=b'Z' => c - b'A',
            b'a'..=b'z' => c - b'a' + 26,
            b'0'..=b'9' => c - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            b'=' | b'\n' | b'\r' | b' ' => continue,
            _ => return None,
        };
        acc = (acc << 6) | u32::from(v);
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((acc >> bits) as u8);
            acc &= (1 << bits) - 1;
        }
    }
    Some(out)
}

fn text(b64: &str) -> Result<String, String> {
    base64(b64)
        .and_then(|b| String::from_utf8(b).ok())
        .ok_or_else(|| "a signature or a key is not valid base64".to_string())
}

/// `data` was signed with the private key of `public_key`.
pub(crate) fn verify(public_key: &str, signature: &str, data: &[u8]) -> Result<(), String> {
    let key = PublicKey::decode(&text(public_key)?).map_err(|e| format!("the key: {e}"))?;
    let sig = Signature::decode(&text(signature)?).map_err(|e| format!("the signature: {e}"))?;
    key.verify(data, &sig, true)
        .map_err(|_| "the installer's signature does not match: it was not installed".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn base64_is_read() {
        assert_eq!(base64("aGVsbG8=").unwrap(), b"hello");
        assert_eq!(base64("aGVsbG8").unwrap(), b"hello");
        assert_eq!(base64("aGVs\nbG8=").unwrap(), b"hello");
        assert!(base64("a$b").is_none());
    }

    #[test]
    fn the_key_of_the_releases_is_valid() {
        assert!(PublicKey::decode(&text(crate::PUBLIC_KEY).unwrap()).is_ok());
    }

    #[test]
    fn what_is_not_signed_is_refused() {
        let bad = "Zm9v";
        assert!(verify(crate::PUBLIC_KEY, bad, b"installer").is_err());
        assert!(verify("###", bad, b"installer").is_err());
    }
}
