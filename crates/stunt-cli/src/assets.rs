//! The open-model assets as an [`AssetSource`]: [`DirSource`] reads them from disk, and
//! [`OpenAssets`] names where the tables and the packs sit in a source, so the loaders take
//! keys rather than paths (issue #2135).

use std::borrow::Cow;
use std::path::{Path, PathBuf};

use stunt_scene::{AssetError, AssetSource};

/// The files under `root`, keyed by their '/'-separated path below it.
pub(crate) struct DirSource {
    root: PathBuf,
}

impl DirSource {
    pub(crate) fn new(root: impl Into<PathBuf>) -> Self {
        Self { root: root.into() }
    }
}

impl AssetSource for DirSource {
    fn read(&self, key: &str) -> Result<Option<Cow<'_, [u8]>>, AssetError> {
        let path = self.root.join(key);
        if !path.is_file() {
            return Ok(None);
        }
        std::fs::read(&path)
            .map(|bytes| Some(Cow::Owned(bytes)))
            .map_err(|e| AssetError::Read {
                key: key.to_owned(),
                message: e.to_string(),
            })
    }

    fn list(&self, prefix: &str) -> Result<Vec<String>, AssetError> {
        let Ok(entries) = std::fs::read_dir(self.root.join(prefix)) else {
            return Ok(Vec::new());
        };
        let mut keys: Vec<String> = entries
            .filter_map(Result::ok)
            .filter(|e| e.file_type().is_ok_and(|t| !t.is_dir()))
            .map(|e| format!("{prefix}{}", e.file_name().to_string_lossy()))
            .collect();
        keys.sort_unstable();
        Ok(keys)
    }
}

/// Where the open-model tables and the asset packs sit in a source.
pub(crate) struct OpenAssets<'a> {
    pub(crate) source: &'a dyn AssetSource,
    /// The open-model folder's key prefix, ending in '/', such as `data/open/`.
    pub(crate) open: String,
    /// The packs' key prefix, ending in '/', such as `assets/packs/`.
    pub(crate) packs: String,
}

impl OpenAssets<'_> {
    /// The bytes of `key`, `None` when absent.
    pub(crate) fn bytes(&self, key: &str) -> Result<Option<Vec<u8>>, String> {
        self.source
            .read(key)
            .map(|b| b.map(Cow::into_owned))
            .map_err(|e| e.to_string())
    }

    /// `key` as text, `None` when absent.
    pub(crate) fn text(&self, key: &str) -> Result<Option<String>, String> {
        self.source.read_text(key).map_err(|e| e.to_string())
    }

    /// `key` as text, an error naming it when absent.
    pub(crate) fn required_text(&self, key: &str) -> Result<String, String> {
        self.text(key)?.ok_or_else(|| format!("{key}: not found"))
    }

    /// The keys directly under `prefix`, sorted.
    pub(crate) fn list(&self, prefix: &str) -> Result<Vec<String>, String> {
        self.source.list(prefix).map_err(|e| e.to_string())
    }

    /// The open-model table `name`'s key.
    pub(crate) fn open_key(&self, name: &str) -> String {
        format!("{}{name}", self.open)
    }

    /// The pack file `name`'s key.
    pub(crate) fn pack_key(&self, name: &str) -> String {
        normalise(&format!("{}{name}", self.packs))
    }
}

/// The disk source for the open-model folder `dir`: rooted two levels above it, where
/// `assets/packs` sits beside `data/open`.
pub(crate) fn dir_source(dir: &Path) -> (DirSource, String) {
    let dir = std::path::absolute(dir).unwrap_or_else(|_| dir.to_path_buf());
    let tail: Vec<String> = dir
        .components()
        .rev()
        .take(2)
        .map(|c| c.as_os_str().to_string_lossy().into_owned())
        .collect();
    let root = dir
        .ancestors()
        .nth(2)
        .unwrap_or_else(|| Path::new("/"))
        .to_path_buf();
    let open = tail
        .iter()
        .rev()
        .fold(String::new(), |k, c| format!("{k}{c}/"));
    (DirSource::new(root), open)
}

/// `key` with `.` and `..` segments resolved, as a relative URI joins onto its file's folder.
pub(crate) fn normalise(key: &str) -> String {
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

/// The repository's own open-model folder and packs, for tests.
#[cfg(test)]
pub(crate) fn repo_source() -> DirSource {
    DirSource::new(crate::test_support::workspace_root())
}

/// `source`'s assets laid out as the repository lays them out, for tests.
#[cfg(test)]
pub(crate) fn repo_assets(source: &dyn AssetSource) -> OpenAssets<'_> {
    OpenAssets {
        source,
        open: "data/open/".to_owned(),
        packs: "assets/packs/".to_owned(),
    }
}
