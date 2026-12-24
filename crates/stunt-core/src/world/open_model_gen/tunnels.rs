//! Generators for the arched tunnel portal of issue #2344 and the short overpass beside it,
//! each a clean-room mesh in a unit box on `y = 0`, read from pictures of the game's shapes (no geometry).
//!
//! Mouths and bores face `±x` unless named otherwise: the rows turn them with `yaw`.

use super::{OpenModelMesh, Paint, cuboid, hexahedron};

/// The pink-brown of the overpass abutments: the brick ramp's darker half, which the
/// island palette turns a warm brown (it has no muted pink).
const PINK: Paint = Paint {
    base: 144,
    dim: 1,
    bright: 5,
};

/// The arched portal's pale stone: the grey ramp's upper levels.
const STONE: Paint = Paint {
    base: 32,
    dim: 8,
    bright: 14,
};

/// The overpass deck's fascia: the red ramp's dark end.
const FASCIA: Paint = Paint {
    base: 16,
    dim: 1,
    bright: 4,
};

/// The overpass deck's road: the grey ramp, as the other bridge decks.
const ROAD: Paint = Paint {
    base: 32,
    dim: 2,
    bright: 10,
};

/// The dark of a tunnel's lining at `step` of [`DEPTH_STEPS`] in from the mouth: the black end of the grey ramp at
/// `base` 0, two levels darker each step so the back of the mouth is black.
fn lining(step: u8) -> Paint {
    let level = DEPTH_STEPS
        .saturating_sub(step)
        .saturating_sub(1)
        .saturating_mul(2);
    Paint {
        base: 0,
        dim: level,
        bright: level.saturating_add(1),
    }
}

/// How many bands a tunnel's lining darkens over, from the mouth in.
const DEPTH_STEPS: u8 = 4;

/// The lining's thickness, a share of the box.
const LINER: f32 = 0.02;

/// The generator names this module knows.
#[cfg(test)]
const NAMES: &[&str] = &["tunnel:portal:arched", "bridge:overpass"];

/// The mesh for the tunnel generator `name`, or `None` for another name.
pub(super) fn mesh(name: &str) -> Option<OpenModelMesh> {
    match name {
        "tunnel:portal:arched" => Some(portal_arched()),
        "bridge:overpass" => Some(overpass()),
        _ => None,
    }
}

/// The arched portal's bore in the stone across `x`, to [`BORE_LOW`] over that width and to [`BORE_HIGH`] in a
/// narrower step, so its top steps like an arch; the [`LINER`]-thick lining leaves it clear from 0.3 to 0.7 up to
/// 0.5, and up to 0.6 in the step.
const BORE: (f32, f32) = (0.28, 0.72);
const BORE_LOW: f32 = 0.52;
const BORE_HIGH: f32 = 0.62;
/// The step's sides across `x`.
const BORE_STEP: (f32, f32) = (0.36, 0.64);
/// The portal face's foot along `z`, and how far it leans back by the top.
const FOOT: f32 = 1.0;
const LEAN: f32 = 0.4;

/// A pale stone portal facing `+z`: a block across `x` 0.2 to 0.8 whose face leans back, a bore through it along
/// `z` with a stepped top and a dark lining, and wing walls at both ends angled back in plan.
fn portal_arched() -> OpenModelMesh {
    let mut mesh = OpenModelMesh::default();
    let (left, right) = BORE;
    let (step_left, step_right) = BORE_STEP;
    let front = |y: f32| FOOT - LEAN * y;
    let slab = |mesh: &mut OpenModelMesh, x0: f32, x1: f32, y0: f32, y1: f32, paint: Paint| {
        hexahedron(
            mesh,
            |i, j, k| {
                let y = if j { y1 } else { y0 };
                [if i { x1 } else { x0 }, y, if k { front(y) } else { 0.0 }]
            },
            paint,
        );
    };
    slab(&mut mesh, 0.2, left, 0.0, 1.0, STONE);
    slab(&mut mesh, right, 0.8, 0.0, 1.0, STONE);
    slab(&mut mesh, left, step_left, BORE_LOW, 1.0, STONE);
    slab(&mut mesh, step_right, right, BORE_LOW, 1.0, STONE);
    slab(&mut mesh, step_left, step_right, BORE_HIGH, 1.0, STONE);
    // The lining: thin dark sides and roofs, the bore left open end to end.
    let dark = lining(DEPTH_STEPS);
    slab(&mut mesh, left, left + LINER, 0.0, BORE_LOW, dark);
    slab(&mut mesh, right - LINER, right, 0.0, BORE_LOW, dark);
    slab(
        &mut mesh,
        left + LINER,
        step_left,
        BORE_LOW - LINER,
        BORE_LOW,
        dark,
    );
    slab(
        &mut mesh,
        step_right,
        right - LINER,
        BORE_LOW - LINER,
        BORE_LOW,
        dark,
    );
    slab(
        &mut mesh,
        step_left,
        step_left + LINER,
        BORE_LOW,
        BORE_HIGH,
        dark,
    );
    slab(
        &mut mesh,
        step_right - LINER,
        step_right,
        BORE_LOW,
        BORE_HIGH,
        dark,
    );
    slab(
        &mut mesh,
        step_left + LINER,
        step_right - LINER,
        BORE_HIGH - LINER,
        BORE_HIGH,
        dark,
    );
    // Wing walls: from the face's foot back toward the box's ends, their tops falling outward.
    for (inner, outer) in [(0.2f32, 0.0f32), (0.8, 1.0)] {
        hexahedron(
            &mut mesh,
            |i, j, k| {
                let t = if i { 1.0 } else { 0.0 };
                let x = inner + (outer - inner) * t;
                // The wall runs back from the face's foot to `z = 0.25` at its end, 0.15 thick.
                let z_face = 0.75f32.mul_add(-t, FOOT);
                let z = if k { z_face } else { z_face - 0.15 };
                let top = 0.75 - 0.2 * t;
                [x, if j { top } else { 0.0 }, z]
            },
            STONE,
        );
    }
    mesh
}

/// The overpass deck's underside and road.
const DECK: (f32, f32) = (0.7, 0.78);

/// A short overpass along `x`: a brick abutment at each end (the far one standing higher), a road deck between them
/// on a dark red fascia, and parapet posts at the abutments' corners.
fn overpass() -> OpenModelMesh {
    let mut mesh = OpenModelMesh::default();
    cuboid(&mut mesh, [0.0, 0.0, 0.0], [0.1, DECK.1, 1.0], PINK);
    cuboid(&mut mesh, [0.9, 0.0, 0.0], [1.0, 0.86, 1.0], PINK);
    cuboid(&mut mesh, [0.1, DECK.0, 0.25], [0.9, DECK.1, 0.3], FASCIA);
    cuboid(&mut mesh, [0.1, DECK.0, 0.7], [0.9, DECK.1, 0.75], FASCIA);
    cuboid(&mut mesh, [0.1, DECK.0, 0.3], [0.9, DECK.1, 0.7], ROAD);
    for (x0, x1, y0) in [(0.0, 0.1, DECK.1), (0.9, 1.0, 0.86)] {
        for (z0, z1) in [(0.0, 0.12), (0.88, 1.0)] {
            cuboid(&mut mesh, [x0, y0, z0], [x1, 1.0, z1], PINK);
        }
    }
    mesh
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_name_has_a_mesh() {
        for name in NAMES {
            assert!(mesh(name).is_some(), "{name} has a mesh");
        }
    }

    /// The triangles of `mesh` whose projection on axes `u` and `v` covers the point `(a, b)`: an edge-on
    /// triangle covers only the points on its line.
    fn covering(
        mesh: &OpenModelMesh,
        (u, v): (usize, usize),
        (a, b): (f32, f32),
    ) -> impl Iterator<Item = &[[f32; 3]; 3]> {
        mesh.triangles.iter().map(|(t, _)| t).filter(move |t| {
            let [p, q, r] = t.map(|c| (c[u], c[v]));
            let sign = |(x0, y0): (f32, f32), (x1, y1): (f32, f32)| {
                (x1 - x0) * (b - y0) - (y1 - y0) * (a - x0)
            };
            let d = [sign(p, q), sign(q, r), sign(r, p)];
            d.iter().all(|&s| s >= 0.0) || d.iter().all(|&s| s <= 0.0)
        })
    }

    #[test]
    fn the_arched_portal_is_open_along_z_and_no_smaller_than_the_old_portal() {
        let mesh = portal_arched();
        // The old portal's bore: 0.4 of the width by 0.5 of the height. Seen along `z`, nothing covers it.
        for x in [0.31, 0.4, 0.5, 0.6, 0.69] {
            for y in [0.05, 0.25, 0.49] {
                assert!(
                    covering(&mesh, (0, 1), (x, y)).next().is_none(),
                    "({x}, {y}) is open along z"
                );
            }
        }
        assert!(
            covering(&mesh, (0, 1), (0.5, 0.8)).next().is_some(),
            "stone stands over the bore"
        );
    }
}
