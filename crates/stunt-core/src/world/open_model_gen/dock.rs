//! Generators for the docks and piers of issue #2118, each in a unit box: quays and piers
//! round blue water, drawn from the game shapes' top views.

use super::{HANGAR_OLIVE, OpenModelMesh, Paint, WALL_GREY, cuboid, quad};

/// Pier planks: the tan ramp.
const PLANK: Paint = Paint {
    base: 64,
    dim: 4,
    bright: 14,
};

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

/// A grey-green pier on the ground, for the ground-only docks.
const PIER_FLAT: Paint = Paint {
    base: 178,
    dim: 0,
    bright: 0,
};

/// The flat dock generators: one-sided quads on `y = 0`, tiled without overlap.
#[cfg(test)]
pub(super) const FLAT: &[&str] = &["dock:basin:flat", "dock:pier:flat"];

/// The mesh for the dock generator `name`, or `None` for another name.
pub(super) fn mesh(name: &str) -> Option<OpenModelMesh> {
    Some(match name {
        "dock:basin" => basin(),
        "dock:pier" => pier(),
        "dock:harbour" => mirror_x(harbour()),
        "dock:harbour:blocks" => mirror_x(harbour_blocks()),
        "dock:basin:flat" => mirror_x(basin_flat()),
        "dock:pier:flat" => pier_flat(),
        _ => return None,
    })
}

/// A square grey quay frame round an open middle, a strip of water outside it.
fn basin() -> OpenModelMesh {
    const WATER_EDGE: f32 = 0.08;
    const QUAY: f32 = 0.18;
    let mut mesh = OpenModelMesh::default();
    let (o, i) = (WATER_EDGE, WATER_EDGE + QUAY);
    let (fo, fi) = (1.0 - o, 1.0 - i);
    // The water ring: two long strips along x, two short ones between them.
    cuboid(&mut mesh, [0.0, 0.0, 0.0], [1.0, 0.03, o], WATER);
    cuboid(&mut mesh, [0.0, 0.0, fo], [1.0, 0.03, 1.0], WATER);
    cuboid(&mut mesh, [0.0, 0.0, o], [o, 0.03, fo], WATER);
    cuboid(&mut mesh, [fo, 0.0, o], [1.0, 0.03, fo], WATER);
    // The quay frame, the same split.
    cuboid(&mut mesh, [o, 0.0, o], [fo, 0.8, i], WALL_GREY);
    cuboid(&mut mesh, [o, 0.0, fi], [fo, 0.8, fo], WALL_GREY);
    cuboid(&mut mesh, [o, 0.0, i], [i, 0.8, fi], WALL_GREY);
    cuboid(&mut mesh, [fi, 0.0, i], [fo, 0.8, fi], WALL_GREY);
    // A bollard on one corner, as the game's side view shows.
    cuboid(&mut mesh, [o, 0.8, o], [o + 0.02, 1.0, o + 0.02], WALL_GREY);
    mesh
}

/// A plank pier along `x`: a timber deck with olive edges either side.
fn pier() -> OpenModelMesh {
    let mut mesh = OpenModelMesh::default();
    cuboid(&mut mesh, [0.0, 0.0, 0.0], [1.0, 1.0, 0.25], HANGAR_OLIVE);
    cuboid(&mut mesh, [0.0, 0.0, 0.25], [1.0, 1.0, 0.75], PLANK);
    cuboid(&mut mesh, [0.0, 0.0, 0.75], [1.0, 1.0, 1.0], HANGAR_OLIVE);
    mesh
}

/// A harbour, long in `z`: a grey quay at `-x` with two jetties into a basin, and grey-green
/// breakwaters at `+z` and `+x`.
fn harbour() -> OpenModelMesh {
    let mut mesh = OpenModelMesh::default();
    cuboid(&mut mesh, [0.0, 0.0, 0.0], [0.3, 0.6, 0.55], WALL_GREY);
    cuboid(&mut mesh, [0.3, 0.0, 0.0], [0.75, 0.05, 0.55], WATER);
    for z in [0.15, 0.38] {
        cuboid(&mut mesh, [0.3, 0.45, z], [0.42, 0.55, z + 0.03], WALL_GREY);
    }
    cuboid(&mut mesh, [0.3, 0.0, 0.55], [0.45, 1.0, 1.0], HANGAR_OLIVE);
    cuboid(&mut mesh, [0.75, 0.0, 0.05], [0.95, 0.6, 0.3], HANGAR_OLIVE);
    mesh
}

/// Harbour blocks, long in `x`: a grey quay and a basin between two tall grey-green blocks.
fn harbour_blocks() -> OpenModelMesh {
    let mut mesh = OpenModelMesh::default();
    cuboid(&mut mesh, [0.0, 0.3, 0.0], [0.27, 0.5, 0.5], WALL_GREY);
    cuboid(&mut mesh, [0.27, 0.3, 0.0], [0.7, 0.35, 0.5], WATER);
    cuboid(&mut mesh, [0.12, 0.0, 0.5], [0.43, 0.9, 1.0], HANGAR_OLIVE);
    cuboid(&mut mesh, [0.7, 0.1, 0.0], [1.0, 1.0, 0.55], HANGAR_OLIVE);
    mesh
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

/// Open water with one grey-green pier out from the `-z` edge.
fn pier_flat() -> OpenModelMesh {
    let mut mesh = OpenModelMesh::default();
    ground(&mut mesh, [0.0, 0.0], [0.48, 1.0], WATER);
    ground(&mut mesh, [0.54, 0.0], [1.0, 1.0], WATER);
    ground(&mut mesh, [0.48, 0.0], [0.54, 0.5], PIER_FLAT);
    ground(&mut mesh, [0.48, 0.5], [0.54, 1.0], WATER);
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
