//! Generators for street furniture of issue #2290: the phone booth, the portable toilet, the bar
//! bull and the gate. Each is a table of slabs laid out as the prop sheet's top view shows the
//! original (`u` across, `v` down), with heights as its side view shows them;
//! [`super::scenery_misc::table_mesh`] builds it.

use super::marker::NAVY;
use super::scenery::PERIWINKLE;
use super::scenery_misc::{Part, table_mesh};
use super::scenery_ship::orient;
use super::{OpenModelMesh, Paint, ROOF_DARK, STEEL_RED, WALL_GREY, WALL_TAN, WALL_WHITE};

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
