//! Generators for the infrastructure family of issue #2053 that no Kenney model or older
//! generator fits: the ferris wheel, the windmill and the draw bridge, each in a unit box.

use super::nature::hexahedron;
use super::{OpenModelMesh, Paint, ROOF_DARK, ROOF_RED, STEEL_RED, WALL_GREY, WALL_WHITE, cuboid};

/// The ferris wheel's hub, on the `x = 0.5` plane the wheel turns in.
const WHEEL_HUB: [f32; 3] = [0.5, 0.57, 0.5];

/// The ferris wheel rim's radius.
const WHEEL_RADIUS: f32 = 0.4;

/// The windmill's sail hub, in front of the tower's `z = 0.25` face.
const SAIL_HUB: [f32; 3] = [0.5, 0.52, 0.12];

/// Where the draw bridge's two leaves meet, along `z`.
const LEAF_GAP: (f32, f32) = (0.49, 0.51);

/// The mesh for the infrastructure generator `name`, or `None` for another name.
pub(super) fn mesh(name: &str) -> Option<OpenModelMesh> {
    Some(match name {
        "ferris_wheel" => ferris_wheel(),
        "windmill" => windmill(),
        "bridge:draw" => draw_bridge(),
        _ => return None,
    })
}

/// Appends a square beam of half-width `half` from `a` to `b`, its sides square to `across`.
pub(super) fn beam(
    mesh: &mut OpenModelMesh,
    a: [f32; 3],
    b: [f32; 3],
    across: [f32; 3],
    half: f32,
    paint: Paint,
) {
    let d = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
    let side = [
        d[1] * across[2] - d[2] * across[1],
        d[2] * across[0] - d[0] * across[2],
        d[0] * across[1] - d[1] * across[0],
    ];
    let length = side
        .iter()
        .map(|v| v * v)
        .sum::<f32>()
        .sqrt()
        .max(f32::EPSILON);
    let side = side.map(|v| v / length * half);
    let across = across.map(|v| v * half);
    hexahedron(
        mesh,
        |i, j, k| {
            let end = if i { b } else { a };
            let s = if j { 1.0 } else { -1.0 };
            let t = if k { 1.0 } else { -1.0 };
            let ([e0, e1, e2], [s0, s1, s2], [a0, a1, a2]) = (end, side, across);
            [
                e0 + s * s0 + t * a0,
                e1 + s * s1 + t * a1,
                e2 + s * s2 + t * a2,
            ]
        },
        paint,
    );
}

/// The point on a circle of `radius` about `centre` in the `y`-`z` plane at `step` of `steps`.
fn on_wheel(centre: [f32; 3], radius: f32, step: usize, steps: usize) -> [f32; 3] {
    let (sin, cos) = (core::f32::consts::TAU * step as f32 / steps as f32).sin_cos();
    [
        centre[0],
        centre[1] + radius * sin,
        centre[2] + radius * cos,
    ]
}

/// The ferris wheel: a rim with spokes and hanging cars on the `x = 0.5` plane, held at its
/// hub by two A-frames, in a unit box narrower along `x` than `z` so the wheel turns to
/// face across the prop box's short axis.
fn ferris_wheel() -> OpenModelMesh {
    const STEPS: usize = 16;
    const X: [f32; 3] = [1.0, 0.0, 0.0];
    let mut mesh = OpenModelMesh::default();
    for (step, next) in (0..STEPS).zip((1..STEPS).chain(core::iter::once(0))) {
        let a = on_wheel(WHEEL_HUB, WHEEL_RADIUS, step, STEPS);
        let b = on_wheel(WHEEL_HUB, WHEEL_RADIUS, next, STEPS);
        beam(&mut mesh, a, b, X, 0.025, STEEL_RED);
        if step % 2 == 0 {
            beam(&mut mesh, WHEEL_HUB, a, X, 0.012, WALL_GREY);
            let [x, y, z] = a;
            cuboid(
                &mut mesh,
                [x - 0.15, y - 0.1, z - 0.04],
                [x + 0.15, y - 0.03, z + 0.04],
                WALL_WHITE,
            );
        }
    }
    for x in [0.2, 0.8] {
        for z in [0.15, 0.85] {
            cuboid(
                &mut mesh,
                [x - 0.05, 0.0, z - 0.05],
                [x + 0.05, 0.04, z + 0.05],
                ROOF_DARK,
            );
            beam(
                &mut mesh,
                [x, 0.04, z],
                [x, WHEEL_HUB[1], WHEEL_HUB[2]],
                X,
                0.03,
                WALL_GREY,
            );
        }
    }
    let [_, hub_y, hub_z] = WHEEL_HUB;
    cuboid(
        &mut mesh,
        [0.15, hub_y - 0.03, hub_z - 0.03],
        [0.85, hub_y + 0.03, hub_z + 0.03],
        ROOF_DARK,
    );
    mesh
}

/// The windmill: a tapering white tower with a red cap and four sails on a hub in front of it,
/// facing `-z`, in a unit box.
fn windmill() -> OpenModelMesh {
    const Z: [f32; 3] = [0.0, 0.0, 1.0];
    let mut mesh = OpenModelMesh::default();
    hexahedron(
        &mut mesh,
        |i, j, k| {
            let half = if j { 0.08 } else { 0.13 };
            let x = if i { 0.5 + half } else { 0.5 - half };
            let z = if k { 0.85 } else { 0.25 };
            [x, if j { 0.6 } else { 0.0 }, z]
        },
        WALL_WHITE,
    );
    cuboid(&mut mesh, [0.4, 0.6, 0.22], [0.6, 0.68, 0.88], ROOF_RED);
    cuboid(&mut mesh, [0.47, 0.49, 0.06], [0.53, 0.55, 0.3], ROOF_DARK);
    for step in 0..4 {
        let (sin, cos) =
            (core::f32::consts::FRAC_PI_4 + core::f32::consts::FRAC_PI_2 * step as f32).sin_cos();
        let tip = [
            SAIL_HUB[0] + 0.5 * cos,
            SAIL_HUB[1] + 0.5 * sin,
            SAIL_HUB[2],
        ];
        beam(&mut mesh, SAIL_HUB, tip, Z, 0.012, ROOF_DARK);
        let inner = [
            SAIL_HUB[0] + 0.12 * cos,
            SAIL_HUB[1] + 0.12 * sin,
            SAIL_HUB[2] + 0.02,
        ];
        let outer = [tip[0], tip[1], tip[2] + 0.02];
        beam(&mut mesh, inner, outer, Z, 0.008, WALL_WHITE);
        // The sail cloth: a flat board beside the stock, square to the hub.
        let side = [-sin * 0.14, cos * 0.14, 0.0];
        hexahedron(
            &mut mesh,
            |i, j, k| {
                let end = if i { outer } else { inner };
                let off = if j { 1.0 } else { 0.0 };
                let z = if k { 0.01 } else { -0.01 };
                [end[0] + off * side[0], end[1] + off * side[1], end[2] + z]
            },
            WALL_WHITE,
        );
    }
    mesh
}

/// The draw bridge, lowered: two road leaves along `z` meeting at mid-span, each with rails
/// along its `x` edges, in a unit box narrower along `x` so the span turns onto the box's long axis.
fn draw_bridge() -> OpenModelMesh {
    let mut mesh = OpenModelMesh::default();
    for (z0, z1) in [(0.0, LEAF_GAP.0), (LEAF_GAP.1, 1.0)] {
        cuboid(&mut mesh, [0.02, 0.0, z0], [0.98, 0.6, z1], WALL_GREY);
        for (x0, x1) in [(0.02, 0.07), (0.93, 0.98)] {
            cuboid(&mut mesh, [x0, 0.6, z0], [x1, 1.0, z1], STEEL_RED);
        }
    }
    mesh
}

#[cfg(test)]
mod tests {
    use super::*;

    fn corners(name: &str) -> Vec<[f32; 3]> {
        mesh(name)
            .expect(name)
            .triangles
            .iter()
            .flat_map(|(corners, _)| *corners)
            .collect()
    }

    #[test]
    fn the_ferris_wheel_has_a_rim_and_hub_on_an_upright_plane() {
        let points = corners("ferris_wheel");
        let [hx, hy, hz] = WHEEL_HUB;
        // Rim corners lie near the hub's circle on every side, top, bottom, front and back.
        let near_rim = |p: &&[f32; 3]| {
            let r = ((p[1] - hy).powi(2) + (p[2] - hz).powi(2)).sqrt();
            (p[0] - hx).abs() < 0.05 && (r - WHEEL_RADIUS).abs() < 0.04
        };
        let rim: Vec<_> = points.iter().filter(near_rim).collect();
        assert!(rim.iter().any(|p| p[1] > hy + 0.36) && rim.iter().any(|p| p[1] < hy - 0.36));
        assert!(rim.iter().any(|p| p[2] > hz + 0.36) && rim.iter().any(|p| p[2] < hz - 0.36));
        assert!(
            points.iter().any(|p| p[1] == 0.0),
            "the frame stands on the ground"
        );
    }

    #[test]
    fn the_windmill_sails_stand_in_front_of_the_tower_and_above_its_top() {
        let points = corners("windmill");
        assert!(points.iter().all(|p| p[2] >= 0.0));
        let sails: Vec<_> = points.iter().filter(|p| p[2] < 0.22).collect();
        assert!(
            sails.iter().any(|p| p[1] > 0.9),
            "a sail reaches above the tower's cap"
        );
        assert!(sails.iter().any(|p| p[0] < 0.2) && sails.iter().any(|p| p[0] > 0.8));
        assert!(
            points.iter().any(|p| p[1] == 0.0),
            "the tower stands on the ground"
        );
    }

    #[test]
    fn the_draw_bridge_leaves_meet_at_mid_span() {
        let points = corners("bridge:draw");
        let near: Vec<_> = points.iter().filter(|p| p[2] <= 0.5).collect();
        let far: Vec<_> = points.iter().filter(|p| p[2] > 0.5).collect();
        assert!(near.iter().any(|p| p[2] == 0.0) && far.iter().any(|p| p[2] >= 1.0));
        assert!(near.iter().all(|p| p[2] <= LEAF_GAP.0) && far.iter().all(|p| p[2] >= LEAF_GAP.1));
    }
}
