//! Generators for the tunnel walls, blocks, wing walls and portals of issue #2344 and the short overpass beside them,
//! each a clean-room mesh in a unit box on `y = 0`, read from pictures of the game's shapes (no geometry).
//!
//! Mouths and bores face `±x` unless named otherwise, as `tunnel:portal` does: the rows turn them with `yaw`.

use super::{OpenModelMesh, Paint, cuboid, hexahedron};

/// The stone tunnel walls' dark grey: the grey ramp's lower levels, which the island palette turns slate.
const SLATE: Paint = Paint {
    base: 32,
    dim: 2,
    bright: 8,
};

/// The pink-brown of the stepped tunnel blocks and the overpass abutments: the brick ramp's darker half, which the
/// island palette turns a warm brown (it has no muted pink).
const PINK: Paint = Paint {
    base: 144,
    dim: 1,
    bright: 5,
};

/// The olive-brown rock of the cutting's wing walls, as `tunnel:portal` paints it.
const ROCK: Paint = Paint {
    base: 64,
    dim: 2,
    bright: 12,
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
const NAMES: &[&str] = &[
    "tunnel:wall:slate:1",
    "tunnel:wall:slate:3:bent",
    "tunnel:block",
    "tunnel:booth",
    "tunnel:wing",
    "tunnel:portal:arched",
    "bridge:overpass",
];

/// The mesh for the tunnel generator `name`, or `None` for another name.
pub(super) fn mesh(name: &str) -> Option<OpenModelMesh> {
    match name {
        "tunnel:block" => Some(block()),
        "tunnel:booth" => Some(booth()),
        "tunnel:wing" => Some(wing()),
        "tunnel:portal:arched" => Some(portal_arched()),
        "bridge:overpass" => Some(overpass()),
        _ => {
            let rest = name.strip_prefix("tunnel:wall:")?;
            let mut parts = rest.split(':');
            let paint = match parts.next()? {
                "slate" => SLATE,
                _ => return None,
            };
            let openings = parts
                .next()?
                .parse::<u8>()
                .ok()
                .filter(|n| (1..=3).contains(n))?;
            let bent = match parts.next() {
                None => false,
                Some("bent") => true,
                Some(_) => return None,
            };
            if parts.next().is_some() {
                return None;
            }
            Some(wall(paint, openings, bent))
        }
    }
}

/// A wall across `z`, filling `x`, with `openings` evenly spaced flat-topped openings through it along
/// `x`; when `bent`, its three thirds along `z` step across `x` in plan, as the game's curving arcade 0x07D3 does.
fn wall(paint: Paint, openings: u8, bent: bool) -> OpenModelMesh {
    let mut mesh = OpenModelMesh::default();
    let n = f32::from(openings);
    // One tall opening reaches most of the way up; a row of them stays lower, as an arcade's do.
    let top = if openings == 1 { 0.85 } else { 0.62 };
    // The opening's share of each bay.
    let gap = if openings == 1 { 0.4 } else { 0.5 };
    // The wall's centre line in plan: straight, or three thirds stepping across `x`.
    let centre = |z: f32| -> f32 {
        if !bent {
            return 0.5;
        }
        match z {
            z if z <= 1.0 / 3.0 => 0.15,
            z if z <= 2.0 / 3.0 => 0.15 + 0.7 * (z - 1.0 / 3.0) * 3.0,
            _ => 0.85,
        }
    };
    let half = if bent { 0.15 } else { 0.5 };
    let mut piece = |z0: f32, z1: f32, y0: f32, y1: f32| {
        hexahedron(
            &mut mesh,
            |i, j, k| {
                let z = if k { z1 } else { z0 };
                let x = centre(z) + if i { half } else { -half };
                [x, if j { y1 } else { y0 }, z]
            },
            paint,
        );
    };
    // Piers between the openings run full height; lintels span the openings above `top`.
    let mut pier_start = 0.0f32;
    let mut runs = Vec::new();
    for bay in 0..openings {
        let b0 = f32::from(bay) / n;
        let b1 = (f32::from(bay) + 1.0) / n;
        let side = (b1 - b0) * (1.0 - gap) / 2.0;
        runs.push((pier_start, b0 + side, 0.0));
        runs.push((b0 + side, b1 - side, top));
        pier_start = b1 - side;
    }
    runs.push((pier_start, 1.0, 0.0));
    for (z0, z1, low) in runs {
        // Split where the wall bends, so each piece stays straight.
        for (a, b) in split_at_bends(z0, z1, bent) {
            piece(a, b, low, 1.0);
        }
    }
    mesh
}

/// `z0..z1` cut where a bent wall turns, so each piece follows one straight run.
fn split_at_bends(z0: f32, z1: f32, bent: bool) -> Vec<(f32, f32)> {
    let mut cuts = vec![z0];
    if bent {
        cuts.extend(
            [1.0 / 3.0, 2.0 / 3.0]
                .into_iter()
                .filter(|&b| b > z0 + 1e-4 && b < z1 - 1e-4),
        );
    }
    cuts.push(z1);
    cuts.iter()
        .zip(cuts.iter().skip(1))
        .map(|(&a, &b)| (a, b))
        .collect()
}

/// The stepped tunnel block's step height, the floor of its mouth, and its mouth's top.
const STEP: f32 = 0.55;
const MOUTH_TOP: f32 = 0.9;
/// The mouth's sides across `z`.
const MOUTH_SIDES: (f32, f32) = (0.3, 0.7);
/// Where the tall part's face stands along `x`, and where the mouth's dark back wall is: the mouth runs back just
/// over half the block's depth clear to the back wall's face, nearly all of the tall part's (Neil's choice on issue
/// #2344).
const FACE: f32 = 0.45;
const MOUTH_BACK: f32 = 0.99;

/// A pink-brown block, its back (`x` 0.45 to 1) full height and its front a low step, with a deep dark mouth
/// going into the tall face above the step: a closed tunnel stub, its lining darkening to the back.
fn block() -> OpenModelMesh {
    let mut mesh = OpenModelMesh::default();
    let (left, right) = MOUTH_SIDES;
    // The step.
    cuboid(&mut mesh, [0.0, 0.0, 0.0], [FACE, STEP, 1.0], PINK);
    // The tall part around the mouth.
    cuboid(&mut mesh, [FACE, 0.0, 0.0], [1.0, 1.0, left], PINK);
    cuboid(&mut mesh, [FACE, 0.0, right], [1.0, 1.0, 1.0], PINK);
    cuboid(&mut mesh, [FACE, 0.0, left], [1.0, STEP, right], PINK);
    cuboid(&mut mesh, [FACE, MOUTH_TOP, left], [1.0, 1.0, right], PINK);
    cuboid(
        &mut mesh,
        [MOUTH_BACK, STEP, left],
        [1.0, MOUTH_TOP, right],
        PINK,
    );
    line_mouth(
        &mut mesh,
        (FACE, MOUTH_BACK),
        (left, right),
        (STEP, MOUTH_TOP),
    );
    mesh
}

/// A small pink booth with a sloped roof and a small dark mouth high on its front: the tunnel block 0x0643, its mouth
/// closed about 0.3 in.
fn booth() -> OpenModelMesh {
    let mut mesh = OpenModelMesh::default();
    let roof = |x: f32| 0.50 + 0.45 * x;
    // A box whose top follows the roof line, 0.50 high at the front and 0.95 at the back.
    let sloped = |mesh: &mut OpenModelMesh, x0: f32, x1: f32, z0: f32, z1: f32, y0: f32| {
        hexahedron(
            mesh,
            |i, j, k| {
                let x = if i { x1 } else { x0 };
                let z = if k { z1 } else { z0 };
                [x, if j { roof(x) } else { y0 }, z]
            },
            PINK,
        );
    };
    // The piers beside the window, the sill under it and the head over it, then the solid behind the mouth.
    sloped(&mut mesh, 0.0, 1.0, 0.0, 0.34, 0.0);
    sloped(&mut mesh, 0.0, 1.0, 0.66, 1.0, 0.0);
    cuboid(&mut mesh, [0.0, 0.0, 0.34], [1.0, 0.22, 0.66], PINK);
    sloped(&mut mesh, 0.0, 1.0, 0.34, 0.66, 0.44);
    cuboid(&mut mesh, [0.30, 0.22, 0.34], [1.0, 0.44, 0.66], PINK);
    line_mouth(&mut mesh, (0.0, 0.30), (0.34, 0.66), (0.22, 0.44));
    mesh
}

/// Appends the dark lining of a mouth running along `x` over `x0..x1` (its open end at `x0`), between `z0..z1` and
/// `y0..y1`: thin walls, floor and roof that darken band by band toward `x1`, and a black back wall there.
fn line_mouth(
    mesh: &mut OpenModelMesh,
    (x0, x1): (f32, f32),
    (z0, z1): (f32, f32),
    (y0, y1): (f32, f32),
) {
    let band = (x1 - LINER - x0) / f32::from(DEPTH_STEPS);
    for step in 0..DEPTH_STEPS {
        let a = x0 + band * f32::from(step);
        let b = a + band;
        let paint = lining(step);
        cuboid(mesh, [a, y0, z0], [b, y1, z0 + LINER], paint);
        cuboid(mesh, [a, y0, z1 - LINER], [b, y1, z1], paint);
        cuboid(
            mesh,
            [a, y0, z0 + LINER],
            [b, y0 + LINER, z1 - LINER],
            paint,
        );
        cuboid(
            mesh,
            [a, y1 - LINER, z0 + LINER],
            [b, y1, z1 - LINER],
            paint,
        );
    }
    cuboid(
        mesh,
        [x1 - LINER, y0, z0],
        [x1, y1, z1],
        lining(DEPTH_STEPS),
    );
}

/// One rock wing wall of a cutting: a panel running along `x`, slanted across `z` in plan, its top falling from the
/// full height at `x = 0` to a little under half at `x = 1`.
fn wing() -> OpenModelMesh {
    let mut mesh = OpenModelMesh::default();
    hexahedron(
        &mut mesh,
        |i, j, k| {
            let x = if i { 1.0 } else { 0.0 };
            let near = if i { 0.0 } else { 0.7 };
            let z = if k { near + 0.3 } else { near };
            let y = if j { 1.0 - 0.55 * x } else { 0.0 };
            [x, y, z]
        },
        ROCK,
    );
    mesh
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

    #[test]
    fn the_wall_takes_one_to_three_openings_and_nothing_else() {
        for name in [
            "tunnel:wall:slate:1",
            "tunnel:wall:slate:2",
            "tunnel:wall:slate:3:bent",
        ] {
            assert!(mesh(name).is_some(), "{name} is a wall");
        }
        for name in [
            "tunnel:wall:slate:0",
            "tunnel:wall:slate:4",
            "tunnel:wall:mauve:1",
            "tunnel:wall:slate:1:curved",
            "tunnel:wall:slate:1:bent:x",
            "tunnel:wall:slate",
        ] {
            assert!(mesh(name).is_none(), "{name} is not a wall");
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

    #[test]
    fn the_blocks_mouth_is_closed_but_deep() {
        let mesh = block();
        // Looking in along `x` at the mouth's middle, the nearest face is closed and stands most of the tall
        // part's depth in.
        let nearest = covering(&mesh, (2, 1), (0.5, 0.7))
            .map(|t| t[0][0])
            .fold(f32::INFINITY, f32::min);
        assert!(nearest < 1.0, "the mouth is closed");
        assert!(
            nearest - FACE > 0.51,
            "the mouth is {} deep",
            nearest - FACE
        );
    }

    #[test]
    fn the_booths_mouth_is_high_small_and_closed() {
        let mesh = booth();
        // Looking in along `x` through the window, the nearest face is the dark back of the mouth, about 0.3 in.
        let nearest = covering(&mesh, (2, 1), (0.5, 0.33))
            .map(|t| t[0][0])
            .fold(f32::INFINITY, f32::min);
        assert!(nearest > 0.2, "the mouth's back is {nearest} in");
        assert!(nearest < 0.31, "the mouth's back is {nearest} in");
    }
}
