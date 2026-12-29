//! The canyon tiles drawn from outlines: rock masses of any plan, and dry pans.
//!
//! A mass is a ring of corners, so it can curve, hook or fall away to the ground, which a
//! [`super::Piece::Mesa`]'s run of cuts cannot.

use super::{FOOT_FOLD, JITTER, RIM_FOLD, TOP, WALL, depth, point, rock, wall};
use crate::prelude::*;
use crate::profile::Profile;
use crate::solid::facing;

/// One corner of a mass: its foot, then its rim, each `[p, q]`, then its rim's height.
///
/// A foot that must reach its box's side is written [`JITTER`] past it, as the seed pulls it back.
#[derive(Clone, Copy, Debug)]
pub(super) struct Col(pub(super) [f32; 2], pub(super) [f32; 2], pub(super) f32);

/// One rock mass outlined by its corners.
#[derive(Clone, Copy, Debug)]
pub(super) struct Mass {
    /// Its corners, clockwise as a prop sheet's top view draws them.
    pub(super) cols: &'static [Col],
    /// How far its walls fold into the rock, as a share of the broad mesas' folds.
    pub(super) fold: f32,
    /// Whether its top stays [`TOP`] where it slopes, rather than wall rock.
    pub(super) capped: bool,
    /// Whether its box-side coordinates stay on the side, and its side walls stay plain.
    pub(super) flush: bool,
}

/// The shortest wall, in shares of the box's side, that folds halfway along.
const FOLD_LEAST: f32 = 0.13;
/// The deepest a fold cuts, as a share of the length of the edge it bends, so a short rim under
/// a long foot cannot fold across its neighbours.
const FOLD_MOST: f32 = 0.18;
/// How high a dry pan lies, as a share of the box height.
const PAN_HEIGHT: f32 = 0.02;
/// The rock of a dry pan: a rosy tan. Local, as no swatch is one.
pub(super) const PLAYA: Colour = Colour::hex(0xbc_93_6f);

/// The plan triangles of the ring `ring`, each with its own heights, or none when the ring
/// crosses itself.
pub(super) fn roof_triangles(ring: &[[f32; 3]]) -> Vec<[[f32; 3]; 3]> {
    let plan: Vec<[f32; 2]> = ring.iter().map(|&[x, _, z]| [x, z]).collect();
    let lift = |[x, z]: [f32; 2]| {
        let height = ring
            .iter()
            .find(|c| c[0].to_bits() == x.to_bits() && c[2].to_bits() == z.to_bits())
            .map_or(0.0, |c| c[1]);
        [x, height, z]
    };
    let Ok(triangles) = Profile::poly(&plan).and_then(|profile| profile.triangle_points()) else {
        return Vec::new();
    };
    triangles.into_iter().map(|tri| tri.map(lift)).collect()
}

/// Whether `col`'s foot and rim stand at the same plan point.
fn vertical(col: &Col) -> bool {
    col.0
        .iter()
        .zip(col.1)
        .all(|(a, b)| a.to_bits() == b.to_bits())
}

/// A mass as the seed draws it: its walls, and the ring of its rim. A `pinned` flush mass's
/// corners on a box side stay put both ways, so a lip can meet its walls without overlapping them.
pub(super) fn walls(
    b: Box3,
    mass: &Mass,
    pinned: bool,
    rng: &mut Rng,
    model: &mut Model,
) -> Vec<[f32; 3]> {
    let on_side = |v: f32| v.to_bits() == 0.0f32.to_bits() || v.to_bits() == 1.0f32.to_bits();
    let mut nudge = |at: [f32; 2]| {
        let held = pinned && at.into_iter().any(on_side);
        at.map(|v| {
            let nudged = (v + rng.range(-JITTER, JITTER)).clamp(0.0, 1.0);
            if mass.flush && (held || on_side(v)) {
                v
            } else {
                nudged
            }
        })
    };
    let cols: Vec<Col> = mass
        .cols
        .iter()
        .map(|&Col(foot, rim, top)| Col(nudge(foot), nudge(rim), top))
        .collect();
    let column = |Col([fp, fq], [rp, rq], top): Col| [point(b, fp, fq, 0.0), point(b, rp, rq, top)];
    let mut ring = Vec::new();
    for (i, (&here, &next)) in cols.iter().zip(cols.iter().cycle().skip(1)).enumerate() {
        let [low, high] = column(here);
        let [next_low, next_high] = column(next);
        ring.push(high);
        let along = [next.0[0] - here.0[0], next.0[1] - here.0[1]];
        let length = along[0].hypot(along[1]);
        // A flush mass's tile-side and vertical walls stay plain, never folded.
        let sides = [here.0, here.1, next.0, next.1];
        let flush_plain = mass.flush
            && (sides.iter().all(|c| c[0].to_bits() == 0.0f32.to_bits())
                || sides.iter().all(|c| c[0].to_bits() == 1.0f32.to_bits())
                || sides.iter().all(|c| c[1].to_bits() == 0.0f32.to_bits())
                || sides.iter().all(|c| c[1].to_bits() == 1.0f32.to_bits())
                || (mass.cols.get(i).is_some_and(vertical)
                    && mass
                        .cols
                        .get((i + 1) % mass.cols.len())
                        .is_some_and(vertical)));
        if length < FOLD_LEAST || flush_plain {
            let out = [next_low[2] - low[2], 0.0, low[0] - next_low[0]];
            rock([low, next_low, next_high], out, 0.0, &WALL, rng, model);
            rock([low, next_high, high], out, 0.0, &WALL, rng, model);
            continue;
        }
        // The rock lies to the right going clockwise, so a fold moves that way.
        let inward = [along[1] / length, -along[0] / length];
        let mut folded = |[ap, aq]: [f32; 2], [cp, cq]: [f32; 2], deepest: f32| {
            let most = (cp - ap).hypot(cq - aq) * FOLD_MOST;
            let by = (deepest * depth(rng) * mass.fold).min(most);
            let [in_p, in_q] = inward;
            [
                f32::midpoint(ap, cp) + in_p * by,
                f32::midpoint(aq, cq) + in_q * by,
            ]
        };
        let middle = Col(
            folded(here.0, next.0, FOOT_FOLD),
            folded(here.1, next.1, RIM_FOLD),
            f32::midpoint(here.2, next.2),
        );
        let [mid_low, mid_high] = column(middle);
        wall(
            [[low, high], [mid_low, mid_high], [next_low, next_high]],
            rng,
            model,
        );
        ring.push(mid_high);
    }
    ring
}

/// The mass in faceted wall rock under one dark top.
pub(super) fn mass(b: Box3, mass: &Mass, pinned: bool, rng: &mut Rng) -> Model {
    let mut model = Model::new();
    let ring = walls(b, mass, pinned, rng, &mut model);
    // Only a slope this mass leaves uncapped asks: at full height, not merely near it.
    let level = 0.999 * b.size()[1];
    let floor = b.point_at([0.5, 0.0, 0.5])[1];
    for tri in roof_triangles(&ring) {
        let flat = tri.iter().all(|c| c[1] - floor >= level);
        // One tone for a sloped top: two would fan out from its corners like a star.
        let tone = if flat || mass.capped { TOP } else { WALL[1] };
        model.add(facing(&tri, [0.0, 1.0, 0.0]), tone, Look::Flat);
    }
    model.ground(GroundKind::Plain, |colour| colour == TOP.0);
    model
}

/// The dry pan inside the corners `ring`, each `[p, q]`, lying flat just off the ground.
pub(super) fn pan(b: Box3, ring: &[[f32; 2]]) -> Model {
    let mut model = Model::new();
    let ring: Vec<[f32; 3]> = ring
        .iter()
        .map(|&[p, q]| point(b, p, q, PAN_HEIGHT))
        .collect();
    for tri in roof_triangles(&ring) {
        model.add(facing(&tri, [0.0, 1.0, 0.0]), PLAYA, Look::Flat);
    }
    model.ground(GroundKind::Sand, |colour| colour == PLAYA.0);
    model
}

/// 0x048C: a ramp of rock rising to a broad finger.
pub(super) const FORK_BASE: Mass = Mass {
    fold: 0.8,
    capped: false,
    flush: false,
    cols: &[
        Col([0.16, 0.02], [0.21, 0.07], 0.10),
        Col([0.17, 0.41], [0.25, 0.43], 1.0),
        Col([0.00, 0.72], [0.12, 0.72], 1.0),
        Col([0.15, 1.00], [0.22, 0.94], 1.0),
        Col([0.49, 1.00], [0.45, 0.94], 1.0),
        Col([0.49, 0.58], [0.41, 0.58], 1.0),
        Col([0.48, 0.39], [0.39, 0.39], 1.0),
        Col([0.66, 0.28], [0.56, 0.28], 0.62),
        Col([0.62, 0.15], [0.55, 0.19], 0.45),
        Col([0.37, -JITTER], [0.37, 0.06], 0.10),
    ],
};
/// The second, thinner finger, falling to its tip.
pub(super) const FORK_FINGER: Mass = Mass {
    fold: 0.6,
    capped: true,
    flush: false,
    cols: &[
        Col([0.65, 0.39], [0.67, 0.46], 0.30),
        Col([0.54, 1.00], [0.62, 0.94], 1.0),
        Col([0.78, 1.00], [0.73, 0.94], 1.0),
        Col([1.0 + JITTER, 0.78], [0.79, 0.74], 1.0),
        Col([0.88, 0.56], [0.75, 0.62], 0.80),
    ],
};

/// 0x048F: a high neck of rock at the near edge.
pub(super) const HEADLAND_NECK: Mass = Mass {
    fold: 0.8,
    capped: true,
    flush: false,
    cols: &[
        Col([0.00, 0.00], [0.15, 0.05], 1.0),
        Col([0.00, 0.37], [0.13, 0.36], 1.0),
        Col([0.15, 0.51], [0.21, 0.43], 1.0),
        Col([0.39, 0.49], [0.33, 0.40], 0.97),
        Col([0.58, 0.34], [0.37, 0.24], 0.92),
        Col([0.55, 0.00], [0.39, 0.06], 0.95),
    ],
};
/// Its lower head, which slopes away to the far right.
pub(super) const HEADLAND_HEAD: Mass = Mass {
    fold: 0.8,
    capped: true,
    flush: false,
    cols: &[
        Col([0.14, 0.45], [0.22, 0.49], 0.50),
        Col([0.07, 0.87], [0.23, 0.78], 0.50),
        Col([0.29, 1.0 + JITTER], [0.36, 0.88], 0.40),
        Col([0.73, 0.88], [0.68, 0.79], 0.30),
        Col([0.87, 0.87], [0.82, 0.80], 0.08),
        Col([1.00, 0.55], [0.91, 0.58], 0.08),
        Col([0.93, 0.46], [0.80, 0.51], 0.30),
        Col([0.59, 0.36], [0.53, 0.45], 0.50),
    ],
};

/// 0x0491: one broad mesa over most of its tile, bitten into along both long sides.
pub(super) const TABLELAND: Mass = Mass {
    fold: 0.7,
    capped: true,
    flush: false,
    cols: &[
        Col([-JITTER, 0.72], [0.11, 0.70], 1.0),
        Col([0.07, 0.91], [0.18, 0.82], 1.0),
        Col([0.34, 0.97], [0.35, 0.88], 1.0),
        Col([0.51, 0.87], [0.51, 0.81], 1.0),
        Col([0.74, 0.86], [0.74, 0.80], 1.0),
        Col([0.88, 1.0 + JITTER], [0.87, 0.91], 1.0),
        Col([1.00, 0.92], [0.96, 0.84], 1.0),
        Col([1.00, 0.29], [0.96, 0.42], 1.0),
        Col([0.85, 0.23], [0.85, 0.36], 1.0),
        Col([0.75, 0.29], [0.71, 0.49], 1.0),
        Col([0.75, 0.00], [0.60, 0.48], 1.0),
        Col([0.37, 0.06], [0.48, 0.29], 1.0),
        Col([0.24, 0.16], [0.30, 0.29], 1.0),
        Col([0.14, 0.40], [0.22, 0.49], 1.0),
        Col([0.02, 0.60], [0.13, 0.63], 1.0),
    ],
};

/// 0x0493: a mesa curving round a bay at its far edge.
pub(super) const HORSESHOE: Mass = Mass {
    fold: 0.7,
    capped: true,
    flush: false,
    cols: &[
        Col([0.00, 0.37], [0.03, 0.49], 1.0),
        Col([0.00, 0.94], [0.05, 0.88], 1.0),
        Col([0.13, 0.98], [0.13, 0.91], 1.0),
        Col([0.27, 0.92], [0.24, 0.85], 1.0),
        Col([0.38, 0.71], [0.37, 0.62], 1.0),
        Col([0.50, 0.80], [0.50, 0.71], 1.0),
        Col([0.63, 0.73], [0.63, 0.65], 1.0),
        Col([0.76, 0.88], [0.79, 0.81], 1.0),
        Col([0.87, 1.00], [0.91, 0.94], 1.0),
        Col([1.00, 1.00], [0.96, 0.93], 1.0),
        Col([1.0 + JITTER, 0.51], [0.95, 0.64], 1.0),
        Col([0.85, 0.36], [0.80, 0.49], 1.0),
        Col([0.62, 0.00], [0.52, 0.28], 1.0),
        Col([0.29, 0.00], [0.26, 0.28], 1.0),
        Col([0.12, 0.29], [0.13, 0.36], 1.0),
    ],
};
/// The dry pan in its bay.
pub(super) const HORSESHOE_PAN: [[f32; 2]; 5] = [
    [0.12, 0.90],
    [0.13, 1.00],
    [0.85, 1.00],
    [0.62, 0.66],
    [0.37, 0.63],
];

/// 0x049B: the crested ridge along the far left.
pub(super) const BROKEN_WALL: Mass = Mass {
    fold: 0.8,
    capped: true,
    flush: false,
    cols: &[
        Col([0.00, 0.25], [0.02, 0.50], 1.0),
        Col([0.00, 1.00], [0.04, 0.95], 1.0),
        Col([0.38, 1.0 + JITTER], [0.26, 0.94], 1.0),
        Col([0.31, 0.85], [0.15, 0.86], 1.0),
        Col([0.19, 0.72], [0.12, 0.74], 1.0),
        Col([0.23, 0.51], [0.13, 0.57], 1.0),
        Col([0.12, 0.43], [0.06, 0.52], 1.0),
    ],
};
/// The big wedge on the right.
pub(super) const BROKEN_WEDGE: Mass = Mass {
    fold: 0.8,
    capped: true,
    flush: false,
    cols: &[
        Col([0.50, 0.00], [0.62, 0.04], 1.0),
        Col([0.37, 0.25], [0.51, 0.22], 1.0),
        Col([0.50, 0.37], [0.55, 0.37], 1.0),
        Col([0.51, 0.59], [0.63, 0.47], 1.0),
        Col([0.66, 0.85], [0.68, 0.50], 1.0),
        Col([0.76, 0.87], [0.74, 0.50], 1.0),
        Col([1.0 + JITTER, 0.50], [0.77, 0.45], 1.0),
        Col([0.75, 0.25], [0.70, 0.24], 1.0),
        Col([0.88, 0.00], [0.74, 0.04], 1.0),
    ],
};
/// The low block at the near left.
pub(super) const BROKEN_BLOCK: Mass = Mass {
    fold: 0.5,
    capped: true,
    flush: false,
    cols: &[
        Col([0.00, 0.00], [0.13, 0.02], 0.65),
        Col([0.00, 0.13], [0.13, 0.10], 0.65),
        Col([0.25, 0.25], [0.22, 0.16], 0.65),
        Col([0.38, 0.13], [0.27, 0.10], 0.65),
        Col([0.38, 0.00], [0.27, 0.02], 0.65),
    ],
};

/// 0x049D: one continuous slope from a narrow crest edge down to a point, with gentle sides:
/// the rims stand well inside the feet, and the rim heights fall
/// steadily away from the crest, so no flat top stands between them. Uncapped, so the slope
/// is wall rock like a mesa's falling top, not the dark level top.
pub(super) const WEDGE: Mass = Mass {
    fold: 0.35,
    capped: false,
    flush: false,
    cols: &[
        Col([-JITTER, 0.00], [-JITTER, 0.00], 0.02),
        Col([0.32, 0.55], [0.43, 0.48], 0.36),
        Col([0.34, 0.85], [0.51, 0.71], 0.63),
        Col([0.66, 1.0 + JITTER], [0.72, 0.81], 0.94),
        Col([1.00, 0.86], [0.90, 0.72], 1.0),
        Col([1.00, 0.00], [0.81, 0.25], 0.80),
        Col([0.56, 0.00], [0.53, 0.13], 0.40),
    ],
};

/// 0x04A2: a C of low mesa, open to the left, round its pan.
pub(super) const RING: Mass = Mass {
    fold: 0.6,
    capped: true,
    flush: false,
    cols: &[
        Col([0.07, 0.10], [0.09, 0.19], 1.0),
        Col([0.00, 0.40], [0.05, 0.40], 1.0),
        Col([0.11, 0.54], [0.14, 0.47], 1.0),
        Col([0.31, 0.54], [0.31, 0.47], 1.0),
        Col([0.45, 0.47], [0.41, 0.42], 1.0),
        Col([0.55, 0.35], [0.54, 0.27], 1.0),
        Col([0.66, 0.37], [0.70, 0.31], 1.0),
        Col([0.72, 0.54], [0.79, 0.53], 1.0),
        Col([0.50, 0.66], [0.54, 0.74], 1.0),
        Col([0.29, 0.88], [0.34, 0.86], 1.0),
        Col([0.32, 0.94], [0.36, 0.90], 1.0),
        Col([0.55, 0.97], [0.55, 0.88], 1.0),
        Col([0.68, 0.90], [0.67, 0.80], 1.0),
        Col([0.86, 0.94], [0.84, 0.84], 1.0),
        Col([1.00, 0.73], [0.94, 0.70], 1.0),
        Col([1.00, 0.52], [0.94, 0.53], 1.0),
        Col([0.87, 0.41], [0.82, 0.45], 1.0),
        Col([1.00, 0.20], [0.82, 0.36], 1.0),
        Col([0.80, 0.19], [0.74, 0.30], 1.0),
        Col([0.57, -JITTER], [0.57, 0.17], 1.0),
        Col([0.45, 0.00], [0.47, 0.17], 1.0),
        Col([0.34, 0.22], [0.38, 0.29], 1.0),
        Col([0.22, 0.10], [0.23, 0.20], 1.0),
    ],
};
/// The block apart from the ring's far arm.
pub(super) const RING_OUTLIER: Mass = Mass {
    fold: 0.5,
    capped: true,
    flush: false,
    cols: &[
        Col([0.15, 0.59], [0.15, 0.68], 0.85),
        Col([0.04, 0.74], [0.09, 0.75], 0.85),
        Col([0.10, 1.00], [0.12, 0.93], 0.85),
        Col([0.20, 1.00], [0.19, 0.93], 0.85),
        Col([0.24, 0.86], [0.20, 0.83], 0.85),
    ],
};
/// The ring's dry pan.
pub(super) const RING_PAN: [[f32; 2]; 5] = [
    [0.41, 0.66],
    [0.43, 0.38],
    [0.64, 0.30],
    [0.76, 0.54],
    [0.54, 0.70],
];

/// 0x04A5: the far bar, which hooks over at its end.
pub(super) const HOOK_BAR: Mass = Mass {
    fold: 0.6,
    capped: true,
    flush: false,
    cols: &[
        Col([0.46, 0.40], [0.53, 0.42], 1.0),
        Col([0.46, 0.63], [0.54, 0.62], 1.0),
        Col([0.55, 0.93], [0.62, 0.85], 0.85),
        Col([0.63, 1.00], [0.66, 0.90], 0.75),
        Col([0.85, 0.95], [0.81, 0.86], 0.75),
        Col([1.00, 0.80], [0.87, 0.79], 0.85),
        Col([0.76, 0.61], [0.69, 0.66], 1.0),
        Col([0.76, 0.36], [0.70, 0.39], 1.0),
        Col([0.62, 0.34], [0.62, 0.39], 1.0),
    ],
};
/// The near ramp, which rises to a cliff on the right.
pub(super) const HOOK_RAMP: Mass = Mass {
    fold: 0.6,
    capped: true,
    flush: false,
    cols: &[
        Col([0.00, 0.00], [0.00, 0.00], 0.02),
        Col([0.31, 0.19], [0.35, 0.16], 0.45),
        Col([0.63, 0.25], [0.66, 0.19], 0.78),
        Col([0.91, 0.46], [0.90, 0.38], 1.0),
        Col([1.00, 0.42], [0.95, 0.36], 1.0),
        Col([1.00, 0.00], [0.94, 0.05], 1.0),
        Col([0.55, 0.00], [0.57, 0.04], 0.60),
    ],
};

/// 0x04A7: the broad block across the far end.
pub(super) const SHARDS_BLOCK: Mass = Mass {
    fold: 0.6,
    capped: true,
    flush: false,
    cols: &[
        Col([0.18, 0.73], [0.24, 0.81], 1.0),
        Col([-JITTER, 0.91], [0.22, 0.90], 1.0),
        Col([0.13, 1.0 + JITTER], [0.27, 0.95], 1.0),
        Col([0.67, 1.00], [0.57, 0.96], 1.0),
        Col([0.61, 0.85], [0.56, 0.84], 1.0),
        Col([0.49, 0.75], [0.44, 0.82], 1.0),
        Col([0.36, 0.78], [0.35, 0.82], 1.0),
    ],
};
/// The nearer, crooked shard.
pub(super) const SHARDS_LEFT: Mass = Mass {
    fold: 0.25,
    capped: true,
    flush: false,
    cols: &[
        Col([0.61, 0.00], [0.61, 0.12], 1.0),
        Col([0.43, 0.21], [0.51, 0.28], 1.0),
        Col([0.54, 0.47], [0.59, 0.47], 1.0),
        Col([0.49, 0.65], [0.55, 0.64], 1.0),
        Col([0.55, 0.75], [0.58, 0.72], 1.0),
        Col([0.62, 0.75], [0.62, 0.72], 1.0),
        Col([0.68, 0.45], [0.64, 0.45], 1.0),
        Col([0.71, 0.13], [0.65, 0.16], 1.0),
    ],
};
/// The longer shard beside it.
pub(super) const SHARDS_RIGHT: Mass = Mass {
    fold: 0.4,
    capped: true,
    flush: false,
    cols: &[
        Col([0.76, 0.18], [0.77, 0.23], 1.0),
        Col([0.73, 0.64], [0.80, 0.63], 1.0),
        Col([0.67, 0.72], [0.74, 0.72], 1.0),
        Col([0.73, 0.91], [0.78, 0.84], 1.0),
        Col([0.91, 0.91], [0.87, 0.84], 1.0),
        Col([0.97, 0.81], [0.90, 0.79], 1.0),
        Col([0.94, 0.64], [0.87, 0.64], 1.0),
        Col([1.00, 0.48], [0.90, 0.49], 1.0),
        Col([0.85, 0.22], [0.80, 0.25], 1.0),
    ],
};

/// 0x0497: the west mesa of a cleft ridge.
pub(super) const RIDGE_WEST: Mass = Mass {
    fold: 0.6,
    capped: true,
    flush: true,
    cols: &[
        Col([0.00, 1.00], [0.00, 0.90], 1.0),
        Col([0.15, 0.85], [0.10, 0.80], 1.0),
        Col([0.30, 0.95], [0.30, 0.75], 1.0),
        Col([0.45, 0.90], [0.40, 0.65], 1.0),
        Col([0.40, 0.10], [0.35, 0.30], 1.0),
        Col([0.25, 0.15], [0.20, 0.35], 1.0),
        Col([0.10, 0.25], [0.10, 0.45], 1.0),
        Col([0.00, 0.45], [0.00, 0.60], 1.0),
    ],
};

/// Its east mesa.
pub(super) const RIDGE_EAST: Mass = Mass {
    fold: 0.6,
    capped: true,
    flush: true,
    cols: &[
        Col([0.55, 0.90], [0.60, 0.65], 1.0),
        Col([0.75, 0.80], [0.75, 0.55], 1.0),
        Col([1.00, 0.90], [1.00, 0.60], 1.0),
        Col([1.00, 0.00], [1.00, 0.00], 1.0),
        Col([0.80, 0.00], [0.80, 0.00], 1.0),
        Col([0.70, 0.05], [0.70, 0.15], 1.0),
        Col([0.55, 0.10], [0.60, 0.25], 1.0),
    ],
};

/// The low saddle across the cleft.
pub(super) const RIDGE_SADDLE: Mass = Mass {
    fold: 0.4,
    capped: false,
    flush: true,
    cols: &[
        Col([0.35, 0.85], [0.35, 0.70], 0.55),
        Col([0.60, 0.85], [0.60, 0.70], 0.55),
        Col([0.60, 0.10], [0.60, 0.25], 0.55),
        Col([0.35, 0.15], [0.35, 0.30], 0.55),
    ],
};

/// 0x0484: the butte on the far side of a lake inlet.
pub(super) const POOL_NORTH: Mass = Mass {
    fold: 0.6,
    capped: true,
    flush: true,
    cols: &[
        Col([0.60, 1.00], [0.70, 1.00], 1.0),
        Col([1.00, 1.00], [1.00, 1.00], 1.0),
        Col([1.00, 0.65], [1.00, 0.65], 1.0),
        Col([0.85, 0.60], [0.85, 0.65], 1.0),
        Col([0.75, 0.65], [0.75, 0.70], 1.0),
        Col([0.60, 0.70], [0.65, 0.75], 1.0),
        Col([0.50, 0.85], [0.60, 0.85], 1.0),
    ],
};

/// The butte on its near side.
pub(super) const POOL_SOUTH: Mass = Mass {
    fold: 0.6,
    capped: true,
    flush: true,
    cols: &[
        Col([0.60, 0.45], [0.65, 0.40], 1.0),
        Col([0.85, 0.50], [0.85, 0.45], 1.0),
        Col([1.00, 0.50], [1.00, 0.50], 1.0),
        Col([1.00, 0.00], [1.00, 0.15], 1.0),
        Col([0.70, 0.20], [0.80, 0.25], 1.0),
        Col([0.50, 0.25], [0.65, 0.35], 1.0),
    ],
};

/// The saddle that closes the inlet's head.
pub(super) const POOL_SADDLE: Mass = Mass {
    fold: 0.4,
    capped: false,
    flush: true,
    cols: &[
        Col([0.55, 0.70], [0.60, 0.65], 0.84),
        Col([0.75, 0.70], [0.75, 0.65], 0.84),
        Col([0.80, 0.45], [0.75, 0.45], 0.84),
        Col([0.60, 0.40], [0.65, 0.45], 0.84),
    ],
};

/// The low terrace that runs out to the point.
pub(super) const POOL_BENCH: Mass = Mass {
    fold: 0.7,
    capped: false,
    flush: true,
    cols: &[
        Col([0.25, 0.65], [0.30, 0.60], 0.45),
        Col([0.40, 0.85], [0.45, 0.80], 0.45),
        Col([0.65, 0.85], [0.60, 0.80], 0.45),
        Col([0.70, 0.45], [0.70, 0.45], 0.45),
        Col([0.60, 0.20], [0.60, 0.25], 0.45),
        Col([0.20, 0.10], [0.25, 0.20], 0.45),
        Col([0.00, 0.25], [0.10, 0.25], 0.45),
        Col([0.10, 0.45], [0.15, 0.45], 0.45),
    ],
};

/// The cleft ridge's floor, along its near side: the same rosy tan as the pan it meets.
pub(super) const CLEFT_FLOOR: [[f32; 2]; 7] = [
    [0.05, 0.00],
    [0.80, 0.00],
    [0.65, 0.10],
    [0.55, 0.25],
    [0.40, 0.30],
    [0.25, 0.30],
    [0.05, 0.40],
];

/// 0x047A: a capped crag against the tile's sides.
pub(super) const CAPPED_CRAG: Mass = Mass {
    fold: 0.6,
    capped: true,
    flush: true,
    cols: &[
        Col([0.00, 0.35], [0.20, 0.40], 0.7),
        Col([0.20, 0.65], [0.30, 0.65], 1.0),
        Col([0.15, 1.00], [0.25, 0.90], 1.0),
        Col([1.00, 1.00], [1.00, 1.00], 1.0),
        Col([1.00, 0.00], [1.00, 0.30], 1.0),
        Col([0.75, 0.25], [0.75, 0.40], 1.0),
        Col([0.40, 0.15], [0.50, 0.45], 0.9),
    ],
};
/// 0x047C: a cliff aproned out to the far side.
pub(super) const APRON: Mass = Mass {
    fold: 0.6,
    capped: true,
    flush: true,
    cols: &[
        Col([0.00, 0.00], [0.00, 0.00], 1.0),
        Col([0.00, 1.00], [0.00, 0.65], 1.0),
        Col([0.35, 1.00], [0.29, 0.65], 1.0),
        Col([0.76, 0.90], [0.41, 0.55], 1.0),
        Col([0.94, 0.70], [0.53, 0.40], 1.0),
        Col([0.94, 0.35], [0.65, 0.25], 1.0),
        Col([1.00, 0.25], [0.65, 0.20], 1.0),
        Col([0.88, 0.00], [0.65, 0.00], 1.0),
    ],
};
/// 0x0486: a point cliff jutting from the far side.
pub(super) const POINT: Mass = Mass {
    fold: 0.6,
    capped: true,
    flush: true,
    cols: &[
        Col([0.50, 0.00], [0.65, 0.05], 1.0),
        Col([0.00, 0.50], [0.45, 0.40], 1.0),
        Col([0.00, 1.00], [0.55, 0.65], 1.0),
        Col([1.00, 1.00], [1.00, 0.65], 1.0),
        Col([1.00, 0.00], [1.00, 0.05], 1.0),
    ],
};
/// 0x0488: a shoulder cliff along the near edge.
pub(super) const SHOULDER: Mass = Mass {
    fold: 0.6,
    capped: true,
    flush: true,
    cols: &[
        Col([0.00, 0.00], [0.00, 0.00], 1.0),
        Col([0.00, 0.75], [0.00, 0.65], 1.0),
        Col([0.56, 1.00], [0.28, 0.55], 1.0),
        Col([0.83, 0.80], [0.56, 0.55], 1.0),
        Col([1.00, 0.40], [0.72, 0.30], 1.0),
        Col([0.89, 0.00], [0.61, 0.00], 1.0),
    ],
};
/// 0x0495: a slanting cliff mass.
pub(super) const SLANT: Mass = Mass {
    fold: 0.6,
    capped: true,
    flush: true,
    cols: &[
        Col([0.00, 0.00], [0.00, 0.44], 1.0),
        Col([0.00, 1.00], [0.00, 1.00], 1.0),
        Col([1.00, 1.00], [0.80, 1.00], 1.0),
        Col([0.80, 0.50], [0.55, 0.72], 1.0),
        Col([0.65, 0.11], [0.40, 0.56], 1.0),
        Col([0.20, 0.06], [0.15, 0.44], 1.0),
    ],
};

/// 0x047E: the gorge's north-west corner mass.
pub(super) const GORGE_NW: Mass = Mass {
    fold: 0.6,
    capped: true,
    flush: true,
    cols: &[
        Col([0.00, 0.65], [0.00, 0.70], 1.0),
        Col([0.00, 1.00], [0.00, 1.00], 1.0),
        Col([0.22, 1.00], [0.18, 1.00], 1.0),
        Col([0.25, 0.85], [0.15, 0.85], 1.0),
        Col([0.15, 0.70], [0.10, 0.74], 1.0),
    ],
};
/// The gorge's north-east corner mass.
pub(super) const GORGE_NE: Mass = Mass {
    fold: 0.6,
    capped: true,
    flush: true,
    cols: &[
        Col([0.78, 0.85], [0.85, 0.85], 1.0),
        Col([0.76, 1.00], [0.80, 1.00], 1.0),
        Col([1.00, 1.00], [1.00, 1.00], 1.0),
        Col([1.00, 0.65], [1.00, 0.70], 1.0),
        Col([0.88, 0.70], [0.90, 0.75], 1.0),
    ],
};
/// The gorge's south-west corner mass.
pub(super) const GORGE_SW: Mass = Mass {
    fold: 0.6,
    capped: true,
    flush: true,
    cols: &[
        Col([0.00, 0.10], [0.00, 0.15], 1.0),
        Col([0.00, 0.35], [0.00, 0.30], 1.0),
        Col([0.28, 0.30], [0.22, 0.27], 1.0),
        Col([0.30, 0.05], [0.24, 0.10], 1.0),
        Col([0.12, 0.00], [0.10, 0.08], 1.0),
    ],
};
/// The gorge's south-east corner mass.
pub(super) const GORGE_SE: Mass = Mass {
    fold: 0.6,
    capped: true,
    flush: true,
    cols: &[
        Col([0.70, 0.05], [0.76, 0.10], 1.0),
        Col([0.72, 0.32], [0.76, 0.28], 1.0),
        Col([1.00, 0.38], [1.00, 0.33], 1.0),
        Col([0.92, 0.02], [0.90, 0.08], 1.0),
    ],
};

/// The gorge pool's water, running a little under its corner masses so no gap shows.
pub(super) const GORGE_WATER: [[f32; 2]; 10] = [
    [0.20, 0.27],
    [0.80, 0.27],
    [1.00, 0.33],
    [1.00, 0.72],
    [0.84, 0.86],
    [0.84, 1.00],
    [0.16, 1.00],
    [0.16, 0.86],
    [0.00, 0.72],
    [0.00, 0.33],
];

/// 0x0480: the north cliff of an edge pool.
pub(super) const EDGE_NORTH: Mass = Mass {
    fold: 0.6,
    capped: true,
    flush: true,
    cols: &[
        Col([0.00, 0.60], [0.00, 0.60], 1.0),
        Col([0.00, 1.00], [0.00, 1.00], 1.0),
        Col([0.75, 1.00], [0.55, 1.00], 1.0),
        Col([1.00, 0.95], [0.65, 0.90], 1.0),
        Col([0.85, 0.75], [0.65, 0.70], 1.0),
        Col([0.95, 0.60], [0.70, 0.60], 1.0),
        Col([0.45, 0.60], [0.45, 0.62], 1.0),
    ],
};
/// The south cliff of the edge pool.
pub(super) const EDGE_SOUTH: Mass = Mass {
    fold: 0.6,
    capped: true,
    flush: true,
    cols: &[
        Col([0.00, 0.00], [0.00, 0.00], 1.0),
        Col([0.00, 0.40], [0.00, 0.42], 1.0),
        Col([0.45, 0.40], [0.45, 0.38], 1.0),
        Col([0.95, 0.45], [0.70, 0.45], 1.0),
        Col([0.90, 0.20], [0.65, 0.20], 1.0),
        Col([0.65, 0.00], [0.55, 0.00], 1.0),
        Col([0.35, 0.05], [0.35, 0.05], 1.0),
    ],
};
/// The low saddle between the edge pool's cliffs.
pub(super) const EDGE_SADDLE: Mass = Mass {
    fold: 0.4,
    capped: false,
    flush: true,
    cols: &[
        Col([0.40, 0.65], [0.45, 0.62], 0.84),
        Col([0.92, 0.65], [0.68, 0.62], 0.84),
        Col([0.92, 0.35], [0.68, 0.38], 0.84),
        Col([0.40, 0.35], [0.45, 0.38], 0.84),
    ],
};

/// 0x0482: the west mass of an inlet.
pub(super) const INLET_WEST: Mass = Mass {
    fold: 0.6,
    capped: true,
    flush: true,
    cols: &[
        Col([0.00, 0.00], [0.00, 0.00], 1.0),
        Col([0.00, 0.75], [0.00, 0.70], 1.0),
        Col([0.15, 0.95], [0.20, 0.80], 1.0),
        Col([0.52, 1.00], [0.52, 0.80], 1.0),
        Col([0.52, 0.55], [0.52, 0.55], 1.0),
        Col([0.40, 0.30], [0.35, 0.30], 1.0),
        Col([0.25, 0.00], [0.20, 0.00], 1.0),
    ],
};
/// The east mass of the inlet.
pub(super) const INLET_EAST: Mass = Mass {
    fold: 0.6,
    capped: true,
    flush: true,
    cols: &[
        Col([0.48, 0.55], [0.48, 0.55], 1.0),
        Col([0.48, 1.00], [0.48, 0.80], 1.0),
        Col([0.70, 0.90], [0.70, 0.75], 1.0),
        Col([1.00, 0.75], [1.00, 0.65], 1.0),
        Col([1.00, 0.00], [1.00, 0.00], 1.0),
        Col([0.75, 0.00], [0.80, 0.00], 1.0),
        Col([0.65, 0.30], [0.70, 0.30], 1.0),
    ],
};

/// 0x049F: the west mass of a pool basin.
pub(super) const BASIN_WEST: Mass = Mass {
    fold: 0.6,
    capped: true,
    flush: false,
    cols: &[
        Col([-JITTER, 0.10], [0.10, 0.15], 1.0),
        Col([0.12, 0.57], [0.17, 0.52], 1.0),
        Col([0.23, 0.75], [0.27, 0.68], 1.0),
        Col([0.42, 0.85], [0.40, 0.70], 1.0),
        Col([0.35, 0.55], [0.35, 0.55], 1.0),
        Col([0.25, 0.25], [0.25, 0.25], 1.0),
        Col([0.33, -JITTER], [0.33, 0.05], 1.0),
    ],
};
/// The north mass of the pool basin.
pub(super) const BASIN_NORTH: Mass = Mass {
    fold: 0.6,
    capped: true,
    flush: false,
    cols: &[
        Col([0.42, 0.85], [0.40, 0.70], 1.0),
        Col([0.72, 1.00], [0.70, 0.90], 1.0),
        Col([0.88, 0.96], [0.85, 0.85], 1.0),
        Col([1.00, 0.62], [0.92, 0.62], 1.0),
        Col([0.70, 0.55], [0.70, 0.55], 1.0),
        Col([0.55, 0.65], [0.55, 0.65], 1.0),
    ],
};
/// The east mass of the pool basin.
pub(super) const BASIN_EAST: Mass = Mass {
    fold: 0.6,
    capped: true,
    flush: false,
    cols: &[
        Col([0.70, 0.55], [0.72, 0.52], 1.0),
        Col([1.00, 0.62], [0.92, 0.60], 1.0),
        Col([0.92, 0.44], [0.85, 0.42], 1.0),
        Col([0.98, 0.30], [0.90, 0.28], 1.0),
        Col([0.88, 0.05], [0.83, 0.12], 1.0),
        Col([0.65, 0.00], [0.65, 0.08], 1.0),
        Col([0.65, 0.22], [0.68, 0.22], 1.0),
    ],
};
/// The low south mass of the pool basin.
pub(super) const BASIN_SOUTH: Mass = Mass {
    fold: 0.0,
    capped: true,
    flush: false,
    cols: &[
        Col([0.33, 0.00], [0.33, 0.05], 0.8),
        Col([0.19, 0.25], [0.20, 0.24], 0.8),
        Col([0.74, 0.22], [0.75, 0.22], 0.8),
        Col([0.65, 0.00], [0.65, 0.08], 0.8),
    ],
};

/// The south rim west of the channel through it.
pub(super) const BASIN_SOUTH_WEST: Mass = Mass {
    fold: 0.0,
    capped: true,
    flush: false,
    cols: &[
        Col([0.33, 0.00], [0.33, 0.05], 0.8),
        Col([0.19, 0.25], [0.20, 0.24], 0.8),
        Col([0.43, 0.23], [0.43, 0.22], 0.8),
        Col([0.45, 0.00], [0.45, 0.06], 0.8),
    ],
};
/// The south rim east of the channel.
pub(super) const BASIN_SOUTH_EAST: Mass = Mass {
    fold: 0.0,
    capped: true,
    flush: false,
    cols: &[
        Col([0.55, 0.00], [0.55, 0.06], 0.8),
        Col([0.57, 0.23], [0.57, 0.22], 0.8),
        Col([0.74, 0.22], [0.75, 0.22], 0.8),
        Col([0.65, 0.00], [0.65, 0.08], 0.8),
    ],
};
