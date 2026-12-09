//! Generators for the standing stones of issue #2119: weathered sarsens: uprights that taper, lean and
//! bulge unevenly under a lintel spanning `x`, each a clean-room mesh in a square unit footprint (a tie counts as long in `x`)
//! standing on `y = 0`.

use super::{OpenModelMesh, Paint, quad};

/// Weathered stone: the grey ramp's darker levels.
const STONE: Paint = Paint {
    base: 32,
    dim: 2,
    bright: 10,
};

/// Lichen-pale grey on the upper courses, a few levels up the same ramp.
const LICHEN: Paint = Paint {
    base: 36,
    dim: 2,
    bright: 10,
};

/// Height of the uprights' tops, where the lintel sits.
const LINTEL_LOW: f32 = 0.82;

/// The mesh for the standing-stone generator `name`, or `None` for another name.
pub(super) fn mesh(name: &str) -> Option<OpenModelMesh> {
    let mut mesh = OpenModelMesh::default();
    match name {
        "stonehenge:trilithon" => {
            upright(&mut mesh, 0.0, 0.36, 1.0);
            upright(&mut mesh, 0.64, 1.0, 2.0);
            lintel(&mut mesh, 0.0, 1.0, 3.0);
        }
        "stonehenge:row" => {
            for (x0, x1, seed) in [(0.0, 0.16, 4.0), (0.3, 0.46, 5.0), (0.6, 0.76, 6.0)] {
                upright(&mut mesh, x0, x1, seed);
            }
            lintel(&mut mesh, 0.0, 0.76, 8.0);
            // The fallen stone lying at the end of the row.
            slab(&mut mesh, [0.88, 0.0, 0.25], [1.0, 0.45, 0.75], 9.0);
        }
        _ => return None,
    }
    Some(mesh)
}

/// A deterministic value in `-1..1` for a `seed` and a lattice point `n` (both small floats).
fn jitter(seed: f32, n: f32) -> f32 {
    let x = (seed * 12.9898 + n * 78.233).sin() * 43_758.547;
    (x - x.floor()).mul_add(2.0, -1.0)
}

/// Appends an irregular sarsen on `x0..x1` up to the lintel: four rings of uneven corners that
/// taper, lean a little and bulge near mid-height, the upper course in lichen grey.
fn upright(mesh: &mut OpenModelMesh, x0: f32, x1: f32, seed: f32) {
    let width = x1 - x0;
    let lean = [jitter(seed, 90.0) * 0.03, jitter(seed, 91.0) * 0.03];
    // Height, and how hard weathering bites: never the foot or the seat of the lintel.
    let levels = [(0.0, 0.0), (0.3, 1.0), (0.62, 1.0), (LINTEL_LOW, 0.0)];
    let rings: Vec<[[f32; 3]; 4]> = levels
        .iter()
        .zip([0.0f32, 8.0, 16.0, 24.0])
        .map(|(&(y, bite), base)| {
            let t = y / LINTEL_LOW;
            let inset = 0.1 * t * width;
            let wear = 0.06 * width * bite;
            let corner = |c: f32, cx: f32, cz: f32| -> [f32; 3] {
                let n = base + c * 2.0;
                [
                    (cx + lean[0] * t + jitter(seed, n) * wear).clamp(0.0, 1.0),
                    y,
                    (cz + lean[1] * t + jitter(seed, n + 1.0) * wear).clamp(0.0, 1.0),
                ]
            };
            [
                corner(0.0, x0 + inset, inset + 0.02),
                corner(1.0, x1 - inset, inset + 0.02),
                corner(2.0, x1 - inset, 0.98 - inset),
                corner(3.0, x0 + inset, 0.98 - inset),
            ]
        })
        .collect();
    stack(mesh, &rings);
}

/// Appends the lintel over `x0..x1`: a rough slab seated slightly into the uprights, as if on
/// tenons.
fn lintel(mesh: &mut OpenModelMesh, x0: f32, x1: f32, seed: f32) {
    slab(mesh, [x0, LINTEL_LOW - 0.04, 0.15], [x1, 1.0, 0.85], seed);
}

/// Appends a rough slab `min..max`: a box with every corner nudged and a lichen top.
fn slab(mesh: &mut OpenModelMesh, min: [f32; 3], max: [f32; 3], seed: f32) {
    let amount_x = 0.04 * (max[0] - min[0]).min(0.4);
    let amount_z = 0.04 * (max[2] - min[2]).min(0.4);
    let rings = [(min[1], 0.0f32), (max[1], 4.0)].map(|(y, base)| {
        let corner = |c: f32, x: f32, z: f32| -> [f32; 3] {
            let n = base + c;
            let sag = if base > 0.0 {
                jitter(seed, n + 40.0) * 0.015
            } else {
                0.0
            };
            [
                (x + jitter(seed, n * 3.0) * amount_x).clamp(0.0, 1.0),
                (y + sag).clamp(0.0, 1.0),
                (z + jitter(seed, n * 3.0 + 2.0) * amount_z).clamp(0.0, 1.0),
            ]
        };
        [
            corner(0.0, min[0], min[2]),
            corner(1.0, max[0], min[2]),
            corner(2.0, max[0], max[2]),
            corner(3.0, min[0], max[2]),
        ]
    });
    stack(mesh, &rings);
}

/// Appends a closed stack of four-corner rings, bottom to top, each running `x0z0`, `x1z0`,
/// `x1z1`, `x0z1`; the last course and the top are lichen grey.
fn stack(mesh: &mut OpenModelMesh, rings: &[[[f32; 3]; 4]]) {
    let last = rings.len().saturating_sub(2);
    for (course, (lo, hi)) in rings.iter().zip(rings.iter().skip(1)).enumerate() {
        let paint = if course == last { LICHEN } else { STONE };
        for (((&a, &a_next), &b), &b_next) in lo
            .iter()
            .zip(lo.iter().cycle().skip(1))
            .zip(hi)
            .zip(hi.iter().cycle().skip(1))
        {
            quad(mesh, [a, b, b_next, a_next], paint);
        }
    }
    if let (Some(&[a, b, c, d]), Some(&[e, f, g, h])) = (rings.first(), rings.last()) {
        quad(mesh, [a, b, c, d], STONE);
        quad(mesh, [e, h, g, f], LICHEN);
    }
}
