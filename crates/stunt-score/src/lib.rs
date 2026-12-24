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
    let mut file = std::fs::File::open(path)?;
    let mut hasher = Sha256::new();
    std::io::copy(&mut file, &mut HasherWriter(&mut hasher))?;
    Ok(hex(&hasher.finalize()))
}

/// A `Sha256` as an [`std::io::Write`]: `digest` 0.11 provides no `io::Write`
/// for `Sha256`, so this adapter lets `io::copy` drive [`sha256_file`]'s loop
/// instead of a hand-rolled `fill_buf`/`consume`.
struct HasherWriter<'a>(&'a mut Sha256);

impl std::io::Write for HasherWriter<'_> {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        self.0.update(buf);
        Ok(buf.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

fn hex(digest: &[u8]) -> String {
    digest.iter().fold(String::with_capacity(64), |mut hex, b| {
        let _ = write!(hex, "{b:02x}");
        hex
    })
}
