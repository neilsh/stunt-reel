//! Where the open-model tables and the asset packs sit in an [`AssetSource`], so the loaders
//! take keys rather than paths (issue #2135).

use std::borrow::Cow;

use crate::AssetSource;

/// Where the open-model tables and the asset packs sit in a source.
pub struct OpenAssets<'a> {
    /// The source the keys are read from.
    pub source: &'a dyn AssetSource,
    /// The open-model folder's key prefix, ending in '/', such as `data/open/`.
    pub open: String,
    /// The packs' key prefix, ending in '/', such as `assets/packs/`.
    pub packs: String,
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
    pub fn bytes(&self, key: &str) -> Result<Option<Vec<u8>>, String> {
        self.source
            .read(key)
            .map(|b| b.map(Cow::into_owned))
            .map_err(|e| e.to_string())
    }

    /// `key` as text, `None` when absent.
    pub fn text(&self, key: &str) -> Result<Option<String>, String> {
        self.source.read_text(key).map_err(|e| e.to_string())
    }

    /// `key` as text, an error naming it when absent.
    pub fn required_text(&self, key: &str) -> Result<String, String> {
        self.text(key)?.ok_or_else(|| format!("{key}: not found"))
    }

    /// The keys directly under `prefix`, sorted.
    pub fn list(&self, prefix: &str) -> Result<Vec<String>, String> {
        self.source.list(prefix).map_err(|e| e.to_string())
    }

    /// The open-model table `name`'s key.
    pub fn open_key(&self, name: &str) -> String {
        format!("{}{name}", self.open)
    }

    /// The pack file `name`'s key.
    pub fn pack_key(&self, name: &str) -> String {
        normalise(&format!("{}{name}", self.packs))
    }
}

/// `key` with `.` and `..` segments resolved, as a relative URI joins onto its file's folder.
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
