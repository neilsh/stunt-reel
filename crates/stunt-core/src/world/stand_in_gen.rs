//! Clean-room procedural stand-in meshes by generator name (issue #1863), authored in a unit box; no game geometry.

use super::stand_in::StandInMesh;
use super::stand_in_plane::{BODY, DARK, GLASS, Paint, TAIL, shade};

/// Generator names [`generator_mesh`] knows.
pub const GENERATORS: &[&str] = &["balloon", "paraglider", "boat", "bird"];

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

/// Canopy cells across the paraglider's span.
const CELLS: usize = 8;

/// The boat hull's cross-sections along `z`, as `(z, bottom half-width, top half-width)`.
const HULL_SECTIONS: [(f32, f32, f32); 4] = [
    (0.00, 0.30, 0.45),
    (0.60, 0.30, 0.48),
    (0.85, 0.15, 0.35),
    (1.00, 0.00, 0.02),
];

/// The bird's rings along `z`, as `(z, centre y, half-width, half-height)`.
const BIRD_RINGS: [(f32, f32, f32, f32); 5] = [
    (0.00, 0.50, 0.01, 0.01),
    (0.25, 0.50, 0.05, 0.06),
    (0.55, 0.50, 0.07, 0.09),
    (0.85, 0.52, 0.05, 0.06),
    (1.00, 0.53, 0.01, 0.01),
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

/// The boat's hull: the upper shadow ramp.
const HULL: Paint = Paint {
    base: 0,
    dim: 7,
    bright: 12,
};

/// The `name` generator's mesh in a unit box, or `None` when no generator has that name.
#[must_use]
pub fn generator_mesh(name: &str) -> Option<StandInMesh> {
    match name {
        "balloon" => Some(balloon()),
        "paraglider" => Some(paraglider()),
        "boat" => Some(boat()),
        "bird" => Some(bird()),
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

/// The paraglider as a two-tone canopy over a pilot, in a unit box.
fn paraglider() -> StandInMesh {
    let mut mesh = StandInMesh::default();
    for (i, next) in (0..CELLS).zip(1..=CELLS) {
        let x0 = i as f32 / CELLS as f32;
        let x1 = next as f32 / CELLS as f32;
        let paint = if i.is_multiple_of(2) { TAIL } else { CREAM };
        let centre = canopy_height(i);
        cuboid(
            &mut mesh,
            [x0, centre - 0.025, 0.30],
            [x1, centre + 0.025, 0.70],
            paint,
        );
    }
    for (x, cell) in [(0.20, 1), (0.40, 3), (0.60, 4), (0.80, 6)] {
        let bottom = canopy_height(cell) - 0.025;
        cuboid(
            &mut mesh,
            [x - 0.005, 0.12, 0.495],
            [x + 0.005, bottom, 0.505],
            DARK,
        );
    }
    cuboid(&mut mesh, [0.47, 0.0, 0.47], [0.53, 0.12, 0.53], BODY);
    mesh
}

/// The paraglider canopy's centre height over cell `i`.
fn canopy_height(i: usize) -> f32 {
    0.80 + 0.15 * (core::f32::consts::PI * (i as f32 + 0.5) / CELLS as f32).sin()
}

/// The boat as a cream-decked hull, a cabin and a roof, in a unit box.
fn boat() -> StandInMesh {
    let mut mesh = StandInMesh::default();
    let rings = HULL_SECTIONS.map(hull_ring);
    loft(&mut mesh, &rings, HULL, CREAM, HULL);
    cuboid(&mut mesh, [0.25, 0.35, 0.15], [0.75, 0.75, 0.50], CREAM);
    cuboid(&mut mesh, [0.24, 0.58, 0.20], [0.76, 0.66, 0.45], GLASS);
    cuboid(&mut mesh, [0.22, 0.75, 0.12], [0.78, 0.80, 0.53], TAIL);
    mesh
}

/// The four corners of a hull cross-section, counter-clockwise about `+z`.
fn hull_ring((z, bottom, top): (f32, f32, f32)) -> [[f32; 3]; 4] {
    [
        [0.5 - bottom, 0.0, z],
        [0.5 + bottom, 0.0, z],
        [0.5 + top, 0.35, z],
        [0.5 - top, 0.35, z],
    ]
}

/// The bird as a lofted body with spread wings, a tail and a beak, in a unit box.
fn bird() -> StandInMesh {
    let mut mesh = StandInMesh::default();
    let rings = BIRD_RINGS.map(bird_ring);
    loft(&mut mesh, &rings, BODY, BODY, BODY);
    cuboid(&mut mesh, [0.0, 0.50, 0.40], [0.45, 0.53, 0.65], BODY);
    cuboid(&mut mesh, [0.55, 0.50, 0.40], [1.0, 0.53, 0.65], BODY);
    cuboid(&mut mesh, [0.40, 0.49, 0.0], [0.60, 0.51, 0.15], BODY);
    cuboid(&mut mesh, [0.49, 0.51, 0.95], [0.51, 0.53, 1.0], BASKET);
    mesh
}

/// The four corners of a bird cross-section, counter-clockwise about `+z`.
fn bird_ring((z, y, half_width, half_height): (f32, f32, f32, f32)) -> [[f32; 3]; 4] {
    [
        [0.5 - half_width, y - half_height, z],
        [0.5 + half_width, y - half_height, z],
        [0.5 + half_width, y + half_height, z],
        [0.5 - half_width, y + half_height, z],
    ]
}

/// Appends a closed loft through `rings`, each four corners counter-clockwise about `+z`: sides
/// on `side`, top on `top`, and both ends on `end`.
fn loft(mesh: &mut StandInMesh, rings: &[[[f32; 3]; 4]], side: Paint, top: Paint, end: Paint) {
    for (back, front) in rings.iter().zip(rings.iter().skip(1)) {
        for (i, (((&b, &b_next), &f), &f_next)) in back
            .iter()
            .zip(back.iter().cycle().skip(1))
            .zip(front)
            .zip(front.iter().cycle().skip(1))
            .enumerate()
        {
            let paint = if i == 2 { top } else { side };
            quad(mesh, [b, b_next, f_next, f], paint);
        }
    }
    if let (Some(&[fbl, fbr, ftr, ftl]), Some(&[lbl, lbr, ltr, ltl])) =
        (rings.first(), rings.last())
    {
        quad(mesh, [fbl, ftl, ftr, fbr], end);
        quad(mesh, [lbl, lbr, ltr, ltl], end);
    }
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

/// The squared area of `a`-`b`-`c`: zero when the corners are collinear.
fn area_squared([a, b, c]: [[f32; 3]; 3]) -> f32 {
    let [ax, ay, az] = a;
    let [bx, by, bz] = b;
    let [cx, cy, cz] = c;
    let [ux, uy, uz] = [bx - ax, by - ay, bz - az];
    let [vx, vy, vz] = [cx - ax, cy - ay, cz - az];
    let [nx, ny, nz] = [uy * vz - uz * vy, uz * vx - ux * vz, ux * vy - uy * vx];
    nx * nx + ny * ny + nz * nz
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

/// Appends the nonzero-area triangles of `corners` on `paint`.
fn quad(mesh: &mut StandInMesh, corners: [[f32; 3]; 4], paint: Paint) {
    let [a, b, c, d] = corners;
    for [x, y, z] in [[a, b, c], [a, c, d]] {
        if area_squared([x, y, z]) > 0.0 {
            tri(mesh, x, y, z, paint);
        }
    }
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
                mesh.triangles.len() >= 40,
                "{name} has at least 40 triangles; the boat and bird have fewer than 100"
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
    fn every_generator_triangle_has_area() {
        for &name in GENERATORS {
            let mesh = generator_mesh(name).expect("a known generator has a mesh");
            for (corners, _) in &mesh.triangles {
                assert!(
                    area_squared(*corners) > 0.0,
                    "{name}: {corners:?} has nonzero area"
                );
            }
        }
    }

    #[test]
    fn every_generator_is_closed() {
        use std::collections::BTreeMap;

        for &name in GENERATORS {
            let mesh = generator_mesh(name).expect("a known generator has a mesh");
            let mut edges = BTreeMap::new();
            for (corners, _) in &mesh.triangles {
                let [a, b, c] = *corners;
                let [a, b, c] = [round_corner(a), round_corner(b), round_corner(c)];
                for (start, end) in [(a, b), (b, c), (c, a)] {
                    let edge = if start < end {
                        (start, end)
                    } else {
                        (end, start)
                    };
                    let count = edges.entry(edge).or_insert(0u32);
                    *count = count.saturating_add(1);
                }
            }
            for (edge, count) in edges {
                assert!(
                    count.is_multiple_of(2),
                    "{name}: edge {edge:?} borders {count} triangles"
                );
            }
        }
    }

    /// `corner` on the 1e-4 grid, as an integer triple.
    #[expect(
        clippy::cast_possible_truncation,
        reason = "a unit-box coordinate times 1e4 rounds into an i32"
    )]
    fn round_corner(corner: [f32; 3]) -> [i32; 3] {
        corner.map(|value| (value * 10_000.0).round() as i32)
    }
}
