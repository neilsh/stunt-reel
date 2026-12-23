//! The civic landmarks: Union Station, the White House, the Los Angeles Coliseum and the
//! Parthenon.

use crate::parts::arcade::{Arcade, Head, arcade};
use crate::parts::bands::{paint, windows};
use crate::prelude::*;
use crate::solid::{strip, taper_box};

use super::{add, add_box, add_outline_tier, ellipse, loop_at, part, upright};

/// Likeness colour: cream stucco.
const CREAM: Colour = Colour::hex(0xd8_cc_b0);
/// Likeness colour: red clay tile.
const TILE: Colour = Colour::hex(0xa8_48_2c);
/// Likeness colour: the running track.
const TRACK: Colour = Colour::hex(0xa8_5a_3c);
/// Likeness colour: tiered concrete seating.
const SEAT: Colour = Colour::hex(0xb8_a8_88);
/// Likeness colour: the outer wall.
const WALL: Colour = Colour::hex(0xc4_b4_98);
/// Likeness colour: Pentelic marble.
const STONE: Colour = Colour::hex(0xb8_b0_a4);

/// Adds the tapered solid over the shares `lo` to `hi` of `b` in `colour`, when `budget`
/// can pay.
fn add_taper(
    m: &mut Model,
    budget: &mut Budget,
    b: Box3,
    insets: [f32; 4],
    lo: [f32; 3],
    hi: [f32; 3],
    colour: Colour,
) {
    if let Some(piece) = part(b, lo, hi) {
        add(m, budget, taper_box(insets, true).fit_box(piece), colour);
    }
}

/// Union Station, Los Angeles (`b` is x-long, its front and loggia on `+z`, the clock tower
/// at the `+x` end): long low halls of cream stucco under red clay-tile roofs, a taller
/// waiting room in the middle and an arcaded loggia along the patio front, all in the back part
/// of the box: films run a train and a camera along the front of it.
/// Spends `budget` in the order below, so the last pieces drop first.
pub(super) fn union_station(b: Box3, budget: &mut Budget, m: &mut Model) {
    add_box(
        m,
        budget,
        b,
        [0.0, 0.0, 0.0],
        [1.0, 0.03, 0.66],
        swatch::CONCRETE.lighter(0.1),
    );
    // A walk out to the front of the box, low enough for the train to pass over.
    add_box(
        m,
        budget,
        b,
        [0.64, 0.0, 0.66],
        [0.74, 0.005, 1.0],
        swatch::CONCRETE.lighter(0.1),
    );
    // Every piece below is placed in a box moved back by 0.30 of the depth.
    let back = |[x, y, z]: [f32; 3]| [x, y, z - 0.30 * b.length()];
    let Ok(b) = Box3::try_new(back(b.min()), back(b.max())) else {
        return;
    };
    add_box(m, budget, b, [0.0, 0.03, 0.30], [0.74, 0.30, 0.80], CREAM);
    add_taper(
        m,
        budget,
        b,
        [0.0, 0.0, 0.5, 0.5],
        [0.0, 0.30, 0.30],
        [0.74, 0.42, 0.80],
        TILE,
    );
    add_box(m, budget, b, [0.22, 0.30, 0.38], [0.56, 0.46, 0.72], CREAM);
    add_taper(
        m,
        budget,
        b,
        [0.0, 0.0, 0.5, 0.5],
        [0.22, 0.46, 0.38],
        [0.56, 0.58, 0.72],
        TILE,
    );
    // The clock tower at the `+x` end, in three stages under a pyramid roof.
    add_box(m, budget, b, [0.78, 0.03, 0.36], [0.92, 0.50, 0.72], CREAM);
    add_box(
        m,
        budget,
        b,
        [0.795, 0.50, 0.375],
        [0.905, 0.72, 0.705],
        CREAM.lighter(0.04),
    );
    add_box(m, budget, b, [0.78, 0.72, 0.36], [0.92, 0.82, 0.72], CREAM);
    add_taper(
        m,
        budget,
        b,
        [0.5, 0.5, 0.5, 0.5],
        [0.775, 0.82, 0.355],
        [0.925, 0.98, 0.725],
        TILE,
    );
    // The clock faces, white panels proud of the belfry stage.
    for (lo, hi) in [
        ([0.82, 0.735, 0.352], [0.88, 0.805, 0.36]),
        ([0.82, 0.735, 0.72], [0.88, 0.805, 0.728]),
        ([0.772, 0.735, 0.47], [0.78, 0.805, 0.61]),
        ([0.92, 0.735, 0.47], [0.928, 0.805, 0.61]),
    ] {
        add_box(m, budget, b, lo, hi, swatch::WHITE);
    }
    // The arcaded loggia along the patio front, under its shed roof.
    if let Some(piece) = part(b, [0.0, 0.03, 0.80], [0.62, 0.26, 0.88]) {
        let detail = Detail::from_budget(budget.0);
        m.try_add(
            budget,
            arcade(
                piece,
                Axis::X,
                Arcade {
                    openings: 12,
                    opening_share: 0.62,
                    spring: 0.55,
                    head: Head::Round,
                    sill: 0.0,
                },
                detail,
                CREAM.darker(0.04),
            ),
        );
    }
    add_taper(
        m,
        budget,
        b,
        [0.0, 0.0, 0.0, 1.0],
        [0.0, 0.26, 0.80],
        [0.62, 0.31, 0.90],
        TILE,
    );
}

/// The White House, Washington (`b` is x-long, its north portico on `+z`): a two-storey
/// sandstone mansion painted white on a raised basement under a parapet roof, the north
/// portico of four Ionic columns across under a triangular pediment, the curved south portico, and
/// the lower East and West Wings, on lawns.
/// Spends `budget` in the order below, so the last pieces drop first.
pub(super) fn white_house(b: Box3, budget: &mut Budget, m: &mut Model) {
    let white = swatch::WHITE;
    add_box(
        m,
        budget,
        b,
        [0.0, 0.0, 0.0],
        [1.0, 0.05, 1.0],
        swatch::GRASS,
    );
    m.ground(GroundKind::Grass, |c| c == swatch::GRASS.0);
    if let Some(piece) = part(b, [0.20, 0.05, 0.30], [0.80, 0.58, 0.70]) {
        let panes = windows(swatch::GLASS.lighter(0.15), 3, 9, 0.06);
        for face in [BoxFace::N, BoxFace::S] {
            m.try_add(budget, paint(&piece.face_frame(face), white, &panes));
        }
        for face in [BoxFace::E, BoxFace::W] {
            m.try_add(
                budget,
                paint(&piece.face_frame(face), white.darker(0.03), &[]),
            );
        }
        m.try_add(
            budget,
            paint(&piece.face_frame(BoxFace::Top), white.darker(0.1), &[]),
        );
    }
    add_box(
        m,
        budget,
        b,
        [0.0, 0.05, 0.38],
        [0.20, 0.30, 0.62],
        white.darker(0.03),
    );
    add_box(
        m,
        budget,
        b,
        [0.80, 0.05, 0.38],
        [1.0, 0.30, 0.62],
        white.darker(0.03),
    );
    add_box(
        m,
        budget,
        b,
        [0.20, 0.58, 0.30],
        [0.80, 0.61, 0.70],
        white.darker(0.12),
    );
    // The north portico: four columns across under an entablature and a triangular pediment.
    for x in [0.37, 0.457, 0.543, 0.63] {
        add(
            m,
            budget,
            upright(b, [x, 0.80], [0.05, 0.52], 0.026, 0.85, 8),
            white.lighter(0.03),
        );
    }
    add_box(m, budget, b, [0.33, 0.52, 0.74], [0.67, 0.56, 0.86], white);
    add_taper(
        m,
        budget,
        b,
        [0.5, 0.5, 0.0, 0.0],
        [0.33, 0.56, 0.74],
        [0.67, 0.66, 0.86],
        white.lighter(0.03),
    );
    // The curved south portico, with its flared roof slab.
    let bow = ellipse([0.5, 0.30], [0.12, 0.10], 12);
    add_outline_tier(
        m,
        budget,
        b,
        &bow,
        [0.05, 0.40],
        [1.0, 1.0],
        white.darker(0.04),
    );
    add_outline_tier(
        m,
        budget,
        b,
        &bow,
        [0.40, 0.43],
        [1.04, 1.04],
        white.darker(0.12),
    );
    // The flag over the roof.
    add_box(
        m,
        budget,
        b,
        [0.495, 0.61, 0.49],
        [0.505, 0.98, 0.50],
        swatch::GREY,
    );
    add_box(
        m,
        budget,
        b,
        [0.505, 0.88, 0.488],
        [0.56, 0.96, 0.495],
        swatch::RED,
    );
}

/// The Los Angeles Memorial Coliseum (`b` is z-long, the peristyle at the `-z` end): a huge
/// elliptical bowl of tiered concrete seating round an oval running track and grass field,
/// its outer wall, and at the east end the peristyle, a colonnade of round
/// arches carrying the Olympic torch.
/// Spends `budget` in the order below, so the last pieces drop first.
pub(super) fn la_coliseum(b: Box3, budget: &mut Budget, m: &mut Model) {
    add_outline_tier(
        m,
        budget,
        b,
        &ellipse([0.5, 0.5], [0.22, 0.36], 24),
        [0.0, 0.10],
        [1.0, 1.0],
        swatch::GRASS,
    );
    m.ground(GroundKind::Grass, |c| c == swatch::GRASS.0);
    let track = |half: [f32; 2]| loop_at(b, half, 0.10);
    add(
        m,
        budget,
        strip(&track([0.27, 0.41]), &track([0.22, 0.36])),
        TRACK,
    );
    m.ground(GroundKind::Sand, |c| c == TRACK.0);
    add(
        m,
        budget,
        strip(
            &loop_at(b, [0.35, 0.45], 0.32),
            &loop_at(b, [0.27, 0.41], 0.10),
        ),
        SEAT,
    );
    add(
        m,
        budget,
        strip(
            &loop_at(b, [0.36, 0.455], 0.32),
            &loop_at(b, [0.35, 0.45], 0.32),
        ),
        WALL,
    );
    add(
        m,
        budget,
        strip(
            &loop_at(b, [0.46, 0.495], 0.62),
            &loop_at(b, [0.36, 0.455], 0.32),
        ),
        SEAT.darker(0.1),
    );
    add(
        m,
        budget,
        strip(
            &loop_at(b, [0.50, 0.50], 0.62),
            &loop_at(b, [0.50, 0.50], 0.0),
        ),
        WALL,
    );
    add(
        m,
        budget,
        strip(
            &loop_at(b, [0.50, 0.50], 0.62),
            &loop_at(b, [0.46, 0.495], 0.62),
        ),
        WALL.lighter(0.1),
    );
    // The peristyle at the `-z` end: an arcaded wall carrying the torch tower.
    if let Some(piece) = part(b, [0.26, 0.0, 0.0], [0.74, 0.90, 0.05]) {
        let detail = Detail::from_budget(budget.0);
        m.try_add(
            budget,
            arcade(
                piece,
                Axis::X,
                Arcade {
                    openings: 9,
                    opening_share: 0.7,
                    spring: 0.5,
                    head: Head::Round,
                    sill: 0.0,
                },
                detail,
                WALL.lighter(0.08),
            ),
        );
    }
    // The end pylons of the colonnade, standing clear above the rim.
    for (x0, x1) in [(0.23, 0.27), (0.73, 0.77)] {
        add_box(
            m,
            budget,
            b,
            [x0, 0.0, 0.0],
            [x1, 0.96, 0.06],
            WALL.lighter(0.15),
        );
    }
    add_box(
        m,
        budget,
        b,
        [0.46, 0.90, 0.0],
        [0.54, 0.96, 0.05],
        WALL.lighter(0.08),
    );
    add(
        m,
        budget,
        upright(b, [0.5, 0.025], [0.96, 1.0], 0.8, 0.0, 6),
        swatch::GOLD,
    );
}

/// The Parthenon, Athens (`b` is square, its gable ends facing `±z`): a Doric temple of
/// Pentelic marble on a three-step base, a peristyle of 8 columns across each end and 17
/// along each side round the inner cella, under a low-pitched gabled roof with a triangular
/// pediment at each end.
/// Spends `budget` in the order below, so the last pieces drop first.
pub(super) fn parthenon(b: Box3, budget: &mut Budget, m: &mut Model) {
    add_box(
        m,
        budget,
        b,
        [0.0, 0.0, 0.0],
        [1.0, 0.05, 1.0],
        STONE.darker(0.04),
    );
    add_box(m, budget, b, [0.03, 0.05, 0.03], [0.97, 0.09, 0.97], STONE);
    add_box(
        m,
        budget,
        b,
        [0.06, 0.09, 0.06],
        [0.94, 0.13, 0.94],
        STONE.lighter(0.02),
    );
    add_box(
        m,
        budget,
        b,
        [0.22, 0.13, 0.18],
        [0.78, 0.62, 0.82],
        STONE.darker(0.08),
    );
    add_box(
        m,
        budget,
        b,
        [0.07, 0.62, 0.07],
        [0.93, 0.70, 0.93],
        STONE.lighter(0.04),
    );
    // The peristyle: 8 columns across each end and 17 along each side, corners shared.
    for z in [0.09, 0.91] {
        for k in 0..8u8 {
            let x = 0.09 + f32::from(k) * (0.82 / 7.0);
            add(
                m,
                budget,
                upright(b, [x, z], [0.13, 0.62], 0.107, 0.80, 6),
                STONE.lighter(0.05),
            );
        }
    }
    for x in [0.09, 0.91] {
        for j in 1..16u8 {
            let z = 0.09 + f32::from(j) * (0.82 / 16.0);
            add(
                m,
                budget,
                upright(b, [x, z], [0.13, 0.62], 0.107, 0.80, 6),
                STONE.lighter(0.05),
            );
        }
    }
    add_taper(
        m,
        budget,
        b,
        [0.5, 0.5, 0.0, 0.0],
        [0.07, 0.70, 0.07],
        [0.93, 0.94, 0.93],
        STONE.darker(0.12),
    );
}
