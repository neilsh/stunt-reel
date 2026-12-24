//! The pterosaur: a slim body, a long neck, head and beak under a swept-back crest, membrane
//! wings with a scalloped trailing edge and a clawed leading arm, trailing feet and a kite tail.

use super::{blade, spar, wings};
use crate::parts::limb::{Section, limb, s};
use crate::prelude::*;

/// The hide's olive.
const HIDE: Colour = swatch::OLIVE_DRAB;
/// The wing arms and beak.
const ARM: Colour = swatch::DARK_WOOD;
/// The crest's red-brown.
const CREST: Colour = swatch::ROOF_BROWN;
/// The claws and eyes.
const DARK: Colour = swatch::BLACK;
/// The wing membrane, a khaki paler than the hide.
const MEMBRANE: Colour = Colour::rgb(150, 136, 90);

/// Builds the pterosaur into `m`, in budget order.
pub(super) fn build(b: Box3, budget: &mut Budget, m: &mut Model) {
    let h = b.height();
    let sec = |z, y, half_x, half: f32| -> Section { s(z, y, half_x, half * h) };
    let body = limb(
        b,
        0.5,
        6,
        &[
            sec(0.300, 0.40, 0.010, 0.05),
            sec(0.370, 0.40, 0.026, 0.12),
            sec(0.450, 0.40, 0.044, 0.18),
            sec(0.530, 0.40, 0.047, 0.19),
            sec(0.600, 0.43, 0.034, 0.15),
            sec(0.660, 0.48, 0.018, 0.09),
        ],
    );
    m.try_add_solid(budget, body, HIDE, Look::Flat);
    let neck = limb(
        b,
        0.5,
        6,
        &[
            sec(0.615, 0.45, 0.022, 0.12),
            sec(0.690, 0.59, 0.016, 0.10),
            sec(0.745, 0.71, 0.026, 0.13),
            sec(0.820, 0.69, 0.020, 0.11),
        ],
    );
    m.try_add_solid(budget, neck, HIDE, Look::Flat);
    let beak = spar(
        b,
        Axis::Z,
        &[
            [0.5, 0.670, 0.800, 0.014, 0.075],
            [0.5, 0.625, 0.890, 0.009, 0.045],
            [0.5, 0.560, 1.000, 0.001, 0.006],
        ],
    );
    m.try_add_solid(budget, beak, ARM, Look::Flat);
    wings(budget, m, |right| wing(b, right));
    feet(b, budget, m);
    let outline = [
        [0.730, 0.800],
        [1.000, 0.545],
        [0.860, 0.640],
        [0.740, 0.690],
        [0.700, 0.750],
    ]
    .map(|[y, z]| {
        let p = b.point_at([0.0, y, z]);
        [p[1], p[2]]
    });
    let span = b.point_at([0.494, 0.0, 0.0])[0]..b.point_at([0.506, 0.0, 0.0])[0];
    if let Some(crest) = Profile::poly(&outline)
        .ok()
        .and_then(|p| Solid::extrude(&p, Axis::X, span, Caps::Both).ok())
    {
        m.try_add_solid(budget, crest, CREST, Look::Flat);
    }
    tail(b, budget, m);
    let mut eyes = Model::new();
    for x in [[0.466, 0.482], [0.534, 0.518]] {
        eyes.add(
            spar(
                b,
                Axis::X,
                &[
                    [x[0], 0.740, 0.772, 0.012, 0.006],
                    [x[1], 0.740, 0.772, 0.032, 0.014],
                ],
            ),
            DARK,
            Look::Flat,
        );
    }
    m.try_add(budget, eyes);
}

/// One wing: the membrane, the bent leading arm and its three claws.
fn wing(b: Box3, right: bool) -> Model {
    let mut wing = Model::new();
    wing.add(
        blade(
            b,
            right,
            &[
                [0.470, 0.450, 0.610, 0.300, 0.022],
                [0.360, 0.485, 0.665, 0.465, 0.016],
                [0.260, 0.515, 0.700, 0.390, 0.014],
                [0.130, 0.500, 0.625, 0.465, 0.012],
                [0.000, 0.475, 0.450, 0.415, 0.006],
            ],
        ),
        MEMBRANE,
        Look::Flat,
    );
    let across = |x: f32| if right { 1.0 - x } else { x };
    wing.add(
        spar(
            b,
            Axis::X,
            &[
                [across(0.475), 0.452, 0.610, 0.045, 0.022],
                [across(0.260), 0.517, 0.700, 0.032, 0.015],
                [across(0.004), 0.476, 0.445, 0.012, 0.005],
            ],
        ),
        ARM,
        Look::Flat,
    );
    for (x, half) in [(0.236f32, 0.0040f32), (0.258, 0.0045), (0.280, 0.0035)] {
        wing.add(
            spar(
                b,
                Axis::Z,
                &[
                    [across(x), 0.515, 0.695, half, 0.022],
                    [across(x - 0.008), 0.470, 0.752, half * 0.2, 0.004],
                ],
            ),
            DARK,
            Look::Flat,
        );
    }
    wing
}

/// Adds the two legs trailing down to clawed feet on the floor.
fn feet(b: Box3, budget: &mut Budget, m: &mut Model) {
    let mut feet = Model::new();
    for (x, foot) in [(0.480f32, 0.462f32), (0.520, 0.538)] {
        feet.add(
            spar(
                b,
                Axis::Y,
                &[
                    [foot, 0.040, 0.245, 0.004, 0.012],
                    [x, 0.370, 0.390, 0.011, 0.028],
                ],
            ),
            HIDE,
            Look::Flat,
        );
        feet.add(
            spar(
                b,
                Axis::Z,
                &[
                    [foot, 0.022, 0.190, 0.011, 0.022],
                    [foot, 0.030, 0.265, 0.006, 0.030],
                ],
            ),
            DARK,
            Look::Flat,
        );
    }
    m.try_add(budget, feet);
}

/// Adds the thin tail and its diamond vane.
fn tail(b: Box3, budget: &mut Budget, m: &mut Model) {
    let stem = spar(
        b,
        Axis::Z,
        &[
            [0.5, 0.415, 0.105, 0.003, 0.015],
            [0.5, 0.400, 0.330, 0.010, 0.040],
        ],
    );
    m.try_add_solid(budget, stem, HIDE, Look::Flat);
    let outline = [
        [0.500, 0.000],
        [0.535, 0.065],
        [0.500, 0.130],
        [0.465, 0.065],
    ]
    .map(|[x, z]| {
        let p = b.point_at([x, 0.0, z]);
        [p[0], p[2]]
    });
    let span = b.point_at([0.0, 0.395, 0.0])[1]..b.point_at([0.0, 0.440, 0.0])[1];
    if let Some(vane) = Profile::poly(&outline)
        .ok()
        .and_then(|p| Solid::extrude(&p, Axis::Y, span, Caps::Both).ok())
    {
        m.try_add_solid(budget, vane, CREST, Look::Flat);
    }
}
