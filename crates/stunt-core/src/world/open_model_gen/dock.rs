//! Generator for the ground dock of issue #2118, in a unit box: a quay plan round blue water,
//! drawn from the game shape's top view.

use super::{OpenModelMesh, Paint, quad};

/// Open water: the blue ramp, unshaded like the ground's water.
const WATER: Paint = Paint {
    base: 208,
    dim: 0,
    bright: 0,
};

/// A quay's flat grey top, for the ground-only docks.
const QUAY_FLAT: Paint = Paint {
    base: 38,
    dim: 0,
    bright: 0,
};

/// The flat dock generators: one-sided quads on `y = 0`, tiled without overlap.
#[cfg(test)]
pub(super) const FLAT: &[&str] = &["dock:basin:flat"];

/// The mesh for the dock generator `name`, or `None` for another name.
pub(super) fn mesh(name: &str) -> Option<OpenModelMesh> {
    Some(match name {
        "dock:basin:flat" => mirror_x(basin_flat()),
        _ => return None,
    })
}

/// Appends the upward rectangle from `(x0, z0)` to `(x1, z1)` on `y = 0`.
fn ground(mesh: &mut OpenModelMesh, [x0, z0]: [f32; 2], [x1, z1]: [f32; 2], paint: Paint) {
    quad(
        mesh,
        [[x0, 0.0, z0], [x0, 0.0, z1], [x1, 0.0, z1], [x1, 0.0, z0]],
        paint,
    );
}

/// A basin on the ground, long in `x`: an L of grey quay at `+x` and `+z`, a stub at `-x -z`.
fn basin_flat() -> OpenModelMesh {
    let mut mesh = OpenModelMesh::default();
    ground(&mut mesh, [0.88, 0.0], [1.0, 1.0], QUAY_FLAT);
    ground(&mut mesh, [0.5, 0.72], [0.88, 1.0], QUAY_FLAT);
    ground(&mut mesh, [0.0, 0.0], [0.25, 0.25], QUAY_FLAT);
    ground(&mut mesh, [0.0, 0.72], [0.5, 1.0], WATER);
    ground(&mut mesh, [0.25, 0.0], [0.88, 0.72], WATER);
    ground(&mut mesh, [0.0, 0.25], [0.25, 0.72], WATER);
    mesh
}

/// `mesh` mirrored across `x = 0.5`, its triangles rewound to keep facing out: the layouts
/// above are authored with the game's top view mirrored.
fn mirror_x(mut mesh: OpenModelMesh) -> OpenModelMesh {
    for (corners, _) in &mut mesh.triangles {
        let [a, b, c] = corners.map(|[x, y, z]| [1.0 - x, y, z]);
        *corners = [a, c, b];
    }
    mesh
}
