//! Generators for the stadium family of issue #2116: an octagonal hall, a seating slab
//! and a marked field, each a clean-room mesh authored in a unit box standing on `y = 0`.

#![expect(
    clippy::arithmetic_side_effects,
    reason = "segment counters stay below 8, far from usize overflow"
)]

use super::geometry::hexahedron;
use super::{GRASS, OpenModelMesh, Paint, ROOF_DARK, WALL_WHITE, cuboid};

/// Seating and hall walls: the grey ramp's middle levels, a blue-grey on the island palette.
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
/// A hall's roof: the red ramp's darkest levels.
const MAROON: Paint = Paint {
    base: 16,
    dim: 0,
    bright: 3,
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
        "stadium:hall" => hall(m, true),
        "stadium:hall:plain" => hall(m, false),
        "stadium:seats" => seats(m),
        "stadium:field" => field(m),
        _ => return None,
    }
    Some(mesh)
}

/// Corner `corner` of the octagon about the box centre whose flats touch radius `0.5 * scale`.
fn octagon(corner: usize, scale: f32) -> [f32; 2] {
    let half = core::f32::consts::PI / 8.0;
    #[expect(clippy::cast_precision_loss, reason = "corner is at most 8")]
    let angle = half + core::f32::consts::FRAC_PI_4 * corner as f32;
    let radius = 0.5 * scale / half.cos();
    let (sin, cos) = angle.sin_cos();
    [0.5 + radius * cos, 0.5 + radius * sin]
}

/// Appends an octagonal ring from flat radius `inner` to `outer` (as scales of the box), its
/// inner edge at height `low` and outer edge at `high`, closed below at `base`.
fn ring(
    mesh: &mut OpenModelMesh,
    (inner, outer): (f32, f32),
    (base, low, high): (f32, f32, f32),
    paint: Paint,
) {
    for corner in 0..8 {
        hexahedron(
            mesh,
            |i, j, k| {
                let [x, z] = octagon(
                    if k { corner } else { corner + 1 },
                    if i { outer } else { inner },
                );
                let top = if i { high } else { low };
                [x, if j { top } else { base }, z]
            },
            paint,
        );
    }
}

/// The octagonal hall: blue walls under a flat maroon roof, with a dark window band when
/// `windows`.
fn hall(mesh: &mut OpenModelMesh, windows: bool) {
    let wall = if windows { 0.97 } else { 1.0 };
    ring(mesh, (0.0, wall), (0.0, 0.88, 0.88), SEATS_BLUE);
    if windows {
        ring(mesh, (wall, 1.0), (0.3, 0.55, 0.55), ROOF_DARK);
    }
    ring(mesh, (0.0, 1.0), (0.88, 1.0, 1.0), MAROON);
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
