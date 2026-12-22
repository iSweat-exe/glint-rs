// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! The signing key of the releases (minisign). The app holds the public half
//! (`release-key.pub`); the private half, encrypted with a password, stays
//! with whoever releases and in the repository's secrets. Public key and
//! signature are written as the app reads them: the minisign text, in base64.

use std::fs;
use std::io::{Cursor, Write};
use std::path::{Path, PathBuf};

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use minisign::{KeyAlgorithm, KeyPair, SecretKeyBox};

use crate::version;

const PUBLIC_KEY_FILE: &str = "crates/services/glint-update/release-key.pub";
const KEY_VAR: &str = "GLINT_SIGNING_KEY";
const PASSWORD_VAR: &str = "GLINT_SIGNING_PASSWORD";

/// Makes a new pair: the private key in `~/.glint/signing.key`, the public one
/// in the repository. Asks for a password.
pub fn generate(root: &Path) -> Result<String, String> {
    // An empty or relative home would put the private key in the repository.
    let home = ["USERPROFILE", "HOME"]
        .into_iter()
        .filter_map(std::env::var_os)
        .map(PathBuf::from)
        .find(|p| p.is_absolute())
        .ok_or("no home folder")?;
    let key = home.join(".glint").join("signing.key");
    write_pair(&key, &root.join(PUBLIC_KEY_FILE), None)?;
    Ok(format!(
        "private key: {key}\n\
         public key:  {PUBLIC_KEY_FILE} (commit it)\n\n\
         In the repository's Settings > Secrets and variables > Actions, add:\n  \
         {KEY_VAR}       the content of the private key file\n  \
         {PASSWORD_VAR}  its password\n\n\
         Keep a backup of both: without them, installed copies cannot be updated.",
        key = key.display()
    ))
}

/// `password`: `None` asks for it in the terminal.
fn write_pair(key: &Path, public: &Path, password: Option<String>) -> Result<(), String> {
    // Ed25519: what the app verifies (the crate's default is another).
    let pair = KeyPair::generate_encrypted_keypair(KeyAlgorithm::Ed25519, password)
        .map_err(|e| e.to_string())?;
    let secret = pair
        .sk
        .to_box(None)
        .map_err(|e| e.to_string())?
        .into_string();
    let public_text = pair.pk.to_box().map_err(|e| e.to_string())?.into_string();
    if let Some(dir) = key.parent() {
        fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    }
    // Never over an existing key: it may be the only copy.
    fs::File::create_new(key)
        .and_then(|mut file| file.write_all(secret.as_bytes()))
        .map_err(|e| format!("{}: {e}", key.display()))?;
    fs::write(public, format!("{}\n", STANDARD.encode(public_text)))
        .map_err(|e| format!("{}: {e}", public.display()))
}

/// Signs the installer of the current version, with the key of the
/// environment: `<installer>.sig`.
pub fn sign(root: &Path) -> Result<String, String> {
    let secret = std::env::var(KEY_VAR).map_err(|_| format!("{KEY_VAR} is not set"))?;
    let password = std::env::var(PASSWORD_VAR).unwrap_or_default();
    let version = version::current(root)?;
    let installer = root
        .join("target")
        .join("installer")
        .join(format!("Glint_{version}_x64-setup.exe"));
    let data = fs::read(&installer).map_err(|e| format!("{}: {e}", installer.display()))?;
    let signature = signature_of(&data, &secret, password)?;
    let mut out = installer.into_os_string();
    out.push(".sig");
    fs::write(&out, signature).map_err(|e| e.to_string())?;
    Ok(format!("signed: {}", Path::new(&out).display()))
}

fn signature_of(data: &[u8], secret: &str, password: String) -> Result<String, String> {
    let key = SecretKeyBox::from_string(secret)
        .and_then(|b| b.into_secret_key(Some(password)))
        .map_err(|e| format!("the private key or its password: {e}"))?;
    let signature = minisign::sign(None, &key, Cursor::new(data), None, None)
        .map_err(|e| e.to_string())?
        .into_string();
    Ok(STANDARD.encode(signature))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::feed;

    #[test]
    fn what_is_signed_here_the_app_accepts() {
        let dir = std::env::temp_dir().join(format!("glint-keys-{}", std::process::id()));
        let (key, public) = (dir.join("signing.key"), dir.join("key.pub"));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        write_pair(&key, &public, Some("secret".into())).unwrap();
        let secret = fs::read_to_string(&key).unwrap();
        let public_key = fs::read_to_string(&public).unwrap();
        let signature = signature_of(b"installer", &secret, "secret".into()).unwrap();
        feed::verify(&public_key, &signature, b"installer").unwrap();
        assert!(feed::verify(&public_key, &signature, b"tampered").is_err());
        assert!(signature_of(b"installer", &secret, "wrong".into()).is_err());
        // The private key is not overwritten.
        assert!(write_pair(&key, &public, Some("secret".into())).is_err());
        let _ = fs::remove_dir_all(&dir);
    }
}
