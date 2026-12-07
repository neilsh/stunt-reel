//! Terraced cliffs built from the Modular Terrain pack's 1 m cliff pieces (`assets/packs/modular-terrain/`,
//! issue #1981): a height map of whole layers becomes stacked rock walls with flat tops, one
//! [`OpenModelMesh`] that the island stretches to its prop's box like any pack model.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use stunt_core::world::OpenModelMesh;

/// One `[[terrace]]` row of `prop_assets.toml`.
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct TerraceRow {
    pub(crate) id: u16,
    /// Layers per cell: one string per `x` cell, one base-36 digit per `z` cell.
    heights: Vec<String>,
    /// The `x` cells whose tops are drawn as a path, such as a road through a notch.
    #[serde(default)]
    path_rows: Vec<usize>,
    /// Colours (0–255 sRGB) that replace the pack's material colours, by material name.
    #[serde(default)]
    colours: HashMap<String, [u8; 3]>,
    /// Build from the smooth hill-slope pieces instead of the stacked cliff walls: each slope
    /// climbs one layer over two cells, so heights that step every two cells meet as one slope.
    #[serde(default)]
    slopes: bool,
    #[serde(default)]
    pub(crate) yaw: u8,
}

/// The colour of the pack's `Dirt` path material (`hilly/Path_Center.mtl`), for a cliff top over a
/// path cell, whose own `.mtl` has no `Dirt`.
const PATH_KD: [f32; 3] = [196.0, 175.0, 143.0];

/// One pack piece: its triangles in its 1 m cell, each with a material name.
type Piece = Vec<([[f32; 3]; 3], String)>;

/// The outward side a straight wall faces at each quarter turn: `-z`, `+x`, `+z`, `-x`.
const SIDES: [(i32, i32); 4] = [(0, -1), (1, 0), (0, 1), (-1, 0)];

/// Entry `q` (mod 4) of a per-side array.
fn side<T: Copy + Default>(of: &[T; 4], q: u8) -> T {
    of.get(usize::from(q % 4)).copied().unwrap_or_default()
}

/// A turn of `p` by `q` quarter turns about `+y`, taking `-z` to `+x`.
fn turn(p: [f32; 3], q: u8) -> [f32; 3] {
    (0..q % 4).fold(p, |[x, y, z], _| [-z, y, x])
}

/// Reads the triangles of the Wavefront `.obj` at `path` with the material each was drawn in.
pub(crate) fn load_obj(path: &Path) -> Result<Piece, String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let mut vertices: Vec<[f32; 3]> = Vec::new();
    let mut material = String::new();
    let mut out = Vec::new();
    for line in text.lines() {
        let mut words = line.split_whitespace();
        match words.next() {
            Some("v") => {
                let v: Vec<f32> = words.filter_map(|w| w.parse().ok()).collect();
                let &[x, y, z] = v
                    .get(..3)
                    .ok_or_else(|| format!("{}: short v", path.display()))?
                else {
                    unreachable!("a three-element slice")
                };
                vertices.push([x, y, z]);
            }
            Some("usemtl") => words.next().unwrap_or_default().clone_into(&mut material),
            Some("f") => {
                let corners = words
                    .map(|w| {
                        w.split('/')
                            .next()
                            .and_then(|i| i.parse::<usize>().ok())
                            .and_then(|i| vertices.get(i.checked_sub(1)?).copied())
                            .ok_or_else(|| format!("{}: bad face {line}", path.display()))
                    })
                    .collect::<Result<Vec<_>, _>>()?;
                let Some((&first, rest)) = corners.split_first() else {
                    continue;
                };
                for pair in rest.windows(2) {
                    if let &[b, c] = pair {
                        out.push(([first, b, c], material.clone()));
                    }
                }
            }
            _ => {}
        }
    }
    Ok(out)
}

/// The `Kd` colour (0–255) of each material in the `.mtl` at `path`.
fn load_mtl(path: &Path) -> Result<HashMap<String, [f32; 3]>, String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let mut out = HashMap::new();
    let mut name = String::new();
    for line in text.lines() {
        let mut words = line.split_whitespace();
        match words.next() {
            Some("newmtl") => words.next().unwrap_or_default().clone_into(&mut name),
            Some("Kd") => {
                let v: Vec<f32> = words.filter_map(|w| w.parse().ok()).collect();
                if let &[r, g, b, ..] = v.as_slice() {
                    out.insert(name.clone(), [r * 255.0, g * 255.0, b * 255.0]);
                }
            }
            _ => {}
        }
    }
    Ok(out)
}

/// Where each piece goes: a pack file, the centre of its cell's floor, its quarter turns, and
/// whether it tops a path cell, where its grass is drawn in the path's colour.
type Placement = (&'static str, [f32; 3], u8, bool);

/// The pieces for `heights` (`heights[x][z]` layers): rock walls on each side that faces a lower
/// cell, outer corners where two such sides meet, inner corners where only a diagonal cell is
/// lower, and a flat top on every level the walls step down to; `path` cells' tops are a path.
fn placements(heights: &[Vec<u32>], path: &[usize]) -> Vec<Placement> {
    let at = |x: i64, z: i64| -> u32 {
        let (Ok(x), Ok(z)) = (usize::try_from(x), usize::try_from(z)) else {
            return 0;
        };
        heights.get(x).and_then(|r| r.get(z)).copied().unwrap_or(0)
    };
    let mut out = Vec::new();
    for (xi, row) in heights.iter().enumerate() {
        for (zi, &h) in row.iter().enumerate() {
            let (x, z) = (
                i64::try_from(xi).unwrap_or(i64::MAX),
                i64::try_from(zi).unwrap_or(i64::MAX),
            );
            #[expect(clippy::cast_precision_loss, reason = "a cell index is far below 2^24")]
            let (cx, cz) = (xi as f32 + 0.5, zi as f32 + 0.5);
            // A cliff's walls stand back from its cell's edge, so the cell also carries the floor
            // of each lower level next to it.
            let mut floors: Vec<u32> = (-1..=1)
                .flat_map(|a| (-1..=1).map(move |b| (a, b)))
                .map(|(a, b)| at(x + a, z + b))
                .filter(|&n| n > 0 && n < h)
                .collect();
            floors.sort_unstable();
            floors.dedup();
            for n in floors {
                #[expect(clippy::cast_precision_loss, reason = "a layer count is small")]
                out.push(("hilly/Grass_Flat.obj", [cx, n as f32, cz], 0, false));
            }
            for y in 0..h {
                let kind = if y + 1 == h {
                    "Top"
                } else if y == 0 {
                    "Base"
                } else {
                    "Mid"
                };
                #[expect(clippy::cast_precision_loss, reason = "a layer count is small")]
                let c = [cx, y as f32, cz];
                let on_path = y + 1 == h && path.contains(&xi);
                let low = SIDES.map(|(a, b)| at(x + i64::from(a), z + i64::from(b)) <= y);
                // Outer corner `q` joins the walls facing sides `q` and `q + 1`.
                let corner = (0..4u8).find(|&q| side(&low, q) && side(&low, q + 1));
                if let Some(q) = corner {
                    out.push((piece(kind, "Corner_Outer_Sm"), c, q, on_path));
                    continue;
                }
                let walls: Vec<u8> = (0..4u8).filter(|&q| side(&low, q)).collect();
                if !walls.is_empty() {
                    out.extend(
                        walls
                            .into_iter()
                            .map(|q| (piece(kind, "Straight"), c, q, on_path)),
                    );
                    continue;
                }
                let inner = (0..4u8).find(|&q| {
                    let (a, b) = (side(&SIDES, q), side(&SIDES, q + 1));
                    at(x + i64::from(a.0 + b.0), z + i64::from(a.1 + b.1)) <= y
                });
                if let Some(q) = inner {
                    out.push((piece(kind, "Corner_Inner_Sm"), c, q, on_path));
                } else if y + 1 == h {
                    #[expect(clippy::cast_precision_loss, reason = "a layer count is small")]
                    let top = h as f32;
                    if path.contains(&xi) {
                        out.push(("hilly/Path_Center.obj", [cx, top + 0.2, cz], 0, true));
                    } else {
                        out.push(("hilly/Grass_Flat.obj", [cx, top, cz], 0, false));
                    }
                }
            }
        }
    }
    out
}

/// The hill-slope pieces for `heights`: on each cell's top, a slope down each side that faces a
/// lower cell (it covers the cell and its lower neighbour), an outer corner where two such sides
/// meet, an inner corner where only a diagonal cell is lower, else a flat top; `path` cells' flat
/// tops are a path.
fn slope_placements(heights: &[Vec<u32>], path: &[usize]) -> Vec<Placement> {
    let at = |x: i64, z: i64| -> u32 {
        let (Ok(x), Ok(z)) = (usize::try_from(x), usize::try_from(z)) else {
            return 0;
        };
        heights.get(x).and_then(|r| r.get(z)).copied().unwrap_or(0)
    };
    let mut out = Vec::new();
    for (xi, row) in heights.iter().enumerate() {
        for (zi, &h) in row.iter().enumerate() {
            let Some(y) = h.checked_sub(1) else {
                continue;
            };
            let (x, z) = (
                i64::try_from(xi).unwrap_or(i64::MAX),
                i64::try_from(zi).unwrap_or(i64::MAX),
            );
            #[expect(
                clippy::cast_precision_loss,
                reason = "cell indices and layers are small"
            )]
            let c = [xi as f32 + 0.5, y as f32, zi as f32 + 0.5];
            let low = SIDES.map(|(a, b)| at(x + i64::from(a), z + i64::from(b)) < h);
            if let Some(q) = (0..4u8).find(|&q| side(&low, q) && side(&low, q + 1)) {
                out.push(("hilly/Hill_Corner_Outer_2x2.obj", c, q, false));
                continue;
            }
            let walls: Vec<u8> = (0..4u8).filter(|&q| side(&low, q)).collect();
            if !walls.is_empty() {
                out.extend(
                    walls
                        .into_iter()
                        .map(|q| ("hilly/Hill_Side.obj", c, q, false)),
                );
                continue;
            }
            let inner = (0..4u8).find(|&q| {
                let (a, b) = (side(&SIDES, q), side(&SIDES, q + 1));
                at(x + i64::from(a.0 + b.0), z + i64::from(a.1 + b.1)) < h
            });
            let [cx, cy, cz] = c;
            out.push(match inner {
                Some(q) => ("hilly/Hill_Corner_Inner_2x2.obj", c, q, false),
                None if path.contains(&xi) => {
                    ("hilly/Path_Center.obj", [cx, cy + 1.2, cz], 0, true)
                }
                None => ("hilly/Grass_Flat.obj", [cx, cy + 1.0, cz], 0, false),
            });
        }
    }
    out
}

/// The cliff piece of layer `kind` (`Base`, `Mid` or `Top`) and shape `shape`.
fn piece(kind: &str, shape: &str) -> &'static str {
    match (kind, shape) {
        ("Base", "Straight") => "cliff/Cliff_Base_Straight.obj",
        ("Base", "Corner_Outer_Sm") => "cliff/Cliff_Base_Corner_Outer_Sm.obj",
        ("Base", _) => "cliff/Cliff_Base_Corner_Inner_Sm.obj",
        ("Mid", "Straight") => "cliff/Cliff_Mid_Straight.obj",
        ("Mid", "Corner_Outer_Sm") => "cliff/Cliff_Mid_Corner_Outer_Sm.obj",
        ("Mid", _) => "cliff/Cliff_Mid_Corner_Inner_Sm.obj",
        (_, "Straight") => "cliff/Cliff_Top_Straight.obj",
        (_, "Corner_Outer_Sm") => "cliff/Cliff_Top_Corner_Outer_Sm.obj",
        _ => "cliff/Cliff_Top_Corner_Inner_Sm.obj",
    }
}

/// The parsed height map of `row`.
fn heights(row: &TerraceRow) -> Result<Vec<Vec<u32>>, String> {
    row.heights
        .iter()
        .map(|s| {
            s.chars()
                .map(|c| {
                    c.to_digit(36)
                        .ok_or_else(|| format!("terrace {:#06x}: bad height {c:?}", row.id))
                })
                .collect()
        })
        .collect()
}

/// The mesh `row` describes, from the pack at `pack`, its colours snapped by `snap_rgb`.
pub(crate) fn terrace_mesh(
    row: &TerraceRow,
    pack: &Path,
    snap_rgb: impl Fn([f32; 3]) -> u8,
) -> Result<OpenModelMesh, String> {
    let mut pieces: HashMap<&str, (Piece, HashMap<String, [f32; 3]>)> = HashMap::new();
    let mut mesh = OpenModelMesh {
        yaw_quarters: row.yaw % 4,
        ..OpenModelMesh::default()
    };
    let mut snapped: HashMap<String, u8> = HashMap::new();
    let heights = heights(row)?;
    let placed = if row.slopes {
        slope_placements(&heights, &row.path_rows)
    } else {
        placements(&heights, &row.path_rows)
    };
    for (file, [ox, oy, oz], q, on_path) in placed {
        if !pieces.contains_key(file) {
            let obj: PathBuf = pack.join(file);
            let mtl = load_mtl(&obj.with_extension("mtl"))?;
            pieces.insert(file, (load_obj(&obj)?, mtl));
        }
        let Some((tris, kd)) = pieces.get(file) else {
            continue;
        };
        for (corners, material) in tris {
            let material = if on_path && material == "Grass" {
                "Dirt"
            } else {
                material.as_str()
            };
            let colour = *snapped.entry(material.to_owned()).or_insert_with(|| {
                let rgb = row.colours.get(material).map_or_else(
                    || kd.get(material).copied().unwrap_or(PATH_KD),
                    |c| c.map(f32::from),
                );
                snap_rgb(rgb)
            });
            let placed = corners.map(|p| {
                let [x, y, z] = turn(p, q);
                [x + ox, y + oy, z + oz]
            });
            mesh.triangles.push((placed, colour));
        }
    }
    Ok(mesh)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_wall_turned_a_quarter_faces_plus_x() {
        assert_eq!(turn([0.0, 0.0, -1.0], 1), [1.0, 0.0, 0.0]);
    }

    #[test]
    fn a_lone_column_is_one_outer_corner_piece_per_layer_with_no_top() {
        let p = placements(&[vec![2]], &[]);
        assert_eq!(p.len(), 2);
        assert!(p.iter().all(|(f, _, _, _)| f.contains("Corner_Outer")));
    }

    #[test]
    fn a_closed_block_has_a_flat_top_in_its_middle() {
        let p = placements(&vec![vec![1; 3]; 3], &[1]);
        let tops: Vec<_> = p
            .iter()
            .filter(|(f, _, _, _)| f.starts_with("hilly/"))
            .collect();
        assert_eq!(tops.len(), 1);
        assert_eq!(tops.first().map(|t| t.0), Some("hilly/Path_Center.obj"));
    }
}
