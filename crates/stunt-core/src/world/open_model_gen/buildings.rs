//! Generators for the flagged buildings of issue #2162: flat footprints, sparse town blocks and
//! small buildings in large lots, each drawn by footprint and mass from the prop sheet's top
//! view (`u` across, `v` down) rather than copied from the original's vertices.
//!
//! The `:z` and `:t` suffixes of [`super::scenery_ship`] quarter- and half-turn a mesh to its box.

use super::prism as round_prism;
use super::scenery::{BLUE, LAWN};
use super::scenery_misc::fill_plan;
use super::scenery_ship::{orient, prism, suffixes};
use super::{
    OpenModelMesh, Paint, ROOF_DARK, ROOF_RED, WALL_BRICK, WALL_GREY, WALL_TAN, WALL_WHITE, cone,
    cuboid, gable_roof,
};

/// The mauve grey of a flat-roofed block seen from above.
const MAUVE: Paint = Paint {
    base: 0,
    dim: 12,
    bright: 16,
};
/// Tree leaves and trunks, as the other generated trees draw them.
const LEAF: Paint = Paint {
    base: 168,
    dim: 2,
    bright: 14,
};
const TRUNK: Paint = Paint {
    base: 128,
    dim: 2,
    bright: 9,
};
/// The grey green of a small lot's block.
const GREY_GREEN: Paint = Paint {
    base: 160,
    dim: 0,
    bright: 1,
};
/// A lot outline's dark olive line.
const ISLAND_EDGE: Paint = Paint {
    base: 96,
    dim: 2,
    bright: 10,
};
/// A road's asphalt.
const ASPHALT: Paint = Paint {
    base: 38,
    dim: 0,
    bright: 0,
};

/// Every generator name this module draws, with its `:z` form where a box is long in `z`.
#[cfg(test)]
pub(super) const NAMES: &[&str] = &[
    "flat:footprint:l",
    "flat:footprint:l:wide",
    "flat:footprint:step",
    "flat:footprint:slant",
    "flat:footprint:notch",
    "flat:footprint:step:pool",
    "flat:footprint:step:down",
    "town_block:sparse:0",
    "town_block:sparse:1",
    "town_block:sparse:2",
    "town_block:sparse:3",
    "town_block:sparse:4",
    "town_block:sparse:5",
    "town_block:sparse:6",
    "lot:small:gable",
    "lot:small:pair",
    "lot:small:corner:tl",
    "lot:small:corner:br",
    "lot:small:trapezoid",
    "building:compound:three",
    "building:diamond",
    "building:tower:pyramid",
    "building:tower:wings:diamond",
    "building:tower:wings:oval",
    "building:compound:mast:dark",
    "building:compound:mast:pale",
    "building:compound:low",
    "building:slab:a",
    "building:slab:b",
    "building:slab:c",
    "building:slab:d",
    "building:slab:e",
    "building:slab:f",
    "building:gable:board",
];

/// Appends the box `[u0, v0]..[u1, v1]` from `low` to `high`.
fn block(
    mesh: &mut OpenModelMesh,
    [u0, v0]: [f32; 2],
    [u1, v1]: [f32; 2],
    low: f32,
    high: f32,
    paint: Paint,
) {
    cuboid(mesh, [u0, low, v0], [u1, high, v1], paint);
}

/// Appends a convex plan prism from `low` to `high`.
fn plan(mesh: &mut OpenModelMesh, points: &[[f32; 2]], low: f32, high: f32, paint: Paint) {
    prism(
        mesh,
        points,
        |[u, v], end| [u, if end { high } else { low }, v],
        paint,
    );
}

/// A far-LOD block's grey roof as flat blocks, with `lawns` showing as triangles and `pools` blue.
fn footprint(
    rects: &[([f32; 2], [f32; 2])],
    lawns: &[&[[f32; 2]]],
    pools: &[([f32; 2], [f32; 2])],
) -> OpenModelMesh {
    let mut mesh = OpenModelMesh::default();
    let roof = if lawns.is_empty() { 0.0 } else { 0.5 };
    for &points in lawns {
        plan(&mut mesh, points, 0.0, 0.5, LAWN);
    }
    for &(lo, hi) in rects {
        block(&mut mesh, lo, hi, roof, 1.0, MAUVE);
    }
    for &(lo, hi) in pools {
        block(&mut mesh, lo, hi, 0.9, 1.0, BLUE);
    }
    mesh
}

/// A lot's hairline outline: four low bars round the unit square.
fn outline(mesh: &mut OpenModelMesh) {
    for (lo, hi) in [
        ([0.0, 0.0], [1.0, 0.006]),
        ([0.0, 0.994], [1.0, 1.0]),
        ([0.0, 0.006], [0.006, 0.994]),
        ([0.994, 0.006], [1.0, 0.994]),
    ] {
        block(mesh, lo, hi, 0.0, 0.02, ISLAND_EDGE);
    }
}

/// One `(houses, trees, road, diagonal)` layout per sparse block.
const SPARSE: [(u32, u32, bool, bool); 7] = [
    (9, 12, false, false),
    (7, 10, true, false),
    (11, 9, false, false),
    (16, 3, false, false),
    (15, 4, false, false),
    (10, 11, false, false),
    (9, 7, false, true),
];

/// The block of scattered houses and trees laid out by layout `index`, in a unit box.
fn sparse_block(index: usize) -> OpenModelMesh {
    let (houses, trees, road, diagonal) = SPARSE.get(index).copied().unwrap_or_default();
    let mut mesh = OpenModelMesh::default();
    let mut state = u32::try_from(index)
        .unwrap_or_default()
        .wrapping_mul(2_654_435_761)
        .wrapping_add(7);
    // The next 16-bit draw; `unit` turns one into a fraction in `0..1` and `take` into a cell.
    let mut next = || {
        state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        state >> 16
    };
    let unit = |draw: u32| f32::from(u8::try_from(draw & 0xFF).unwrap_or_default()) / 256.0;
    // A 6 x 6 grid of cells; each thing takes a free cell, near the diagonal when asked to.
    let mut free: Vec<(u8, u8)> = (0..6u8)
        .flat_map(|i| (0..6u8).map(move |j| (i, j)))
        .filter(|&(i, j)| !(road && (i == 2 || i == 3)) && (!diagonal || i.abs_diff(j) <= 1))
        .collect();
    let mut take = |draw: u32| {
        let at = usize::try_from(draw).ok()?.checked_rem(free.len())?;
        Some(free.swap_remove(at))
    };
    if road {
        block(&mut mesh, [0.35, 0.0], [0.65, 1.0], 0.0, 0.03, ASPHALT);
    }
    for _ in 0..houses {
        let Some((i, j)) = take(next()) else { break };
        let (u, v) = (f32::from(i) / 6.0 + 0.02, f32::from(j) / 6.0 + 0.02);
        let (w, d) = (0.07 + 0.06 * unit(next()), 0.07 + 0.06 * unit(next()));
        let height = 0.4 + 0.3 * unit(next());
        let wall = match next() % 4 {
            0 => WALL_GREY,
            1 => WALL_TAN,
            2 => WALL_BRICK,
            _ => WALL_WHITE,
        };
        block(&mut mesh, [u, v], [u + w, v + d], 0.0, height, wall);
        if next() % 2 == 0 {
            gable_roof(
                &mut mesh,
                [u, height, v],
                [u + w, height + 0.1, v + d],
                ROOF_RED,
            );
        }
    }
    for _ in 0..trees {
        let Some((i, j)) = take(next()) else { break };
        let (x, z) = (f32::from(i) / 6.0 + 0.08, f32::from(j) / 6.0 + 0.08);
        let top = 0.7 + 0.3 * unit(next());
        round_prism(&mut mesh, (x, z), 0.008, 0.0, top * 0.4, 4, TRUNK);
        cone(&mut mesh, (x, z), 0.04, top * 0.3, [x, top, z], 8, LEAF);
    }
    mesh
}

/// The mesh for the generator `name`, or `None` for another name.
pub(super) fn mesh(name: &str) -> Option<OpenModelMesh> {
    let (base, long_z, half) = suffixes(name);
    let mut mesh = match base {
        "flat:footprint:l" => footprint(
            &[([0.0, 0.0], [0.47, 0.5]), ([0.0, 0.5], [1.0, 1.0])],
            &[],
            &[],
        ),
        "flat:footprint:l:wide" => footprint(
            &[([0.0, 0.0], [0.33, 0.5]), ([0.0, 0.5], [1.0, 1.0])],
            &[],
            &[],
        ),
        "flat:footprint:step" => footprint(
            &[
                ([0.0, 0.0], [0.33, 0.34]),
                ([0.0, 0.34], [0.66, 0.67]),
                ([0.0, 0.67], [1.0, 1.0]),
            ],
            &[],
            &[],
        ),
        "flat:footprint:slant" => {
            let mut mesh = footprint(&[], &[&[[0.0, 0.8], [1.0, 1.0], [0.0, 1.0]]], &[]);
            plan(
                &mut mesh,
                &[[0.0, 0.0], [1.0, 0.17], [1.0, 0.8], [0.0, 0.8]],
                0.5,
                1.0,
                MAUVE,
            );
            mesh
        }
        "flat:footprint:notch" => footprint(
            &[([0.0, 0.03], [1.0, 0.8]), ([0.75, 0.8], [1.0, 0.97])],
            &[&[[0.0, 0.8], [0.75, 0.8], [1.0, 1.0], [0.0, 1.0]]],
            &[([0.2, 0.03], [0.55, 0.1])],
        ),
        "flat:footprint:step:pool" => footprint(
            &[([0.3, 0.0], [1.0, 0.85]), ([0.0, 0.25], [0.3, 0.85])],
            &[&[[0.0, 0.85], [1.0, 0.85], [1.0, 1.0], [0.0, 1.0]]],
            &[([0.45, 0.03], [0.85, 0.1]), ([0.08, 0.28], [0.28, 0.34])],
        ),
        "flat:footprint:step:down" => footprint(
            &[
                ([0.1, 0.0], [0.75, 0.33]),
                ([0.37, 0.33], [0.75, 0.66]),
                ([0.55, 0.66], [0.75, 1.0]),
            ],
            &[],
            &[],
        ),
        _ if base.starts_with("building:") => mass(base)?,
        _ => {
            if let Some(index) = base.strip_prefix("town_block:sparse:") {
                sparse_block(index.parse::<usize>().ok().filter(|&i| i < SPARSE.len())?)
            } else {
                lot(base)?
            }
        }
    };
    fill_plan(&mut mesh);
    orient(&mut mesh, long_z, half);
    Some(mesh)
}

/// The slanted dark slabs `building:slab:a` to `f`: a plan, and how far the top shrinks.
const SLABS: [(&[[f32; 2]], f32); 6] = [
    (&[[0.15, 0.2], [0.5, 0.0], [1.0, 0.8], [0.6, 1.0]], 1.0),
    (&[[0.15, 0.0], [0.7, 0.1], [0.9, 1.0], [0.35, 0.9]], 1.0),
    (&[[0.0, 0.25], [1.0, 0.0], [1.0, 0.7], [0.0, 1.0]], 1.0),
    (&[[0.0, 0.75], [0.8, 0.0], [1.0, 0.2], [0.2, 1.0]], 1.0),
    (&[[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]], 0.55),
    (&[[0.2, 0.0], [0.7, 0.0], [1.0, 1.0], [0.0, 1.0]], 1.0),
];

/// A building mass named `name`, in sheet coordinates, or `None` for another name.
fn mass(name: &str) -> Option<OpenModelMesh> {
    let mut mesh = OpenModelMesh::default();
    match name {
        "building:compound:three" => {
            block(&mut mesh, [0.0, 0.3], [0.25, 0.9], 0.0, 0.35, WALL_GREY);
            block(&mut mesh, [0.3, 0.45], [0.45, 0.85], 0.0, 0.25, WALL_GREY);
            block(&mut mesh, [0.5, 0.3], [0.75, 0.9], 0.0, 0.4, MAUVE);
            block(&mut mesh, [0.82, 0.05], [1.0, 0.4], 0.0, 1.0, WALL_GREY);
            block(&mut mesh, [0.85, 0.08], [0.97, 0.37], 1.0, 1.0, ROOF_DARK);
        }
        "building:diamond" => {
            plan_top(
                &mut mesh,
                &[[0.5, 0.0], [1.0, 0.5], [0.5, 1.0], [0.0, 0.5]],
                0.0,
                1.0,
                1.0,
                ROOF_DARK,
            );
        }
        "building:tower:pyramid" => {
            plan_top(
                &mut mesh,
                &[[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]],
                0.0,
                0.15,
                0.6,
                GREY_GREEN,
            );
            block(&mut mesh, [0.2, 0.2], [0.8, 0.8], 0.15, 0.7, WALL_BRICK);
            plan_top(
                &mut mesh,
                &[[0.2, 0.2], [0.8, 0.2], [0.8, 0.8], [0.2, 0.8]],
                0.7,
                0.95,
                0.05,
                ROOF_DARK,
            );
            block(&mut mesh, [0.48, 0.48], [0.52, 0.52], 0.95, 1.0, ROOF_DARK);
        }
        "building:tower:wings:diamond" | "building:tower:wings:oval" => {
            block(&mut mesh, [0.0, 0.1], [0.45, 0.9], 0.0, 0.3, MAUVE);
            block(&mut mesh, [0.12, 0.3], [0.33, 0.7], 0.3, 1.0, WALL_GREY);
            if name.ends_with("diamond") {
                plan_top(
                    &mut mesh,
                    &[[0.8, 0.3], [0.95, 0.5], [0.8, 0.7], [0.65, 0.5]],
                    0.0,
                    0.1,
                    1.0,
                    WALL_WHITE,
                );
            } else {
                round_prism(&mut mesh, (0.8, 0.5), 0.15, 0.0, 0.1, 8, GREY_GREEN);
            }
        }
        "building:compound:mast:dark" | "building:compound:mast:pale" => {
            let mast = if name.ends_with("dark") {
                ROOF_DARK
            } else {
                WALL_WHITE
            };
            block(&mut mesh, [0.0, 0.45], [0.5, 0.6], 0.0, 0.14, ROOF_DARK);
            block(&mut mesh, [0.3, 0.62], [0.9, 0.85], 0.0, 0.14, ROOF_DARK);
            block(&mut mesh, [0.55, 0.15], [1.0, 0.35], 0.0, 0.2, WALL_BRICK);
            block(&mut mesh, [0.6, 0.38], [0.72, 0.5], 0.0, 1.0, mast);
        }
        "building:compound:low" => {
            block(&mut mesh, [0.0, 0.45], [0.5, 0.6], 0.0, 0.14, ROOF_DARK);
            block(&mut mesh, [0.3, 0.62], [0.9, 0.85], 0.0, 0.14, ROOF_DARK);
            block(&mut mesh, [0.55, 0.15], [1.0, 0.35], 0.0, 0.2, WALL_BRICK);
            block(&mut mesh, [0.65, 0.41], [0.67, 0.43], 0.0, 1.0, WALL_GREY);
        }
        "building:gable:board" => {
            // Two triangular gable ends a long span apart.
            gable_roof(&mut mesh, [0.0, 0.0, 0.0], [0.08, 1.0, 1.0], ROOF_DARK);
            gable_roof(&mut mesh, [0.92, 0.0, 0.0], [1.0, 1.0, 1.0], ROOF_DARK);
        }
        _ => {
            let letter = name.strip_prefix("building:slab:")?;
            let index = usize::from(letter.bytes().next()?.checked_sub(b'a')?);
            let &(points, top) = SLABS.get(index)?;
            plan_top(&mut mesh, points, 0.0, 1.0, top, ROOF_DARK);
        }
    }
    Some(mesh)
}

/// Appends a convex plan prism from `low` to `high`, its top scaled by `top` about the centre.
fn plan_top(
    mesh: &mut OpenModelMesh,
    points: &[[f32; 2]],
    low: f32,
    high: f32,
    top: f32,
    paint: Paint,
) {
    #[expect(clippy::cast_precision_loss, reason = "a polygon has a few corners")]
    let n = points.len() as f32;
    let cu = points.iter().map(|p| p[0]).sum::<f32>() / n;
    let cv = points.iter().map(|p| p[1]).sum::<f32>() / n;
    prism(
        mesh,
        points,
        |[u, v], end| {
            if end {
                [cu + (u - cu) * top, high, cv + (v - cv) * top]
            } else {
                [u, low, v]
            }
        },
        paint,
    );
}

/// The small building in a large lot named `name`, outline included.
fn lot(name: &str) -> Option<OpenModelMesh> {
    let mut mesh = OpenModelMesh::default();
    outline(&mut mesh);
    match name {
        "lot:small:gable" => {
            block(&mut mesh, [0.3, 0.2], [0.8, 0.75], 0.02, 0.5, WALL_BRICK);
            gable_roof(&mut mesh, [0.3, 0.5, 0.2], [0.8, 0.8, 0.75], ROOF_DARK);
            plan(
                &mut mesh,
                &[[0.05, 0.475], [0.3, 0.2], [0.3, 0.75]],
                0.02,
                0.3,
                MAUVE,
            );
        }
        "lot:small:pair" => {
            block(&mut mesh, [0.35, 0.2], [0.8, 0.5], 0.02, 0.6, ROOF_DARK);
            block(&mut mesh, [0.1, 0.75], [0.55, 1.0], 0.02, 0.3, GREY_GREEN);
        }
        "lot:small:corner:tl" => {
            block(&mut mesh, [0.0, 0.0], [0.37, 0.42], 0.02, 0.6, MAUVE);
        }
        "lot:small:corner:br" => {
            block(&mut mesh, [0.5, 0.5], [1.0, 1.0], 0.02, 0.9, GREY_GREEN);
        }
        "lot:small:trapezoid" => {
            plan(
                &mut mesh,
                &[[0.35, 0.55], [0.7, 0.4], [0.7, 1.0], [0.35, 1.0]],
                0.02,
                0.6,
                ROOF_DARK,
            );
        }
        _ => return None,
    }
    Some(mesh)
}

#[cfg(test)]
mod tests {
    use super::{NAMES, mesh};

    #[test]
    fn every_building_fills_its_plan() {
        for name in NAMES {
            let mesh = mesh(name).expect("a listed name has a mesh");
            assert!(!mesh.triangles.is_empty(), "{name} is empty");
            let (lo, hi) = mesh.triangles.iter().flat_map(|(t, _)| t.iter()).fold(
                ([f32::MAX; 3], [f32::MIN; 3]),
                |(lo, hi), c| {
                    (
                        [lo[0].min(c[0]), lo[1].min(c[1]), lo[2].min(c[2])],
                        [hi[0].max(c[0]), hi[1].max(c[1]), hi[2].max(c[2])],
                    )
                },
            );
            for axis in [0, 2] {
                assert!(
                    lo[axis].abs() < 1e-5 && (hi[axis] - 1.0).abs() < 1e-5,
                    "{name} axis {axis}"
                );
            }
            assert!(hi[1] <= 1.0 + 1e-5 && lo[1] >= -1e-5, "{name} height");
        }
    }

    #[test]
    fn sparse_blocks_differ() {
        let a = mesh("town_block:sparse:0").expect("known");
        let b = mesh("town_block:sparse:1").expect("known");
        assert_ne!(a.triangles, b.triangles);
        assert!(mesh("town_block:sparse:7").is_none());
    }

    #[test]
    fn the_turn_suffix_moves_an_uneven_piece() {
        let plain = mesh("flat:footprint:l").expect("known");
        let turned = mesh("flat:footprint:l:z").expect("known");
        assert_ne!(plain.triangles, turned.triangles);
    }

    #[test]
    fn every_name_is_a_listed_generator() {
        for name in NAMES {
            assert!(super::super::GENERATORS.contains(name), "{name}");
        }
    }
}
