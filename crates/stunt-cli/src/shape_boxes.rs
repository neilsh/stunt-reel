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
//! `--check` compares the measured rows of ids already in the table and fails past the
//! tolerance; `--append` adds rows for ids the table lacks and leaves every existing byte as it
//! was; otherwise the rows are printed.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::fs;
use std::path::PathBuf;

use clap::{CommandFactory as _, Parser};
use stunt_core::contracts::{SodModelIr, VERTEX_FLAG_LINE};
use stunt_core::link::shape_chunks;
use stunt_core::scene::decode_res_shapes;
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
    #[arg(long, value_name = "DIR")]
    sidata: Option<PathBuf>,
    /// Hex shape ids (0x optional), comma- or whitespace-separated
    #[arg(long, value_name = "IDS", value_delimiter = ',')]
    ids: Vec<String>,
    /// The shapes.csv to check or append to
    #[arg(long, value_name = "CSV", default_value = "data/open/shapes.csv")]
    csv: PathBuf,
    /// Compare each id's measured row with the table's; exit non-zero past the tolerance
    #[arg(long, conflicts_with = "append")]
    check: bool,
    /// Append rows for the ids the table lacks, keeping existing rows byte-identical
    #[arg(long)]
    append: bool,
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

impl BoxRow {
    /// Measures `shape` (when it decoded) as the row of `id` from `res`.
    pub(crate) fn measure(id: u16, res: &str, shape: Option<&SodModelIr>) -> Self {
        let values = shape.and_then(|shape| {
            let extent = shape.extent()?;
            let lift = shape.decode().map_or(0.0, |record| {
                f32::from(record.header.ground_y_offset) * record.header.scale_factor
            });
            let [x0, y0, z0] = extent.min;
            let [x1, y1, z1] = extent.max;
            // The decoder stands every vertex `lift` up; the table keeps the model's own y.
            Some([x0, y0 - lift, z0, x1, y1 - lift, z1, lift])
        });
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
                for v in values {
                    // `+ 0.0` turns -0.00 into 0.00.
                    let _ = write!(line, ",{:.2}", (v * 100.0).round() / 100.0 + 0.0);
                }
                let tris = self.tris.map_or_else(String::new, |t| t.to_string());
                let _ = write!(line, ",{},,,,,{tris},", self.family);
            }
            None => line.push_str(",,,,,,,,,,,,,,"),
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

/// Decodes the game tree and measures each of `ids`; an id no `RES` file holds is an error.
fn measure(args: &Args, ids: &BTreeSet<u16>) -> Result<BTreeMap<u16, BoxRow>, String> {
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
    let mut rows = BTreeMap::new();
    for &id in ids {
        let held = chunks
            .get(&id)
            .is_some_and(|payload| chunk_name(id, payload).starts_with("MODEL_"));
        if !held {
            return Err(format!("{} holds no shape 0x{id:04X}", args.game.display()));
        }
        let [_, index] = id.to_le_bytes();
        let res = res_archive_stem(index).ok_or_else(|| format!("0x{id:04X}: no RES file"))?;
        rows.insert(id, BoxRow::measure(id, res, decoded.shapes.get(&id)));
    }
    Ok(rows)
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
    let (a, b) = (want.get(14), got.get(14));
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
        assert_eq!(row.line(), "0x0105,GAME,,,,,,,,,,,,,,");
        assert_eq!(row.line().split(',').count(), 16);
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
            "0x0102,GAME,-0.12,0.00,-0.43,0.12,0.12,0.43,0.12,gray,,,,,12,"
        );
    }

    #[test]
    fn differs_allows_the_tolerance_and_flags_more() {
        let want = "0x0102,GAME,-0.12,-0.12,-0.43,0.12,0.12,0.43,0.12,gray,,,,19,12,40";
        let ok = "0x0102,GAME,-0.10,-0.12,-0.43,0.12,0.12,0.43,0.12,gray,,,,,12,";
        assert_eq!(differs(want, ok), None);
        for got in [
            "0x0102,GAME,-0.20,-0.12,-0.43,0.12,0.12,0.43,0.12,gray,,,,,12,",
            "0x0102,GAME,,,,,,,,,,,,,,",
            "0x0102,GAME,-0.12,-0.12,-0.43,0.12,0.12,0.43,0.12,sand,,,,,12,",
            "0x0102,PLANES,-0.12,-0.12,-0.43,0.12,0.12,0.43,0.12,,,,,,12,",
            "0x0102,GAME,-0.12,-0.12,-0.43,0.12,0.12,0.43,0.12,gray,,,,,13,",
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
    fn ids_parse_with_or_without_prefix() {
        assert_eq!(parse_id("0x0A1F"), Ok(0x0A1F));
        assert_eq!(parse_id("a1f"), Ok(0x0A1F));
        parse_id("zz").unwrap_err();
    }
}
