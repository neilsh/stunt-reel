//! Generators for the checkered air-race flags of issue #2091's follow-up, each a clean-room mesh
//! in a unit box on `y = 0`.

#![expect(
    clippy::arithmetic_side_effects,
    reason = "segment and cell counters stay below 32, far from usize overflow"
)]

use super::geometry::hexahedron;
use super::{OpenModelMesh, Paint, ROOF_DARK, STEEL_RED, WALL_WHITE, area_squared, tri};

/// The navy at index 208, unshaded: its ramp's brighter steps leave the island palette.
pub(super) const NAVY: Paint = Paint {
    base: 208,
    dim: 0,
    bright: 0,
};
/// The generator names this module knows.
#[cfg(test)]
const NAMES: &[&str] = &["marker:race-flag:white-black", "marker:race-flag:red-black"];

/// The mesh for the marker generator `name`, or `None` for another name.
pub(super) fn mesh(name: &str) -> Option<OpenModelMesh> {
    let mut mesh = OpenModelMesh::default();
    let m = &mut mesh;
    match name {
        "marker:race-flag:white-black" => checker_pylon(m, WALL_WHITE),
        "marker:race-flag:red-black" => checker_pylon(m, STEEL_RED),
        _ => return None,
    }
    Some(mesh)
}

/// Appends `a`-`b`-`c` on `paint` when it has area.
fn face(mesh: &mut OpenModelMesh, a: [f32; 3], b: [f32; 3], c: [f32; 3], paint: Paint) {
    if area_squared([a, b, c]) > 0.0 {
        tri(mesh, a, b, c, paint);
    }
}

/// Appends the closed slab of the convex polygon `points` (counter-clockwise seen from `+z`)
/// extruded over `z0..z1`.
fn slab(mesh: &mut OpenModelMesh, points: &[[f32; 2]], (z0, z1): (f32, f32), paint: Paint) {
    #[expect(clippy::cast_precision_loss, reason = "a polygon has a few corners")]
    let count = points.len() as f32;
    let cx = points.iter().map(|p| p[0]).sum::<f32>() / count;
    let cy = points.iter().map(|p| p[1]).sum::<f32>() / count;
    for (&[x0, y0], &[x1, y1]) in points.iter().zip(points.iter().cycle().skip(1)) {
        face(mesh, [cx, cy, z1], [x0, y0, z1], [x1, y1, z1], paint);
        face(mesh, [cx, cy, z0], [x1, y1, z0], [x0, y0, z0], paint);
        face(mesh, [x0, y0, z0], [x1, y1, z0], [x1, y1, z1], paint);
        face(mesh, [x0, y0, z0], [x1, y1, z1], [x0, y0, z1], paint);
    }
}

/// The air-race turn flag planes fly by: a checkered square cone on `light` and dark cells, a pennant over it.
fn checker_pylon(mesh: &mut OpenModelMesh, light: Paint) {
    let (base, top, height) = (0.48, 0.22, 0.72);
    let half = |y: f32| base + (top - base) * y / height;
    let rows = 4;
    for row in 0..rows {
        #[expect(clippy::cast_precision_loss, reason = "four rows")]
        let (y0, y1) = (
            height * row as f32 / rows as f32,
            height * (row + 1) as f32 / rows as f32,
        );
        for col in 0..2 {
            for side in 0..4 {
                let paint = if (row + col + side) % 2 == 0 {
                    light
                } else {
                    ROOF_DARK
                };
                // A cell of one face of the frustum, `t` along the face, `u` outward.
                let at = |t: f32, y: f32, out: bool| -> [f32; 3] {
                    let h = half(y) + if out { 0.015 } else { 0.0 };
                    let s = -h + 2.0 * h * t;
                    let [x, z] = match side {
                        0 => [s, h],
                        1 => [h, -s],
                        2 => [-s, -h],
                        _ => [-h, s],
                    };
                    [0.5 + x, y, 0.5 + z]
                };
                #[expect(clippy::cast_precision_loss, reason = "two columns")]
                let (t0, t1) = (col as f32 / 2.0, (col + 1) as f32 / 2.0);
                hexahedron(
                    mesh,
                    |i, j, k| at(if i { t1 } else { t0 }, if j { y1 } else { y0 }, k),
                    paint,
                );
            }
        }
    }
    pennant(mesh, 0.5, STEEL_RED);
}

/// A pennant over the box centre at `x`, pointing toward `-x`.
fn pennant(mesh: &mut OpenModelMesh, x: f32, paint: Paint) {
    slab(
        mesh,
        &[[x, 0.82], [x, 0.98], [x - 0.22, 0.9]],
        (0.49, 0.51),
        paint,
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_marker_name_is_a_listed_generator_with_a_mesh() {
        for &name in NAMES {
            assert!(super::super::GENERATORS.contains(&name), "{name} is listed");
            assert!(mesh(name).is_some(), "{name} has a mesh");
        }
    }
}
