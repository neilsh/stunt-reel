//! Generators for the standing stones of issue #2119: straight tapered uprights under a lintel
//! spanning `x`, each a clean-room mesh in a square unit footprint (a tie counts as long in `x`)
//! standing on `y = 0`.

use super::nature::hexahedron;
use super::{OpenModelMesh, Paint, cuboid};

/// Weathered stone: the grey ramp's darker levels.
const STONE: Paint = Paint {
    base: 32,
    dim: 2,
    bright: 10,
};

/// Height of the uprights' tops, where the lintel sits.
const LINTEL_LOW: f32 = 0.82;

/// The mesh for the standing-stone generator `name`, or `None` for another name.
pub(super) fn mesh(name: &str) -> Option<OpenModelMesh> {
    let mut mesh = OpenModelMesh::default();
    match name {
        "stonehenge:trilithon" => {
            upright(&mut mesh, 0.0, 0.36);
            upright(&mut mesh, 0.64, 1.0);
            cuboid(&mut mesh, [0.0, LINTEL_LOW, 0.15], [1.0, 1.0, 0.85], STONE);
        }
        "stonehenge:row" => {
            for (x0, x1) in [(0.0, 0.16), (0.3, 0.46), (0.6, 0.76)] {
                upright(&mut mesh, x0, x1);
            }
            cuboid(&mut mesh, [0.0, LINTEL_LOW, 0.15], [0.76, 1.0, 0.85], STONE);
            cuboid(&mut mesh, [0.88, 0.0, 0.25], [1.0, 0.45, 0.75], STONE);
        }
        _ => return None,
    }
    Some(mesh)
}

/// Appends an upright on `x0..x1` up to the lintel, a little narrower at the top.
fn upright(mesh: &mut OpenModelMesh, x0: f32, x1: f32) {
    let taper = (x1 - x0) * 0.08;
    hexahedron(
        mesh,
        |i, j, k| {
            let inset = if j { taper } else { 0.0 };
            [
                if i { x1 - inset } else { x0 + inset },
                if j { LINTEL_LOW } else { 0.0 },
                if k { 1.0 - inset } else { inset },
            ]
        },
        STONE,
    );
}
