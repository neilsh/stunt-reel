//! Where the open-model tables and the asset packs sit in an [`AssetSource`], so the loaders
//! take keys rather than paths (issue #2135).

use std::borrow::Cow;

use crate::{AssetError, AssetSource};

/// Where the open-model tables and the asset packs sit in a source.
pub struct OpenAssets<'a> {
    /// The source the keys are read from.
    pub source: &'a dyn AssetSource,
    /// The open-model folder's key prefix, ending in '/', such as `data/open/`.
    pub open: Cow<'a, str>,
    /// The packs' key prefix, ending in '/', such as `assets/packs/`.
    pub packs: Cow<'a, str>,
}

impl std::fmt::Debug for OpenAssets<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("OpenAssets")
            .field("open", &self.open)
            .field("packs", &self.packs)
            .finish_non_exhaustive()
    }
}

impl OpenAssets<'_> {
    /// The bytes of `key`, `None` when absent.
    ///
    /// # Errors
    /// [`AssetError`] when the source cannot read `key`.
    pub fn bytes(&self, key: &str) -> Result<Option<Vec<u8>>, AssetError> {
        self.source.read(key).map(|b| b.map(Cow::into_owned))
    }

    /// `key` as text, `None` when absent.
    ///
    /// # Errors
    /// [`AssetError`] when the source cannot read `key` as text.
    pub fn text(&self, key: &str) -> Result<Option<String>, AssetError> {
        self.source.read_text(key)
    }

    /// `key` as text, an error naming it when absent.
    ///
    /// # Errors
    /// [`AssetError::NotFound`] when there is no such asset, and as [`Self::text`] otherwise.
    pub fn required_text(&self, key: &str) -> Result<String, AssetError> {
        self.text(key)?.ok_or_else(|| AssetError::NotFound {
            key: key.to_owned(),
        })
    }

    /// The keys directly under `prefix`, sorted.
    ///
    /// # Errors
    /// [`AssetError`] when the source cannot list `prefix`.
    pub fn list(&self, prefix: &str) -> Result<Vec<String>, AssetError> {
        self.source.list(prefix)
    }

    /// The open-model table `name`'s key.
    #[must_use]
    pub fn open_key(&self, name: &str) -> String {
        format!("{}{name}", self.open)
    }

    /// The pack file `name`'s key.
    #[must_use]
    pub fn pack_key(&self, name: &str) -> String {
        normalise(&format!("{}{name}", self.packs))
    }
}

/// `key` with `.` and `..` segments resolved, as a relative URI joins onto its file's folder.
#[must_use]
pub fn normalise(key: &str) -> String {
    let mut parts: Vec<&str> = Vec::new();
    for part in key.split('/') {
        match part {
            "" | "." => {}
            ".." => {
                parts.pop();
            }
            p => parts.push(p),
        }
    }
    parts.join("/")
}
