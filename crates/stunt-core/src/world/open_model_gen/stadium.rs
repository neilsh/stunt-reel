//! Generator for the marked field of issue #2116, a clean-room mesh authored in a unit box
//! standing on `y = 0`.

use super::{GRASS, OpenModelMesh, Paint, WALL_WHITE, cuboid};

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
        "stadium:field" => field(m),
        _ => return None,
    }
    Some(mesh)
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
