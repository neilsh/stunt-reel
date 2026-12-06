//! Clean-room procedural stand-in meshes by generator name (issue #1863), authored in a unit box; no game geometry.

use super::stand_in::StandInMesh;
use super::stand_in_plane::{DARK, Paint, TAIL, shade};

/// Generator names [`generator_mesh`] knows.
pub const GENERATORS: &[&str] = &["balloon"];

/// Gores around the balloon's envelope.
const GORES: usize = 12;

/// The envelope's profile rings from top to bottom, as `(y, radius)` about the vertical axis.
const RINGS: [(f32, f32); 8] = [
    (1.00, 0.00),
    (0.97, 0.22),
    (0.90, 0.38),
    (0.78, 0.48),
    (0.62, 0.50),
    (0.46, 0.44),
    (0.34, 0.30),
    (0.27, 0.12),
];

/// The light stripe: the grey ramp's bright end.
const CREAM: Paint = Paint {
    base: 32,
    dim: 20,
    bright: 31,
};

/// The basket: a small dark wicker box under the envelope.
const BASKET: Paint = Paint {
    base: 0,
    dim: 9,
    bright: 13,
};

/// The `name` generator's mesh in a unit box, or `None` when no generator has that name.
#[must_use]
pub fn generator_mesh(name: &str) -> Option<StandInMesh> {
    match name {
        "balloon" => Some(balloon()),
        _ => None,
    }
}

/// The balloon as an envelope, basket and four ropes, in a unit box.
fn balloon() -> StandInMesh {
    let mut mesh = StandInMesh::default();
    push_envelope(&mut mesh);
    cuboid(&mut mesh, [0.44, 0.00, 0.44], [0.56, 0.08, 0.56], BASKET);
    for x in [0.445, 0.545] {
        for z in [0.445, 0.545] {
            cuboid(&mut mesh, [x, 0.08, z], [x + 0.01, 0.27, z + 0.01], DARK);
        }
    }
    mesh
}

/// Appends the envelope's 12 gores and its bottom cap, gore `k` red when even and cream when odd.
fn push_envelope(mesh: &mut StandInMesh) {
    let ring = |k: usize, y: f32, radius: f32| -> [f32; 3] {
        let angle = core::f32::consts::TAU * k as f32 / GORES as f32;
        let (sin, cos) = angle.sin_cos();
        [0.5 + radius * cos, y, 0.5 + radius * sin]
    };
    let gores = || (0..GORES).zip((1..GORES).chain(core::iter::once(0)));
    for (&(back_y, back_radius), &(front_y, front_radius)) in RINGS.iter().zip(RINGS.iter().skip(1))
    {
        for (k, next) in gores() {
            let paint = if k.is_multiple_of(2) { TAIL } else { CREAM };
            let b0 = ring(k, back_y, back_radius);
            let b1 = ring(next, back_y, back_radius);
            let f0 = ring(k, front_y, front_radius);
            let f1 = ring(next, front_y, front_radius);
            if back_radius < f32::EPSILON {
                // The top ring is a point, so only the quad's lower triangle has area.
                tri(mesh, b0, f1, f0, paint);
            } else {
                tri(mesh, b0, b1, f1, paint);
                tri(mesh, b0, f1, f0, paint);
            }
        }
    }
    if let Some(&(cap_y, cap_radius)) = RINGS.last() {
        let centre = [0.5, cap_y, 0.5];
        for (k, next) in gores() {
            let paint = if k.is_multiple_of(2) { TAIL } else { CREAM };
            tri(
                mesh,
                centre,
                ring(k, cap_y, cap_radius),
                ring(next, cap_y, cap_radius),
                paint,
            );
        }
    }
}

/// Appends `a`-`b`-`c` wound outward, coloured on `paint` by its unit normal.
fn tri(mesh: &mut StandInMesh, a: [f32; 3], b: [f32; 3], c: [f32; 3], paint: Paint) {
    let [ax, ay, az] = a;
    let [bx, by, bz] = b;
    let [cx, cy, cz] = c;
    let [ux, uy, uz] = [bx - ax, by - ay, bz - az];
    let [vx, vy, vz] = [cx - ax, cy - ay, cz - az];
    let [nx, ny, nz] = [uy * vz - uz * vy, uz * vx - ux * vz, ux * vy - uy * vx];
    let len = (nx * nx + ny * ny + nz * nz).sqrt();
    let normal = [nx / len, ny / len, nz / len];
    mesh.triangles.push(([a, b, c], shade(normal, paint)));
}

/// Appends `corners` as two outward triangles on `paint`.
fn quad(mesh: &mut StandInMesh, [a, b, c, d]: [[f32; 3]; 4], paint: Paint) {
    tri(mesh, a, b, c, paint);
    tri(mesh, a, c, d, paint);
}

/// Appends the 12 outward triangles of the box `min..max` on `paint`.
fn cuboid(mesh: &mut StandInMesh, min: [f32; 3], max: [f32; 3], paint: Paint) {
    let [x0, y0, z0] = min;
    let [x1, y1, z1] = max;
    for corners in [
        [[x0, y0, z0], [x0, y0, z1], [x0, y1, z1], [x0, y1, z0]],
        [[x1, y0, z0], [x1, y1, z0], [x1, y1, z1], [x1, y0, z1]],
        [[x0, y0, z0], [x1, y0, z0], [x1, y0, z1], [x0, y0, z1]],
        [[x0, y1, z0], [x0, y1, z1], [x1, y1, z1], [x1, y1, z0]],
        [[x0, y0, z0], [x0, y1, z0], [x1, y1, z0], [x1, y0, z0]],
        [[x0, y0, z1], [x1, y0, z1], [x1, y1, z1], [x0, y1, z1]],
    ] {
        quad(mesh, corners, paint);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_generator_gives_a_mesh_in_the_unit_box() {
        for &name in GENERATORS {
            let mesh = generator_mesh(name).expect("a known generator has a mesh");
            assert!(
                mesh.triangles.len() >= 100,
                "{name} has at least 100 triangles"
            );
            assert_eq!(mesh.yaw_quarters, 0, "{name} has no yaw quarters");
            for (corners, _) in &mesh.triangles {
                for corner in corners {
                    for value in corner {
                        assert!(
                            (-1e-5..=1.0 + 1e-5).contains(value),
                            "{name}: {corner:?} lies in the unit box"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn an_unknown_generator_has_no_mesh() {
        assert!(generator_mesh("nope").is_none());
    }

    #[test]
    fn every_balloon_triangle_has_area() {
        let mesh = generator_mesh("balloon").expect("balloon");
        for (corners, _) in &mesh.triangles {
            let [a, b, c] = *corners;
            let [ax, ay, az] = a;
            let [bx, by, bz] = b;
            let [cx, cy, cz] = c;
            let [ux, uy, uz] = [bx - ax, by - ay, bz - az];
            let [vx, vy, vz] = [cx - ax, cy - ay, cz - az];
            let [nx, ny, nz] = [uy * vz - uz * vy, uz * vx - ux * vz, ux * vy - uy * vx];
            let area = nx * nx + ny * ny + nz * nz;
            assert!(area > 0.0, "{corners:?} has nonzero area");
        }
    }
}
