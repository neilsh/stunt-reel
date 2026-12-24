//! `stuntreel shape-boxes`: measure stock shapes' boxes in the columns of `data/open/shapes.csv`.
//!
//! Each `MODEL_%04X.SOD` item of a game tree's `RES/*.RES` files is decoded as
//! `shape-catalog` decodes it; its row holds the decoded vertices' extent with the header's
//! ground lift (`ground_y_offset × scale_factor`) taken back out of y, that lift, the
//! colour family with the largest share of its triangles (ties in palette order) and its
//! surface triangle count (`tris`: every level of detail and state, without the quads that
//! draw lines and dots). The film-use and `near` columns stay empty.
//!
//! Columns by position: `id, res`, the seven box values, `family, category`, three film-use
//! counts, `tris, near`.
//!
//! `--check` compares each measured row with the table's, failing for an id the table lacks and
//! for any field that differs (a value past the tolerance included); `--append` adds rows for ids the table lacks and leaves every existing byte as it
//! was; otherwise the rows are printed. `--box-only` instead prints each row's first nine
//! fields (id, res and the box values) without computing a colour family or triangle count,
//! and never reads the table.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::fs;
use std::path::PathBuf;

use clap::{CommandFactory as _, Parser};
use stunt_core::contracts::{SodModelIr, VERTEX_FLAG_LINE};
use stunt_core::link::shape_chunks;
use stunt_core::scene::{ArchiveShapes, decode_res_shapes};
use stunt_core::sod::ShadeLight;
use stunt_core::vfs::{chunk_name, res_archive_stem, res_regions};

use crate::scene::{read_anchor_table, read_res_files};
use crate::shape_catalog::census::Geometry;

/// Largest difference, in metres, `--check` accepts between a measured and a committed value
/// (`tests/test_open_props.py`'s rounding allowance).
const TOLERANCE: f32 = 0.06;

/// `shape-boxes` options as clap parses them.
#[derive(Debug, Parser)]
#[command(
    bin_name = "stuntreel shape-boxes",
    about = "Measure stock shapes' boxes as data/open/shapes.csv rows"
)]
struct Args {
    /// Game tree whose RES/*.RES files hold the shapes
    #[arg(long, value_name = "DIR")]
    game: PathBuf,
    /// Directory searched first for ANCHORPT.DAT
    #[arg(long, value_name = "DIR", value_parser = crate::scene::parse_existing_dir)]
    sidata: Option<PathBuf>,
    /// Hex shape ids (0x optional), comma- or whitespace-separated
    #[arg(long, value_name = "IDS", value_delimiter = ',')]
    ids: Vec<String>,
    /// The shapes.csv to check or append to (ignored with `--box-only`)
    #[arg(long, value_name = "CSV", default_value = "data/open/shapes.csv")]
    csv: PathBuf,
    /// Compare each id's measured row with the table's; exit non-zero past the tolerance
    #[arg(long, conflicts_with = "append")]
    check: bool,
    /// Append rows for the ids the table lacks, keeping existing rows byte-identical
    #[arg(long)]
    append: bool,
    /// Print only each id's first nine fields (bounds and lift); `--csv` is ignored
    #[arg(long, conflicts_with_all = ["check", "append"])]
    box_only: bool,
}

/// Help text for `stuntreel shape-boxes`, also listed under the main `--help`.
pub(crate) fn usage() -> String {
    Args::command().render_help().to_string()
}

/// One measured `shapes.csv` row.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct BoxRow {
    pub(crate) id: u16,
    pub(crate) res: String,
    /// `min_x, min_y, min_z, max_x, max_y, max_z, lift`, or `None` for a shape with no vertices.
    pub(crate) values: Option<[f32; 7]>,
    pub(crate) family: String,
    /// [`surface_triangles`] of the shape; `None` when `values` is.
    pub(crate) tris: Option<u32>,
}

/// `shape`'s box values (`min_x, min_y, min_z, max_x, max_y, max_z, lift`), `None` for a
/// missing shape or one with no vertices.
fn box_values(shape: Option<&SodModelIr>) -> Option<[f32; 7]> {
    let shape = shape?;
    let extent = shape.extent()?;
    let lift = shape.decode().map_or(0.0, |record| {
        f32::from(record.header.ground_y_offset) * record.header.scale_factor
    });
    let [x0, y0, z0] = extent.min;
    let [x1, y1, z1] = extent.max;
    // The decoder stands every vertex `lift` up; the table keeps the model's own y.
    Some([x0, y0 - lift, z0, x1, y1 - lift, z1, lift])
}

/// Appends `values` to `line` as `,{:.2}` fields rounded to centimetres without negative zero.
fn push_box_values(line: &mut String, values: [f32; 7]) {
    for v in values {
        // `+ 0.0` turns -0.00 into 0.00.
        let _ = write!(line, ",{:.2}", (v * 100.0).round() / 100.0 + 0.0);
    }
}

impl BoxRow {
    /// Measures `shape` (when it decoded) as the row of `id` from `res`.
    pub(crate) fn measure(id: u16, res: &str, shape: Option<&SodModelIr>) -> Self {
        let values = box_values(shape);
        let shape = shape.filter(|_| values.is_some());
        let family = shape
            .and_then(|shape| {
                Geometry::of(shape)
                    .families
                    .first()
                    .map(|share| share.family)
            })
            .unwrap_or_default()
            .to_string();
        Self {
            id,
            res: res.to_string(),
            values,
            family,
            tris: shape.map(surface_triangles),
        }
    }

    /// The row as `shapes.csv` writes it, film-use and `near` columns empty.
    pub(crate) fn line(&self) -> String {
        let mut line = format!("0x{:04X},{}", self.id, self.res);
        match self.values {
            Some(values) => {
                push_box_values(&mut line, values);
                let tris = self.tris.map_or_else(String::new, |t| t.to_string());
                let _ = write!(line, ",{},,,,,,{tris},", self.family);
            }
            None => line.push_str(",,,,,,,,,,,,,,,"),
        }
        line
    }
}

/// One box-only row: an id, its RES stem and [`box_values`], with no colour family or
/// triangle count.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct BoxOnlyRow {
    pub(crate) id: u16,
    pub(crate) res: String,
    /// `min_x, min_y, min_z, max_x, max_y, max_z, lift`, or `None` for a shape with no vertices.
    pub(crate) values: Option<[f32; 7]>,
}

impl BoxOnlyRow {
    /// Measures `shape` (when it decoded) as the box-only row of `id` from `res`, through
    /// [`box_values`] alone.
    pub(crate) fn measure(id: u16, res: &str, shape: Option<&SodModelIr>) -> Self {
        Self {
            id,
            res: res.to_string(),
            values: box_values(shape),
        }
    }

    /// The row's nine fields: `id,res` then the seven box values, blank when there are none.
    pub(crate) fn line(&self) -> String {
        let mut line = format!("0x{:04X},{}", self.id, self.res);
        match self.values {
            Some(values) => push_box_values(&mut line, values),
            None => line.push_str(",,,,,,,"),
        }
        line
    }
}

/// `shape`'s triangles over every mesh slice, level of detail and state, less the quads that
/// draw a line or dot (a corner flagged `VERTEX_FLAG_LINE`): the original a model's triangle
/// budget is measured against.
pub(crate) fn surface_triangles(shape: &SodModelIr) -> u32 {
    let is_line = |i: &u32| {
        shape
            .vertices
            .get(*i as usize)
            .is_some_and(|v| v.flags & VERTEX_FLAG_LINE != 0)
    };
    let count = shape
        .meshes()
        .flat_map(|mesh| mesh.indices.as_chunks::<3>().0)
        .filter(|tri| !tri.iter().any(is_line))
        .count();
    u32::try_from(count).unwrap_or(u32::MAX)
}

/// Parses one hex id, `0x` optional.
fn parse_id(token: &str) -> Result<u16, String> {
    let digits = token
        .trim()
        .trim_start_matches("0x")
        .trim_start_matches("0X");
    u16::from_str_radix(digits, 16).map_err(|e| format!("bad shape id {token:?}: {e}"))
}

/// Runs `stuntreel shape-boxes` with `args` (without the subcommand name).
pub(crate) fn run(args: impl IntoIterator<Item = String>) -> Result<(), String> {
    let argv = std::iter::once("stuntreel shape-boxes".to_string()).chain(args);
    let args = Args::try_parse_from(argv).unwrap_or_else(|e| e.exit());
    let ids: BTreeSet<u16> = args
        .ids
        .iter()
        .flat_map(|chunk| chunk.split_whitespace())
        .map(parse_id)
        .collect::<Result<_, _>>()?;
    if ids.is_empty() {
        return Err("--ids names no shape".into());
    }
    if args.box_only {
        let rows = measure_box_only(&args, &ids)?;
        for row in rows.values() {
            println!("{}", row.line());
        }
        return Ok(());
    }
    let rows = measure(&args, &ids)?;
    if args.check {
        check(&args, &rows)
    } else if args.append {
        append(&args, &rows)
    } else {
        for row in rows.values() {
            println!("{}", row.line());
        }
        Ok(())
    }
}

/// Decodes the game tree and resolves each of `ids` to its RES stem; an id no `RES` file
/// holds, or whose high byte no stem lists, is an error. Both measure paths share this.
fn decoded_shapes(
    args: &Args,
    ids: &BTreeSet<u16>,
) -> Result<(ArchiveShapes, BTreeMap<u16, String>), String> {
    let files = read_res_files(&args.game)?;
    let regions = files
        .iter()
        .map(|(path, bytes)| {
            res_regions(bytes).map_err(|e| format!("parse {}: {e}", path.display()))
        })
        .collect::<Result<Vec<_>, _>>()?;
    let anchors = read_anchor_table(args.sidata.as_deref(), &args.game.join("RES"))?;
    let decoded = decode_res_shapes(&regions, &anchors, ShadeLight::default())
        .map_err(|e| format!("{}: {e}", args.game.display()))?;
    let chunks = shape_chunks(&regions).map_err(|e| format!("{}: {e}", args.game.display()))?;
    let mut stems = BTreeMap::new();
    for &id in ids {
        let held = chunks
            .get(&id)
            .is_some_and(|payload| chunk_name(id, payload).starts_with("MODEL_"));
        if !held {
            return Err(format!("{} holds no shape 0x{id:04X}", args.game.display()));
        }
        let [_, index] = id.to_le_bytes();
        let res = res_archive_stem(index).ok_or_else(|| format!("0x{id:04X}: no RES file"))?;
        stems.insert(id, res.to_string());
    }
    Ok((decoded, stems))
}

/// Decodes the game tree and measures each of `ids`; an id no `RES` file holds is an error.
fn measure(args: &Args, ids: &BTreeSet<u16>) -> Result<BTreeMap<u16, BoxRow>, String> {
    let (decoded, stems) = decoded_shapes(args, ids)?;
    Ok(stems
        .iter()
        .map(|(&id, res)| (id, BoxRow::measure(id, res, decoded.shapes.get(&id))))
        .collect())
}

/// As [`measure`], but only [`box_values`] of each id: no colour family or triangle count.
fn measure_box_only(args: &Args, ids: &BTreeSet<u16>) -> Result<BTreeMap<u16, BoxOnlyRow>, String> {
    let (decoded, stems) = decoded_shapes(args, ids)?;
    Ok(stems
        .iter()
        .map(|(&id, res)| (id, BoxOnlyRow::measure(id, res, decoded.shapes.get(&id))))
        .collect())
}

/// The table's rows by id, as written.
fn read_table(args: &Args) -> Result<(String, BTreeMap<u16, String>), String> {
    let text =
        fs::read_to_string(&args.csv).map_err(|e| format!("read {}: {e}", args.csv.display()))?;
    let mut lines = BTreeMap::new();
    for line in text.lines().skip(1) {
        let id = parse_id(line.split(',').next().unwrap_or_default())?;
        lines.insert(id, line.to_string());
    }
    Ok((text, lines))
}

/// Fails when a measured row differs from the table's (see [`differs`]).
fn check(args: &Args, rows: &BTreeMap<u16, BoxRow>) -> Result<(), String> {
    let (_, table) = read_table(args)?;
    let mut failures = Vec::new();
    for row in rows.values() {
        let Some(line) = table.get(&row.id) else {
            failures.push(format!("0x{:04X}: not in the table", row.id));
            continue;
        };
        if let Some(why) = differs(line, &row.line()) {
            failures.push(format!("0x{:04X}: {why}", row.id));
        }
    }
    println!(
        "[stuntreel] shape-boxes: {} of {} rows agree within {TOLERANCE} m",
        rows.len() - failures.len(),
        rows.len()
    );
    if failures.is_empty() {
        Ok(())
    } else {
        Err(failures.join("\n"))
    }
}

/// Why committed line `want` and measured line `got` disagree, if they do: `res`, a blank
/// box on one side only, a value past [`TOLERANCE`], the family, or the triangle count.
pub(crate) fn differs(want: &str, got: &str) -> Option<String> {
    const COLUMNS: [&str; 7] = ["min_x", "min_y", "min_z", "max_x", "max_y", "max_z", "lift"];
    let want: Vec<&str> = want.split(',').collect();
    let got: Vec<&str> = got.split(',').collect();
    if want.get(1) != got.get(1) {
        return Some(format!("res {:?} != {:?}", want.get(1), got.get(1)));
    }
    for (i, column) in COLUMNS.iter().enumerate() {
        let a = want.get(i + 2).copied().unwrap_or_default();
        let b = got.get(i + 2).copied().unwrap_or_default();
        match (a.parse::<f32>(), b.parse::<f32>()) {
            (Ok(x), Ok(y)) if (x - y).abs() > TOLERANCE => {
                return Some(format!("{column} {a} != {b}"));
            }
            (Ok(_), Ok(_)) => {}
            _ if a.is_empty() && b.is_empty() => {}
            _ => return Some(format!("{column} {a:?} != {b:?}")),
        }
    }
    let (a, b) = (want.get(9), got.get(9));
    if a != b {
        return Some(format!("family {a:?} != {b:?}"));
    }
    let (a, b) = (want.get(15), got.get(15));
    (a != b).then(|| format!("tris {a:?} != {b:?}"))
}

/// Appends the rows of the ids the table lacks, sorted by id, after its last line.
fn append(args: &Args, rows: &BTreeMap<u16, BoxRow>) -> Result<(), String> {
    let (mut text, table) = read_table(args)?;
    let new: Vec<&BoxRow> = rows
        .values()
        .filter(|r| !table.contains_key(&r.id))
        .collect();
    if !text.ends_with('\n') {
        text.push('\n');
    }
    for row in &new {
        text.push_str(&row.line());
        text.push('\n');
    }
    fs::write(&args.csv, text).map_err(|e| format!("write {}: {e}", args.csv.display()))?;
    println!(
        "[stuntreel] shape-boxes: appended {} rows to {} ({} already there)",
        new.len(),
        args.csv.display(),
        rows.len() - new.len()
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_blank_row_writes_empty_columns() {
        let row = BoxRow::measure(0x0105, "GAME", None);
        assert_eq!(row.line(), "0x0105,GAME,,,,,,,,,,,,,,,");
        assert_eq!(row.line().split(',').count(), 17);
    }

    #[test]
    fn a_measured_row_rounds_to_centimetres_without_negative_zero() {
        let row = BoxRow {
            id: 0x0102,
            res: "GAME".into(),
            values: Some([-0.124, -0.001, -0.43, 0.12, 0.12, 0.43, 0.12]),
            family: "gray".into(),
            tris: Some(12),
        };
        assert_eq!(
            row.line(),
            "0x0102,GAME,-0.12,0.00,-0.43,0.12,0.12,0.43,0.12,gray,,,,,,12,"
        );
    }

    #[test]
    fn differs_allows_the_tolerance_and_flags_more() {
        let want = "0x0102,GAME,-0.12,-0.12,-0.43,0.12,0.12,0.43,0.12,gray,,,,19,8,12,40";
        let ok = "0x0102,GAME,-0.10,-0.12,-0.43,0.12,0.12,0.43,0.12,gray,,,,,,12,";
        assert_eq!(differs(want, ok), None);
        for got in [
            "0x0102,GAME,-0.20,-0.12,-0.43,0.12,0.12,0.43,0.12,gray,,,,,,12,",
            "0x0102,GAME,,,,,,,,,,,,,,,",
            "0x0102,GAME,-0.12,-0.12,-0.43,0.12,0.12,0.43,0.12,sand,,,,,,12,",
            "0x0102,PLANES,-0.12,-0.12,-0.43,0.12,0.12,0.43,0.12,,,,,,,12,",
            "0x0102,GAME,-0.12,-0.12,-0.43,0.12,0.12,0.43,0.12,gray,,,,,,13,",
        ] {
            assert!(differs(want, got).is_some(), "{got}");
        }
    }

    #[test]
    fn a_fixture_shape_measures_as_its_table_row() {
        let bytes = fs::read(
            crate::test_support::workspace_root().join("tests/fixtures/synthetic_minimal.all"),
        )
        .expect("fixture");
        let decoded = stunt_core::scene::decode_archive_shapes(&bytes, &[], ShadeLight::default())
            .expect("decode");
        let shape = decoded.shapes.get(&1).expect("shape 0x0001");
        let row = BoxRow::measure(0x0001, "GAME", Some(shape));
        let tris = surface_triangles(shape);
        assert!(tris > 0);
        assert!(tris <= Geometry::of(shape).triangles);
        let line = row.line();
        let table =
            fs::read_to_string(crate::test_support::workspace_root().join("data/open/shapes.csv"))
                .expect("shapes.csv");
        let columns: Vec<&str> = table
            .lines()
            .next()
            .unwrap_or_default()
            .split(',')
            .collect();
        let fields: Vec<&str> = line.split(',').collect();
        assert_eq!(fields.len(), columns.len());
        let at = |name: &str| fields[columns.iter().position(|c| *c == name).unwrap()];
        assert_eq!(at("tris"), tris.to_string());
        assert_eq!(at("near"), "");
        assert_eq!(differs(&line, &line), None);
    }

    #[test]
    fn surface_triangles_leave_out_line_quads() {
        use stunt_core::contracts::{NodeKind, SodVertex, VisibilityCondition};
        let mut model = SodModelIr::new("WIRED");
        let vertex = |x: f32, flags: u8| SodVertex {
            position: [x, 0.0, 0.0],
            normal: [0.0, 1.0, 0.0],
            palette_index: 0,
            flags,
            scenery_class: 0,
            decal_tie: 0,
            list_rank: 0,
            floor_bias: 0.0,
            true_colour: [0; 4],
            smooth_normal: [0; 4],
        };
        model.vertices = vec![
            vertex(0.0, 0),
            vertex(1.0, 0),
            vertex(2.0, 0),
            vertex(3.0, VERTEX_FLAG_LINE),
        ];
        model.indices = vec![0, 1, 2, 0, 1, 3];
        let node = model.allocate_node(
            "BODY",
            None,
            [0.0; 16],
            VisibilityCondition::Always,
            NodeKind::Mesh {
                vertex_offset: 0,
                vertex_count: 4,
                index_offset: 0,
                index_count: 6,
                is_decal: false,
            },
        );
        model.root_nodes = vec![node];
        assert_eq!(Geometry::of(&model).triangles, 2);
        assert_eq!(surface_triangles(&model), 1);
    }

    #[test]
    fn box_only_conflicts_with_check_and_append() {
        for flag in ["--check", "--append"] {
            let parsed = Args::try_parse_from([
                "stuntreel shape-boxes",
                "--game",
                "game",
                "--ids",
                "0x0001",
                "--box-only",
                flag,
            ]);
            assert!(parsed.is_err(), "{flag} must conflict with --box-only");
        }
    }

    #[test]
    fn box_only_with_csv_parses_and_the_default_parse_is_unchanged() {
        let args = Args::try_parse_from([
            "stuntreel shape-boxes",
            "--game",
            "game",
            "--ids",
            "0x0001",
            "--box-only",
            "--csv",
            "other.csv",
        ])
        .expect("--box-only --csv parses");
        assert!(args.box_only);
        assert_eq!(args.csv, PathBuf::from("other.csv"));

        let default =
            Args::try_parse_from(["stuntreel shape-boxes", "--game", "game", "--ids", "0x0001"])
                .expect("default parse");
        assert!(!default.box_only && !default.check && !default.append);
        assert_eq!(default.csv, PathBuf::from("data/open/shapes.csv"));
        assert!(default.sidata.is_none());
    }

    #[test]
    fn a_fixture_shape_box_only_measures_as_the_box_row_box() {
        let bytes = fs::read(
            crate::test_support::workspace_root().join("tests/fixtures/synthetic_minimal.all"),
        )
        .expect("fixture");
        let decoded = stunt_core::scene::decode_archive_shapes(&bytes, &[], ShadeLight::default())
            .expect("decode");
        let shape = decoded.shapes.get(&1).expect("shape 0x0001");
        let expected = [-5.00, -5.00, 0.00, 0.00, 0.00, 0.00, 0.00];
        assert_eq!(box_values(Some(shape)), Some(expected));
        let row = BoxOnlyRow::measure(0x0001, "GAME", Some(shape));
        assert_eq!(row.values, Some(expected));
        assert_eq!(
            row.line(),
            "0x0001,GAME,-5.00,-5.00,0.00,0.00,0.00,0.00,0.00"
        );
        assert_eq!(row.line().split(',').count(), 9);
        assert_eq!(
            BoxRow::measure(0x0001, "GAME", Some(shape)).values,
            Some(expected)
        );
    }

    #[test]
    fn a_shape_with_lift_has_it_taken_out_of_its_y_bounds() {
        use stunt_core::sod::{DecodeMode, decode_sod};

        // The fixture already decodes at scale_index 1 (factor 0.5): giving its header a
        // ground_y_offset of 4 lifts its decoded vertices by 2.00 m, which the box values
        // take back out of y.
        let mut bytes = fs::read(
            crate::test_support::workspace_root().join("tests/fixtures/synthetic_minimal.sod"),
        )
        .expect("fixture");
        // Header layout: OP_ID (2 bytes), bounding size (2), then ground_y_offset.
        bytes[4..6].copy_from_slice(&4i16.to_le_bytes());
        let shape = decode_sod(&bytes, "LIFTED", None, DecodeMode::Strict).expect("decode");
        let record = shape.decode().expect("decoded shape keeps its record");
        assert_eq!(record.header.ground_y_offset, 4);
        assert_eq!(record.header.scale_index, 1);
        let expected = [-5.00, -5.00, 0.00, 0.00, 0.00, 0.00, 2.00];
        assert_eq!(box_values(Some(&shape)), Some(expected));
        let row = BoxOnlyRow::measure(0x0001, "GAME", Some(&shape));
        assert_eq!(row.values, Some(expected));
        assert_eq!(
            row.line(),
            "0x0001,GAME,-5.00,-5.00,0.00,0.00,0.00,0.00,2.00"
        );
        assert_eq!(
            BoxRow::measure(0x0001, "GAME", Some(&shape)).values,
            Some(expected)
        );
    }

    #[test]
    fn box_only_missing_and_empty_shapes_are_blank_nine_field_lines() {
        for shape in [None, Some(SodModelIr::new("EMPTY"))] {
            assert_eq!(box_values(shape.as_ref()), None);
            let row = BoxOnlyRow::measure(0x0001, "GAME", shape.as_ref());
            assert_eq!(row.values, None);
            assert_eq!(row.line(), "0x0001,GAME,,,,,,,");
            assert_eq!(row.line().split(',').count(), 9);
        }
    }

    /// A unique empty directory under the system temp dir, removed on drop.
    struct TempGame(PathBuf);

    impl TempGame {
        fn new() -> Self {
            use std::sync::atomic::{AtomicU32, Ordering};
            static NEXT: AtomicU32 = AtomicU32::new(0);
            let dir = std::env::temp_dir().join(format!(
                "stuntreel_shape_boxes_test_{}_{}",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            ));
            fs::create_dir_all(&dir).expect("create temp dir");
            Self(dir)
        }
    }

    impl Drop for TempGame {
        fn drop(&mut self) {
            drop(fs::remove_dir_all(&self.0));
        }
    }

    /// A `.RES` file with `res_index` `index` whose item `n` is `items[n - 1]`.
    fn res_file(index: u8, items: &[&[u8]]) -> Vec<u8> {
        let le = |offset: usize| u32::try_from(offset).expect("small").to_le_bytes();
        let mut offset = 4 * (items.len() + 2);
        let count = u8::try_from(items.len()).expect("at most 255 items");
        let mut out = vec![b'R', b'S', index, count];
        for item in items {
            out.extend_from_slice(&le(offset));
            offset += item.len();
        }
        out.extend_from_slice(&le(offset));
        for item in items {
            out.extend_from_slice(item);
        }
        out
    }

    /// A synthetic game tree whose `RES/SHAPES.RES` holds the fixture model as item 1 of
    /// `index`; returns the tree root (inside `t`).
    fn game_tree(t: &TempGame, index: u8) -> PathBuf {
        let model = fs::read(
            crate::test_support::workspace_root().join("tests/fixtures/synthetic_minimal.sod"),
        )
        .expect("fixture");
        let res = t.0.join("game").join("RES");
        fs::create_dir_all(&res).expect("dirs");
        fs::write(res.join("SHAPES.RES"), res_file(index, &[&model])).expect("write RES");
        t.0.join("game")
    }

    fn box_only_run(game: &std::path::Path, id: &str) -> Result<(), String> {
        run(vec![
            "--game".to_string(),
            game.display().to_string(),
            "--box-only".to_string(),
            "--ids".to_string(),
            id.to_string(),
            "--csv".to_string(),
            game.join("no-such-table.csv").display().to_string(),
        ])
    }

    #[test]
    fn box_only_errors_for_an_id_no_res_file_holds_and_one_with_no_res_stem() {
        let t = TempGame::new();
        // Index 0x00: item 1 is shape 0x0001, whose high byte no RES stem lists.
        let game = game_tree(&t, 0x00);
        let err = box_only_run(&game, "0x0002").expect_err("no such chunk");
        assert!(err.contains("holds no shape 0x0002"), "{err}");
        let err = box_only_run(&game, "0x0001").expect_err("no stem for index 0x00");
        assert!(err.contains("no RES file"), "{err}");
    }

    #[test]
    fn box_only_measures_a_synthetic_game_tree_without_reading_the_table() {
        let t = TempGame::new();
        // Index 0x01 is GAME's: item 1 is shape 0x0101.
        let game = game_tree(&t, 0x01);
        // `--csv` names a file that does not exist; box-only must not read it.
        box_only_run(&game, "0x0101").expect("box-only run");

        let args = Args::try_parse_from([
            "stuntreel shape-boxes",
            "--game",
            &game.display().to_string(),
            "--ids",
            "0x0101",
            "--box-only",
            "--csv",
            &game.join("no-such-table.csv").display().to_string(),
        ])
        .expect("parse");
        let rows = measure_box_only(&args, &BTreeSet::from([0x0101])).expect("measure");
        let row = rows.get(&0x0101).expect("row 0x0101");
        assert_eq!(row.res, "GAME");
        assert_eq!(
            row.line(),
            "0x0101,GAME,-5.00,-5.00,0.00,0.00,0.00,0.00,0.00"
        );
    }

    #[test]
    fn ids_parse_with_or_without_prefix() {
        assert_eq!(parse_id("0x0A1F"), Ok(0x0A1F));
        assert_eq!(parse_id("a1f"), Ok(0x0A1F));
        parse_id("zz").unwrap_err();
    }
}
