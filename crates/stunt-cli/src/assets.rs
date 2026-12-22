//! The open-model assets as an [`AssetSource`]: [`DirSource`] reads them from disk, and
//! [`stunt_scene::OpenAssets`] names where the tables and the packs sit in a source, so the loaders take
//! keys rather than paths (issue #2135).

use std::borrow::Cow;
use std::path::{Path, PathBuf};

#[cfg(test)]
use stunt_scene::OpenAssets;
use stunt_scene::{AssetError, AssetSource};

/// The files under `root`, keyed by their '/'-separated path below it.
pub(crate) struct DirSource {
    root: PathBuf,
}

impl DirSource {
    pub(crate) fn new(root: impl Into<PathBuf>) -> Self {
        Self { root: root.into() }
    }

    /// The entry `key` names below the root, each segment matched exactly or else in any
    /// case (`[I8]`); `None` when a segment has no match.
    /// The path carries the disk's spelling, which a case-insensitive file system
    /// (Windows) would not give back from `join` and `exists`.
    fn find(&self, key: &str) -> Option<PathBuf> {
        key.split('/')
            .filter(|s| !s.is_empty())
            .try_fold(self.root.clone(), |dir, segment| {
                let names: Vec<PathBuf> = std::fs::read_dir(&dir)
                    .ok()?
                    .filter_map(Result::ok)
                    .map(|e| e.path())
                    .collect();
                let name = |p: &PathBuf| p.file_name().map(|n| n.to_string_lossy().into_owned());
                names
                    .iter()
                    .find(|p| name(p).as_deref() == Some(segment))
                    .or_else(|| {
                        names
                            .iter()
                            .find(|p| name(p).is_some_and(|n| n.eq_ignore_ascii_case(segment)))
                    })
                    .cloned()
            })
    }
}

impl AssetSource for DirSource {
    fn read(&self, key: &str) -> Result<Option<Cow<'_, [u8]>>, AssetError> {
        let Some(path) = self.find(key).filter(|p| p.is_file()) else {
            return Ok(None);
        };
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
        let dir = match prefix.strip_suffix('/') {
            Some(dir) => self.find(dir),
            None => Some(self.root.clone()),
        };
        let Some(dir) = dir.filter(|d| d.is_dir()) else {
            return Ok(Vec::new());
        };
        // The folder as the disk spells it, which a key in another case may not.
        let spelt = dir.strip_prefix(&self.root).map_or_else(
            |_| prefix.to_owned(),
            |rel| {
                rel.components().fold(String::new(), |mut key, c| {
                    key.push_str(&c.as_os_str().to_string_lossy());
                    key.push('/');
                    key
                })
            },
        );
        let mut keys = Vec::new();
        for entry in std::fs::read_dir(&dir).map_err(error)? {
            let entry = entry.map_err(error)?;
            if entry.path().is_file() {
                keys.push(format!("{spelt}{}", entry.file_name().to_string_lossy()));
            }
        }
        keys.sort_unstable();
        Ok(keys)
    }
}

/// The disk source for the open-model folder `dir`: rooted two levels above it, where
/// `assets/packs` sits beside `data/open`.
pub(crate) fn dir_source(dir: &Path) -> (DirSource, String) {
    // Resolved as the old `dir.join("../../assets/packs")` was by the file system, `..` and
    // links included.
    let dir = std::fs::canonicalize(dir)
        .or_else(|_| std::path::absolute(dir))
        .unwrap_or_else(|_| dir.to_path_buf());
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
        open: "data/open/".into(),
        packs: "assets/packs/".into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    /// A source that records every key read from the one it wraps.
    struct Recording<'a> {
        inner: &'a dyn AssetSource,
        read: RefCell<Vec<String>>,
    }

    impl AssetSource for Recording<'_> {
        fn read(&self, key: &str) -> Result<Option<Cow<'_, [u8]>>, AssetError> {
            let bytes = self.inner.read(key)?;
            if bytes.is_some() {
                self.read.borrow_mut().push(key.to_owned());
            }
            Ok(bytes.map(|b| Cow::Owned(b.into_owned())))
        }

        fn list(&self, prefix: &str) -> Result<Vec<String>, AssetError> {
            self.inner.list(prefix)
        }
    }

    /// The committed open models load the same from the disk and from memory holding only the
    /// files the disk load read: the golden check that the loader needs nothing but keys.
    #[test]
    fn open_models_load_the_same_from_disk_and_from_memory() {
        let disk = repo_source();
        let recording = Recording {
            inner: &disk,
            read: RefCell::new(Vec::new()),
        };
        let from_disk = stunt_scene::island_features::load_open_models(
            &repo_assets(&recording),
            &stunt_scene::PackOrder::default(),
        )
        .expect("disk");
        let memory: stunt_scene::MemSource = recording
            .read
            .take()
            .into_iter()
            .map(|key| {
                let bytes = disk.read(&key).unwrap().unwrap().into_owned();
                (key, bytes)
            })
            .collect();
        let from_memory = stunt_scene::island_features::load_open_models(
            &repo_assets(&memory),
            &stunt_scene::PackOrder::default(),
        )
        .expect("memory");
        assert!(!from_disk.props.is_empty() && !from_disk.cels.is_empty());
        // Compared field by field, the cels in id order: a HashMap's Debug order differs
        // between two maps holding the same entries.
        let cels = |m: &stunt_scene::island_features::OpenModels| {
            let mut c: Vec<_> = m
                .cels
                .iter()
                .map(|(id, cel)| format!("{id}{cel:?}"))
                .collect();
            c.sort();
            c
        };
        let same = |a: String, b: String, what: &str| assert!(a == b, "{what} differ");
        same(
            format!("{:?}", from_disk.features),
            format!("{:?}", from_memory.features),
            "features",
        );
        same(
            format!("{:?}", from_disk.props),
            format!("{:?}", from_memory.props),
            "props",
        );
        same(
            format!("{:?}", from_disk.shapes),
            format!("{:?}", from_memory.shapes),
            "shapes",
        );
        same(
            format!("{:?}", from_disk.hills),
            format!("{:?}", from_memory.hills),
            "hills",
        );
        same(
            format!("{:?}", from_disk.palette),
            format!("{:?}", from_memory.palette),
            "palette",
        );
        let (a, b) = (cels(&from_disk), cels(&from_memory));
        let diff: Vec<String> = a
            .iter()
            .zip(&b)
            .filter(|(x, y)| x != y)
            .map(|(x, _)| x.chars().take(12).collect())
            .collect();
        assert!(a == b, "cels differ: {} vs {}, {diff:?}", a.len(), b.len());
    }

    #[test]
    fn a_dir_source_matches_keys_in_any_case_and_lists_files_only() {
        let source = repo_source();
        assert!(source.read("DATA/OPEN/Features.TOML").unwrap().is_some());
        assert!(source.read("data/open/no-such.toml").unwrap().is_none());
        assert!(
            source.read("data/open").unwrap().is_none(),
            "a folder is no asset"
        );
        let listed = source.list("data/").unwrap();
        assert!(listed.iter().all(|k| !k.ends_with("/open")), "{listed:?}");
        assert!(source.list("no-such/").unwrap().is_empty());
        let listed = source.list("DATA/OPEN/").unwrap();
        assert!(
            listed.contains(&"data/open/features.toml".to_owned()),
            "{listed:?}"
        );
    }

    #[test]
    fn the_packs_root_resolves_dot_dot_in_the_open_folder() {
        let root = crate::test_support::workspace_root();
        let (source, open) = dir_source(&root.join("data/open/../open"));
        assert_eq!(open, "data/open/");
        assert!(source.read("assets/packs").unwrap().is_none());
        assert!(!source.list("data/open/").unwrap().is_empty());
    }

    fn memory(files: &[(&str, &[u8])]) -> stunt_scene::MemSource {
        files
            .iter()
            .map(|(k, b)| ((*k).to_owned(), b.to_vec()))
            .collect()
    }

    #[test]
    fn props_beside_props_toml_are_refused_even_without_group_files() {
        let source = memory(&[("o/props/readme.txt", b"x"), ("o/props.toml", b"")]);
        let assets = OpenAssets {
            source: &source,
            open: "o/".into(),
            packs: "p/".into(),
        };
        let err = stunt_scene::island_features::load_props(&assets).unwrap_err();
        assert!(
            err.to_string().contains("both props/ and props.toml"),
            "{err}"
        );
    }

    #[test]
    fn an_unreadable_mapping_or_props_table_is_an_error() {
        let features = crate::island_features::read_island_features(
            &crate::test_support::workspace_root().join("data/open/features.toml"),
        )
        .expect("features");
        let apply = |files: &[(&str, &[u8])]| {
            let source = memory(files);
            let assets = OpenAssets {
                source: &source,
                open: "o/".into(),
                packs: "p/".into(),
            };
            stunt_scene::prop_assets::apply_prop_assets(
                &mut [],
                &mut features.clone(),
                &assets,
                &stunt_scene::PackOrder::default(),
                &stunt_core::contracts::MODE_13H_PALETTE,
                None,
                &stunt_scene::provenance::PropSources::default(),
            )
        };
        let letters: &[u8] = b"[letters]\ndir = \"x\"\n";

        let mapping = apply(&[("o/prop_assets.toml", &[0xFF, 0xFE])]).unwrap_err();
        assert!(
            mapping.to_string().contains("o/prop_assets.toml"),
            "{mapping}"
        );
        let props =
            apply(&[("o/prop_assets.toml", letters), ("o/props/a.toml", &[0xFF])]).unwrap_err();
        assert!(props.to_string().contains("o/props/a.toml"), "{props}");

        apply(&[("o/props/a.toml", &[0xFF])]).expect("no mapping file, so no props are read");
        apply(&[("o/prop_assets.toml", letters), ("o/props/a.toml", b"")])
            .expect("an absent props.toml is skipped");
    }
}
