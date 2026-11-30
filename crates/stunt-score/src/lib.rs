//! The parity engine: scores a render store against a capture (`[I6]`).
//!
//! Moved out of `stunt-cli` (#699) so the scorer is callable as a library; it depends on no
//! GPU crate. `stuntreel parity` parses its arguments into [`parity::Options`] and calls [`parity::run`].

pub mod parity;
pub mod parity_artifacts;
pub mod render_store;
#[cfg(test)]
mod test_support;

use std::fmt::Write as _;
use std::io::{BufRead as _, BufReader};
use std::path::Path;

use sha2::{Digest as _, Sha256};

/// Lowercase hex SHA-256.
#[must_use]
pub fn sha256(bytes: &[u8]) -> String {
    hex(&Sha256::digest(bytes))
}

/// Lowercase hex SHA-256 of a file's bytes, read in pieces so a large plane is never held whole.
///
/// # Errors
///
/// The I/O error from opening or reading `path`.
pub fn sha256_file(path: &Path) -> std::io::Result<String> {
    let mut reader = BufReader::new(std::fs::File::open(path)?);
    let mut hasher = Sha256::new();
    loop {
        let chunk = reader.fill_buf()?;
        if chunk.is_empty() {
            break;
        }
        hasher.update(chunk);
        let used = chunk.len();
        reader.consume(used);
    }
    Ok(hex(&hasher.finalize()))
}

fn hex(digest: &[u8]) -> String {
    digest.iter().fold(String::with_capacity(64), |mut hex, b| {
        let _ = write!(hex, "{b:02x}");
        hex
    })
}
