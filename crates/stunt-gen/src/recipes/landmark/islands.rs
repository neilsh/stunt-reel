//! The island landmarks: Alcatraz.

use crate::colour::LIGHTHOUSE_SHAFT_GLOW;
use crate::parts::mark::{On, mark, rect};
use crate::prelude::*;
use stunt_core::contracts::EmissiveMaterial;

use super::{add, add_box, add_outline_tier, ellipse, upright};

/// Alcatraz's cliffs: a sun-bleached tan sandstone.
const CLIFF: Colour = Colour::hex(0xa8_a0_88);
/// The scrub and thin grass on its slopes: an olive khaki, since yellower greens snap to sand.
const SCRUB: Colour = Colour::hex(0x70_70_3c);
/// The cell house and the other buildings' weathered cream concrete.
const CONCRETE: Colour = swatch::WALL;
/// The cell house's grey skylight roof.
const ROOF: Colour = Colour::hex(0x8e_8a_82);
/// The water tower's weathered brown steel.
const RUST: Colour = swatch::ROOF_WOOD;

/// Heights as shares of the box, which stands on the waterline: the cliff tops, the scrub
/// slopes' tops, the north plateau, the crest the cell house stands on and the south summit.
const CLIFF_TOP: f32 = 0.10;
const SLOPE_TOP: f32 = 0.22;
const PLATEAU: f32 = 0.30;
const CREST: f32 = 0.40;
const SUMMIT: f32 = 0.61;

/// The crest the cell house stands on, `[x, z]` shares.
const CREST_OUTLINE: [[f32; 2]; 8] = [
    [0.20, 0.30],
    [0.28, 0.22],
    [0.56, 0.22],
    [0.64, 0.30],
    [0.64, 0.72],
    [0.58, 0.80],
    [0.28, 0.80],
    [0.20, 0.72],
];

/// The island's outline as shares of the box, `[x, z]` in order: a long hump, rounded at both
/// ends, bulging toward `+x` where the dock lies.
const OUTLINE: [[f32; 2]; 19] = [
    [0.40, 0.00],
    [0.62, 0.03],
    [0.80, 0.12],
    [0.90, 0.26],
    [0.92, 0.42],
    [0.88, 0.58],
    [0.96, 0.68],
    [1.00, 0.78],
    [0.92, 0.88],
    [0.74, 0.96],
    [0.52, 1.00],
    [0.32, 0.97],
    [0.16, 0.86],
    [0.06, 0.72],
    [0.00, 0.55],
    [0.00, 0.38],
    [0.06, 0.22],
    [0.16, 0.10],
    [0.28, 0.03],
];

/// The Alcatraz light: a stout white concrete tower on the island's high point, a black gallery
/// under a lit lantern and a dark red cap.
fn lighthouse(b: Box3, at: [f32; 2], foot: f32, budget: &mut Budget, m: &mut Model) {
    let r = 0.03 * b.width();
    let span = 1.0 - foot;
    let shaft = foot + 0.72 * span;
    m.try_add_solid(
        budget,
        upright(b, at, [foot, shaft], r, 0.72, 8),
        swatch::WHITE,
        Look::Emissive(EmissiveMaterial::night(LIGHTHOUSE_SHAFT_GLOW)),
    );
    let deck = shaft + 0.07 * span;
    add(
        m,
        budget,
        upright(b, at, [shaft, deck], 1.0 * r, 1.4, 8),
        swatch::BLACK,
    );
    let lamp = deck + 0.12 * span;
    let mut lantern = Model::new();
    lantern.add(
        upright(b, at, [deck, lamp], 0.7 * r, 1.0, 8),
        Colour::rgb(0xf0, 0xd8, 0x90),
        Look::NightLit,
    );
    lantern.lamp(b.point_at([at[0], f32::midpoint(deck, lamp), at[1]]), 218);
    m.try_add(budget, lantern);
    add(
        m,
        budget,
        upright(b, at, [lamp, 1.0], 0.85 * r, 0.0, 8),
        swatch::DARK_RED,
    );
}

/// Alcatraz in `b`, built along `z` with the light at the `+z` end: the Rock in San Francisco
/// Bay, a steep-cliffed island of about 520 by 180 m that was a lighthouse (1854; the present
/// tower 1909), a fort and a federal prison (1934-63).
/// The tall three-storey concrete cell house lies along the crest, the lighthouse stands on the
/// south summit, the water tower and the power house with its chimney at the north end, the
/// New Industries building on the north-west shore, and the dock with the apartment block
/// (Building 64) on the east shore, below the roofless Warden's house, with the stepped
/// parade-ground gardens climbing the south-east slope.
/// A `far` one keeps only the rock, the cell house and the lighthouse.
/// Spends `budget` in the order below, so the last pieces drop first.
pub(super) fn alcatraz(b: Box3, far: bool, budget: &mut Budget, m: &mut Model) {
    // The far outline's widest corner stands at 0.96, so a far island's widths are taken in a
    // box that much wider, and its outline reaches the box's `+x` side.
    let [x0, y0, z0] = b.min();
    let [_, y1, z1] = b.max();
    let b = if far {
        Box3::from_min_max([x0, y0, z0], [x0 + b.width() / 0.96, y1, z1]).unwrap_or(b)
    } else {
        b
    };
    // A far island's outline has every other corner, so the rock leaves room for the light.
    let outline: Vec<[f32; 2]> = OUTLINE
        .iter()
        .step_by(if far { 2 } else { 1 })
        .copied()
        .collect();
    // The rock: sheer cliffs from the waterline, scrub slopes, the north plateau, the crest the
    // cell house stands on, and the south summit under the light.
    let scrub = SCRUB;
    let crest = Colour::hex(0x8c_86_70);
    add_outline_tier(m, budget, b, &outline, [0.0, CLIFF_TOP], [1.0, 0.97], CLIFF);
    add_outline_tier(
        m,
        budget,
        b,
        &outline,
        [CLIFF_TOP, SLOPE_TOP],
        [0.97, 0.84],
        scrub,
    );
    add_outline_tier(
        m,
        budget,
        b,
        &outline,
        [SLOPE_TOP, PLATEAU],
        [0.80, 0.74],
        crest,
    );
    add_outline_tier(
        m,
        budget,
        b,
        &CREST_OUTLINE,
        [PLATEAU, CREST],
        [1.0, 0.92],
        crest,
    );
    let knoll = ellipse([0.42, 0.90], [0.19, 0.085], 10);
    add_outline_tier(m, budget, b, &knoll, [SLOPE_TOP, SUMMIT], [1.0, 0.4], scrub);
    m.ground(GroundKind::Grass, |c| c == scrub.0);
    lighthouse(b, [0.42, 0.90], SUMMIT, budget, m);
    // The cell house: a long three-storey block under a shallow grey skylight roof.
    add_box(
        m,
        budget,
        b,
        [0.32, CREST, 0.26],
        [0.58, CREST + 0.14, 0.66],
        CONCRETE,
    );
    add_box(
        m,
        budget,
        b,
        [0.36, CREST + 0.14, 0.28],
        [0.54, CREST + 0.155, 0.64],
        ROOF,
    );
    if far {
        return;
    }
    // The dining hall and administration wing at its south end, and the recreation yard.
    add_box(
        m,
        budget,
        b,
        [0.30, CREST, 0.66],
        [0.60, CREST + 0.08, 0.76],
        CONCRETE,
    );
    add_box(
        m,
        budget,
        b,
        [0.20, CREST, 0.64],
        [0.32, CREST + 0.01, 0.78],
        crest.lighter(0.1),
    );
    // The water tower on the north plateau: a tank on four thin legs.
    for [x, z] in [[0.47, 0.13], [0.53, 0.13], [0.47, 0.17], [0.53, 0.17]] {
        add_box(
            m,
            budget,
            b,
            [x - 0.005, PLATEAU, z - 0.005],
            [x + 0.005, PLATEAU + 0.13, z + 0.005],
            RUST,
        );
    }
    add(
        m,
        budget,
        upright(
            b,
            [0.50, 0.15],
            [PLATEAU + 0.13, PLATEAU + 0.20],
            0.028 * b.width(),
            1.0,
            8,
        ),
        RUST,
    );
    // The power house and its chimney on the north-west shore.
    add_box(
        m,
        budget,
        b,
        [0.20, SLOPE_TOP, 0.10],
        [0.36, SLOPE_TOP + 0.09, 0.24],
        CONCRETE.darker(0.1),
    );
    add(
        m,
        budget,
        upright(
            b,
            [0.24, 0.12],
            [SLOPE_TOP + 0.09, 0.46],
            0.008 * b.width(),
            0.8,
            6,
        ),
        CONCRETE.darker(0.25),
    );
    // The New Industries building on the north-west shore terrace.
    add_box(
        m,
        budget,
        b,
        [0.14, CLIFF_TOP, 0.30],
        [0.30, CLIFF_TOP + 0.202, 0.56],
        CONCRETE,
    );
    // The dock at the waterline, the apartment block above it and the roofless Warden's house
    // on the slope.
    add_box(
        m,
        budget,
        b,
        [0.82, 0.0, 0.70],
        [1.00, 0.02, 0.88],
        crest.lighter(0.2),
    );
    add_box(
        m,
        budget,
        b,
        [0.76, 0.02, 0.74],
        [0.94, 0.222, 0.88],
        CONCRETE,
    );
    let warden = add_box(
        m,
        budget,
        b,
        [0.68, PLATEAU, 0.68],
        [0.76, PLATEAU + 0.06, 0.76],
        CONCRETE,
    );
    if warden {
        // Its open top, painted dark.
        let open = rect([0.70, 0.74], [0.70, 0.74]);
        mark(b, On::Top(PLATEAU + 0.06), 0.004, &open, swatch::GLASS).lay(m, budget);
    }
    // The parade-ground gardens: three green terraces climbing the south-east slope.
    for (k, x) in [0.74f32, 0.70, 0.66].into_iter().enumerate() {
        let rise = 0.03 * (k + 1) as f32;
        add_box(
            m,
            budget,
            b,
            [x, PLATEAU - 0.02, 0.46],
            [x + 0.08, PLATEAU + rise, 0.60],
            swatch::GRASS,
        );
    }
    m.ground(GroundKind::Grass, |c| c == swatch::GRASS.0);
}
