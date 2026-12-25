//! Generators for the flagged building masses of issue #2162, each drawn from the prop sheet's top view (`u` across, `v` down) rather
//! than copied from the original's vertices.
//!
//! The `:z` and `:t` suffixes of [`super::scenery_ship`] quarter- and half-turn a mesh to its box.

use super::scenery_misc::fill_plan;
use super::scenery_ship::{orient, suffixes};
use super::{OpenModelMesh, Paint, ROOF_DARK, WALL_GREY, cuboid};

/// The mauve grey of a flat-roofed block seen from above.
const MAUVE: Paint = Paint {
    base: 0,
    dim: 12,
    bright: 16,
};
/// Every generator name this module draws, with its `:z` form where a box is long in `z`.
#[cfg(test)]
pub(super) const NAMES: &[&str] = &["building:compound:three"];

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

/// The mesh for the generator `name`, or `None` for another name.
pub(super) fn mesh(name: &str) -> Option<OpenModelMesh> {
    let (base, long_z, half) = suffixes(name);
    let mut mesh = mass(base)?;
    fill_plan(&mut mesh);
    orient(&mut mesh, long_z, half);
    Some(mesh)
}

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
    fn every_name_is_a_listed_generator() {
        for name in NAMES {
            assert!(super::super::GENERATORS.contains(name), "{name}");
        }
    }
}
