//! The drive-in cinema's generator: colours and layout are read by eye from pictures of the game
//! shape; no geometry is taken from it.

use super::marker::NAVY;
use super::scenery_misc::{Part, table_mesh};
use super::scenery_ship::orient;
use super::{
    OpenModelMesh, Paint, ROOF_RED, STEEL_RED, WALL_BRICK, WALL_GREY, WALL_TAN, WALL_WHITE,
};

/// The drive-in's dark brown lot: the brick ramp's darkest levels.
const LOT: Paint = Paint {
    base: 144,
    dim: 0,
    bright: 1,
};

/// The drive-in's pale blue screen: the sky ramp's lighter levels.
const SCREEN: Paint = Paint {
    base: 224,
    dim: 5,
    bright: 9,
};

/// The drive-in's mesh, or `None` for another name.
pub(super) fn mesh(name: &str) -> Option<OpenModelMesh> {
    let mut mesh = table_mesh(TABLE, name)?;
    orient(&mut mesh, false, true);
    Some(mesh)
}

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

/// The roadside objects, laid out as the prop sheet's top view shows the
/// original (`u` across, `v` down), with heights as its side and front views show them.
const TABLE: &[(&str, &[Part])] = &[(
    // 0x402A: a drive-in cinema: a dark lot with rows of speaker posts, a projection booth,
    // a sand entry strip, and a tall blue screen with two dark heads on a dark base.
    "prop:drive-in",
    &[
        slab!(0.0, 0.0, 1.0, 1.0, 0.0, 0.02, LOT),
        slab!(0.0, 0.0, 1.0, 0.08, 0.0, 0.03, WALL_TAN),
        slab!(0.3, 0.8, 0.98, 0.98, 0.02, 0.3, NAVY),
        slab!(0.3, 0.82, 0.98, 0.86, 0.3, 1.0, SCREEN),
        slab!(0.3, 0.86, 0.98, 0.9, 0.3, 0.75, NAVY),
        slab!(0.7, 0.81, 0.88, 0.91, 0.3, 0.6, ROOF_RED),
        slab!(0.73, 0.81, 0.85, 0.91, 0.6, 0.72, ROOF_RED),
        slab!(0.44, 0.81, 0.62, 0.91, 0.3, 0.56, ROOF_RED),
        slab!(0.47, 0.81, 0.59, 0.91, 0.56, 0.68, ROOF_RED),
        slab!(0.42, 0.42, 0.55, 0.5, 0.02, 0.12, WALL_WHITE),
        slab!(0.87, 0.63, 0.9, 0.65, 0.02, 0.06, WALL_GREY),
        slab!(0.67, 0.63, 0.7, 0.65, 0.02, 0.06, WALL_GREY),
        slab!(0.27, 0.63, 0.3, 0.65, 0.02, 0.06, WALL_GREY),
        slab!(0.07, 0.63, 0.1, 0.65, 0.02, 0.06, WALL_GREY),
        slab!(0.87, 0.33, 0.9, 0.35, 0.02, 0.06, WALL_GREY),
        slab!(0.67, 0.33, 0.7, 0.35, 0.02, 0.06, WALL_GREY),
        slab!(0.27, 0.33, 0.3, 0.35, 0.02, 0.06, WALL_GREY),
        slab!(0.07, 0.33, 0.1, 0.35, 0.02, 0.06, WALL_GREY),
        slab!(0.87, 0.18, 0.9, 0.2, 0.02, 0.06, WALL_GREY),
        slab!(0.47, 0.18, 0.5, 0.2, 0.02, 0.06, WALL_GREY),
        slab!(0.07, 0.18, 0.1, 0.2, 0.02, 0.06, WALL_GREY),
        slab!(0.1, 0.94, 0.15, 0.98, 0.02, 0.08, STEEL_RED),
        slab!(0.45, 0.0, 0.6, 0.08, 0.03, 0.12, WALL_BRICK),
    ],
)];

#[cfg(test)]
mod tests {
    use super::mesh;
    use crate::world::open_model_gen::GENERATORS;

    #[test]
    fn every_one_off_fills_its_plan_and_keeps_its_heights() {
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
    fn every_one_off_is_a_listed_generator() {
        for name in super::TABLE.iter().map(|(name, _)| *name) {
            assert!(GENERATORS.contains(&name), "{name}");
        }
    }
}
