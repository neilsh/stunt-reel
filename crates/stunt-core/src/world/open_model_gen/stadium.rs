//! Generators for the stadium family of issue #2116: octagonal halls and bowls, stand sections
//! and a marked field, each a clean-room mesh authored in a unit box standing on `y = 0`.

#![expect(
    clippy::arithmetic_side_effects,
    reason = "segment counters stay below 8, far from usize overflow"
)]

use super::geometry::hexahedron;
use super::{GRASS, OpenModelMesh, Paint, ROOF_DARK, WALL_TAN, WALL_WHITE, cuboid};

/// Seating and hall walls: the grey ramp's middle levels, a blue-grey on the island palette.
const SEATS_BLUE: Paint = Paint {
    base: 32,
    dim: 6,
    bright: 14,
};
/// Brown terraces, rims and floors: the brick ramp.
const BROWN: Paint = Paint {
    base: 144,
    dim: 1,
    bright: 6,
};
/// Terrace seating, light tiers: the brick ramp's middle levels, a rust brown.
const RUST: Paint = Paint {
    base: 144,
    dim: 4,
    bright: 6,
};
/// Terrace seating, dark tiers: the brick ramp's lowest levels.
const DARK_BROWN: Paint = Paint {
    base: 144,
    dim: 0,
    bright: 3,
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
        "stadium:bowl:blue:brown" => bowl(m, SEATS_BLUE, Floor::Plain(BROWN), false),
        "stadium:bowl:blue:green" => bowl(m, SEATS_BLUE, Floor::Plain(GRASS), false),
        "stadium:bowl:blue:green:rim" => bowl(m, SEATS_BLUE, Floor::Plain(GRASS), true),
        "stadium:bowl:brown:pitch" => bowl(m, BROWN, Floor::Pitch, false),
        "stadium:seats" => seats(m),
        "stadium:stand" => stand(m),
        "stadium:terrace" => terrace(m, 0.0),
        "stadium:terrace:end" => terrace(m, 0.25),
        "stadium:field" => field(m),
        _ => return None,
    }
    Some(mesh)
}

/// A bowl's floor: one paint, or a brown floor round a grey-green pitch long in `x`.
#[derive(Clone, Copy)]
enum Floor {
    Plain(Paint),
    Pitch,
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

/// The octagonal bowl: a wall at the box edge, seating sloping down to the floor and, when
/// `rim`, a brown band round the floor.
fn bowl(mesh: &mut OpenModelMesh, seats: Paint, floor: Floor, rim: bool) {
    ring(mesh, (0.6, 1.0), (0.0, 0.04, 1.0), seats);
    let (floor_paint, pitch) = match floor {
        Floor::Plain(paint) => (paint, false),
        Floor::Pitch => (BROWN, true),
    };
    if rim {
        ring(mesh, (0.52, 0.6), (0.0, 0.04, 0.04), BROWN);
    }
    ring(
        mesh,
        (0.0, if rim { 0.52 } else { 0.6 }),
        (0.0, 0.03, 0.03),
        floor_paint,
    );
    if pitch {
        cuboid(mesh, [0.3, 0.03, 0.4], [0.7, 0.045, 0.6], GREY_GREEN);
    }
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

/// The stand section: a trapezoid, its long back along `z = 0` and short front at `z = 1`,
/// blue seating sloping from the brown back wall down to the front.
fn stand(mesh: &mut OpenModelMesh) {
    let (front_in, back_wall) = (0.25, 0.08);
    hexahedron(
        mesh,
        |i, j, k| {
            let x = match (i, k) {
                (false, false) => 0.0,
                (true, false) => 1.0,
                (false, true) => front_in,
                (true, true) => 1.0 - front_in,
            };
            let z = if k { 1.0 } else { back_wall };
            let y = match (j, k) {
                (false, _) => 0.0,
                (true, false) => 0.92,
                (true, true) => 0.1,
            };
            [x, y, z]
        },
        SEATS_BLUE,
    );
    cuboid(mesh, [0.0, 0.0, 0.0], [1.0, 1.0, back_wall], BROWN);
}

/// A terraced stand: four rust and brown tiers stepping down from a tan-rimmed brown back wall
/// at `z = 0` to a low tan lip at `z = 1`, the front pulled in by `front_in` on each side.
fn terrace(mesh: &mut OpenModelMesh, front_in: f32) {
    const TIERS: usize = 4;
    let back_wall = 0.08;
    let (top_back, top_front) = (0.92f32, 0.1f32);
    let at = |t: f32| {
        (
            back_wall + (1.0 - back_wall) * t,
            top_back + (top_front - top_back) * t,
        )
    };
    #[expect(clippy::cast_precision_loss, reason = "tier counts are below 8")]
    for tier in 0..TIERS {
        let (t0, t1) = (tier as f32 / TIERS as f32, (tier + 1) as f32 / TIERS as f32);
        let paint = if tier % 2 == 0 { RUST } else { DARK_BROWN };
        hexahedron(
            mesh,
            |i, j, k| {
                let t = if k { t1 } else { t0 };
                let (z, y) = at(t);
                let inset = front_in * t;
                let x = if i { 1.0 - inset } else { inset };
                [x, if j { y } else { 0.0 }, z]
            },
            paint,
        );
    }
    cuboid(mesh, [0.0, 0.0, 0.0], [1.0, 0.92, back_wall], BROWN);
    cuboid(mesh, [0.0, 0.92, 0.0], [1.0, 1.0, back_wall], WALL_TAN);
    cuboid(
        mesh,
        [front_in, 0.0, 0.96],
        [1.0 - front_in, 0.12, 1.0],
        WALL_TAN,
    );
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn terrace_has_several_paints_and_a_high_back() {
        let m = mesh("stadium:terrace").expect("terrace generator");
        let paints: std::collections::BTreeSet<u8> = m.triangles.iter().map(|t| t.1).collect();
        assert!(paints.len() >= 3);
        let top = m
            .triangles
            .iter()
            .flat_map(|t| t.0)
            .max_by(|a, b| a[1].total_cmp(&b[1]))
            .expect("corners");
        assert!(top[2] < 0.1, "highest corner at z = {}", top[2]);
    }
}
