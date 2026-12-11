//! Generators for the marker family of issue #2091's follow-up: targets, hands, a totem, a plain
//! panel and checkered air-race flags, each a clean-room mesh named by its form in a unit box on `y = 0`.

#![expect(
    clippy::arithmetic_side_effects,
    reason = "segment and cell counters stay below 32, far from usize overflow"
)]

use super::nature::hexahedron;
use super::{
    CREAM, OpenModelMesh, Paint, ROOF_DARK, STEEL_RED, WALL_BRICK, WALL_GREY, WALL_TAN, WALL_WHITE,
    area_squared, cuboid, shade, tri,
};

/// The navy at index 208, unshaded: its ramp's brighter steps leave the island palette.
pub(super) const NAVY: Paint = Paint {
    base: 208,
    dim: 0,
    bright: 0,
};
/// The warmest bright tan, the palette's nearest to orange.
const ORANGE: Paint = Paint {
    base: 80,
    dim: 10,
    bright: 15,
};

/// The generator names this module knows.
#[cfg(test)]
const NAMES: &[&str] = &[
    "marker:bullseye",
    "marker:target",
    "marker:hand:point",
    "marker:hand:point-left",
    "marker:hand:thumb",
    "marker:totem",
    "marker:totem:grey",
    "marker:totem:dark",
    "marker:totem:red",
    "marker:panel",
    "marker:race-flag:white-black",
    "marker:race-flag:red-black",
    "marker:race-flag:hex",
    "marker:billboard:logo",
];

/// The mesh for the marker generator `name`, or `None` for another name.
pub(super) fn mesh(name: &str) -> Option<OpenModelMesh> {
    let mut mesh = OpenModelMesh::default();
    let m = &mut mesh;
    match name {
        "marker:bullseye" => bullseye(m),
        "marker:target" => target(m),
        "marker:hand:point" => pointing_hand(m),
        "marker:hand:point-left" => {
            pointing_hand(m);
            mirror_x(m);
        }
        "marker:hand:thumb" => thumb_up(m),
        "marker:totem" => totem(m, WALL_TAN, WALL_GREY),
        "marker:totem:grey" => totem(m, WALL_GREY, WALL_GREY),
        "marker:totem:dark" => totem(m, ROOF_DARK, ROOF_DARK),
        "marker:totem:red" => totem(m, STEEL_RED, ROOF_DARK),
        "marker:panel" => cuboid(m, [0.0, 0.0, 0.45], [1.0, 1.0, 0.55], WALL_GREY),
        "marker:race-flag:white-black" => checker_pylon(m, WALL_WHITE),
        "marker:race-flag:red-black" => checker_pylon(m, STEEL_RED),
        "marker:race-flag:hex" => hex_pylon(m),
        "marker:billboard:logo" => logo_billboard(m),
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

/// Repaints the triangles from `from` on `paint` where they face back or sideways, leaving the
/// fronts and the two ends alone.
fn paint_sides(mesh: &mut OpenModelMesh, from: usize, paint: Paint) {
    for ([a, b, c], colour) in mesh.triangles.iter_mut().skip(from) {
        let [ux, uy, uz] = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
        let [vx, vy, vz] = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
        let [nx, ny, nz] = [uy * vz - uz * vy, uz * vx - ux * vz, ux * vy - uy * vx];
        let len = (nx * nx + ny * ny + nz * nz).sqrt();
        let [nx, ny, nz] = [nx / len, ny / len, nz / len];
        if nz < 0.9 && nx.abs() < 0.9 {
            *colour = shade([nx, ny, nz], paint);
        }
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

/// The `sides` corners of a regular polygon about `(x, y)`, counter-clockwise from `phase`.
fn polygon((x, y): (f32, f32), radius: f32, sides: usize, phase: f32) -> Vec<[f32; 2]> {
    (0..sides)
        .map(|i| {
            #[expect(clippy::cast_precision_loss, reason = "sides is small")]
            let angle = phase + core::f32::consts::TAU * i as f32 / sides as f32;
            let (sin, cos) = angle.sin_cos();
            [x + radius * cos, y + radius * sin]
        })
        .collect()
}

/// Appends concentric discs about `(x, y)`, outermost first, each a step thicker toward both faces
/// so the inner ones show on either side of the board.
fn rings(
    mesh: &mut OpenModelMesh,
    centre: (f32, f32),
    discs: &[(f32, Paint)],
    sides: usize,
    phase: f32,
    (z0, z1): (f32, f32),
) {
    for (step, &(radius, paint)) in discs.iter().enumerate() {
        #[expect(clippy::cast_precision_loss, reason = "a target has a few rings")]
        let grow = 0.01 * (step + 1) as f32;
        slab(
            mesh,
            &polygon(centre, radius, sides, phase),
            (z0 - grow, z1 + grow),
            paint,
        );
    }
}

/// The bull's eye: a navy board with a cream ring round a dark red eye.
fn bullseye(mesh: &mut OpenModelMesh) {
    cuboid(mesh, [0.0, 0.0, 0.46], [1.0, 1.0, 0.54], NAVY);
    rings(
        mesh,
        (0.5, 0.5),
        &[(0.4, CREAM), (0.2, STEEL_RED)],
        24,
        0.0,
        (0.46, 0.54),
    );
}

/// The target: octagonal red and black rings on a grey board, braced by two legs behind.
fn target(mesh: &mut OpenModelMesh) {
    cuboid(mesh, [0.0, 0.0, 0.82], [1.0, 1.0, 0.9], WALL_GREY);
    let phase = core::f32::consts::PI / 8.0;
    rings(
        mesh,
        (0.5, 0.5),
        &[
            (0.54, STEEL_RED),
            (0.42, ROOF_DARK),
            (0.3, STEEL_RED),
            (0.18, ROOF_DARK),
            (0.08, STEEL_RED),
        ],
        8,
        phase,
        (0.82, 0.9),
    );
    for x in [0.05, 0.87] {
        hexahedron(
            mesh,
            |i, j, k| {
                let x = if i { x + 0.08 } else { x };
                let z = if k { 0.1 } else { 0.02 };
                let y = if j { 0.6 } else { 0.0 };
                [x, y, if j { z + 0.7 } else { z }]
            },
            WALL_BRICK,
        );
    }
}

/// The pointing hand, cuff at `x = 0` and forefinger reaching `x = 1`.
fn pointing_hand(mesh: &mut OpenModelMesh) {
    cuboid(mesh, [0.0, 0.1, 0.3], [0.06, 0.8, 0.7], WALL_BRICK);
    let from = mesh.triangles.len();
    cuboid(mesh, [0.06, 0.2, 0.33], [0.5, 0.72, 0.67], WALL_TAN);
    cuboid(mesh, [0.5, 0.6, 0.4], [1.0, 0.74, 0.6], WALL_TAN);
    for (i, y) in [0.24, 0.36, 0.48].into_iter().enumerate() {
        #[expect(clippy::cast_precision_loss, reason = "three curled fingers")]
        let reach = 0.62 - 0.03 * i as f32;
        cuboid(mesh, [0.5, y, 0.38], [reach, y + 0.11, 0.62], WALL_TAN);
    }
    cuboid(mesh, [0.2, 0.72, 0.42], [0.45, 0.82, 0.58], WALL_TAN);
    paint_sides(mesh, from, NAVY);
}

/// The thumbs-up fist, cuff at `x = 0` and the thumb standing to `y = 1`.
fn thumb_up(mesh: &mut OpenModelMesh) {
    cuboid(mesh, [0.0, 0.05, 0.3], [0.07, 0.6, 0.7], WALL_BRICK);
    let from = mesh.triangles.len();
    cuboid(mesh, [0.07, 0.08, 0.33], [0.82, 0.58, 0.67], WALL_TAN);
    for (i, y) in [0.1, 0.22, 0.34, 0.46].into_iter().enumerate() {
        #[expect(clippy::cast_precision_loss, reason = "four curled fingers")]
        let reach = 1.0 - 0.04 * i as f32;
        cuboid(mesh, [0.82, y, 0.36], [reach, y + 0.1, 0.64], WALL_TAN);
    }
    hexahedron(
        mesh,
        |i, j, k| {
            let lean = if j { 0.06 } else { 0.0 };
            [
                if i { 0.62 } else { 0.38 } + lean,
                if j { 1.0 } else { 0.58 },
                if k { 0.62 } else { 0.38 },
            ]
        },
        WALL_TAN,
    );
    paint_sides(mesh, from, NAVY);
}

/// The totem pole: stacked carved blocks, a red flare, spread wings and a beaked head.
fn totem(mesh: &mut OpenModelMesh, body: Paint, wings: Paint) {
    let (x0, x1, z0, z1) = (0.42, 0.58, 0.42, 0.58);
    for (low, high) in [(0.0, 0.2), (0.2, 0.38), (0.42, 0.62), (0.62, 0.86)] {
        cuboid(mesh, [x0, low, z0], [x1, high, z1], body);
        // Eyes and a mouth carved dark on the front.
        let eye = low + (high - low) * 0.65;
        for x in [0.45, 0.52] {
            cuboid(
                mesh,
                [x, eye, z1],
                [x + 0.03, eye + 0.03, z1 + 0.02],
                ROOF_DARK,
            );
        }
        let mouth = low + (high - low) * 0.25;
        cuboid(
            mesh,
            [0.46, mouth, z1],
            [0.54, mouth + 0.03, z1 + 0.02],
            STEEL_RED,
        );
    }
    // The red flare between the second and third blocks.
    hexahedron(
        mesh,
        |i, j, k| {
            let r = if j { 0.14 } else { 0.06 };
            [
                if i { 0.5 + r } else { 0.5 - r },
                if j { 0.42 } else { 0.38 },
                if k { 0.5 + r * 0.6 } else { 0.5 - r * 0.6 },
            ]
        },
        STEEL_RED,
    );
    // Wings spread across x, dipping toward the tips.
    for (x_in, x_out) in [(x0, 0.0), (x1, 1.0)] {
        hexahedron(
            mesh,
            |i, j, k| {
                let tip = i;
                let x = if tip { x_out } else { x_in };
                let y = if tip { 0.74 } else { 0.78 } + if j { 0.04 } else { 0.0 };
                [x, y, if k { 0.54 } else { 0.46 }]
            },
            wings,
        );
    }
    cuboid(mesh, [0.44, 0.86, 0.44], [0.56, 1.0, 0.56], WALL_TAN);
    cuboid(mesh, [0.47, 0.9, 0.56], [0.53, 0.94, 0.64], ROOF_DARK);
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

/// The hexagonal air-race flag: a red and white hex drum with an orange top, a narrower drum on it and a
/// pennant over all.
fn hex_pylon(mesh: &mut OpenModelMesh) {
    let drum = |mesh: &mut OpenModelMesh, radius: f32, (low, high): (f32, f32)| {
        for side in 0..6 {
            let paint = if side % 2 == 0 { STEEL_RED } else { WALL_WHITE };
            #[expect(clippy::cast_precision_loss, reason = "six sides")]
            let (a0, a1) = (
                core::f32::consts::TAU * side as f32 / 6.0,
                core::f32::consts::TAU * (side + 1) as f32 / 6.0,
            );
            hexahedron(
                mesh,
                |i, j, k| {
                    let angle = if i { a1 } else { a0 };
                    let r = if k { radius } else { 0.0 };
                    let (sin, cos) = angle.sin_cos();
                    // The inner corners meet at a small core so no face is degenerate.
                    let r = r.max(0.02);
                    [0.5 + r * cos, if j { high } else { low }, 0.5 + r * sin]
                },
                paint,
            );
        }
    };
    drum(mesh, 0.5, (0.0, 0.4));
    slab_y(mesh, 0.28, (0.4, 0.42), ORANGE);
    drum(mesh, 0.2, (0.42, 0.72));
    pennant(mesh, 0.5, WALL_BRICK);
}

/// Appends a closed hexagonal disc of `radius` about the box centre over `low..high` in `y`.
fn slab_y(mesh: &mut OpenModelMesh, radius: f32, (low, high): (f32, f32), paint: Paint) {
    let corners = polygon((0.5, 0.5), radius, 6, 0.0);
    for (&[x0, z0], &[x1, z1]) in corners.iter().zip(corners.iter().cycle().skip(1)) {
        face(
            mesh,
            [0.5, high, 0.5],
            [x1, high, z1],
            [x0, high, z0],
            paint,
        );
        face(mesh, [0.5, low, 0.5], [x0, low, z0], [x1, low, z1], paint);
        face(mesh, [x0, low, z0], [x0, high, z0], [x1, high, z1], paint);
        face(mesh, [x0, low, z0], [x1, high, z1], [x1, low, z1], paint);
    }
}

/// The logo billboard: a tall navy board carrying an orange mark of steps.
fn logo_billboard(mesh: &mut OpenModelMesh) {
    cuboid(mesh, [0.0, 0.0, 0.46], [1.0, 1.0, 0.54], NAVY);
    for (min, max) in [
        ([0.25, 0.62], [0.75, 0.72]),
        ([0.35, 0.3], [0.48, 0.56]),
        ([0.6, 0.3], [0.72, 0.42]),
    ] {
        cuboid(mesh, [min[0], min[1], 0.44], [max[0], max[1], 0.56], ORANGE);
    }
}

/// Mirrors `mesh` across `x = 0.5`, keeping its faces wound outward.
fn mirror_x(mesh: &mut OpenModelMesh) {
    for (corners, _) in &mut mesh.triangles {
        for corner in corners.iter_mut() {
            corner[0] = 1.0 - corner[0];
        }
        corners.swap(1, 2);
    }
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

    #[test]
    fn the_left_hand_points_the_other_way() {
        let tip = |name| {
            mesh(name)
                .expect("a marker")
                .triangles
                .iter()
                .flat_map(|(c, _)| c.iter().copied())
                .filter(|c| c[1] > 0.59 && c[1] < 0.75)
                .map(|c| c[0])
                .fold(0.5f32, |far, x| {
                    if (x - 0.5).abs() > (far - 0.5).abs() {
                        x
                    } else {
                        far
                    }
                })
        };
        assert!(tip("marker:hand:point") > 0.95);
        assert!(tip("marker:hand:point-left") < 0.05);
    }

    /// `a`-`b`-`c`'s unit normal, as [`paint_sides`] computes it.
    fn normal([a, b, c]: [[f32; 3]; 3]) -> [f32; 3] {
        let [ux, uy, uz] = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
        let [vx, vy, vz] = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
        let [nx, ny, nz] = [uy * vz - uz * vy, uz * vx - ux * vz, ux * vy - uy * vx];
        let len = (nx * nx + ny * ny + nz * nz).sqrt();
        [nx / len, ny / len, nz / len]
    }

    #[test]
    fn the_hand_is_tan_in_front_and_blue_behind() {
        let hand = mesh("marker:hand:point").expect("a pointing hand");
        let mut navy = false;
        for ([a, b, c], paint) in &hand.triangles {
            let n = normal([*a, *b, *c]);
            if n[2] > 0.9 && n[0] > 0.06 {
                assert_eq!(*paint, WALL_TAN.base);
            }
            // The stored field is the shaded ramp index, so a front face keeps WALL_TAN's shade.
            if n[2] > 0.9 && (a[0] + b[0] + c[0]) / 3.0 > 0.06 {
                assert_eq!(*paint, shade(n, WALL_TAN));
            }
            navy |= *paint == NAVY.base;
        }
        assert!(navy, "the sides and back are navy");
    }
}
