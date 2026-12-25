//! `stuntreel cad-export`: open models as the `project/` files of a Claude 3D Builds artifact.
//!
//! Each prop is drawn as [`open_model_shape`] draws it, and its triangles become one binary STL
//! and one Partdown part per colour, because an imported mesh takes one colour.
//! A colour's faces that do not close a solid by themselves are thickened inward into a plate,
//! so every edge of a mesh is matched by its reverse.
//! A thin or many-faced plate can still be one the viewer's importer patches.
//! Screen-space geometry (lines, discs, lamp dots) has no size in the world and is left out.

use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use clap::{CommandFactory as _, Parser};
use stunt_core::contracts::{
    MODE_13H_PALETTE, NodeKind, SodModelIr, VERTEX_FLAG_DISC, VERTEX_FLAG_LINE,
};
use stunt_core::world::open_model_shape;

use crate::island_features::{Role, default_dir, read_open_models};
use crate::sod_census::civil_date;

#[cfg(test)]
mod tests;

/// The most colours, and so parts, one model keeps before near colours merge.
const MAX_COLOURS: usize = 24;

/// A plate's thickness, as a share of the model's largest extent.
const PLATE_SHARE: f32 = 0.002;

/// The clear space between two models side by side, as a share of the wider one.
const GAP_SHARE: f32 = 0.25;

/// Generator families this command does not export: a gun, and every `ship:` section, those
/// being the generators made for carrier and warship hulls (#2154).
const WEAPON_GENERATORS: [&str; 2] = ["prop:gun", "ship"];

/// Weapon models whose row's generator does not say so: armoured vehicles, guns, missiles, bombs,
/// warships, carriers and submarines, a gun-pit bunker and its far twin, a rocket, a guyed spire,
/// a car with a roof gun, two catapult parts, a tank monument, and the combat aircraft of
/// `data/open/planes.toml`.
const WEAPON_IDS: [u16; 143] = [
    0x032F, 0x0330, 0x0331, 0x0332, 0x0333, 0x0334, 0x0335, 0x0336, 0x0337, 0x0338, 0x0339, 0x033A,
    0x033B, 0x033D, 0x033E, 0x033F, 0x0340, 0x0341, 0x0342, 0x0343, 0x0344, 0x0345, 0x0346, 0x0347,
    0x0348, 0x0349, 0x034A, 0x034B, 0x03DF, 0x03E0, 0x046D, 0x046E, 0x05AB, 0x05F9, 0x05FB, 0x07B9,
    0x07BA, 0x07BB, 0x3E02, 0x3E03, 0x3E04, 0x3E05, 0x3E06, 0x3E07, 0x3E08, 0x3E09, 0x3E0A, 0x3E0B,
    0x3E0C, 0x3E0D, 0x3E0E, 0x3E0F, 0x3E10, 0x3E11, 0x3E13, 0x3E15, 0x3E18, 0x3E19, 0x3E1A, 0x3E1B,
    0x3E1C, 0x3E1D, 0x3E1E, 0x3E1F, 0x3E20, 0x3E21, 0x3E22, 0x3E23, 0x3E24, 0x3E25, 0x3E26, 0x3E27,
    0x3E28, 0x3E29, 0x3E2A, 0x3E2B, 0x3E2C, 0x3E2D, 0x3E2E, 0x3E2F, 0x3E30, 0x3E31, 0x3E32, 0x3E33,
    0x3E34, 0x3E35, 0x3E38, 0x3E39, 0x3E3B, 0x3E3D, 0x3E3F, 0x3E40, 0x3E42, 0x3E43, 0x3E44, 0x3E48,
    0x3E49, 0x3E4A, 0x3E4B, 0x3E4C, 0x3E4D, 0x3E4E, 0x3E50, 0x3E51, 0x3E52, 0x3E53, 0x3E54, 0x3E55,
    0x3E56, 0x3F22, 0x400F, 0x4162, 0x416E, 0x7F02, 0x7F04, 0x7F06, 0x7F09, 0x7F0A, 0x7F0B, 0x7F0D,
    0x7F0F, 0x7F10, 0x7F13, 0x7F14, 0x7F15, 0x7F16, 0x7F17, 0x7F18, 0x7F19, 0x7F1A, 0x7F1B, 0x7F1C,
    0x7F1D, 0x7F1E, 0x7F25, 0x7F26, 0x7F2B, 0x7F2C, 0x7F2D, 0x7F2E, 0x7F2F, 0x7F32, 0x7F33,
];

/// `cad-export` options as clap parses them.
#[derive(Debug, Parser)]
#[command(
    bin_name = "stuntreel cad-export",
    about = "Write open models as the project files of a Claude 3D Builds artifact"
)]
struct Options {
    /// Hex prop ids (0x optional), comma-separated; drawn side by side in this order
    #[arg(long, value_name = "ID,...", value_delimiter = ',', required = true, value_parser = parse_id)]
    ids: Vec<u16>,
    /// The open-model directory [default: the committed data/open]
    #[arg(long, value_name = "DIR")]
    open_models: Option<PathBuf>,
    /// The shape packs to draw from, comma-separated, first wins (as stuntreel --packs)
    #[arg(long, value_name = "PACK,...", value_parser = clap::value_parser!(stunt_scene::PackOrder))]
    packs: Option<stunt_scene::PackOrder>,
    /// Output directory; its project/ folder must not exist yet
    #[arg(long, value_name = "DIR")]
    out: PathBuf,
}

/// Help text for `stuntreel cad-export`, also listed under the main `--help`.
pub(crate) fn usage() -> String {
    Options::command().render_help().to_string()
}

fn parse_id(text: &str) -> Result<u16, String> {
    let hex = text
        .strip_prefix("0x")
        .or_else(|| text.strip_prefix("0X"))
        .unwrap_or(text);
    u16::from_str_radix(hex, 16).map_err(|e| format!("{text}: not a hex prop id ({e})"))
}

/// Runs `stuntreel cad-export` with `args` (without the subcommand name).
///
/// # Errors
/// A weapon model's id, an id with no open model or no solid geometry, unloadable open models,
/// an existing `project/` folder, or a failed write.
pub(crate) fn run(args: impl IntoIterator<Item = String>) -> Result<(), String> {
    let argv = std::iter::once("stuntreel cad-export".to_string()).chain(args);
    let options = Options::try_parse_from(argv).unwrap_or_else(|e| e.exit());
    let dir = options.open_models.clone().unwrap_or_else(default_dir);
    // Refused before the open models load, which takes seconds.
    refuse_weapons(&dir, &options.ids)?;
    let open = read_open_models(&dir, &options.packs.clone().unwrap_or_default())?;
    let palette = open
        .palette
        .as_ref()
        .map_or(MODE_13H_PALETTE, |p| p.apply(&MODE_13H_PALETTE));

    let mut models = Vec::new();
    for &id in &options.ids {
        // An actor's box carries no scenery lift; placement is recentred below anyway.
        let prop = open
            .lookup(id, Role::Actor)
            .ok_or_else(|| format!("0x{id:04X} has no open model"))?;
        let triangles = solid_triangles(&open_model_shape(&prop), &palette);
        if triangles.is_empty() {
            return Err(format!("0x{id:04X} draws no solid triangles"));
        }
        models.push((id, triangles));
    }
    let project = options.out.join("project");
    if project.exists() {
        return Err(format!("{} already exists", project.display()));
    }
    write_project(&project, &side_by_side(models))?;
    println!("wrote {}", project.display());
    Ok(())
}

fn is_weapon_generator(generator: &str) -> bool {
    WEAPON_GENERATORS.iter().any(|family| {
        generator
            .strip_prefix(family)
            .is_some_and(|rest| rest.is_empty() || rest.starts_with(':'))
    })
}

/// Errors if one of `ids` is a weapon model by [`WEAPON_IDS`] or its `props/` row under `dir`.
fn refuse_weapons(dir: &Path, ids: &[u16]) -> Result<(), String> {
    let refuse = |id: u16| {
        Err(format!(
            "0x{id:04X} is a weapon model, which is not exported"
        ))
    };
    if let Some(&id) = ids.iter().find(|id| WEAPON_IDS.contains(id)) {
        return refuse(id);
    }
    let props = dir.join("props");
    let fail = |e: &dyn std::fmt::Display| format!("{}: {e}", props.display());
    for entry in fs::read_dir(&props).map_err(|e| fail(&e))? {
        let path = entry.map_err(|e| fail(&e))?.path();
        if path.extension().is_none_or(|ext| ext != "toml") {
            continue;
        }
        let text = fs::read_to_string(&path).map_err(|e| fail(&e))?;
        let table: toml::Table = toml::from_str(&text).map_err(|e| fail(&e))?;
        let rows = table.get("prop").and_then(toml::Value::as_array);
        for row in rows.into_iter().flatten() {
            let id = row.get("id").and_then(toml::Value::as_integer);
            let weapon = row
                .get("generator")
                .and_then(toml::Value::as_str)
                .is_some_and(is_weapon_generator);
            if weapon && let Some(&id) = ids.iter().find(|&&i| id == Some(i64::from(i))) {
                return refuse(id);
            }
        }
    }
    Ok(())
}

/// One triangle in millimetres, `z` up, with its colour.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Triangle {
    corners: [[f32; 3]; 3],
    colour: [u8; 3],
    /// Whether it marks another face, as a marking does (`[I5]`).
    decal: bool,
}

/// The world-space triangles of `shape`, wound anticlockwise seen from outside, each in its
/// vertex's true colour, else its palette entry's.
fn solid_triangles(shape: &SodModelIr, palette: &[(u8, u8, u8); 256]) -> Vec<Triangle> {
    let decals: Vec<std::ops::Range<usize>> = shape
        .nodes
        .iter()
        .filter_map(|node| match node.kind {
            NodeKind::Mesh {
                index_offset,
                index_count,
                is_decal: true,
                ..
            } => {
                let start = usize::try_from(index_offset).ok()?;
                Some(start..start + usize::try_from(index_count).ok()?)
            }
            _ => None,
        })
        .collect();
    let mut out = Vec::new();
    for (number, face) in shape.indices.as_chunks::<3>().0.iter().enumerate() {
        let Some(vertices) = face
            .iter()
            .map(|&i| shape.vertices.get(usize::try_from(i).ok()?))
            .collect::<Option<Vec<_>>>()
        else {
            continue;
        };
        let [a, b, c] = vertices.as_slice() else {
            continue;
        };
        if [a, b, c]
            .iter()
            .any(|v| v.flags & (VERTEX_FLAG_LINE | VERTEX_FLAG_DISC) != 0)
        {
            continue;
        }
        // Metres, `y` up to millimetres, `z` up: a rotation, so the winding holds.
        let mm = |[x, y, z]: [f32; 3]| [x * 1000.0, -z * 1000.0, y * 1000.0];
        let mut corners = [mm(a.position), mm(b.position), mm(c.position)];
        let [nx, ny, nz] = a.normal;
        let normal = [nx, -nz, ny];
        if dot(facet(corners), normal) < 0.0 {
            corners.swap(1, 2);
        }
        let colour = if a.is_true_colour() {
            let [r, g, b, _] = a.true_colour;
            [r, g, b]
        } else {
            let (r, g, b) = palette
                .get(usize::from(a.palette_index))
                .copied()
                .unwrap_or_default();
            [r, g, b]
        };
        let decal = decals.iter().any(|d| d.contains(&(number * 3)));
        out.push(Triangle {
            corners,
            colour,
            decal,
        });
    }
    out
}

fn sub(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    let ([ax, ay, az], [bx, by, bz]) = (a, b);
    [ax - bx, ay - by, az - bz]
}

fn dot(a: [f32; 3], b: [f32; 3]) -> f32 {
    let ([ax, ay, az], [bx, by, bz]) = (a, b);
    ax * bx + ay * by + az * bz
}

/// The cross product of two of the triangle's edges: its outward normal, twice its area long.
fn facet([a, b, c]: [[f32; 3]; 3]) -> [f32; 3] {
    let ([ux, uy, uz], [vx, vy, vz]) = (sub(b, a), sub(c, a));
    [uy * vz - uz * vy, uz * vx - ux * vz, ux * vy - uy * vx]
}

/// The lowest and highest corner of `triangles`.
fn bounds(triangles: &[Triangle]) -> ([f32; 3], [f32; 3]) {
    let mut lo = [f32::INFINITY; 3];
    let mut hi = [f32::NEG_INFINITY; 3];
    for corner in triangles.iter().flat_map(|t| t.corners) {
        for ((l, h), v) in lo.iter_mut().zip(&mut hi).zip(corner) {
            *l = l.min(v);
            *h = h.max(v);
        }
    }
    (lo, hi)
}

/// Each model stood on `z = 0`, in a row along `x` centred on the origin.
fn side_by_side(models: Vec<(u16, Vec<Triangle>)>) -> Vec<(u16, Vec<Triangle>)> {
    let widths: Vec<f32> = models
        .iter()
        .map(|(_, t)| {
            let ([x0, ..], [x1, ..]) = bounds(t);
            x1 - x0
        })
        .collect();
    let gap = widths.iter().copied().fold(0.0, f32::max) * GAP_SHARE;
    let total: f32 =
        widths.iter().sum::<f32>() + gap * widths.iter().skip(1).map(|_| 1.0).sum::<f32>();
    let mut left = -total / 2.0;
    models
        .into_iter()
        .zip(widths)
        .map(|((id, mut triangles), width)| {
            let ([x0, y0, z0], [_, y1, _]) = bounds(&triangles);
            let shift = [left - x0, -y0.midpoint(y1), -z0];
            for corner in triangles.iter_mut().flat_map(|t| &mut t.corners) {
                for (v, d) in corner.iter_mut().zip(shift) {
                    *v += d;
                }
            }
            left += width + gap;
            (id, triangles)
        })
        .collect()
}

/// A corner's place to a tenth of a millimetre, so shared corners compare equal.
type Key = [i64; 3];

#[expect(
    clippy::cast_possible_truncation,
    reason = "a model's corners are far inside i64"
)]
fn key(corner: [f32; 3]) -> Key {
    corner.map(|v| (f64::from(v) * 10.0).round() as i64)
}

/// The triangle's directed edges, as corner indices `0..3`.
const EDGES: [(usize, usize); 3] = [(0, 1), (1, 2), (2, 0)];

#[expect(
    clippy::indexing_slicing,
    reason = "EDGES holds indices below a triangle's three corners"
)]
fn edges(corners: [[f32; 3]; 3]) -> [([f32; 3], [f32; 3]); 3] {
    EDGES.map(|(i, j)| (corners[i], corners[j]))
}

/// An edge's net run from its lower end, and its two ends, lower first.
type Balance = (i32, [f32; 3], [f32; 3]);

/// How often each edge of `triangles` runs one way more than the other, with its two ends in
/// that order; matched edges, and edges with both ends at one place, are left out.
fn unmatched(triangles: &[[[f32; 3]; 3]]) -> Vec<(u32, [f32; 3], [f32; 3])> {
    let mut balance: BTreeMap<(Key, Key), Balance> = BTreeMap::new();
    for (a, b) in triangles.iter().flat_map(|&t| edges(t)) {
        let (from, to) = (key(a), key(b));
        match from.cmp(&to) {
            Ordering::Less => balance.entry((from, to)).or_insert((0, a, b)).0 += 1,
            Ordering::Greater => balance.entry((to, from)).or_insert((0, b, a)).0 -= 1,
            Ordering::Equal => {}
        }
    }
    balance
        .into_values()
        .filter(|&(n, ..)| n != 0)
        .map(|(n, low, high)| {
            let (from, to) = if n > 0 { (low, high) } else { (high, low) };
            (n.unsigned_abs(), from, to)
        })
        .collect()
}

/// Whether every directed edge of `triangles` is matched by its reverse, as a solid's are.
fn closed(triangles: &[[[f32; 3]; 3]]) -> bool {
    unmatched(triangles).is_empty()
}

/// The open `faces` with a copy of them `thickness` behind, walled round the rim.
fn plate(faces: &[[[f32; 3]; 3]], thickness: f32) -> Vec<[[f32; 3]; 3]> {
    let mut normals: HashMap<Key, [f32; 3]> = HashMap::new();
    for &face in faces {
        let n = facet(face);
        for corner in face {
            let sum = normals.entry(key(corner)).or_default();
            for (s, v) in sum.iter_mut().zip(n) {
                *s += v;
            }
        }
    }
    let behind = |corner: [f32; 3]| {
        let n = normals.get(&key(corner)).copied().unwrap_or_default();
        let length = dot(n, n).sqrt();
        if length > 0.0 {
            let ([x, y, z], [nx, ny, nz]) = (corner, n);
            let t = thickness / length;
            [x - nx * t, y - ny * t, z - nz * t]
        } else {
            corner
        }
    };
    let mut out = faces.to_vec();
    out.extend(faces.iter().map(|&face| {
        let [a, b, c] = face.map(behind);
        [a, c, b]
    }));
    // An edge more than two faces share needs as many walls as it is short of reverses.
    for (count, from, to) in unmatched(faces) {
        for _ in 0..count {
            out.push([to, from, behind(from)]);
            out.push([to, behind(from), behind(to)]);
        }
    }
    out
}

/// Which connected piece (by shared corners) each of `triangles` belongs to.
fn pieces(triangles: &[Triangle]) -> Vec<usize> {
    fn root(parent: &mut [usize], mut i: usize) -> usize {
        while let Some(&up) = parent.get(i) {
            if up == i {
                break;
            }
            let above = parent.get(up).copied().unwrap_or(up);
            if let Some(slot) = parent.get_mut(i) {
                *slot = above;
            }
            i = above;
        }
        i
    }
    let mut parent: Vec<usize> = (0..triangles.len()).collect();
    let mut owner: HashMap<Key, usize> = HashMap::new();
    for (i, t) in triangles.iter().enumerate() {
        for corner in t.corners {
            let first = *owner.entry(key(corner)).or_insert(i);
            let (a, b) = (root(&mut parent, i), root(&mut parent, first));
            if let Some(slot) = parent.get_mut(a) {
                *slot = b;
            }
        }
    }
    (0..triangles.len()).map(|i| root(&mut parent, i)).collect()
}

/// `triangles` with near colours merged into their mean until at most `max` remain.
fn merge_colours(triangles: &mut [Triangle], max: usize) {
    let distinct: BTreeSet<[u8; 3]> = triangles.iter().map(|t| t.colour).collect();
    if distinct.len() <= max {
        return;
    }
    for bits in (1..=5u32).rev() {
        let cell = |c: [u8; 3]| c.map(|v| v >> (8 - bits));
        let mut sums: BTreeMap<[u8; 3], ([u64; 3], u64)> = BTreeMap::new();
        for t in triangles.iter() {
            let (sum, count) = sums.entry(cell(t.colour)).or_default();
            for (s, v) in sum.iter_mut().zip(t.colour) {
                *s += u64::from(v);
            }
            *count += 1;
        }
        if sums.len() <= max || bits == 1 {
            for t in triangles.iter_mut() {
                if let Some(&(sum, count)) = sums.get(&cell(t.colour)) {
                    t.colour = sum.map(|s| u8::try_from(s / count.max(1)).unwrap_or(u8::MAX));
                }
            }
            return;
        }
    }
}

/// Each colour's meshes of one model, every edge matched by its reverse.
fn colour_meshes(mut triangles: Vec<Triangle>) -> BTreeMap<[u8; 3], Vec<[[f32; 3]; 3]>> {
    // A two-sided face is the same three corners twice; one copy, thickened, stands for both.
    let mut seen = BTreeSet::new();
    // A sliver with two corners at one place has no face to keep.
    triangles.retain(|t| {
        let mut corners = t.corners.map(key);
        corners.sort_unstable();
        let [a, b, c] = corners;
        a != b && b != c && seen.insert(corners)
    });
    merge_colours(&mut triangles, MAX_COLOURS);
    let (lo, hi) = bounds(&triangles);
    let thickness = sub(hi, lo).into_iter().fold(0.0, f32::max) * PLATE_SHARE;
    // A marking's plate lies behind it, so the marking moves out by that much to clear its face.
    for t in triangles.iter_mut().filter(|t| t.decal) {
        let n = facet(t.corners);
        let length = dot(n, n).sqrt();
        if length > 0.0 {
            for corner in &mut t.corners {
                for (v, d) in corner.iter_mut().zip(n) {
                    *v += d / length * thickness;
                }
            }
        }
    }

    let mut by_piece: BTreeMap<usize, Vec<Triangle>> = BTreeMap::new();
    for (&piece, &t) in pieces(&triangles).iter().zip(&triangles) {
        by_piece.entry(piece).or_default().push(t);
    }
    let mut meshes: BTreeMap<[u8; 3], Vec<[[f32; 3]; 3]>> = BTreeMap::new();
    for piece in by_piece.values() {
        let mut by_colour: BTreeMap<[u8; 3], Vec<[[f32; 3]; 3]>> = BTreeMap::new();
        for t in piece {
            by_colour.entry(t.colour).or_default().push(t.corners);
        }
        for (colour, faces) in by_colour {
            let mesh = meshes.entry(colour).or_default();
            if closed(&faces) {
                mesh.extend(faces);
            } else {
                mesh.extend(plate(&faces, thickness));
            }
        }
    }
    meshes
}

/// A binary STL of `triangles`, normals left zero.
fn stl(triangles: &[[[f32; 3]; 3]]) -> Vec<u8> {
    let mut out = vec![0; 80];
    out.extend(
        u32::try_from(triangles.len())
            .unwrap_or(u32::MAX)
            .to_le_bytes(),
    );
    for t in triangles {
        out.extend([0; 12]);
        for v in t.iter().flatten() {
            out.extend(v.to_le_bytes());
        }
        out.extend([0; 2]);
    }
    out
}

/// Standard padded base64.
fn base64(bytes: &[u8]) -> String {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let mut word = [0u8; 4];
        for (w, &b) in word.iter_mut().skip(1).zip(chunk) {
            *w = b;
        }
        let word = u32::from_be_bytes(word);
        for place in 0..4 {
            if place <= chunk.len() {
                let six = (word >> (18 - 6 * place)) & 63;
                let digit = ALPHABET.get(usize::try_from(six).unwrap_or(0));
                out.push(char::from(digit.copied().unwrap_or(b'A')));
            } else {
                out.push('=');
            }
        }
    }
    out
}

/// `seconds` after the Unix epoch as `YYYY-MM-DDThh:mm:ssZ`.
fn utc(seconds: u64) -> String {
    let date = civil_date(i64::try_from(seconds / 86_400).unwrap_or(0));
    let rest = seconds % 86_400;
    format!(
        "{date}T{:02}:{:02}:{:02}Z",
        rest / 3600,
        rest / 60 % 60,
        rest % 60
    )
}

fn write(path: &Path, text: &str) -> Result<(), String> {
    fs::write(path, text).map_err(|e| format!("write {}: {e}", path.display()))
}

/// Writes `design.json`, `main.asm.txt` and each colour's part and mesh into `project`.
fn write_project(project: &Path, models: &[(u16, Vec<Triangle>)]) -> Result<(), String> {
    fs::create_dir_all(project).map_err(|e| format!("create {}: {e}", project.display()))?;
    let ids: Vec<String> = models.iter().map(|(id, _)| format!("0x{id:04X}")).collect();
    let title = format!("Open model {} review", ids.join(" "));
    let mut uses = String::new();
    let mut joints = String::new();
    let mut first: Option<String> = None;
    for (index, (id, triangles)) in models.iter().enumerate() {
        for ([r, g, b], mesh) in colour_meshes(triangles.clone()) {
            // The index keeps a prop listed twice from naming two parts alike.
            let name = format!("m{index}_{id:04x}_{r:02x}{g:02x}{b:02x}");
            write(
                &project.join(format!("{name}_mesh.stl.txt")),
                &base64(&stl(&mesh)),
            )?;
            write(
                &project.join(format!("{name}.part.txt")),
                &format!(
                    "partdown 2\npart \"0x{id:04X} #{r:02x}{g:02x}{b:02x}\" {{\n  \
                     material \"Model\" (density: 1000 kg/m3)\n  color \"#{r:02x}{g:02x}{b:02x}\"\n  \
                     bought\n  body = import(\"{name}_mesh.stl\", unit: \"mm\")\n  \
                     frame base = place(origin: [0, 0, 0], z: [0, 0, 1], x: [1, 0, 0])\n}}\n"
                ),
            )?;
            let _infallible: std::fmt::Result =
                writeln!(uses, "  use {name} = part(\"{name}.part\")");
            match &first {
                None => first = Some(name),
                Some(first) => {
                    let _infallible: std::fmt::Result = writeln!(
                        joints,
                        "  joint fix_{name} = fixed({first}.base, {name}.base, same_way: true)"
                    );
                }
            }
        }
    }
    write(
        &project.join("main.asm.txt"),
        &format!("partdown 2\nassembly \"{title}\" {{\n{uses}{joints}}}\n"),
    )?;
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    write(
        &project.join("design.json"),
        &format!(
            "{{\"v\": 1, \"createdOnFiles\": {{\"v\": 1, \"at\": \"{}\"}}, \"title\": \"{title}\", \
             \"units\": \"metric\", \"up\": \"z\", \"couldInjure\": false}}\n",
            utc(now)
        ),
    )
}
