//! The asset-source seam: whole assets by '/'-separated key.

use std::borrow::Cow;

/// Why an [`AssetSource`] could not answer.
#[derive(Debug, thiserror::Error)]
pub enum AssetError {
    /// The backing store failed to read `key`, for example a disk error.
    #[error("cannot read asset {key}: {message}")]
    Read {
        /// The key asked for.
        key: String,
        /// The store's own description of the failure.
        message: String,
    },
    /// An asset exists but is not UTF-8 text.
    #[error("asset {key} is not UTF-8 text")]
    NotText {
        /// The key asked for.
        key: String,
    },
    /// A zip archive could not be read.
    #[error("cannot read zip archive: {0}")]
    Zip(String),
}

/// A read-only store of whole assets, keyed by '/'-separated paths such as
/// `props/house.glb`.
///
/// Lookup ignores ASCII case, as DOS does; unlike a `VfsArchive` (`[I8]`), a source keeps each
/// key's own spelling rather than uppercasing it. The trait is
/// synchronous: a browser fetches (and unzips) everything before it calls in.
pub trait AssetSource {
    /// The whole bytes of `key`, or `Ok(None)` when there is no such asset.
    ///
    /// # Errors
    /// [`AssetError::Read`] when the asset exists but cannot be read.
    fn read(&self, key: &str) -> Result<Option<Cow<'_, [u8]>>, AssetError>;

    /// The keys directly under `prefix` (which ends in '/', or is empty for the root), sorted
    /// by byte order, not recursing into sub-folders, each spelled as the store spells it.
    ///
    /// # Errors
    /// [`AssetError::Read`] when the store cannot be listed.
    fn list(&self, prefix: &str) -> Result<Vec<String>, AssetError>;

    /// `key` as UTF-8 text, or `Ok(None)` when absent.
    ///
    /// # Errors
    /// As [`AssetSource::read`], and [`AssetError::NotText`] when the bytes are not UTF-8.
    fn read_text(&self, key: &str) -> Result<Option<String>, AssetError> {
        let Some(bytes) = self.read(key)? else {
            return Ok(None);
        };
        String::from_utf8(bytes.into_owned())
            .map(Some)
            .map_err(|_| AssetError::NotText {
                key: key.to_owned(),
            })
    }
}
