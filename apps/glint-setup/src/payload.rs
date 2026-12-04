// Copyright (c) 2026 Glint. All rights reserved.
// Glint proprietary and confidential source code. Copying, modification,
// distribution or use without Glint's prior written permission is prohibited.

//! What the installer carries: a zip appended to its own exe.
//!
//! ```text
//! [ installer ][ zip ][ SHA-256 of the zip: 32 ][ zip size: u64 ][ GLNTPAYL ]
//! ```
//!
//! - The zip holds the app: `glint.exe`, and what goes next to it.
//! - The hash tells a download that was cut or damaged. It is not a signature:
//!   the updater checks the whole installer against Glint's minisign key before
//!   it runs it, and a first download comes from the release page.
//! - The installer alone (the file up to the zip) is the uninstaller: the
//!   install copies it into the folder, see [`Payload::lean_len`].
//!
//! Without a payload the installer is in demonstration mode: nothing is written.

use std::fs::File;
use std::io::{self, BufReader, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};

use sha2::{Digest, Sha256};
use zip::ZipArchive;

const MAGIC: &[u8; 8] = b"GLNTPAYL";
/// Hash (32) + zip size (8) + marker (8).
const TRAILER_LEN: u64 = 32 + 8 + 8;

#[derive(Debug)]
pub enum PayloadError {
    Io(io::Error),
    /// The end of the file announces a payload, but it does not hold together.
    Corrupt(&'static str),
    Zip(zip::result::ZipError),
}

impl std::fmt::Display for PayloadError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Io(e) => write!(f, "{e}"),
            Self::Corrupt(why) => write!(f, "damaged installer: {why}"),
            Self::Zip(e) => write!(f, "unreadable archive: {e}"),
        }
    }
}

impl std::error::Error for PayloadError {}

impl From<io::Error> for PayloadError {
    fn from(e: io::Error) -> Self {
        Self::Io(e)
    }
}

impl From<zip::result::ZipError> for PayloadError {
    fn from(e: zip::result::ZipError) -> Self {
        Self::Zip(e)
    }
}

/// A file of the payload.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    /// Its place in the archive.
    pub index: usize,
    /// Relative to the install folder, with Windows' separators.
    pub path: PathBuf,
    /// Its size once extracted.
    pub size: u64,
    pub is_dir: bool,
}

/// The payload at the end of an exe.
#[derive(Debug, Clone)]
pub struct Payload {
    file: PathBuf,
    zip_start: u64,
    zip_len: u64,
    hash: [u8; 32],
    entries: Vec<Entry>,
}

impl Payload {
    /// The running exe's payload, if it has one.
    pub fn from_current_exe() -> Result<Option<Self>, PayloadError> {
        Self::from_file(&std::env::current_exe()?)
    }

    /// A file's payload; `None` when it carries none.
    pub fn from_file(path: &Path) -> Result<Option<Self>, PayloadError> {
        let mut file = File::open(path)?;
        let total = file.metadata()?.len();
        if total < TRAILER_LEN {
            return Ok(None);
        }
        file.seek(SeekFrom::Start(total - TRAILER_LEN))?;
        let mut trailer = [0u8; TRAILER_LEN as usize];
        file.read_exact(&mut trailer)?;
        if &trailer[trailer.len() - 8..] != MAGIC {
            return Ok(None);
        }
        let mut hash = [0u8; 32];
        hash.copy_from_slice(&trailer[..32]);
        let mut len = [0u8; 8];
        len.copy_from_slice(&trailer[32..40]);
        let zip_len = u64::from_le_bytes(len);
        let zip_start = (total - TRAILER_LEN)
            .checked_sub(zip_len)
            .ok_or(PayloadError::Corrupt(
                "the announced size is larger than the file",
            ))?;
        let mut payload = Self {
            file: path.to_path_buf(),
            zip_start,
            zip_len,
            hash,
            entries: Vec::new(),
        };
        payload.entries = payload.read_entries()?;
        Ok(Some(payload))
    }

    fn read_entries(&self) -> Result<Vec<Entry>, PayloadError> {
        let mut archive = self.archive()?;
        let mut entries = Vec::with_capacity(archive.len());
        for index in 0..archive.len() {
            let file = archive.by_index_raw(index)?;
            // `enclosed_name` refuses absolute paths and `..`.
            let path = file
                .enclosed_name()
                .ok_or(PayloadError::Corrupt("a path leaves the install folder"))?;
            entries.push(Entry {
                index,
                path,
                size: file.size(),
                is_dir: file.is_dir(),
            });
        }
        Ok(entries)
    }

    /// The archive, read from the file as it is needed.
    pub fn archive(&self) -> Result<ZipArchive<Section>, PayloadError> {
        let section = Section::open(&self.file, self.zip_start, self.zip_len)?;
        Ok(ZipArchive::new(section)?)
    }

    pub fn entries(&self) -> &[Entry] {
        &self.entries
    }

    /// The files' size once extracted.
    pub fn unpacked_size(&self) -> u64 {
        self.entries.iter().map(|e| e.size).sum()
    }

    /// The installer alone: this many bytes from the start of its file.
    pub fn lean_len(&self) -> u64 {
        self.zip_start
    }

    pub fn file(&self) -> &Path {
        &self.file
    }

    /// The zip is what the packer hashed.
    pub fn is_intact(&self) -> io::Result<bool> {
        let mut section = Section::open(&self.file, self.zip_start, self.zip_len)?;
        let mut hasher = Sha256::new();
        let mut buf = vec![0u8; 256 * 1024];
        loop {
            let n = section.read(&mut buf)?;
            if n == 0 {
                break;
            }
            hasher.update(&buf[..n]);
        }
        let hash: [u8; 32] = hasher.finalize().into();
        Ok(hash == self.hash)
    }
}

/// A window on part of a file: the zip.
#[derive(Debug)]
pub struct Section {
    inner: BufReader<File>,
    start: u64,
    len: u64,
    pos: u64,
}

impl Section {
    fn open(path: &Path, start: u64, len: u64) -> io::Result<Self> {
        let mut file = File::open(path)?;
        file.seek(SeekFrom::Start(start))?;
        Ok(Self {
            inner: BufReader::with_capacity(64 * 1024, file),
            start,
            len,
            pos: 0,
        })
    }
}

impl Read for Section {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        let remaining = self.len.saturating_sub(self.pos);
        let want = buf
            .len()
            .min(usize::try_from(remaining).unwrap_or(usize::MAX));
        if want == 0 {
            return Ok(0);
        }
        let n = self.inner.read(&mut buf[..want])?;
        self.pos += n as u64;
        Ok(n)
    }
}

impl Seek for Section {
    fn seek(&mut self, from: SeekFrom) -> io::Result<u64> {
        let target = match from {
            SeekFrom::Start(n) => i128::from(n),
            SeekFrom::End(n) => i128::from(self.len) + i128::from(n),
            SeekFrom::Current(n) => i128::from(self.pos) + i128::from(n),
        };
        let target = u64::try_from(target)
            .map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, "negative position"))?;
        if target != self.pos {
            self.inner.seek(SeekFrom::Start(self.start + target))?;
            self.pos = target;
        }
        Ok(target)
    }
}

/// `out`: the installer `lean` with the zip `zip` after it, and the trailer.
pub fn write_payload(lean: &Path, zip: &Path, out: &Path) -> io::Result<()> {
    let mut hasher = Sha256::new();
    let mut output = io::BufWriter::new(File::create(out)?);
    io::copy(&mut File::open(lean)?, &mut output)?;
    let mut zip_len = 0u64;
    let mut zip_file = File::open(zip)?;
    let mut buf = vec![0u8; 256 * 1024];
    loop {
        let n = zip_file.read(&mut buf)?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
        output.write_all(&buf[..n])?;
        zip_len += n as u64;
    }
    let hash: [u8; 32] = hasher.finalize().into();
    output.write_all(&hash)?;
    output.write_all(&zip_len.to_le_bytes())?;
    output.write_all(MAGIC)?;
    output.flush()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("glint-setup-{}-{name}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    /// A zip of `files`.
    fn zip_of(path: &Path, files: &[(&str, &[u8])]) {
        let mut zip = zip::ZipWriter::new(File::create(path).unwrap());
        for (name, bytes) in files {
            let stored = zip::write::SimpleFileOptions::default()
                .compression_method(zip::CompressionMethod::Stored);
            zip.start_file(*name, stored).unwrap();
            zip.write_all(bytes).unwrap();
        }
        zip.finish().unwrap();
    }

    #[test]
    fn a_payload_is_found_and_intact() {
        let dir = temp("round");
        let (lean, zip, out) = (dir.join("lean.exe"), dir.join("a.zip"), dir.join("out.exe"));
        std::fs::write(&lean, b"MZ-installer").unwrap();
        zip_of(&zip, &[("glint.exe", b"app"), ("notes/a.txt", b"hello")]);
        write_payload(&lean, &zip, &out).unwrap();

        let p = Payload::from_file(&out).unwrap().unwrap();
        assert_eq!(p.lean_len(), b"MZ-installer".len() as u64);
        assert_eq!(p.entries().len(), 2);
        assert_eq!(p.unpacked_size(), 3 + 5);
        assert!(p.is_intact().unwrap());
        let mut text = String::new();
        p.archive()
            .unwrap()
            .by_name("notes/a.txt")
            .unwrap()
            .read_to_string(&mut text)
            .unwrap();
        assert_eq!(text, "hello");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_damaged_zip_is_noticed() {
        let dir = temp("damage");
        let (lean, zip, out) = (dir.join("lean.exe"), dir.join("a.zip"), dir.join("out.exe"));
        std::fs::write(&lean, b"MZ").unwrap();
        zip_of(&zip, &[("glint.exe", b"app")]);
        write_payload(&lean, &zip, &out).unwrap();
        let mut bytes = std::fs::read(&out).unwrap();
        // A byte of the stored file, well inside the zip.
        let at = bytes.windows(3).position(|w| w == b"app").unwrap();
        bytes[at] ^= 0xff;
        std::fs::write(&out, bytes).unwrap();
        let p = Payload::from_file(&out).unwrap().unwrap();
        assert!(!p.is_intact().unwrap());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_file_without_payload_has_none() {
        let dir = temp("none");
        let file = dir.join("plain.exe");
        std::fs::write(&file, vec![7u8; 4096]).unwrap();
        assert!(Payload::from_file(&file).unwrap().is_none());
        std::fs::write(&file, b"tiny").unwrap();
        assert!(Payload::from_file(&file).unwrap().is_none());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_size_larger_than_the_file_is_refused() {
        let dir = temp("lie");
        let file = dir.join("lie.exe");
        let mut bytes = vec![0u8; 16];
        bytes.extend_from_slice(&[0u8; 32]);
        bytes.extend_from_slice(&u64::MAX.to_le_bytes());
        bytes.extend_from_slice(MAGIC);
        std::fs::write(&file, bytes).unwrap();
        assert!(matches!(
            Payload::from_file(&file),
            Err(PayloadError::Corrupt(_))
        ));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
