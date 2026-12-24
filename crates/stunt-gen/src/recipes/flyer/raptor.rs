//! The raptor: a lofted brown body and golden head, broad wings ending in splayed primaries,
//! hanging talons, a fanned tail and a hooked beak.

use super::{blade, spar, wings};
use crate::parts::limb::{Section, limb, s};
use crate::prelude::*;

/// The body's dark brown.
const BODY: Colour = swatch::DARK_WOOD;
/// The golden head and wing coverts.
const GOLD: Colour = swatch::OCHRE;
/// The flight feathers' brown.
const WING_BROWN: Colour = swatch::WOOD;
/// The primaries, talons and eyes.
const DARK: Colour = swatch::BLACK;
/// The beak and legs.
const HORN: Colour = swatch::YELLOW;

/// Builds the raptor into `m`, in budget order.
pub(super) fn build(b: Box3, budget: &mut Budget, m: &mut Model) {
    let h = b.height();
    let sec = |z, y, half_x, half: f32| -> Section { s(z, y, half_x, half * h) };
    let body = limb(
        b,
        0.5,
        8,
        &[
            sec(0.22, 0.47, 0.025, 0.06),
            sec(0.32, 0.45, 0.062, 0.13),
            sec(0.45, 0.43, 0.092, 0.19),
            sec(0.58, 0.45, 0.096, 0.21),
            sec(0.68, 0.52, 0.070, 0.15),
            sec(0.74, 0.58, 0.042, 0.11),
        ],
    );
    m.try_add_solid(budget, body, BODY, Look::Flat);
    wings(budget, m, |right| wing(b, right));
    let head = limb(
        b,
        0.5,
        6,
        &[
            sec(0.690, 0.56, 0.052, 0.13),
            sec(0.790, 0.69, 0.064, 0.14),
            sec(0.875, 0.68, 0.036, 0.085),
        ],
    );
    m.try_add_solid(budget, head, GOLD, Look::Flat);
    legs(b, budget, m);
    tail(b, budget, m);
    let outline = [
        [0.735, 0.860],
        [0.705, 0.945],
        [0.670, 0.975],
        [0.535, 0.965],
        [0.615, 0.930],
        [0.615, 0.860],
    ]
    .map(|[y, z]| {
        let p = b.point_at([0.0, y, z]);
        [p[1], p[2]]
    });
    let span = b.point_at([0.482, 0.0, 0.0])[0]..b.point_at([0.518, 0.0, 0.0])[0];
    if let Some(beak) = Profile::poly(&outline)
        .ok()
        .and_then(|p| Solid::extrude(&p, Axis::X, span, Caps::Both).ok())
    {
        m.try_add_solid(budget, beak, HORN, Look::Flat);
    }
    let mut eyes = Model::new();
    for x in [[0.428, 0.458], [0.572, 0.542]] {
        eyes.add(
            spar(
                b,
                Axis::X,
                &[
                    [x[0], 0.725, 0.822, 0.012, 0.006],
                    [x[1], 0.725, 0.822, 0.030, 0.016],
                ],
            ),
            DARK,
            Look::Flat,
        );
    }
    m.try_add(budget, eyes);
}

/// One wing with its covert band and four primaries.
fn wing(b: Box3, right: bool) -> Model {
    let mut wing = Model::new();
    wing.add(
        blade(
            b,
            right,
            &[
                [0.450, 0.500, 0.665, 0.330, 0.050],
                [0.320, 0.535, 0.700, 0.345, 0.040],
                [0.200, 0.565, 0.665, 0.365, 0.032],
                [0.115, 0.585, 0.625, 0.375, 0.024],
            ],
        ),
        WING_BROWN,
        Look::Flat,
    );
    wing.add(
        blade(
            b,
            right,
            &[
                [0.440, 0.545, 0.672, 0.500, 0.028],
                [0.310, 0.572, 0.706, 0.525, 0.026],
                [0.190, 0.592, 0.662, 0.540, 0.018],
            ],
        ),
        GOLD,
        Look::Flat,
    );
    // Each primary leaves the wing's end a step further back and reaches a little less far.
    for (k, (tip, root_z, tip_z)) in [
        (0.0f32, 0.595f32, 0.585f32),
        (0.004, 0.528, 0.475),
        (0.018, 0.462, 0.368),
        (0.045, 0.402, 0.278),
    ]
    .into_iter()
    .enumerate()
    {
        let lift = 0.006 * k as f32;
        wing.add(
            blade(
                b,
                right,
                &[
                    [0.135, 0.584 - lift, root_z + 0.030, root_z - 0.032, 0.018],
                    [tip, 0.630 - lift, tip_z + 0.010, tip_z - 0.012, 0.007],
                ],
            ),
            DARK,
            Look::Flat,
        );
    }
    wing
}

/// Adds the two hanging legs, each with three fore talons and one aft.
fn legs(b: Box3, budget: &mut Budget, m: &mut Model) {
    let mut legs = Model::new();
    for x in [0.462f32, 0.538] {
        legs.add(
            spar(
                b,
                Axis::Y,
                &[
                    [x, 0.070, 0.505, 0.008, 0.013],
                    [x, 0.320, 0.450, 0.018, 0.030],
                ],
            ),
            HORN,
            Look::Flat,
        );
        for (dx, z, half) in [
            (-0.022f32, 0.580f32, 0.0055f32),
            (0.0, 0.596, 0.0060),
            (0.022, 0.576, 0.0050),
            (0.001, 0.420, 0.0053),
        ] {
            // A talon runs from the foot down to a point on the floor.
            let foot = [x, 0.085, 0.505, half, 0.024];
            let tip = [x + dx, 0.0, z, 0.0, 0.0];
            let claw = if z > 0.505 { [foot, tip] } else { [tip, foot] };
            legs.add(spar(b, Axis::Z, &claw), DARK, Look::Flat);
        }
    }
    m.try_add(budget, legs);
}

/// Adds the fanned tail.
fn tail(b: Box3, budget: &mut Budget, m: &mut Model) {
    let outline = [
        [0.475, 0.290],
        [0.375, 0.045],
        [0.440, 0.000],
        [0.500, 0.035],
        [0.560, 0.000],
        [0.625, 0.045],
        [0.525, 0.290],
    ]
    .map(|[x, z]| {
        let p = b.point_at([x, 0.0, z]);
        [p[0], p[2]]
    });
    let span = b.point_at([0.0, 0.450, 0.0])[1]..b.point_at([0.0, 0.495, 0.0])[1];
    if let Some(fan) = Profile::poly(&outline)
        .ok()
        .and_then(|p| Solid::extrude(&p, Axis::Y, span, Caps::Both).ok())
    {
        m.try_add_solid(budget, fan, BODY.darker(0.2), Look::Flat);
    }
}
