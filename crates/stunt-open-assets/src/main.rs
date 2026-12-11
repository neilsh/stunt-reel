//! Prints the files the open-model fit reads from a checkout, one '/'-separated path below its
//! root per line, sorted and spelled as on disk: the web player's open-assets zip holds exactly
//! these (#2136, ADR 0068).
//!
//! `stunt-open-assets [ROOT]`: `ROOT` is the checkout, holding `data/open/` and
//! `assets/packs/`; the current directory by default.

#![allow(
    clippy::print_stderr,
    reason = "a command-line tool reports its error to its terminal"
)]

use std::borrow::Cow;
use std::cell::RefCell;
use std::collections::BTreeSet;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use stunt_scene::island_features::load_open_models;
use stunt_scene::{AssetError, AssetSource, OpenAssets, PackOrder};

/// The files below a root, each key matched segment by segment, exactly or else in any ASCII
/// case, as the CLI's source does; every file read is recorded under its disk spelling.
struct RecordingDir {
    root: PathBuf,
    read: RefCell<BTreeSet<String>>,
}

impl RecordingDir {
    /// The disk path and its key below the root, for the entry `key` names.
    fn find(&self, key: &str) -> Option<(PathBuf, String)> {
        let mut path = self.root.clone();
        let mut spelled = Vec::new();
        for segment in key.split('/').filter(|s| !s.is_empty()) {
            let names: Vec<String> = std::fs::read_dir(&path)
                .ok()?
                .filter_map(Result::ok)
                .map(|e| e.file_name().to_string_lossy().into_owned())
                .collect();
            let name = names
                .iter()
                .find(|n| *n == segment)
                .or_else(|| names.iter().find(|n| n.eq_ignore_ascii_case(segment)))?
                .clone();
            path.push(&name);
            spelled.push(name);
        }
        Some((path, spelled.join("/")))
    }
}

impl AssetSource for RecordingDir {
    fn read(&self, key: &str) -> Result<Option<Cow<'_, [u8]>>, AssetError> {
        let Some((path, spelled)) = self.find(key).filter(|(p, _)| p.is_file()) else {
            return Ok(None);
        };
        let bytes = std::fs::read(&path).map_err(|e| AssetError::Read {
            key: key.to_owned(),
            message: e.to_string(),
        })?;
        self.read.borrow_mut().insert(spelled);
        Ok(Some(Cow::Owned(bytes)))
    }

    fn list(&self, prefix: &str) -> Result<Vec<String>, AssetError> {
        let Some((dir, spelled)) = self.find(prefix).filter(|(p, _)| p.is_dir()) else {
            return Ok(Vec::new());
        };
        let error = |e: std::io::Error| AssetError::Read {
            key: prefix.to_owned(),
            message: e.to_string(),
        };
        let mut keys = Vec::new();
        for entry in std::fs::read_dir(&dir).map_err(error)? {
            let entry = entry.map_err(error)?;
            if entry.path().is_file() {
                let name = entry.file_name().to_string_lossy().into_owned();
                keys.push(if spelled.is_empty() {
                    name
                } else {
                    format!("{spelled}/{name}")
                });
            }
        }
        keys.sort_unstable();
        Ok(keys)
    }
}

/// The files the fit of the checkout at `root` reads, sorted.
fn fitted_files(root: &Path) -> Result<Vec<String>, String> {
    let source = RecordingDir {
        root: root.to_path_buf(),
        read: RefCell::new(BTreeSet::new()),
    };
    load_open_models(
        &OpenAssets {
            source: &source,
            open: "data/open/".to_owned(),
            packs: "assets/packs/".to_owned(),
        },
        &PackOrder::default(),
    )?;
    Ok(source.read.into_inner().into_iter().collect())
}

fn main() -> ExitCode {
    let root = std::env::args_os()
        .nth(1)
        .map_or_else(|| PathBuf::from("."), PathBuf::from);
    match fitted_files(&root) {
        Ok(files) => {
            let mut out = std::io::stdout().lock();
            for file in files {
                if writeln!(out, "{file}").is_err() {
                    return ExitCode::FAILURE;
                }
            }
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("stunt-open-assets: {error}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn workspace_root() -> PathBuf {
        PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").unwrap())
            .ancestors()
            .nth(2)
            .unwrap()
            .to_path_buf()
    }

    #[test]
    fn the_fit_reads_tables_and_pack_files_by_their_disk_spelling() {
        let files = fitted_files(&workspace_root()).unwrap();
        assert!(
            files.contains(&"data/open/features.toml".to_owned()),
            "{files:?}"
        );
        assert!(files.iter().any(|f| f.starts_with("assets/packs/kenney/")));
        assert!(
            files.is_sorted() && files.windows(2).all(|w| w.first() != w.last()),
            "sorted and distinct"
        );
        let root = workspace_root();
        assert!(
            files.iter().all(|f| root.join(f).is_file()),
            "every path is on disk"
        );
    }

    #[test]
    fn a_root_without_the_tables_is_an_error() {
        let error = fitted_files(Path::new("no-such-checkout")).unwrap_err();
        assert!(error.contains("not found"), "{error}");
    }
}
