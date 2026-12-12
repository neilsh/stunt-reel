//! Generators for the marker family of issue #2091's follow-up: targets, hands, a totem, a plain
//! panel, a down-pointing triangle and checkered air-race flags, each a clean-room mesh named by its
//! form in a unit box on `y = 0`.

#![expect(
    clippy::arithmetic_side_effects,
    reason = "segment and cell counters stay below 32, far from usize overflow"
)]

use super::nature::hexahedron;
use super::scenery_misc::ORANGE as PENNANT_ORANGE;
use super::{
    CREAM, OpenModelMesh, Paint, ROOF_DARK, STEEL_RED, WALL_BRICK, WALL_GREY, WALL_TAN, WALL_WHITE,
    area_squared, cuboid, quad, tri,
};

/// A grey-green totem: the road signs' grey green on its ramp, the body at its ramp base.
const GREY_GREEN: Paint = Paint {
    base: 160,
    dim: 2,
    bright: 6,
};
/// The grey-green totem's second step: a flat index 168 on the same ramp, for the dark totem.
const DARK_SAGE: Paint = Paint {
    base: 168,
    dim: 0,
    bright: 0,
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
    "marker:totem:sage",
    "marker:totem:dark-sage",
    "marker:totem:red",
    "marker:panel",
    "marker:race-flag:white-black",
    "marker:race-flag:red-black",
    "marker:race-flag:hex",
    "marker:billboard:logo",
    "marker:triangle:orange",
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
        "marker:totem:sage" => totem(m, GREY_GREEN, WALL_TAN),
        "marker:totem:dark-sage" => totem(m, DARK_SAGE, WALL_TAN),
        "marker:totem:red" => totem(m, STEEL_RED, ROOF_DARK),
        "marker:panel" => cuboid(m, [0.0, 0.0, 0.45], [1.0, 1.0, 0.55], WALL_GREY),
        "marker:race-flag:white-black" => checker_pylon(m, WALL_WHITE),
        "marker:race-flag:red-black" => checker_pylon(m, STEEL_RED),
        "marker:race-flag:hex" => hex_pylon(m),
        "marker:billboard:logo" => logo_billboard(m),
        "marker:triangle:orange" => down_triangle(m),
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
    cuboid(mesh, [0.0, 0.1, 0.3], [0.16, 0.8, 0.7], NAVY);
    cuboid(mesh, [0.16, 0.2, 0.33], [0.5, 0.72, 0.67], WALL_TAN);
    cuboid(mesh, [0.5, 0.6, 0.4], [1.0, 0.74, 0.6], WALL_TAN);
    for (i, y) in [0.24, 0.36, 0.48].into_iter().enumerate() {
        #[expect(clippy::cast_precision_loss, reason = "three curled fingers")]
        let reach = 0.62 - 0.03 * i as f32;
        cuboid(mesh, [0.5, y, 0.38], [reach, y + 0.11, 0.62], WALL_TAN);
    }
    cuboid(mesh, [0.2, 0.72, 0.42], [0.45, 0.82, 0.58], WALL_TAN);
}

/// The thumbs-up fist, cuff at `x = 0` and the thumb standing to `y = 1`.
fn thumb_up(mesh: &mut OpenModelMesh) {
    cuboid(mesh, [0.0, 0.05, 0.3], [0.16, 0.6, 0.7], NAVY);
    cuboid(mesh, [0.16, 0.08, 0.33], [0.82, 0.58, 0.67], WALL_TAN);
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
}

/// The totem pole: stacked carved blocks on `body`, a red flare, spread `wings` and a beaked head.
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
    cuboid(mesh, [0.44, 0.86, 0.44], [0.56, 1.0, 0.56], body);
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

/// Appends the flat orange triangle at the top of its box, as the game draws its shape there: a
/// closed slab over `x` 0.45..0.55, flat edge at `y = 1` and point at `y = 0.75`, plus a speck at
/// `y = 0` so the box fit keeps the triangle's height.
fn down_triangle(mesh: &mut OpenModelMesh) {
    // The triangle in (z, y), wound clockwise in (z, y) so its caps face outward.
    let corners = [[0.0, 1.0], [1.0, 1.0], [0.5, 0.75]];
    let at = |x: f32, [z, y]: [f32; 2]| [x, y, z];
    let (x0, x1) = (0.45, 0.55);
    let [a, b, c] = corners;
    face(mesh, at(x0, a), at(x0, c), at(x0, b), PENNANT_ORANGE);
    face(mesh, at(x1, a), at(x1, b), at(x1, c), PENNANT_ORANGE);
    for (&start, &end) in corners.iter().zip(corners.iter().cycle().skip(1)) {
        quad(
            mesh,
            [at(x0, start), at(x0, end), at(x1, end), at(x1, start)],
            PENNANT_ORANGE,
        );
    }
    cuboid(mesh, [0.49, 0.0, 0.49], [0.51, 0.002, 0.51], PENNANT_ORANGE);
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
    fn the_hands_have_a_navy_sleeve_and_a_tan_hand() {
        let navy = NAVY.base..=NAVY.base.saturating_add(NAVY.bright);
        let tan = WALL_TAN.base..=WALL_TAN.base.saturating_add(WALL_TAN.bright);
        for name in [
            "marker:hand:point",
            "marker:hand:point-left",
            "marker:hand:thumb",
        ] {
            let mesh = mesh(name).expect("a hand");
            // The cuff is at x = 0, mirrored to x = 1 for the left hand.
            let cuff = |c: &[[f32; 3]; 3]| {
                if name.ends_with("left") {
                    c.iter().all(|p| p[0] > 0.85)
                } else {
                    c.iter().all(|p| p[0] < 0.15)
                }
            };
            let sleeve: Vec<_> = mesh
                .triangles
                .iter()
                .filter(|(c, _)| cuff(c))
                .map(|(_, paint)| *paint)
                .collect();
            assert!(!sleeve.is_empty(), "{name} has a sleeve");
            assert!(
                sleeve.iter().all(|p| navy.contains(p)),
                "{name} sleeve is navy"
            );
            let hand_tan = mesh
                .triangles
                .iter()
                .any(|(c, paint)| !cuff(c) && tan.contains(paint));
            assert!(hand_tan, "{name} has a tan hand");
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

    #[test]
    fn the_down_triangle_points_down_from_the_top_of_its_box() {
        let mesh = mesh("marker:triangle:orange").expect("the orange triangle");
        let shades =
            PENNANT_ORANGE.base..=PENNANT_ORANGE.base.saturating_add(PENNANT_ORANGE.bright);
        assert!(
            mesh.triangles
                .iter()
                .all(|(_, paint)| shades.contains(paint)),
            "every face is orange"
        );
        let corners: Vec<[f32; 3]> = mesh
            .triangles
            .iter()
            .flat_map(|(corners, _)| corners.iter().copied())
            .collect();
        for axis in [1, 2] {
            let low = corners.iter().map(|c| c[axis]).fold(1.0f32, f32::min);
            let high = corners.iter().map(|c| c[axis]).fold(0.0f32, f32::max);
            assert!(
                low.abs() < 1e-6 && (high - 1.0).abs() < 1e-6,
                "axis {axis} spans 0..1"
            );
        }
        assert!(
            corners.iter().all(|c| (0.45..=0.55).contains(&c[0])),
            "thin in x"
        );
        let (speck, cloth): (Vec<[f32; 3]>, Vec<[f32; 3]>) =
            corners.iter().copied().partition(|c| c[1] < 0.5);
        assert!(
            speck
                .iter()
                .all(|c| c[1] <= 0.002 && (c[2] - 0.5).abs() <= 0.01),
            "below the triangle only a speck holds the box's foot"
        );
        let tip = cloth.iter().map(|c| c[1]).fold(1.0f32, f32::min);
        assert!((tip - 0.75).abs() < 1e-6, "the point is at y = 0.75");
        assert!(
            cloth
                .iter()
                .filter(|c| (c[1] - 0.75).abs() < 1e-6)
                .all(|c| (c[2] - 0.5).abs() < 1e-6),
            "the point is centred"
        );
    }
}
