//! The gallows: a deck on four tapered legs with a real trapdoor opening, two uprights and a
//! crossbar along `x`, the rope and noose, then braces, the dropped leaf, plank seams and a
//! ladder.

use super::lofted;
use crate::prelude::*;
use crate::solid::{Ends, SideShading, circle};

/// The deck's and crossbar's timber.
pub(super) const DECK: Colour = swatch::WOOD;
/// The rope.
pub(super) const ROPE: Colour = swatch::DESERT;
/// The legs, uprights, braces and seams.
const TIMBER: Colour = swatch::DARK_WOOD;
/// The dropped trapdoor.
const LEAF: Colour = swatch::BLACK;

/// The deck's far edge, short of the box's front to leave room for the ladder.
const FRONT: f32 = 0.86;

/// A closed square beam between two box shares, `half` of the box width thick.
fn beam(b: Box3, from: [f32; 3], to: [f32; 3], across: [f32; 3], half: f32) -> Solid {
    Solid::beam(b.point_at(from), b.point_at(to), across, half * b.width())
}

/// Builds the gallows into `m`, in budget order.
pub(super) fn build(b: Box3, budget: &mut Budget, m: &mut Model) {
    let mut legs = Model::new();
    for x in [0.075f32, 0.925] {
        for z in [0.065f32, FRONT - 0.065] {
            let square = |y: f32, half: f32| {
                [[-1.0f32, -1.0f32], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]]
                    .iter()
                    .map(|&[sx, sz]| b.point_at([x + sx * half, y, z + sz * half]))
                    .collect::<Vec<_>>()
            };
            legs.add(
                lofted(&[square(0.0, 0.030), square(0.500, 0.046)]),
                TIMBER,
                Look::Flat,
            );
        }
    }
    m.try_add(budget, legs);
    let mut deck = Model::new();
    // The side boards overlap the front and back ones and sit a shade lower, so no two share an
    // edge or a face.
    for (lo, hi) in [
        ([0.000, 0.470, 0.000], [1.000, 0.540, 0.290]),
        ([0.000, 0.470, 0.570], [1.000, 0.540, FRONT]),
        ([0.004, 0.473, 0.280], [0.345, 0.537, 0.580]),
        ([0.655, 0.473, 0.280], [0.996, 0.537, 0.580]),
    ] {
        deck.add(
            b.part(lo, hi).map_or_else(Solid::default, Solid::box_),
            DECK,
            Look::Flat,
        );
    }
    m.try_add(budget, deck);
    let mut frame = Model::new();
    for x in [0.065f32, 0.935] {
        frame.add(
            b.part([x - 0.035, 0.505, 0.392], [x + 0.035, 0.970, 0.462])
                .map_or_else(Solid::default, Solid::box_),
            TIMBER,
            Look::Flat,
        );
    }
    frame.add(
        b.part([0.000, 0.935, 0.387], [1.000, 1.000, 0.467])
            .map_or_else(Solid::default, Solid::box_),
        DECK,
        Look::Flat,
    );
    m.try_add(budget, frame);
    let w = b.width();
    let rope = crate::solid::rod(
        b.point_at([0.5, 0.945, 0.427]),
        b.point_at([0.5, 0.775, 0.427]),
        0.011 * w,
        6,
    );
    m.try_add_solid(budget, rope, ROPE, Look::Flat);
    let mut knees = Model::new();
    for (post, bar) in [(0.085f32, 0.230f32), (0.915, 0.770)] {
        knees.add(
            beam(
                b,
                [post, 0.800, 0.427],
                [bar, 0.950, 0.427],
                [0.0, 0.0, 1.0],
                0.022,
            ),
            TIMBER,
            Look::Flat,
        );
    }
    m.try_add(budget, knees);
    m.try_add_solid(
        budget,
        b.part([0.360, 0.195, 0.292], [0.640, 0.490, 0.320])
            .map_or_else(Solid::default, Solid::box_),
        LEAF,
        Look::Flat,
    );
    noose(b, budget, m);
    braces(b, budget, m);
    seams(b, budget, m);
    ladder(b, budget, m);
}

/// Adds the rope loop at the rope's end, facing `+z`.
fn noose(b: Box3, budget: &mut Budget, m: &mut Model) {
    let loop_: Vec<_> = (0..12)
        .map(|k| {
            let (sin, cos) = (std::f32::consts::TAU * k as f32 / 12.0).sin_cos();
            (
                b.point_at([0.5 + 0.055 * sin, 0.705 + 0.075 * cos, 0.427]),
                1.0,
            )
        })
        .collect();
    let rope = circle(0.0115 * b.width(), 4, 0.5);
    if let Ok(solid) = Solid::sweep(
        &rope,
        &loop_,
        [0.0, 0.0, 1.0],
        Ends::Closed,
        SideShading::Smooth,
    ) {
        m.try_add_solid(budget, solid, ROPE, Look::Gouraud);
    }
}

/// Adds crossed braces between the legs on all four sides.
fn braces(b: Box3, budget: &mut Budget, m: &mut Model) {
    let mut braces = Model::new();
    let (low, high) = (0.075f32, 0.450f32);
    let (back, fore) = (0.065f32, FRONT - 0.065);
    for z in [back, fore] {
        for (from, to, half) in [(0.085f32, 0.915f32, 0.014f32), (0.915, 0.085, 0.012)] {
            braces.add(
                beam(b, [from, low, z], [to, high, z], [0.0, 0.0, 1.0], half),
                TIMBER,
                Look::Flat,
            );
        }
    }
    for x in [0.075f32, 0.925] {
        for (from, to, half) in [(back, fore, 0.014f32), (fore, back, 0.012)] {
            braces.add(
                beam(b, [x, low, from], [x, high, to], [1.0, 0.0, 0.0], half),
                TIMBER,
                Look::Flat,
            );
        }
    }
    m.try_add(budget, braces);
}

/// Adds the dark gaps between the deck's planks.
fn seams(b: Box3, budget: &mut Budget, m: &mut Model) {
    let mut seams = Model::new();
    for z in [0.095f32, 0.190, 0.665, 0.760] {
        seams.add(
            b.part([0.008, 0.530, z - 0.005], [0.992, 0.544, z + 0.005])
                .map_or_else(Solid::default, Solid::box_),
            TIMBER,
            Look::Flat,
        );
    }
    for z in [0.375f32, 0.480] {
        for (x0, x1) in [(0.012f32, 0.338f32), (0.662, 0.988)] {
            seams.add(
                b.part([x0, 0.528, z - 0.005], [x1, 0.543, z + 0.005])
                    .map_or_else(Solid::default, Solid::box_),
                TIMBER,
                Look::Flat,
            );
        }
    }
    m.try_add(budget, seams);
}

/// Adds the ladder leaning on the deck's front edge.
fn ladder(b: Box3, budget: &mut Budget, m: &mut Model) {
    let mut ladder = Model::new();
    let (foot, head) = (0.978f32, FRONT - 0.005);
    for x in [0.640f32, 0.840] {
        ladder.add(
            beam(
                b,
                [x, 0.014, foot],
                [x, 0.560, head],
                [1.0, 0.0, 0.0],
                0.016,
            ),
            DECK,
            Look::Flat,
        );
    }
    for k in 1..=5u8 {
        let t = f32::from(k) / 6.0;
        let (y, z) = (0.014 + t * 0.546, foot + t * (head - foot));
        ladder.add(
            beam(b, [0.645, y, z], [0.835, y, z], [0.0, 0.0, 1.0], 0.011),
            TIMBER,
            Look::Flat,
        );
    }
    m.try_add(budget, ladder);
}
