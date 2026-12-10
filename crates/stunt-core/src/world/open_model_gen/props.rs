//! Generators for the street furniture of issue #2290: boombox, call box, lidded bin, benches,
//! phone booth, portable toilet and the lamp post with its basin. Each is a table of slabs laid
//! out as the prop sheet's top view shows the original (`u` across, `v` down), with heights as
//! its side view shows them; [`super::scenery_misc::table_mesh`] builds it.

use super::marker::NAVY;
use super::scenery::{LAWN, PERIWINKLE};
use super::scenery_misc::{Part, table_mesh};
use super::scenery_ship::orient;
use super::{
    HANGAR_OLIVE, ISLAND_ROCK as ROCK, OpenModelMesh, Paint, ROOF_DARK, WALL_GREY, WALL_TAN,
    WALL_WHITE,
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
            assert!(super::super::GENERATORS.contains(name), "{name}");
        }
    }
}
