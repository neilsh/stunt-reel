//! Generators for the street furniture of issue #2290: boombox, call box, lidded bin, benches,
//! phone booth, portable toilet and the lamp post with its basin. Each is a table of slabs laid
//! out as the prop sheet's top view shows the original (`u` across, `v` down), with heights as
//! its side view shows them; [`super::scenery_misc::table_mesh`] builds it.

use super::marker::NAVY;
use super::scenery::{BLUE, LAWN, PERIWINKLE};
use super::scenery_misc::{Part, table_mesh};
use super::scenery_ship::orient;
use super::{
    HANGAR_OLIVE, ISLAND_ROCK as ROCK, OpenModelMesh, Paint, ROOF_DARK, STEEL_RED, WALL_BRICK,
    WALL_GREY, WALL_TAN, WALL_WHITE,
};

/// The glass of a phone booth and a portable toilet's door.
const GLASS: Paint = WALL_WHITE;

/// A portable toilet's blue: the cold steel ramp's bluish levels.
const TOILET_BLUE: Paint = PERIWINKLE;

/// The dark green of the lidded bin.
const BIN_GREEN: Paint = Paint {
    base: 192,
    dim: 0,
    bright: 4,
};

/// The dark grass of a grave plot.
const GRASS_DARK: Paint = Paint {
    base: 192,
    dim: 0,
    bright: 1,
};

/// The slightly lighter olive of a coffin's lid.
const COFFIN_LID: Paint = Paint {
    base: 96,
    dim: 8,
    bright: 22,
};

/// The mid olive tan of a haystack's shoulders.
const HAY_MID: Paint = Paint {
    base: 96,
    dim: 10,
    bright: 24,
};

/// The dark brown posts of the lean-to.
const LEAN_POST: Paint = Paint {
    base: 112,
    dim: 0,
    bright: 4,
};

/// A slab over the rectangle `u0..u1` by `v0..v1`, from height `lo` to `hi`, in `paint`.
macro_rules! slab {
    ($u0:expr, $v0:expr, $u1:expr, $v1:expr, $lo:expr, $hi:expr, $paint:expr) => {
        Part(
            &[[$u0, $v0], [$u1, $v0], [$u1, $v1], [$u0, $v1]],
            $lo,
            $hi,
            1.0,
            $paint,
        )
    };
}

/// Generator names and their slabs.
const TABLE: &[(&str, &[Part])] = &[
    (
        "prop:boombox",
        &[
            slab!(0.0, 0.04, 1.0, 0.96, 0.0, 0.9, WALL_GREY),
            slab!(0.38, 0.3, 0.62, 0.7, 0.9, 1.0, ROOF_DARK),
            slab!(0.06, 0.0, 0.38, 0.04, 0.12, 0.78, ROOF_DARK),
            slab!(0.62, 0.0, 0.94, 0.04, 0.12, 0.78, ROOF_DARK),
            slab!(0.42, 0.0, 0.58, 0.04, 0.3, 0.6, WALL_WHITE),
            slab!(0.06, 0.96, 0.38, 1.0, 0.12, 0.78, ROOF_DARK),
            slab!(0.62, 0.96, 0.94, 1.0, 0.12, 0.78, ROOF_DARK),
        ],
    ),
    (
        "prop:callbox",
        &[
            slab!(0.3, 0.55, 0.55, 0.77, 0.0, 0.85, HANGAR_OLIVE),
            slab!(0.08, 0.2, 0.92, 0.55, 0.4, 0.58, WALL_TAN),
            slab!(0.1, 0.55, 0.9, 0.6, 0.82, 1.0, NAVY),
        ],
    ),
    (
        "prop:bin:lid",
        &[
            slab!(0.0, 0.0, 1.0, 1.0, 0.0, 0.8, BIN_GREEN),
            slab!(0.0, 0.0, 1.0, 1.0, 0.8, 0.84, ROOF_DARK),
            slab!(0.0, 0.0, 1.0, 0.34, 0.84, 1.0, BIN_GREEN),
            slab!(0.0, 0.34, 1.0, 0.67, 0.84, 0.94, BIN_GREEN),
            slab!(0.0, 0.67, 1.0, 1.0, 0.84, 0.88, BIN_GREEN),
        ],
    ),
    (
        "prop:bench:plank",
        &[
            slab!(0.0, 0.0, 1.0, 1.0, 0.0, 0.04, LAWN),
            slab!(0.38, 0.12, 0.62, 0.2, 0.04, 0.85, ROCK),
            slab!(0.38, 0.8, 0.62, 0.88, 0.04, 0.85, ROCK),
            slab!(0.38, 0.0, 0.62, 1.0, 0.85, 0.95, WALL_TAN),
        ],
    ),
    (
        "prop:bench:slats",
        &[
            slab!(0.0, 0.0, 0.03, 0.1, 0.0, 0.45, LAWN),
            slab!(0.97, 0.0, 1.0, 0.1, 0.0, 0.45, LAWN),
            slab!(0.0, 0.9, 0.03, 1.0, 0.0, 0.45, LAWN),
            slab!(0.97, 0.9, 1.0, 1.0, 0.0, 0.45, LAWN),
            slab!(0.0, 0.0, 1.0, 0.1, 0.45, 0.5, LAWN),
            slab!(0.0, 0.18, 1.0, 0.28, 0.45, 0.5, LAWN),
            slab!(0.0, 0.36, 1.0, 0.46, 0.45, 0.5, LAWN),
            slab!(0.0, 0.54, 1.0, 0.64, 0.45, 0.5, LAWN),
            slab!(0.0, 0.72, 1.0, 0.82, 0.45, 0.5, LAWN),
            slab!(0.0, 0.96, 1.0, 1.0, 0.55, 0.64, LAWN),
            slab!(0.0, 0.96, 1.0, 1.0, 0.7, 0.79, LAWN),
            slab!(0.0, 0.96, 1.0, 1.0, 0.85, 1.0, LAWN),
        ],
    ),
    (
        "prop:booth",
        &[
            slab!(0.0, 0.0, 1.0, 1.0, 0.0, 0.08, ROOF_DARK),
            slab!(0.1, 0.02, 0.9, 0.06, 0.1, 0.82, GLASS),
            slab!(0.1, 0.94, 0.9, 0.98, 0.1, 0.82, GLASS),
            slab!(0.02, 0.1, 0.06, 0.9, 0.1, 0.82, GLASS),
            slab!(0.94, 0.1, 0.98, 0.9, 0.1, 0.82, GLASS),
            slab!(0.0, 0.0, 0.1, 0.1, 0.0, 0.9, ROOF_DARK),
            slab!(0.9, 0.0, 1.0, 0.1, 0.0, 0.9, ROOF_DARK),
            slab!(0.0, 0.9, 0.1, 1.0, 0.0, 0.9, ROOF_DARK),
            slab!(0.9, 0.9, 1.0, 1.0, 0.0, 0.9, ROOF_DARK),
            slab!(0.0, 0.0, 1.0, 1.0, 0.9, 0.96, NAVY),
            slab!(0.0, 0.0, 1.0, 1.0, 0.96, 1.0, ROOF_DARK),
        ],
    ),
    (
        "prop:toilet",
        &[
            Part(
                &[[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]],
                0.0,
                0.95,
                0.8,
                TOILET_BLUE,
            ),
            slab!(0.25, 0.0, 0.75, 0.1, 0.05, 0.75, GLASS),
            slab!(0.25, 0.15, 0.75, 0.5, 0.95, 1.0, GLASS),
        ],
    ),
    (
        "prop:post:basin",
        &[
            slab!(0.0, 0.0, 1.0, 0.55, 0.0, 0.04, LAWN),
            slab!(0.0, 0.55, 1.0, 1.0, 0.0, 0.04, WALL_GREY),
            Part(
                &[
                    [0.42, 0.07],
                    [0.58, 0.07],
                    [0.69, 0.18],
                    [0.69, 0.34],
                    [0.58, 0.45],
                    [0.42, 0.45],
                    [0.31, 0.34],
                    [0.31, 0.18],
                ],
                0.04,
                0.3,
                1.3,
                WALL_GREY,
            ),
            slab!(0.44, 0.62, 0.56, 0.74, 0.04, 0.9, WALL_TAN),
            slab!(0.47, 0.65, 0.53, 1.0, 0.88, 0.94, ROOF_DARK),
        ],
    ),
    (
        "prop:bar:bull",
        &[
            slab!(0.0, 0.2, 1.0, 0.8, 0.0, 0.6, WALL_TAN),
            slab!(0.0, 0.2, 1.0, 0.8, 0.6, 0.7, ROOF_DARK),
            slab!(0.25, 0.78, 0.75, 0.8, 0.36, 0.5, STEEL_RED),
            slab!(0.22, 0.34, 0.7, 0.66, 0.7, 0.74, WALL_GREY),
            slab!(0.3, 0.42, 0.34, 0.46, 0.74, 0.815, ROOF_DARK),
            slab!(0.3, 0.54, 0.34, 0.58, 0.74, 0.815, ROOF_DARK),
            slab!(0.6, 0.42, 0.64, 0.46, 0.74, 0.815, ROOF_DARK),
            slab!(0.6, 0.54, 0.64, 0.58, 0.74, 0.815, ROOF_DARK),
            slab!(0.28, 0.4, 0.66, 0.6, 0.805, 0.88, ROOF_DARK),
            slab!(0.5, 0.38, 0.66, 0.62, 0.88, 0.925, ROOF_DARK),
            slab!(0.66, 0.42, 0.8, 0.58, 0.85, 0.94, ROOF_DARK),
            slab!(0.72, 0.44, 0.76, 0.48, 0.92, 1.0, ROOF_DARK),
            slab!(0.72, 0.52, 0.76, 0.56, 0.92, 1.0, ROOF_DARK),
        ],
    ),
    (
        "prop:gate",
        &[
            slab!(0.6, 0.02, 1.0, 1.0, 0.0, 0.9, BIN_GREEN),
            slab!(0.6, 0.02, 1.0, 1.0, 0.9, 0.95, ROOF_DARK),
            slab!(0.7, 0.0, 0.9, 0.02, 0.5, 0.75, GLASS),
            slab!(0.3, 0.4, 0.4, 0.6, 0.0, 0.7, WALL_GREY),
            slab!(0.0, 0.47, 0.6, 0.53, 0.6, 0.66, WALL_WHITE),
            slab!(0.3, 0.47, 0.5, 0.53, 0.6, 0.66, STEEL_RED),
            slab!(0.05, 0.47, 0.15, 0.53, 0.6, 0.66, STEEL_RED),
        ],
    ),
    (
        "prop:coffin",
        &[
            Part(
                &[
                    [0.25, 0.0],
                    [0.75, 0.0],
                    [1.0, 0.12],
                    [0.8, 1.0],
                    [0.2, 1.0],
                    [0.0, 0.12],
                ],
                0.0,
                0.92,
                1.0,
                HANGAR_OLIVE,
            ),
            Part(
                &[
                    [0.3, 0.1],
                    [0.7, 0.1],
                    [0.85, 0.3],
                    [0.67, 0.9],
                    [0.33, 0.9],
                    [0.15, 0.3],
                ],
                0.92,
                1.0,
                0.9,
                COFFIN_LID,
            ),
        ],
    ),
    (
        "prop:grave",
        &[
            slab!(0.0, 0.0, 1.0, 1.0, 0.0, 0.05, GRASS_DARK),
            slab!(0.3, 0.16, 0.7, 0.96, 0.05, 0.14, ROOF_DARK),
            slab!(0.3, 0.04, 0.7, 0.1, 0.05, 1.0, ROOF_DARK),
        ],
    ),
    (
        "prop:haystack",
        &[
            Part(
                &[[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]],
                0.0,
                0.22,
                0.99,
                HANGAR_OLIVE,
            ),
            Part(
                &[
                    [0.005, 0.005],
                    [0.995, 0.005],
                    [0.995, 0.995],
                    [0.005, 0.995],
                ],
                0.22,
                0.5,
                0.96,
                HAY_MID,
            ),
            Part(
                &[[0.03, 0.03], [0.97, 0.03], [0.97, 0.97], [0.03, 0.97]],
                0.5,
                0.82,
                0.8,
                HAY_MID,
            ),
            Part(
                &[[0.2, 0.2], [0.8, 0.2], [0.8, 0.8], [0.2, 0.8]],
                0.82,
                1.0,
                0.6,
                WALL_TAN,
            ),
        ],
    ),
    (
        "prop:beams:1",
        &[
            slab!(0.0, 0.0, 0.43, 1.0, 0.8, 1.0, WALL_GREY),
            slab!(0.14, 0.0, 0.29, 1.0, 0.2, 0.8, WALL_GREY),
            slab!(0.0, 0.0, 0.43, 1.0, 0.0, 0.2, WALL_GREY),
            slab!(0.57, 0.0, 1.0, 1.0, 0.8, 1.0, WALL_GREY),
            slab!(0.71, 0.0, 0.86, 1.0, 0.2, 0.8, WALL_GREY),
            slab!(0.57, 0.0, 1.0, 1.0, 0.0, 0.2, WALL_GREY),
        ],
    ),
    (
        "prop:beams:2",
        &[
            slab!(0.0, 0.0, 0.43, 1.0, 0.88, 1.0, WALL_GREY),
            slab!(0.14, 0.0, 0.29, 1.0, 0.58, 0.88, WALL_GREY),
            slab!(0.0, 0.0, 0.43, 1.0, 0.45, 0.58, WALL_GREY),
            slab!(0.14, 0.0, 0.29, 1.0, 0.12, 0.45, WALL_GREY),
            slab!(0.0, 0.0, 0.43, 1.0, 0.0, 0.12, WALL_GREY),
            slab!(0.57, 0.0, 1.0, 1.0, 0.88, 1.0, WALL_GREY),
            slab!(0.71, 0.0, 0.86, 1.0, 0.58, 0.88, WALL_GREY),
            slab!(0.57, 0.0, 1.0, 1.0, 0.45, 0.58, WALL_GREY),
            slab!(0.71, 0.0, 0.86, 1.0, 0.12, 0.45, WALL_GREY),
            slab!(0.57, 0.0, 1.0, 1.0, 0.0, 0.12, WALL_GREY),
        ],
    ),
    (
        "prop:gun:bipod",
        &[
            slab!(0.0, 0.0, 0.3, 0.07, 0.0, 1.0, HANGAR_OLIVE),
            slab!(0.7, 0.0, 1.0, 0.07, 0.0, 1.0, HANGAR_OLIVE),
            slab!(0.1, 0.07, 0.9, 0.3, 0.8, 0.9, HANGAR_OLIVE),
            slab!(0.1, 0.3, 0.9, 0.55, 0.72, 0.82, HANGAR_OLIVE),
            slab!(0.1, 0.55, 0.9, 0.8, 0.62, 0.72, HANGAR_OLIVE),
            slab!(0.1, 0.8, 0.9, 0.9, 0.52, 0.62, HANGAR_OLIVE),
            slab!(0.3, 0.9, 0.7, 1.0, 0.0, 0.5, HANGAR_OLIVE),
        ],
    ),
    (
        "prop:pool",
        &[
            slab!(0.0, 0.0, 1.0, 1.0, 0.0, 0.1, WALL_GREY),
            slab!(0.22, 0.0, 0.24, 0.35, 0.1, 0.11, WALL_WHITE),
            slab!(0.37, 0.0, 0.39, 0.35, 0.1, 0.11, WALL_WHITE),
            slab!(0.61, 0.0, 0.63, 0.35, 0.1, 0.11, WALL_WHITE),
            slab!(0.2, 0.0, 0.3, 0.04, 0.1, 0.6, BLUE),
            slab!(0.7, 0.0, 0.8, 0.04, 0.1, 0.6, BLUE),
        ],
    ),
    (
        "prop:lean-to",
        &[
            slab!(0.0, 0.0, 1.0, 1.0, 0.0, 0.03, WALL_TAN),
            slab!(0.0, 0.0, 0.06, 0.06, 0.03, 1.0, LEAN_POST),
            slab!(0.94, 0.0, 1.0, 0.06, 0.03, 1.0, LEAN_POST),
            slab!(0.0, 0.0, 1.0, 0.2, 0.97, 1.0, WALL_TAN),
            slab!(0.0, 0.2, 1.0, 0.4, 0.79, 0.82, WALL_TAN),
            slab!(0.0, 0.4, 1.0, 0.6, 0.61, 0.64, WALL_TAN),
            slab!(0.0, 0.6, 1.0, 0.8, 0.43, 0.46, WALL_TAN),
            slab!(0.0, 0.8, 1.0, 1.0, 0.25, 0.28, WALL_TAN),
            slab!(0.1, 0.4, 0.4, 0.55, 0.03, 0.3, WALL_BRICK),
            slab!(0.55, 0.15, 0.9, 0.3, 0.03, 0.45, WALL_TAN),
        ],
    ),
];

/// The mesh for the prop `name`, or `None` for another name.
///
/// The tables are written as the prop sheet's top view shows the original, which draws a
/// generator half-turned, so the mesh is half-turned back; `:z` quarter-turns a plan long in `z`.
pub(super) fn mesh(name: &str) -> Option<OpenModelMesh> {
    let mut mesh = table_mesh(TABLE, name)?;
    orient(&mut mesh, false, true);
    Some(mesh)
}

#[cfg(test)]
mod tests {
    use super::mesh;

    #[test]
    fn every_prop_fills_its_plan_and_keeps_its_heights() {
        for (name, parts) in super::TABLE {
            let mesh = mesh(name).expect("a table name has a mesh");
            let (mut lo, mut hi) = ([f32::MAX; 3], [f32::MIN; 3]);
            for c in mesh.triangles.iter().flat_map(|(t, _)| t.iter()) {
                for a in 0..3 {
                    lo[a] = lo[a].min(c[a]);
                    hi[a] = hi[a].max(c[a]);
                }
            }
            for a in [0, 2] {
                assert!(
                    lo[a].abs() < 1e-5 && (hi[a] - 1.0).abs() < 1e-5,
                    "{name} axis {a}"
                );
            }
            let top = parts.iter().map(|p| p.2).fold(0.0f32, f32::max);
            assert!((hi[1] - top).abs() < 1e-5, "{name} keeps its height");
        }
    }

    #[test]
    fn every_prop_is_a_listed_generator() {
        for (name, _) in super::TABLE {
            let prefix = format!("{name}:");
            assert!(
                super::super::GENERATORS
                    .iter()
                    .any(|g| g == name || g.starts_with(&prefix)),
                "{name}"
            );
        }
    }
}
