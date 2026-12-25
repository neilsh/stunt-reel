//! Dodger Stadium and the Rose Bowl (#2883).

use super::{add, add_box, add_outline_tier, ellipse, loop_at, upright};
use crate::parts::mark::{On, mark, rect};
use crate::prelude::*;
use crate::solid::strip;

/// Warm pale stucco: snaps outside the grey ramp, where the modern look paints a window grid.
const STUCCO: Colour = Colour::hex(0xd0_c0_b0);

/// Cool concrete for walkways and posts, outside the grey ramp too.
const CONCRETE: Colour = Colour::hex(0xa8_ac_c0);

/// Chalk for field lines and bases.
const CHALK: Colour = Colour::hex(0xe8_e0_c8);

/// The Dodger Stadium's dark blue outfield wall and deck fronts.
const DODGER_BLUE: Colour = Colour::hex(0x30_48_78);

/// The ballpark's deck colours, from the field level up: yellow, light orange, then a light
/// and a darker blue, since the island palette has no turquoise (it draws one as grass green).
const DECKS: [Colour; 4] = [
    Colour::hex(0xe8_c8_58),
    Colour::hex(0xe0_98_58),
    swatch::BLUE,
    swatch::DARK_BLUE,
];

/// Infield and warning-track clay.
const CLAY: Colour = Colour::hex(0xa8_70_48);

/// Rose-red seats, lower and upper.
const ROSE: [Colour; 2] = [Colour::hex(0xa0_38_40), Colour::hex(0x80_28_34)];

/// The grandstand's plan right of the axis, from behind home plate out to the foul pole:
/// each station is its front (`[x, z]` shares) and its back.
const STAND: [[[f32; 2]; 2]; 6] = [
    [[0.500, 0.146], [0.500, 0.000]],
    [[0.543, 0.185], [0.600, 0.013]],
    [[0.577, 0.243], [0.684, 0.106]],
    [[0.672, 0.364], [0.777, 0.226]],
    [[0.766, 0.487], [0.873, 0.349]],
    [[0.879, 0.631], [1.000, 0.493]],
];

/// The outfield wall right of the axis, from centre field to the foul pole.
const WALL_ARC: [[f32; 2]; 5] = [
    [0.500, 0.879],
    [0.600, 0.868],
    [0.701, 0.829],
    [0.784, 0.764],
    [0.854, 0.676],
];

/// The vector from `q` to `p`.
fn sub(p: [f32; 3], q: [f32; 3]) -> [f32; 3] {
    [p[0] - q[0], p[1] - q[1], p[2] - q[2]]
}

/// Home plate's share of the depth.
const HOME_Z: f32 = 0.220;

/// A grandstand cross-section at the station `k` from the axis: `(u, y)` pairs, `u` the share
/// from the front to the back, up to the last deck that reaches that far.
fn profile(k: usize) -> [[f32; 2]; 9] {
    let mut p = [
        [0.0, 0.0],
        [0.0, 0.09],
        [0.34, 0.27],
        [0.34, 0.36],
        [0.62, 0.52],
        [0.62, 0.60],
        [0.80, 0.72],
        [0.80, 0.79],
        [1.0, 0.93],
    ];
    // Past the third station the top deck ends, and past the fourth the reserve deck too,
    // each becoming a walkway.
    if k >= 5 {
        p[6] = [0.80, 0.60];
        p[7] = [0.81, 0.60];
        p[8] = [1.0, 0.60];
    } else if k >= 4 {
        p[8] = [1.0, 0.79];
    }
    p
}

/// The grandstand station `k` steps from the axis.
fn station(k: isize) -> [[f32; 2]; 2] {
    STAND.get(k.unsigned_abs()).copied().unwrap_or_default()
}

/// The stand's point `[u, y]` at the signed station `k` (negative left of the axis).
fn stand_point(b: Box3, k: isize, [u, y]: [f32; 2]) -> [f32; 3] {
    let [front, back] = station(k);
    let x = front[0] + (back[0] - front[0]) * u;
    let z = front[1] + (back[1] - front[1]) * u;
    let x = if k < 0 { 1.0 - x } else { x };
    b.point_at([x, y, z])
}

/// The band between profile rows `lower` and `lower + 1` over the stations `from..=to`.
fn band(b: Box3, lower: usize, from: isize, to: isize) -> Solid {
    let row = |r: usize| -> Vec<[f32; 3]> {
        (from..=to)
            .filter_map(|k| {
                let q = profile(k.unsigned_abs()).get(r).copied()?;
                Some(stand_point(b, k, q))
            })
            .collect()
    };
    strip(&row(lower + 1), &row(lower))
}

/// The outfield wall's points from the left pole to the right, at the height share `y`,
/// pushed `out` shares of the depth away from home.
fn wall_line(b: Box3, y: f32, out: f32) -> Vec<[f32; 3]> {
    let left = WALL_ARC.iter().rev().map(|&[x, z]| [1.0 - x, z]);
    let right = WALL_ARC.iter().skip(1).copied();
    left.chain(right)
        .map(|[x, z]| b.point_at([x, y, z + out]))
        .collect()
}

/// The ring of a line from `a` to `c` (`[x, z]` shares), `half` shares wide each side.
fn line(a: [f32; 2], c: [f32; 2], half: f32) -> [[f32; 2]; 4] {
    [
        [a[0] - half, a[1]],
        [c[0] - half, c[1]],
        [c[0] + half, c[1]],
        [a[0] + half, a[1]],
    ]
}

/// The ballpark's field, painted on the grass whose top is at the height share 0.03: the
/// warning track along the wall, the clay infield, foul lines and bases; and the mound.
fn diamond(b: Box3, budget: &mut Budget, m: &mut Model) {
    let h = HOME_Z;
    let paint = |m: &mut Model, budget: &mut Budget, ring: &[[f32; 2]], colour| {
        mark(b, On::Top(0.03), 0.004, ring, colour).lay(m, budget);
    };
    let wall: Vec<[f32; 2]> = WALL_ARC
        .iter()
        .rev()
        .map(|&[x, z]| [1.0 - x, z])
        .chain(WALL_ARC.iter().skip(1).copied())
        .collect();
    for pair in wall.windows(2) {
        let &[[x0, z0], [x1, z1]] = pair else {
            continue;
        };
        let track = [[x0, z0 - 0.045], [x1, z1 - 0.045], [x1, z1], [x0, z0]];
        paint(m, budget, &track, CLAY);
    }
    let infield = [[0.5, h], [0.701, 0.481], [0.5, 0.60], [0.299, 0.481]];
    paint(m, budget, &infield, CLAY);
    let inner = [[0.5, 0.28], [0.622, 0.437], [0.5, 0.53], [0.378, 0.437]];
    paint(m, budget, &inner, swatch::GRASS);
    for pole in [WALL_ARC[4][0], 1.0 - WALL_ARC[4][0]] {
        let ring = line([0.5, h], [pole, WALL_ARC[4][1]], 0.006);
        paint(m, budget, &ring, CHALK);
    }
    for at in [[0.650, 0.414], [0.5, 0.57], [0.350, 0.414], [0.5, h]] {
        let base = rect(
            [at[0] - 0.009, at[0] + 0.009],
            [at[1] - 0.011, at[1] + 0.011],
        );
        paint(m, budget, &base, CHALK);
    }
    add(
        m,
        budget,
        upright(b, [0.5, 0.41], [0.03, 0.085], 1.5, 0.5, 8),
        CLAY,
    );
}

/// An outfield pavilion on the side `side` (`1.0` right, `-1.0` left) of the axis: a bank of
/// seats under a zig-zag roof, with a hexagonal scoreboard above it.
fn pavilion(b: Box3, side: f32, budget: &mut Budget, m: &mut Model) {
    let x = |share: f32| 0.5 + side * share;
    // `(x from the axis, the wall's z there)`.
    let stations: [[f32; 2]; 4] = [
        [0.085, 0.869],
        [0.162, 0.845],
        [0.239, 0.806],
        [0.316, 0.740],
    ];
    let row = |dz: f32, y: f32| -> Vec<[f32; 3]> {
        stations
            .iter()
            .map(|&[s, z]| b.point_at([x(s), y, (z + dz).min(1.0)]))
            .collect()
    };
    add(
        m,
        budget,
        strip(&row(0.12, 0.40), &row(0.02, 0.16)),
        DECKS[1],
    );
    add(
        m,
        budget,
        strip(&row(0.02, 0.16), &row(0.02, 0.0)),
        DODGER_BLUE,
    );
    add(
        m,
        budget,
        strip(&row(0.12, 0.40), &row(0.12, 0.0)),
        CONCRETE,
    );
    let [first, .., last] = stations;
    for [s, z] in [first, last] {
        let at = |dz: f32, y: f32| b.point_at([x(s), y, (z + dz).min(1.0)]);
        add(
            m,
            budget,
            strip(
                &[at(0.02, 0.16), at(0.12, 0.40)],
                &[at(0.02, 0.0), at(0.12, 0.0)],
            ),
            CONCRETE,
        );
    }
    // The wavy roof: ridges and valleys alternating along the pavilion.
    let fold = |dz: f32, lift: f32| -> Vec<[f32; 3]> {
        (0..7u8)
            .map(|i| {
                let t = f32::from(i) / 6.0;
                let s = 0.085 + (0.316 - 0.085) * t;
                let z = match i {
                    0 | 1 => 0.869 - 0.024 * t * 3.0,
                    2 | 3 => 0.845 - 0.039 * (t * 3.0 - 1.0),
                    _ => 0.806 - 0.066 * (t * 3.0 - 2.0),
                };
                let y = if i % 2 == 0 { 0.55 } else { 0.64 };
                b.point_at([x(s), y + lift, (z + dz).min(1.0)])
            })
            .collect()
    };
    add(
        m,
        budget,
        strip(&fold(0.05, 0.0), &fold(0.135, 0.02)),
        STUCCO,
    );
    for [s, z] in stations {
        add(
            m,
            budget,
            upright(b, [x(s), (z + 0.10).min(0.99)], [0.16, 0.58], 0.22, 1.0, 4),
            CONCRETE,
        );
    }
    // The hexagonal scoreboard: a frame and its darker screen, facing home. It stands over the
    // pavilion's inner end, since films put a camera at the rim above its outer end.
    let (cx, z) = (0.145, 0.955);
    let hexagon = |half: f32, y: [f32; 2], z: f32| {
        let mid = f32::midpoint(y[0], y[1]);
        let at = |dx: f32, y: f32| b.point_at([x(cx) + dx * half, y, z]);
        let mut face = strip(
            &[at(-0.62, y[1]), at(0.62, y[1])],
            &[at(-0.62, y[0]), at(0.62, y[0])],
        );
        for end in [-1.0, 1.0] {
            face.append(strip(
                &[at(0.62 * end, y[0]), at(end, mid)],
                &[at(0.62 * end, y[1]), at(end, mid)],
            ));
        }
        face
    };
    add(m, budget, hexagon(0.062, [0.68, 0.98], z), STUCCO);
    add(
        m,
        budget,
        hexagon(0.048, [0.72, 0.94], z - 0.004),
        swatch::NAVY_GREY,
    );
    for dx in [-0.04, 0.04] {
        add(
            m,
            budget,
            upright(b, [x(cx) + dx, 0.962], [0.30, 0.70], 0.25, 1.0, 4),
            CONCRETE,
        );
    }
}

/// Dodger Stadium (`b` is x-long, home plate toward `-z`): four decks curving round home plate
/// and along the foul lines, the upper ones ending sooner, round a grass field with a clay
/// infield, and two outfield pavilions under zig-zag roofs with hexagonal scoreboards.
/// Spends `budget` in the order below, so the last pieces drop first.
pub(super) fn dodger_stadium(b: Box3, budget: &mut Budget, m: &mut Model) {
    // The stand's outer wall.
    let top: Vec<[f32; 3]> = (-5..=5)
        .map(|k: isize| stand_point(b, k, profile(k.unsigned_abs())[8]))
        .collect();
    let foot: Vec<[f32; 3]> = (-5..=5)
        .map(|k: isize| stand_point(b, k, [1.0, 0.0]))
        .collect();
    add(m, budget, strip(&top, &foot), STUCCO);
    // The grass, from the front of the stand out to the wall.
    let mut grass: Vec<[f32; 2]> = (-5..=5)
        .map(|k: isize| {
            let [[x, z], _] = station(k);
            [if k < 0 { 1.0 - x } else { x }, z]
        })
        .collect();
    grass.extend(WALL_ARC.iter().rev().copied());
    grass.extend(WALL_ARC.iter().skip(1).map(|&[x, z]| [1.0 - x, z]));
    // Just inside the stand and the outfield wall, so the slab's sides hide in neither.
    let turf = add_outline_tier(
        m,
        budget,
        b,
        &grass,
        [0.0, 0.03],
        [0.998, 0.998],
        swatch::GRASS,
    );
    // The seat decks and the walls between them.
    // The two blue decks stop a station short of where they flatten into a walkway, since an
    // unmarked level blue face draws as water.
    let mut decks = true;
    for ((row, reach), colour) in [(1, 5), (3, 5), (5, 4), (7, 3)].into_iter().zip(DECKS) {
        decks &= add(m, budget, band(b, row, -reach, reach), colour);
    }
    for (riser, reach, colour) in [
        (0, 5, DODGER_BLUE),
        (2, 5, STUCCO),
        (4, 5, DODGER_BLUE),
        (6, 4, STUCCO),
    ] {
        add(m, budget, band(b, riser, -reach, reach), colour);
    }
    for (row, from, to) in [(5, -5, -4), (5, 4, 5), (7, -5, -3), (7, 3, 5)] {
        add(m, budget, band(b, row, from, to), CONCRETE);
    }
    // The stand's two open ends, one quad under each sloping or level part of the section.
    for k in [-5, 5] {
        for pair in profile(5).windows(2).skip(1) {
            let &[p, q] = pair else {
                continue;
            };
            if q[0] > p[0] {
                add(
                    m,
                    budget,
                    strip(
                        &[stand_point(b, k, p), stand_point(b, k, q)],
                        &[
                            stand_point(b, k, [p[0], 0.0]),
                            stand_point(b, k, [q[0], 0.0]),
                        ],
                    ),
                    CONCRETE,
                );
            }
        }
    }
    for side in [1.0, -1.0] {
        pavilion(b, side, budget, m);
    }
    // The outfield wall with its yellow top line.
    add(
        m,
        budget,
        strip(&wall_line(b, 0.13, 0.0), &wall_line(b, 0.0, 0.0)),
        DODGER_BLUE,
    );
    add(
        m,
        budget,
        strip(&wall_line(b, 0.15, 0.0), &wall_line(b, 0.13, 0.0)),
        swatch::YELLOW,
    );
    if turf {
        diamond(b, budget, m);
    }
    // Fins and two concourse bands on the outer wall.
    for y in [0.30, 0.58] {
        let level = |lift: f32| -> Vec<[f32; 3]> {
            (-4..=4)
                .map(|k: isize| stand_point(b, k, [1.004, y + lift]))
                .collect()
        };
        add(m, budget, strip(&level(0.035), &level(0.0)), CONCRETE);
    }
    for k in [-4isize, -3, -2, 2, 3, 4] {
        let [x, y, z] = stand_point(b, k, [1.0, profile(k.unsigned_abs())[8][1]]);
        let at = [(x - b.min()[0]) / b.width(), (z - b.min()[2]) / b.size()[2]];
        let height = (y - b.min()[1]) / b.height();
        add(
            m,
            budget,
            upright(b, at, [0.0, height - 0.002], 0.45, 0.7, 4),
            STUCCO.darker(0.12),
        );
    }
    // The elevator tower behind home plate.
    add_box(m, budget, b, [0.47, 0.0, 0.0], [0.53, 0.97, 0.04], STUCCO);
    add_box(
        m,
        budget,
        b,
        [0.462, 0.97, 0.0],
        [0.538, 1.0, 0.045],
        CONCRETE,
    );
    // The centre-field batter's eye.
    add_box(
        m,
        budget,
        b,
        [0.43, 0.0, 0.90],
        [0.57, 0.34, 0.93],
        swatch::FOLIAGE_DARK,
    );
    if decks {
        // Aisles, painted up the decks: each a strip in plan, laid on whatever slopes under it.
        for k in [-3isize, -1, 1, 3] {
            let [_, a, b1, c, d, e, f, g, h] = profile(k.unsigned_abs());
            for [lo, hi] in [[a, b1], [c, d], [e, f], [g, h]] {
                let plan = |q: [f32; 2], dx: f32| {
                    let [front, back] = station(k);
                    let x = front[0] + (back[0] - front[0]) * q[0];
                    let x = if k < 0 { 1.0 - x } else { x };
                    [x + dx, front[1] + (back[1] - front[1]) * q[0]]
                };
                let ring = [
                    plan(lo, -0.006),
                    plan(hi, -0.006),
                    plan(hi, 0.006),
                    plan(lo, 0.006),
                ];
                let middle = On::Top(f32::midpoint(lo[1], hi[1]));
                let reach = 0.5 * (hi[1] - lo[1]) + 0.02;
                mark(b, middle, reach, &ring, CONCRETE).lay(m, budget);
            }
        }
    }

    // Light standards on the rim.
    for k in [-3isize, -2, 2, 3] {
        let [x, y, z] = stand_point(b, k, [0.97, 0.90]);
        let at = [(x - b.min()[0]) / b.width(), (z - b.min()[2]) / b.size()[2]];
        let base = (y - b.min()[1]) / b.height();
        add(
            m,
            budget,
            upright(b, at, [base, 0.97], 0.22, 0.8, 4),
            CONCRETE,
        );
        add_box(
            m,
            budget,
            b,
            [at[0] - 0.022, 0.965, at[1] - 0.008],
            [at[0] + 0.022, 1.0, at[1] + 0.008],
            CHALK,
        );
    }
    // The outfield and the diamond.
    m.ground(GroundKind::Grass, |c| c == swatch::GRASS.0)
        .ground(GroundKind::Sand, |c| c == CLAY.0);
}

/// The Rose Bowl (`b` as given, the field along `z`, the south end at `+z` and the west side
/// at `-x`): one continuous elliptical bowl of rose-red seats round its field, a pale outer wall
/// above a planted bank, the press box over the west stands and a blank sign at the south gate.
/// Spends `budget` in the order below, so the last pieces drop first.
pub(super) fn rose_bowl(b: Box3, budget: &mut Budget, m: &mut Model) {
    // Drawn with the field along `x` in the box turned a quarter, then turned back onto `b`.
    let ([x0, y0, z0], [x1, y1, z1]) = (b.min(), b.max());
    let Ok(turned) = Box3::try_new([z0, y0, x0], [z1, y1, x1]) else {
        return;
    };
    let mut bowl = Model::new();
    rose_bowl_along_x(turned, budget, &mut bowl);
    m.push(bowl.yaw_deg(-90.0));
}

/// [`rose_bowl`] before its quarter turn: the field along `x`, south at `+x`, west at `+z`.
fn rose_bowl_along_x(b: Box3, budget: &mut Budget, m: &mut Model) {
    let ring = |from: [f32; 3], to: [f32; 3]| {
        strip(
            &loop_at(b, [to[0], to[1]], to[2]),
            &loop_at(b, [from[0], from[1]], from[2]),
        )
    };
    // `[half x, half z, height]` from the field out to the rim.
    let apron = [0.29, 0.23, 0.04];
    let front = [0.29, 0.23, 0.10];
    let middle = [0.385, 0.355, 0.36];
    let walk = [0.405, 0.375, 0.38];
    let rim = [0.470, 0.465, 0.66];
    let edge = [0.490, 0.488, 0.68];
    let bank = [0.470, 0.470, 0.20];
    let outer_wall = add(m, budget, ring(bank, edge), STUCCO);
    add_outline_tier(
        m,
        budget,
        b,
        &ellipse([0.5, 0.5], [0.29, 0.23], 24),
        [0.0, 0.04],
        [1.0, 1.0],
        swatch::GRASS,
    );
    m.ground(GroundKind::Grass, |c| c == swatch::GRASS.0);
    let lower = add(m, budget, ring(front, middle), ROSE[0]);
    let upper = add(m, budget, ring(walk, rim), ROSE[1]);
    add(m, budget, ring(rim, edge), STUCCO.darker(0.12));
    add(
        m,
        budget,
        ring([0.5, 0.5, 0.0], bank),
        swatch::FOLIAGE_OLIVE,
    );
    // The south gate: two piers and the blank sign between them.
    add_box(m, budget, b, [0.975, 0.80, 0.385], [1.0, 1.0, 0.615], CHALK);
    for z in [0.355, 0.615] {
        add_box(
            m,
            budget,
            b,
            [0.955, 0.0, z],
            [1.0, 0.90, z + 0.030],
            STUCCO.darker(0.06),
        );
    }
    add(m, budget, ring(apron, front), ROSE[1].darker(0.25));
    add(m, budget, ring(middle, walk), CONCRETE);
    // The press box over the west stands: windows toward the field, a flat roof.
    let press = add_box(
        m,
        budget,
        b,
        [0.33, 0.62, 0.905],
        [0.67, 0.90, 0.955],
        STUCCO,
    );
    if press {
        let windows = rect([0.345, 0.655], [0.75, 0.86]);
        mark(b, On::Back(0.905), 0.004, &windows, swatch::GLASS).lay(m, budget);
    }
    add_box(
        m,
        budget,
        b,
        [0.31, 0.90, 0.885],
        [0.69, 0.93, 0.965],
        CONCRETE,
    );
    // Gate doors.
    for z in [0.42, 0.485, 0.55] {
        add_box(
            m,
            budget,
            b,
            [0.975, 0.0, z],
            [0.993, 0.18, z + 0.030],
            swatch::GLASS,
        );
    }
    if lower && upper {
        // Aisles painted up both tiers, at the middle of every other bay.
        for k in 0..12u8 {
            let a = core::f32::consts::TAU * (f32::from(k) + 0.25) / 12.0;
            // The `[x, z]` share of the aisle's point on the ring `[hx, hz]`, turned `turn`.
            let plan = |[hx, hz, _]: [f32; 3], turn: f32| {
                let (s, c) = (a + turn).sin_cos();
                // Stay on the faceted ring's chord.
                let half = core::f32::consts::PI / 24.0;
                let step = core::f32::consts::TAU / 24.0;
                let off = (a + turn).rem_euclid(step) - half;
                let k = half.cos() / off.cos();
                [0.5 + hx * k * c, 0.5 + hz * k * s]
            };
            for [low, high] in [[front, middle], [walk, rim]] {
                let ring = [
                    plan(low, -0.012),
                    plan(high, -0.009),
                    plan(high, 0.009),
                    plan(low, 0.012),
                ];
                let centre = On::Top(f32::midpoint(low[2], high[2]));
                let reach = 0.5 * (high[2] - low[2]) + 0.02;
                mark(b, centre, reach, &ring, CONCRETE).lay(m, budget);
            }
        }
    }

    // Yard lines and end zones stand as thin slabs: as decals they fight the field's depth.
    let slab = |a: [f32; 2], c: [f32; 2], half: f32, y: f32| {
        let side = |dx: f32| {
            [
                b.point_at([a[0] + dx, y, a[1]]),
                b.point_at([c[0] + dx, y, c[1]]),
            ]
        };
        strip(&side(-half), &side(half))
    };
    for x in [-0.20, -0.13, -0.065, 0.0, 0.065, 0.13, 0.20] {
        let chalk = slab([0.5 + x, 0.37], [0.5 + x, 0.63], 0.0022, 0.045);
        add(m, budget, chalk, CHALK);
    }
    for x in [0.5 - 0.232, 0.5 + 0.232] {
        let zone = slab([x, 0.40], [x, 0.60], 0.026, 0.043);
        add(m, budget, zone, ROSE[0]);
    }
    for x in [0.242, 0.752] {
        add_box(
            m,
            budget,
            b,
            [x, 0.04, 0.496],
            [x + 0.006, 0.14, 0.504],
            swatch::GOLD,
        );
        add_box(
            m,
            budget,
            b,
            [x, 0.14, 0.465],
            [x + 0.006, 0.155, 0.535],
            swatch::GOLD,
        );
        for z in [0.465, 0.529] {
            add_box(
                m,
                budget,
                b,
                [x, 0.155, z],
                [x + 0.006, 0.26, z + 0.006],
                swatch::GOLD,
            );
        }
    }
    if outer_wall {
        // Tunnel entrances painted on the outer wall, between buttresses.
        let foot = loop_at(b, [0.4735, 0.4732], 0.21);
        let head = loop_at(b, [0.4775, 0.4765], 0.32);
        for k in (1..24).step_by(2) {
            let (Some(&[low, low_next]), Some(&[high, high_next])) =
                (foot.get(k..k + 2), head.get(k..k + 2))
            else {
                continue;
            };
            let across = |p: [f32; 3], q: [f32; 3], t: f32| {
                let [px, py, pz] = p;
                let [qx, qy, qz] = q;
                [px + (qx - px) * t, py + (qy - py) * t, pz + (qz - pz) * t]
            };
            // From the far jamb, so the frame faces out.
            let o = across(low, low_next, 0.7);
            let frame = FaceFrame {
                o,
                u: sub(across(low, low_next, 0.3), o),
                v: sub(across(high, high_next, 0.7), o),
            };
            let ring = rect([0.0, 1.0], [0.0, 1.0]);
            m.try_decal(budget, &frame, 1.0, &ring, swatch::GLASS);
        }
    }
    // Buttresses round the outer wall.
    let buttress = loop_at(b, [0.478, 0.478], 0.20);
    for (k, p) in buttress.iter().take(24).enumerate() {
        // The gate takes the south end's place.
        if k == 0 {
            continue;
        }
        let at = [
            (p[0] - b.min()[0]) / b.width(),
            (p[2] - b.min()[2]) / b.size()[2],
        ];
        add(
            m,
            budget,
            upright(b, at, [0.20, 0.71], 1.6, 0.75, 4),
            STUCCO.lighter(0.08),
        );
    }
}
