//! Disk access for the tests: the repository's committed assets read through a minimal
//! [`DirSource`], so the crate's own code stays file-free.
#![allow(
    clippy::expect_used,
    reason = "test helpers outside #[test]: a missing CARGO_MANIFEST_DIR is the failure"
)]

use std::borrow::Cow;
use std::path::{Path, PathBuf};

use stunt_core::world::{IslandFeatures, PropOpenModel};

use crate::assets::OpenAssets;
use crate::island_features::{OpenModels, load_open_models, load_props, parse_island_features};
use crate::{AssetError, AssetSource, LoadError};

/// The workspace root, two levels above the `CARGO_MANIFEST_DIR` Cargo sets for a test run.
///
/// Read at run time, never with `env!`, so no test binary records its checkout (issue #486).
pub(crate) fn workspace_root() -> PathBuf {
    let manifest_dir = PathBuf::from(
        std::env::var_os("CARGO_MANIFEST_DIR")
            .expect("CARGO_MANIFEST_DIR is unset: run the tests through cargo"),
    );
    manifest_dir
        .ancestors()
        .nth(2)
        .expect("CARGO_MANIFEST_DIR is crates/<name> inside the workspace")
        .to_path_buf()
}

/// The files under a root, keyed by their '/'-separated path below it; keys match exactly.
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
        let error = |e: std::io::Error| AssetError::Read {
            key: prefix.to_owned(),
            message: e.to_string(),
        };
        let dir = self.root.join(prefix.strip_suffix('/').unwrap_or(""));
        if !dir.is_dir() {
            return Ok(Vec::new());
        }
        let mut keys = Vec::new();
        for entry in std::fs::read_dir(&dir).map_err(error)? {
            let entry = entry.map_err(error)?;
            if entry.path().is_file() {
                keys.push(format!("{prefix}{}", entry.file_name().to_string_lossy()));
            }
        }
        keys.sort_unstable();
        Ok(keys)
    }
}

/// The repository's own open-model folder and packs.
pub(crate) fn repo_source() -> DirSource {
    DirSource::new(workspace_root())
}

/// `source`'s assets laid out as the repository lays them out.
pub(crate) fn repo_assets(source: &dyn AssetSource) -> OpenAssets<'_> {
    OpenAssets {
        source,
        open: "data/open/".into(),
        packs: "assets/packs/".into(),
    }
}

/// The committed open-model folder.
pub(crate) fn default_dir() -> PathBuf {
    workspace_root().join("data/open")
}

/// The assets of the open-model folder `dir`, with the packs two levels above it.
pub(crate) fn dir_assets(dir: &Path) -> (DirSource, String) {
    let root = dir.ancestors().nth(2).unwrap_or_else(|| Path::new("/"));
    let open = dir
        .strip_prefix(root)
        .map_or_else(|_| String::new(), |rel| format!("{}/", rel.display()));
    (DirSource::new(root), open)
}

/// [`load_open_models`] of the open-model folder `dir`.
pub(crate) fn read_open_models(dir: &Path) -> Result<OpenModels, LoadError> {
    let (source, open) = dir_assets(dir);
    load_open_models(
        &OpenAssets {
            source: &source,
            open: open.into(),
            packs: "assets/packs/".into(),
        },
        &crate::PackOrder::default(),
    )
}

/// [`load_props`] of the open-model folder `dir`.
pub(crate) fn read_props(dir: &Path) -> Result<Vec<PropOpenModel>, LoadError> {
    let (source, open) = dir_assets(dir);
    load_props(&OpenAssets {
        source: &source,
        open: open.into(),
        packs: "assets/packs/".into(),
    })
}

/// [`parse_island_features`] of the file at `path`.
pub(crate) fn read_island_features(path: &Path) -> Result<IslandFeatures, LoadError> {
    let text =
        std::fs::read_to_string(path).map_err(|e| LoadError::at(path.display().to_string(), e))?;
    parse_island_features(&text).map_err(|e| LoadError::at(path.display().to_string(), e))
}
