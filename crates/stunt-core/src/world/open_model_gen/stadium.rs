//! Generators for the stadium family of issue #2116: a seating slab
//! and a marked field, each a clean-room mesh authored in a unit box standing on `y = 0`.

use super::geometry::hexahedron;
use super::{GRASS, OpenModelMesh, Paint, WALL_WHITE, cuboid};

/// Seating: the grey ramp's middle levels, a blue-grey on the island palette.
const SEATS_BLUE: Paint = Paint {
    base: 32,
    dim: 6,
    bright: 14,
};
/// Brown rims and floors: the brick ramp.
const BROWN: Paint = Paint {
    base: 144,
    dim: 1,
    bright: 6,
};
/// A pitch or field surround: the grey-green ramp.
const GREY_GREEN: Paint = Paint {
    base: 160,
    dim: 1,
    bright: 5,
};

/// The mesh for the stadium generator `name`, or `None` for another name.
pub(super) fn mesh(name: &str) -> Option<OpenModelMesh> {
    let mut mesh = OpenModelMesh::default();
    let m = &mut mesh;
    match name {
        "stadium:seats" => seats(m),
        "stadium:field" => field(m),
        _ => return None,
    }
    Some(mesh)
}

/// The seating slab: a blue wedge high at `z = 0` sloping down to `z = 1`, a brown back wall.
fn seats(mesh: &mut OpenModelMesh) {
    hexahedron(
        mesh,
        |i, j, k| {
            let top = if k { 0.15 } else { 1.0 };
            [
                if i { 1.0 } else { 0.0 },
                if j { top } else { 0.0 },
                if k { 1.0 } else { 0.0 },
            ]
        },
        SEATS_BLUE,
    );
    cuboid(mesh, [0.0, 0.0, 0.0], [1.0, 1.0, 0.04], BROWN);
}

/// The marked field: a grey-green surround, a green pitch long in `x` and white lines across.
fn field(mesh: &mut OpenModelMesh) {
    cuboid(mesh, [0.0, 0.0, 0.0], [1.0, 0.4, 1.0], GREY_GREEN);
    cuboid(mesh, [0.12, 0.4, 0.2], [0.88, 0.7, 0.8], GRASS);
    for step in 0..6 {
        #[expect(clippy::cast_precision_loss, reason = "step is below 6")]
        let x = 0.12 + 0.76 * (step as f32 + 0.5) / 6.0;
        cuboid(
            mesh,
            [x - 0.005, 0.7, 0.2],
            [x + 0.005, 1.0, 0.8],
            WALL_WHITE,
        );
    }
}
