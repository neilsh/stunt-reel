//! Generators for the infrastructure family of issue #2053 that no Kenney model or older
//! generator fits: the ferris wheel, in a unit box.

use super::geometry::beam;
use super::{OpenModelMesh, ROOF_DARK, STEEL_RED, WALL_GREY, WALL_WHITE, cuboid};

/// The ferris wheel's hub, on the `x = 0.5` plane the wheel turns in.
const WHEEL_HUB: [f32; 3] = [0.5, 0.57, 0.5];

/// The ferris wheel rim's radius.
const WHEEL_RADIUS: f32 = 0.4;

/// The mesh for the infrastructure generator `name`, or `None` for another name.
pub(super) fn mesh(name: &str) -> Option<OpenModelMesh> {
    Some(match name {
        "ferris_wheel" => ferris_wheel(),
        _ => return None,
    })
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
}
