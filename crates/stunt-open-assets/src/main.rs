//! Prints the files the open-model fit reads from a checkout, one '/'-separated path below its
//! root per line, sorted and spelled as on disk: the web player's open-assets zip holds exactly
//! these (#2136, ADR 0068).
//!
//! `stunt-open-assets [--budget] [ROOT]`: `ROOT` is the checkout, holding `data/open/` and
//! `assets/packs/`; the current directory by default. With `--budget` it prints instead one JSON
//! line of the fit's budget figures (`docs/open-models/budget.md`): `placed_triangles`, `fit_ms`
//! (the best of three loads) and `peak_rss_bytes` (`null` off Linux).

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

use stunt_scene::island_features::{OpenModels, load_open_models};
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

/// The open models of the checkout at `source`'s root, in the default pack order.
fn fit(source: &RecordingDir) -> Result<OpenModels, String> {
    load_open_models(
        &OpenAssets {
            source,
            open: "data/open/".to_owned(),
            packs: "assets/packs/".to_owned(),
        },
        &PackOrder::default(),
    )
}

/// A reader of the checkout at `root` that has read nothing yet.
fn recording(root: &Path) -> RecordingDir {
    RecordingDir {
        root: root.to_path_buf(),
        read: RefCell::new(BTreeSet::new()),
    }
}

/// The files the fit of the checkout at `root` reads, sorted.
fn fitted_files(root: &Path) -> Result<Vec<String>, String> {
    let source = recording(root);
    fit(&source)?;
    Ok(source.read.into_inner().into_iter().collect())
}

/// The triangles the island places: each prop mesh's triangles times its shape's `near`
/// placements in `shapes.csv`; a prop without a mesh, or a shape without a row, counts 0.
fn placed_triangles(models: &OpenModels) -> u64 {
    let near: std::collections::HashMap<u16, u32> =
        models.shapes.iter().map(|row| (row.id, row.near)).collect();
    models
        .props
        .iter()
        .filter_map(|prop| {
            let mesh = prop.mesh.as_ref()?;
            let placed = u64::from(*near.get(&prop.id)?);
            Some(placed * mesh.triangles.len() as u64)
        })
        .sum()
}

/// The process's peak resident memory in bytes, from `/proc/self/status`; `None` off Linux.
fn peak_rss_bytes() -> Option<u64> {
    let status = std::fs::read_to_string("/proc/self/status").ok()?;
    let line = status.lines().find(|l| l.starts_with("VmHWM:"))?;
    let kib: u64 = line.split_whitespace().nth(1)?.parse().ok()?;
    Some(kib * 1024)
}

/// The budget figures of the checkout at `root`, as one JSON object.
fn budget(root: &Path) -> Result<String, String> {
    let mut best = f64::INFINITY;
    let mut triangles = 0;
    for _ in 0..3 {
        let started = std::time::Instant::now();
        let fitted = fit(&recording(root))?;
        best = best.min(started.elapsed().as_secs_f64() * 1000.0);
        // Each fit is dropped before the next, so the peak holds one set of models.
        triangles = placed_triangles(&fitted);
    }
    let peak = peak_rss_bytes().map_or_else(|| "null".to_owned(), |b| b.to_string());
    Ok(format!(
        "{{\"placed_triangles\": {triangles}, \"fit_ms\": {best:.1}, \"peak_rss_bytes\": {peak}}}"
    ))
}

fn main() -> ExitCode {
    let mut args: Vec<_> = std::env::args_os().skip(1).collect();
    let budget_mode = args.first().is_some_and(|a| a == "--budget");
    if budget_mode {
        args.remove(0);
    }
    let root = args
        .first()
        .map_or_else(|| PathBuf::from("."), PathBuf::from);
    let lines = if budget_mode {
        budget(&root).map(|line| vec![line])
    } else {
        fitted_files(&root)
    };
    match lines {
        Ok(lines) => {
            let mut out = std::io::stdout().lock();
            for line in lines {
                if writeln!(out, "{line}").is_err() {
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
    fn placed_triangles_multiply_each_mesh_by_its_near_placements() {
        let mut models = fit(&recording(&workspace_root())).unwrap();
        let mut a = models
            .props
            .iter()
            .find(|p| p.mesh.as_ref().is_some_and(|m| m.triangles.len() >= 4))
            .unwrap()
            .clone();
        if let Some(mesh) = a.mesh.as_mut() {
            mesh.triangles.truncate(4);
        }
        let mut b = a.clone();
        b.id = a.id.wrapping_add(1);
        let mut c = a.clone();
        c.id = a.id.wrapping_add(2);
        c.mesh = None;
        let row = |id, near| stunt_scene::island_features::ShapeRow {
            id,
            bounds: None,
            lift: 0.0,
            family: String::new(),
            tris: None,
            near,
        };
        models.shapes = vec![row(a.id, 2), row(b.id, 3), row(c.id, 9)];
        models.props = vec![a, b, c];
        assert_eq!(placed_triangles(&models), 20);
    }

    #[test]
    fn a_root_without_the_tables_is_an_error() {
        let error = fitted_files(Path::new("no-such-checkout")).unwrap_err();
        assert!(error.contains("not found"), "{error}");
    }
}
