//! The asset-source seam: whole assets by '/'-separated key.

use std::borrow::Cow;

/// Why an [`AssetSource`] could not answer.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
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
    /// An asset `key` was required but there is no such asset.
    #[error("{key}: not found")]
    NotFound {
        /// The key asked for.
        key: String,
    },
}

/// Why loading the open models, a pack, or a part of either failed.
///
/// An [`AssetError`](AssetError) or a [`stunt_gen::RecipeError`] keeps its own type inside;
/// [`LoadError::At`] names the file or row a failure came from, over the error that failed,
/// and [`LoadError::Message`] carries the validation failures that are a sentence already.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum LoadError {
    /// An asset could not be read or was absent.
    #[error(transparent)]
    Asset(#[from] AssetError),
    /// A recipe row could not be checked or built.
    #[error(transparent)]
    Recipe(#[from] stunt_gen::RecipeError),
    /// A pack order could not be parsed.
    #[error(transparent)]
    PackOrder(#[from] crate::packs::PackOrderError),
    /// `source` failed while reading or checking `context` (a file, pack or row).
    #[error("{context}: {source}")]
    At {
        /// The file, pack or row being read or checked.
        context: String,
        /// The failure inside it.
        #[source]
        source: Box<Self>,
    },
    /// A validation failure stated as a message.
    #[error("{message}")]
    Message {
        /// What is wrong.
        message: String,
    },
}

impl LoadError {
    /// A validation failure stated as `message`.
    pub(crate) fn message(message: impl Into<String>) -> Self {
        Self::Message {
            message: message.into(),
        }
    }

    /// `source` reframed as a failure while reading or checking `context`.
    pub(crate) fn at(context: impl Into<String>, source: impl Into<Self>) -> Self {
        Self::At {
            context: context.into(),
            source: Box::new(source.into()),
        }
    }
}

impl From<String> for LoadError {
    fn from(message: String) -> Self {
        Self::message(message)
    }
}

impl From<&str> for LoadError {
    fn from(message: &str) -> Self {
        Self::message(message)
    }
}

impl From<toml::de::Error> for LoadError {
    fn from(error: toml::de::Error) -> Self {
        Self::message(error.to_string())
    }
}

impl From<std::io::Error> for LoadError {
    fn from(error: std::io::Error) -> Self {
        Self::message(error.to_string())
    }
}

impl From<std::num::ParseIntError> for LoadError {
    fn from(error: std::num::ParseIntError) -> Self {
        Self::message(error.to_string())
    }
}

impl From<std::num::ParseFloatError> for LoadError {
    fn from(error: std::num::ParseFloatError) -> Self {
        Self::message(error.to_string())
    }
}

impl From<image::ImageError> for LoadError {
    fn from(error: image::ImageError) -> Self {
        Self::message(error.to_string())
    }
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
