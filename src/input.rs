//! Linux local files only. Check the same open description we read.
use std::{fs::OpenOptions, io::Read, os::unix::fs::OpenOptionsExt, path::Path};
use wasmtime::{Result, ensure};

pub const MANIFEST: usize = 64 << 10;
pub const CONTRACT: usize = 256 << 10;
pub const ARTIFACT: usize = 4 << 20;
pub const TOTAL: usize = 16 << 20;

pub fn read(path: &Path, limit: usize) -> Result<Vec<u8>> {
    let file = OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_NONBLOCK | libc::O_NOCTTY)
        .open(path)?;
    let meta = file.metadata()?;
    ensure!(meta.is_file(), "expected regular file");
    ensure!(meta.len() <= limit as u64, "input exceeds {limit} bytes");
    bounded(file, limit)
}
fn bounded(reader: impl Read, limit: usize) -> Result<Vec<u8>> {
    let mut bytes = Vec::new();
    reader
        .take(
            u64::try_from(limit)?
                .checked_add(1)
                .ok_or_else(|| wasmtime::format_err!("invalid limit"))?,
        )
        .read_to_end(&mut bytes)?;
    ensure!(bytes.len() <= limit, "input exceeds {limit} bytes");
    Ok(bytes)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn independent_of_metadata() {
        assert_eq!(bounded(&b"abc"[..], 3).unwrap(), b"abc");
        let mut data = &b"abcde"[..];
        assert!(bounded(&mut data, 3).is_err());
        assert_eq!(data, b"e");
    }
}
