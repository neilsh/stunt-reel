//! Prints the files the open-model fit reads from a checkout, one '/'-separated path below its
//! root per line, sorted and spelled as on disk: the web player's open-assets zip holds exactly
//! these (#2136, ADR 0068).
//!
//! `stunt-open-assets [--budget] [--without PACK]... [--only PACK] [ROOT]`: `ROOT` is the checkout, holding
//! `data/open/` and `assets/packs/`; the current directory by default. `--without PACK` fits
//! with the default order less `PACK`, so the list leaves out the files only that pack reads:
//! the base zip of a lazily fetched pack (#2491). `--only PACK` fits with the order `[PACK]`
//! alone, so the list holds what that pack's table and models need (#2403). With `--budget` it prints instead one JSON
//! line of the fit's budget figures (`docs/open-models/budget.md`): `placed_triangles`,
//! `placed_far_triangles`, `fit_ms` (the best of three loads) and `peak_rss_bytes` (`null` off Linux).

#![allow(
    clippy::print_stderr,
    reason = "a command-line tool reports its error to its terminal"
)]
#![warn(clippy::arithmetic_side_effects)]

use std::borrow::Cow;
use std::cell::RefCell;
use std::collections::{BTreeSet, HashMap};
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use stunt_scene::island_features::{OpenModels, load_open_models};
use stunt_scene::prop_assets::far_placements;
use stunt_scene::{AssetError, AssetSource, LoadError, OpenAssets, PackOrder, PackOrderError};

/// Why counting placed triangles overflowed `u64`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum TriangleCountOverflow {
    /// A mesh holds more than `u64::MAX` triangles.
    MeshTriangles,
    /// One prop's placements times its triangles exceeds `u64::MAX`.
    PropTotal,
    /// The island's total placed triangles exceeds `u64::MAX`.
    Total,
}

impl std::fmt::Display for TriangleCountOverflow {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::MeshTriangles => write!(f, "mesh triangle count overflows u64"),
            Self::PropTotal => write!(f, "placed triangle count overflows u64"),
            Self::Total => write!(f, "placed triangle total overflows u64"),
        }
    }
}

impl std::error::Error for TriangleCountOverflow {}

/// Why the files the fit reads could not be listed, or the arguments could not be read.
#[derive(Debug)]
enum CliError {
    /// The open-model fit failed.
    Load(LoadError),
    /// A pack order name could not be parsed.
    PackOrder(PackOrderError),
    /// Counting placed triangles overflowed `u64`.
    PlacedTriangles(TriangleCountOverflow),
    /// `--without` or `--only` was given without its pack name.
    MissingPackName {
        /// The flag missing its pack name.
        flag: &'static str,
    },
    /// An argument the tool does not take.
    UnexpectedArgument {
        /// The argument as given.
        argument: String,
    },
}

impl std::fmt::Display for CliError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Load(error) => write!(f, "{error}"),
            Self::PackOrder(error) => write!(f, "{error}"),
            Self::PlacedTriangles(error) => write!(f, "{error}"),
            Self::MissingPackName { flag } => write!(f, "{flag} needs a pack name"),
            Self::UnexpectedArgument { argument } => {
                write!(f, "unexpected argument {argument}")
            }
        }
    }
}

impl std::error::Error for CliError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Load(error) => Some(error),
            Self::PackOrder(error) => Some(error),
            Self::PlacedTriangles(error) => Some(error),
            Self::MissingPackName { .. } | Self::UnexpectedArgument { .. } => None,
        }
    }
}

impl From<LoadError> for CliError {
    fn from(error: LoadError) -> Self {
        Self::Load(error)
    }
}

impl From<PackOrderError> for CliError {
    fn from(error: PackOrderError) -> Self {
        Self::PackOrder(error)
    }
}

impl From<TriangleCountOverflow> for CliError {
    fn from(error: TriangleCountOverflow) -> Self {
        Self::PlacedTriangles(error)
    }
}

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

/// The open-model tables and packs below `source`'s root.
fn assets(source: &RecordingDir) -> OpenAssets<'_> {
    OpenAssets {
        source,
        open: "data/open/".into(),
        packs: "assets/packs/".into(),
    }
}

/// The open models of the checkout at `source`'s root, in the pack order `order`.
fn fit(source: &RecordingDir, order: &PackOrder) -> Result<OpenModels, LoadError> {
    load_open_models(&assets(source), order)
}

/// A reader of the checkout at `root` that has read nothing yet.
fn recording(root: &Path) -> RecordingDir {
    RecordingDir {
        root: root.to_path_buf(),
        read: RefCell::new(BTreeSet::new()),
    }
}

/// The files the fit of the checkout at `root` in `order` reads, sorted.
fn fitted_files(root: &Path, order: &PackOrder) -> Result<Vec<String>, LoadError> {
    let source = recording(root);
    fit(&source, order)?;
    Ok(source.read.into_inner().into_iter().collect())
}

/// Each shape's `near` placements in `shapes.csv`.
fn near_placements(models: &OpenModels) -> HashMap<u16, u32> {
    models.shapes.iter().map(|row| (row.id, row.near)).collect()
}

/// The triangles the island places: each prop mesh's triangles times its `placements`; a prop
/// without a mesh or a placement counts 0.
fn placed_triangles(
    models: &OpenModels,
    placements: &HashMap<u16, u32>,
) -> Result<u64, TriangleCountOverflow> {
    models.props.iter().try_fold(0u64, |total, prop| {
        let Some(mesh) = prop.mesh.as_ref() else {
            return Ok(total);
        };
        let Some(placed) = placements.get(&prop.id) else {
            return Ok(total);
        };
        let placed = u64::from(*placed);
        let triangles = u64::try_from(mesh.triangles.len())
            .map_err(|_| TriangleCountOverflow::MeshTriangles)?;
        let count = placed
            .checked_mul(triangles)
            .ok_or(TriangleCountOverflow::PropTotal)?;
        total.checked_add(count).ok_or(TriangleCountOverflow::Total)
    })
}

/// The process's peak resident memory in bytes, from `/proc/self/status`; `None` off Linux.
fn peak_rss_bytes() -> Option<u64> {
    let status = std::fs::read_to_string("/proc/self/status").ok()?;
    let line = status.lines().find(|l| l.starts_with("VmHWM:"))?;
    let kib: u64 = line.split_whitespace().nth(1)?.parse().ok()?;
    kib.checked_mul(1024)
}

/// `text` as a JSON string (RFC 8259): quoted, with `"`, `\` and the control
/// characters escaped; every other character goes through as itself.
fn json_string(text: &str) -> String {
    use std::fmt::Write as _;

    let mut quoted = String::with_capacity(text.len().saturating_add(2));
    quoted.push('"');
    for ch in text.chars() {
        match ch {
            '"' => quoted.push_str("\\\""),
            '\\' => quoted.push_str("\\\\"),
            '\n' => quoted.push_str("\\n"),
            '\r' => quoted.push_str("\\r"),
            '\t' => quoted.push_str("\\t"),
            '\u{8}' => quoted.push_str("\\b"),
            '\u{c}' => quoted.push_str("\\f"),
            ch if ch < ' ' => write!(quoted, "\\u{:04x}", u32::from(ch)).unwrap_or_default(),
            ch => quoted.push(ch),
        }
    }
    quoted.push('"');
    quoted
}

/// The budget figures as one JSON object line; every string in it (the keys) goes
/// through [`json_string`], so the shape stays valid JSON as it grows. Non-finite `fit_ms`
/// is written as `null`.
fn budget_json(near: u64, far: u64, fit_ms: f64, peak_rss_bytes: Option<u64>) -> String {
    let fit_ms = if fit_ms.is_finite() {
        format!("{fit_ms:.1}")
    } else {
        "null".to_owned()
    };
    let peak = peak_rss_bytes.map_or_else(|| "null".to_owned(), |b| b.to_string());
    let fields = [
        format!("{}: {near}", json_string("placed_triangles")),
        format!("{}: {far}", json_string("placed_far_triangles")),
        format!("{}: {fit_ms}", json_string("fit_ms")),
        format!("{}: {peak}", json_string("peak_rss_bytes")),
    ];
    format!("{{{}}}", fields.join(", "))
}

/// The budget figures of the checkout at `root` fitted in `order`, as one JSON object.
fn budget(root: &Path, order: &PackOrder) -> Result<String, CliError> {
    let mut best = f64::INFINITY;
    let placements = far_placements(&assets(&recording(root)))?;
    let (mut near, mut far) = (0, 0);
    for _ in 0..3 {
        let started = std::time::Instant::now();
        let fitted = fit(&recording(root), order)?;
        best = best.min(started.elapsed().as_secs_f64() * 1000.0);
        // Each fit is dropped before the next, so the peak holds one set of models.
        near = placed_triangles(&fitted, &near_placements(&fitted))?;
        far = placed_triangles(&fitted, &placements)?;
    }
    Ok(budget_json(near, far, best, peak_rss_bytes()))
}

/// The command line: `--budget`, the pack order less each `--without` pack, and the root.
fn parse_args(
    args: impl IntoIterator<Item = std::ffi::OsString>,
) -> Result<(bool, PackOrder, PathBuf), CliError> {
    let mut budget_mode = false;
    let mut order = PackOrder::default();
    let mut root = None;
    let mut args = args.into_iter();
    while let Some(arg) = args.next() {
        if arg == "--budget" {
            budget_mode = true;
        } else if arg == "--without" {
            let pack = args
                .next()
                .ok_or(CliError::MissingPackName { flag: "--without" })?;
            order = order.without(&pack.to_string_lossy());
        } else if arg == "--only" {
            let pack = args
                .next()
                .ok_or(CliError::MissingPackName { flag: "--only" })?;
            order = pack.to_string_lossy().parse()?;
        } else if root.is_none() {
            root = Some(PathBuf::from(arg));
        } else {
            return Err(CliError::UnexpectedArgument {
                argument: arg.to_string_lossy().into_owned(),
            });
        }
    }
    Ok((
        budget_mode,
        order,
        root.unwrap_or_else(|| PathBuf::from(".")),
    ))
}

/// The lines to print: the fitted files, or the one budget line with `--budget`.
///
/// # Errors
/// A bad argument, or the fit's [`LoadError`].
fn run() -> Result<Vec<String>, CliError> {
    let (budget_mode, order, root) = parse_args(std::env::args_os().skip(1))?;
    if budget_mode {
        Ok(vec![budget(&root, &order)?])
    } else {
        Ok(fitted_files(&root, &order)?)
    }
}

fn main() -> ExitCode {
    let lines = run();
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
        let files = fitted_files(&workspace_root(), &PackOrder::default()).unwrap();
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
    fn the_fit_without_the_people_pack_leaves_out_exactly_its_table_and_models() {
        let root = workspace_root();
        let all = fitted_files(&root, &PackOrder::default()).unwrap();
        let base = fitted_files(&root, &PackOrder::default().without("people")).unwrap();
        let only: Vec<&String> = all.iter().filter(|f| !base.contains(f)).collect();
        assert!(base.iter().all(|f| all.contains(f)), "base is a subset");
        assert!(
            only.contains(&&"data/open/packs/people.toml".to_owned()),
            "{only:?}"
        );
        assert_eq!(
            only.iter()
                .filter(|f| f.starts_with("assets/packs/quaternius/posed/"))
                .count(),
            23,
            "{only:?}"
        );
        assert_eq!(only.len(), 24, "{only:?}");
    }

    #[test]
    fn the_arguments_take_budget_without_and_a_root() {
        let args = |list: &[&str]| parse_args(list.iter().map(std::ffi::OsString::from));
        let (budget_mode, order, root) = args(&["--without", "people", "r"]).unwrap();
        assert!(!budget_mode && root == Path::new("r"));
        assert!(!order.names().iter().any(|n| n == "people"));
        assert!(args(&["--budget"]).unwrap().0);
        args(&["--without"]).unwrap_err();
        args(&["a", "b"]).unwrap_err();
    }

    #[test]
    fn the_only_listing_reads_one_packs_table_and_models() {
        let root = workspace_root();
        let only = fitted_files(&root, &"kenney".parse().unwrap()).unwrap();
        assert!(
            only.contains(&"data/open/packs/kenney.toml".to_owned()),
            "{only:?}"
        );
        assert!(
            !only
                .iter()
                .any(|f| f.starts_with("assets/packs/quaternius/posed/")),
            "no people models"
        );
        let args = |list: &[&str]| parse_args(list.iter().map(std::ffi::OsString::from));
        assert_eq!(args(&["--only", "kenney"]).unwrap().1.names(), ["kenney"]);
        args(&["--only"]).unwrap_err();
    }

    #[test]
    fn placed_triangles_multiply_each_mesh_by_its_near_placements() {
        let mut models = fit(&recording(&workspace_root()), &PackOrder::default()).unwrap();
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
            films_create: None,
            line: 0,
        };
        models.shapes = vec![row(a.id, 2), row(b.id, 3), row(c.id, 9)];
        models.props = vec![a, b, c];
        assert_eq!(placed_triangles(&models, &near_placements(&models)), Ok(20));
    }

    /// The most triangles, over all its placements, a far version may cost beyond the near
    /// shape it replaces one for one.
    const FAR_EXCESS: u64 = 2_000;

    #[test]
    fn no_far_version_costs_much_more_than_its_near_shape() {
        let root = workspace_root();
        let models = fit(&recording(&root), &PackOrder::default()).unwrap();
        let tris: HashMap<u16, u64> = models
            .props
            .iter()
            .filter_map(|p| Some((p.id, p.mesh.as_ref()?.triangles.len() as u64)))
            .collect();
        let hex = |text: &str| u16::from_str_radix(text.trim_start_matches("0x"), 16).ok();
        let table = std::fs::read_to_string(root.join("data/open/far-shapes.csv")).unwrap();
        let mut over = Vec::new();
        let mut checked = 0;
        for line in table.lines() {
            let fields: Vec<&str> = line.split(',').collect();
            let &[far, "one", near, placed] = fields.as_slice() else {
                continue;
            };
            let (Some(far_tris), Some(near_tris)) = (
                hex(far).and_then(|id| tris.get(&id)),
                hex(near).and_then(|id| tris.get(&id)),
            ) else {
                continue;
            };
            checked += 1;
            let excess = far_tris.saturating_sub(*near_tris) * placed.parse::<u64>().unwrap();
            if excess > FAR_EXCESS {
                over.push(format!(
                    "{far}: {far_tris} triangles against {near_tris} for {near}, {placed} times"
                ));
            }
        }
        assert!(checked > 500, "only {checked} pairs have two meshes");
        assert!(over.is_empty(), "{}", over.join("\n"));
    }

    #[test]
    fn json_strings_are_escaped_per_rfc_8259() {
        assert_eq!(json_string("plain"), "\"plain\"");
        assert_eq!(
            json_string("a\"b\\c\nd\re\tf\u{8}g\u{c}h\u{0}\u{1}\u{1f} \u{7f}ié🛫"),
            "\"a\\\"b\\\\c\\nd\\re\\tf\\bg\\fh\\u0000\\u0001\\u001f \u{7f}ié🛫\""
        );
    }

    #[test]
    fn the_budget_is_one_json_object_line() {
        assert_eq!(
            budget_json(42, 7, 12.34, Some(2048)),
            "{\"placed_triangles\": 42, \"placed_far_triangles\": 7, \"fit_ms\": 12.3, \"peak_rss_bytes\": 2048}"
        );
        assert_eq!(
            budget_json(0, 0, 0.04, None),
            "{\"placed_triangles\": 0, \"placed_far_triangles\": 0, \"fit_ms\": 0.0, \"peak_rss_bytes\": null}"
        );
        for non_finite in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            assert_eq!(
                budget_json(u64::MAX, 0, non_finite, Some(u64::MAX)),
                format!(
                    "{{\"placed_triangles\": {}, \"placed_far_triangles\": 0, \"fit_ms\": null, \"peak_rss_bytes\": {}}}",
                    u64::MAX,
                    u64::MAX
                )
            );
        }
    }

    #[test]
    fn a_root_without_the_tables_is_an_error() {
        let error = fitted_files(Path::new("no-such-checkout"), &PackOrder::default()).unwrap_err();
        assert!(error.to_string().contains("not found"), "{error}");
    }

    #[test]
    fn cli_error_keeps_its_concrete_sources() {
        use std::error::Error as _;

        let load = CliError::from(
            fitted_files(Path::new("no-such-checkout"), &PackOrder::default()).unwrap_err(),
        );
        assert!(
            load.source()
                .is_some_and(|s| s.to_string().contains("not found"))
        );

        let order = CliError::from("bad name".parse::<PackOrder>().unwrap_err());
        assert!(
            order
                .source()
                .is_some_and(|s| s.to_string().contains("bad name"))
        );

        let overflow = CliError::from(TriangleCountOverflow::Total);
        assert_eq!(overflow.to_string(), "placed triangle total overflows u64");
        assert_eq!(
            overflow.source().map(ToString::to_string).as_deref(),
            Some("placed triangle total overflows u64")
        );
    }
}
