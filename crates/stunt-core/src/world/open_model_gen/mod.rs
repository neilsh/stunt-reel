//! Clean-room procedural open-model meshes by generator name (issue #1863), authored in a unit box; no game geometry.
//!
//! **Soft-frozen** (ADR 0072): only a data-only rebinding to an existing generator or a narrow
//! defect fix that leaves its other users unchanged is allowed, plus a ground mark
//! ([`GroundKind`](crate::contracts::shape::GroundKind)) or a night-gated glow
//! ([`EmissiveMaterial::night`](crate::contracts::shape::EmissiveMaterial::night)) on faces a
//! generator already paints; neither changes geometry, colour or row, and the glow changes no day
//! frame. Add no new generators, families or changed shapes here.
//! All new procedural generators and reusable parts go in `crates/stunt-gen/`
//! (`data/open/packs/stunt-gen/`) per `docs/adr/0072-new-procedural-open-models-consolidate-in-stunt-gen.md`.
//! Legacy families may be deleted only after running the Legacy Deletion Pack-Compatibility
//! Checklist across default, `stunt-gen`, `generated`, and affected alternate pack orders.

mod flat_plan;
mod geometry;
mod letters;
mod scenery_ship;

use super::open_model::{OpenModelMesh, crease_normals};
use super::open_model_plane::{Paint, shade};
pub use flat_plan::{GLYPHS, Glyph};
pub(super) use geometry::hexahedron;
pub use letters::LETTER_NAMES;

/// Generator names [`generator_mesh`] knows, besides the `person:<pose>:<colour>` family and [`LETTER_NAMES`] (`PERSON_POSES`, `PERSON_COLOURS`).
pub const GENERATORS: &[&str] = &[
    "wireframe",
    "ship:stern:0",
    "ship:deck:narrow",
    "ship:deck:taper",
    "ship:bow:thin",
    "ship:stern:thin",
    "ship:bow:1",
    "ship:deck:flare",
    "ship:deck:wide",
    "ship:deck:end",
    "ship:island:0",
    "ship:island:wedge",
    "ship:island:tall",
    "ship:island:block",
    "ship:hull:boat",
    "ship:bow:thin:z",
    "ship:deck:end:t",
    "ship:deck:taper:z",
    "ship:island:block:t",
    "ship:island:tall:t",
    "ship:island:wedge:t",
    "ship:stern:thin:z",
    "ship:deck:narrow:z",
    "ship:hull:boat:z",
    "ship:island:0:z",
    "ship:stern:0:z",
];

/// A plain building's walls: the grey ramp.
const WALL_GREY: Paint = Paint {
    base: 32,
    dim: 6,
    bright: 24,
};

/// A church's walls: the light end of the grey ramp.
const WALL_WHITE: Paint = Paint {
    base: 48,
    dim: 4,
    bright: 15,
};

/// A dark roof: the shadow ramp.
const ROOF_DARK: Paint = Paint {
    base: 0,
    dim: 5,
    bright: 11,
};

/// The olive ramp's middle levels.
const HANGAR_OLIVE: Paint = Paint {
    base: 96,
    dim: 6,
    bright: 16,
};

/// The `name` generator's mesh in a unit box, or `None` when no generator has that name.
#[must_use]
pub fn generator_mesh(name: &str) -> Option<OpenModelMesh> {
    let mut mesh = generated_mesh(name)?;
    if name.starts_with("person:") {
        mesh.corner_normals = crease_normals(&mesh, MODEL_CREASE_DEG);
    }
    Some(mesh)
}

/// The crease angle a generated model's corners round within, in degrees (#1994).
const MODEL_CREASE_DEG: f32 = 40.0;

fn generated_mesh(name: &str) -> Option<OpenModelMesh> {
    if name.starts_with("letter:") {
        return letters::mesh(name);
    }
    match name {
        "wireframe" => Some(wireframe()),
        _ => scenery_ship::mesh(name).or_else(|| super::open_model_person::person_mesh(name)),
    }
}

/// Half the thickness of a [`wireframe`] edge, as a share of the unit box.
const WIRE_HALF: f32 = 0.015;

/// The unit box's 12 edges as thin bars: what a shape with no data draws as, so it marks the
/// place without standing in for a form nobody knows.
fn wireframe() -> OpenModelMesh {
    let mut mesh = OpenModelMesh::default();
    let (lo, hi) = (WIRE_HALF * 2.0, 1.0 - WIRE_HALF * 2.0);
    for a in [0.0, hi] {
        for b in [0.0, hi] {
            let (a1, b1) = (a + lo, b + lo);
            cuboid(&mut mesh, [0.0, a, b], [1.0, a1, b1], WALL_WHITE);
            cuboid(&mut mesh, [a, 0.0, b], [a1, 1.0, b1], WALL_WHITE);
            cuboid(&mut mesh, [a, b, 0.0], [a1, b1, 1.0], WALL_WHITE);
        }
    }
    mesh
}

/// The squared area of `a`-`b`-`c`: zero when the corners are collinear.
pub(super) fn area_squared([a, b, c]: [[f32; 3]; 3]) -> f32 {
    let [ax, ay, az] = a;
    let [bx, by, bz] = b;
    let [cx, cy, cz] = c;
    let [ux, uy, uz] = [bx - ax, by - ay, bz - az];
    let [vx, vy, vz] = [cx - ax, cy - ay, cz - az];
    let [nx, ny, nz] = [uy * vz - uz * vy, uz * vx - ux * vz, ux * vy - uy * vx];
    nx * nx + ny * ny + nz * nz
}

/// Appends `a`-`b`-`c` wound outward, coloured on `paint` by its unit normal.
pub(super) fn tri(mesh: &mut OpenModelMesh, a: [f32; 3], b: [f32; 3], c: [f32; 3], paint: Paint) {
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
pub(super) fn quad(mesh: &mut OpenModelMesh, corners: [[f32; 3]; 4], paint: Paint) {
    let [a, b, c, d] = corners;
    for [x, y, z] in [[a, b, c], [a, c, d]] {
        if area_squared([x, y, z]) > 0.0 {
            tri(mesh, x, y, z, paint);
        }
    }
}

/// Appends the 12 outward triangles of the box `min..max` on `paint`.
pub(super) fn cuboid(mesh: &mut OpenModelMesh, min: [f32; 3], max: [f32; 3], paint: Paint) {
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
        for &name in GENERATORS.iter().chain(LETTER_NAMES) {
            let mesh = generator_mesh(name).expect("a known generator has a mesh");
            assert!(
                mesh.triangles.len() >= 12,
                "{name} has at least a box's 12 triangles"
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
        for &name in GENERATORS.iter().chain(LETTER_NAMES) {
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

        for &name in GENERATORS.iter().chain(LETTER_NAMES) {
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
