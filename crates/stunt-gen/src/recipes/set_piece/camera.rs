//! The movie cameras: a chamfered body under a double-hump magazine, a lens front, reel lids, a
//! side viewfinder, a base mount, then a carry handle, crank and knobs. No tripod.

use super::{block_of, lofted};
use crate::prelude::*;
use crate::solid::rod;

/// The lens glass.
pub(super) const LENS: Colour = swatch::BLUE;
/// The body's paint.
const BODY: Colour = swatch::OCHRE;
/// The magazine's paler paint.
const MAGAZINE: Colour = swatch::DESERT;
/// The reel lids and lens barrels.
const METAL: Colour = swatch::GREY;
/// The viewfinder and base.
const FITTING: Colour = swatch::NAVY_GREY;
/// The hood, hubs and handle.
const DARK: Colour = swatch::BLACK;

/// What a camera carries on its front.
#[derive(Clone, Copy, Debug)]
pub(super) enum Front {
    /// One lens in a flared hood.
    Hood,
    /// Two lenses on a plate, the smaller above.
    Twin,
}

/// A ring of `sides` about the box share `at`, `r` metres round, square to `axis`.
fn ring(b: Box3, axis: Axis, at: [f32; 3], r: f32, sides: usize) -> Vec<[f32; 3]> {
    let c = b.point_at(at);
    (0..sides)
        .map(|i| {
            let (sin, cos) = (std::f32::consts::TAU * i as f32 / sides as f32).sin_cos();
            let (u, v) = (cos * r, sin * r);
            match axis {
                Axis::X => [c[0], c[1] + v, c[2] + u],
                Axis::Y => [c[0] + u, c[1], c[2] + v],
                Axis::Z => [c[0] + u, c[1] + v, c[2]],
            }
        })
        .collect()
}

/// Builds a camera with `front` into `m`, in budget order.
pub(super) fn build(b: Box3, budget: &mut Budget, m: &mut Model, front: Front) {
    body(b, budget, m);
    magazine(b, budget, m);
    match front {
        Front::Hood => hood(b, budget, m),
        Front::Twin => twin(b, budget, m),
    }
    reels(b, budget, m);
    viewfinder(b, budget, m);
    mount(b, budget, m);
    fittings(b, budget, m);
    m.ground(GroundKind::Plain, |c| c == LENS.0);
}

/// Adds the chamfered body.
fn body(b: Box3, budget: &mut Budget, m: &mut Model) {
    let rings: Vec<_> = [
        [0.150f32, 0.310, 0.095, 0.535],
        [0.720, 0.340, 0.075, 0.550],
        [0.800, 0.290, 0.105, 0.520],
    ]
    .iter()
    .map(|&[z, half, bottom, top]| {
        let lip = (top - bottom) * 0.14;
        [
            [0.7, bottom],
            [1.0, bottom + lip],
            [1.0, top - lip],
            [0.7, top],
            [-0.7, top],
            [-1.0, top - lip],
            [-1.0, bottom + lip],
            [-0.7, bottom],
        ]
        .iter()
        .map(|&[across, y]| b.point_at([0.5 + across * half, y, z]))
        .collect::<Vec<_>>()
    })
    .collect();
    m.try_add_solid(budget, lofted(&rings), BODY, Look::Flat);
}

/// Adds the magazine's two rounded humps.
fn magazine(b: Box3, budget: &mut Budget, m: &mut Model) {
    let outline = [
        [0.170, 0.520],
        [0.130, 0.680],
        [0.145, 0.840],
        [0.210, 0.950],
        [0.310, 1.000],
        [0.405, 0.950],
        [0.465, 0.850],
        [0.495, 0.850],
        [0.555, 0.950],
        [0.650, 1.000],
        [0.750, 0.950],
        [0.815, 0.840],
        [0.830, 0.680],
        [0.790, 0.520],
        [0.630, 0.500],
        [0.330, 0.500],
    ]
    .map(|[z, y]| {
        let p = b.point_at([0.0, y, z]);
        [p[1], p[2]]
    });
    let span = b.point_at([0.33, 0.0, 0.0])[0]..b.point_at([0.67, 0.0, 0.0])[0];
    if let Some(solid) = Profile::poly(&outline)
        .ok()
        .and_then(|p| Solid::extrude(&p, Axis::X, span, Caps::Both).ok())
    {
        m.try_add_solid(budget, solid, MAGAZINE, Look::Flat);
    }
}

/// Adds the short barrel, the flared hood with its four lips and the lens inside them.
fn hood(b: Box3, budget: &mut Budget, m: &mut Model) {
    let h = b.height().min(2.0 * b.width());
    let barrel = [
        ring(b, Axis::Z, [0.5, 0.30, 0.780], 0.115 * h, 6),
        ring(b, Axis::Z, [0.5, 0.30, 0.905], 0.100 * h, 6),
    ];
    m.try_add_solid(budget, lofted(&barrel), METAL, Look::Flat);
    let frame = |z: f32, half: f32, tall: f32| {
        [[-1.0f32, -1.0f32], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]]
            .iter()
            .map(|&[sx, sy]| b.point_at([0.5 + sx * half, 0.30 + sy * tall, z]))
            .collect::<Vec<_>>()
    };
    let flare = lofted(&[frame(0.875, 0.200, 0.105), frame(0.955, 0.335, 0.175)]);
    m.try_add_solid(budget, flare, DARK, Look::Flat);
    let lens = [
        ring(b, Axis::Z, [0.5, 0.30, 0.945], 0.095 * h, 6),
        ring(b, Axis::Z, [0.5, 0.30, 0.978], 0.075 * h, 6),
    ];
    m.try_add_solid(budget, lofted(&lens), LENS, Look::Flat);
    let mut lips = Model::new();
    for (lo, hi) in [
        ([0.165, 0.447, 0.945], [0.835, 0.482, 1.000]),
        ([0.165, 0.118, 0.945], [0.835, 0.153, 1.000]),
        ([0.170, 0.140, 0.950], [0.222, 0.460, 0.992]),
        ([0.778, 0.140, 0.950], [0.830, 0.460, 0.992]),
    ] {
        lips.add(block_of(b, lo, hi), DARK, Look::Flat);
    }
    m.try_add(budget, lips);
}

/// Adds the lens plate with the large lens low and the small one high.
fn twin(b: Box3, budget: &mut Budget, m: &mut Model) {
    let h = b.height().min(2.0 * b.width());
    for (y, r) in [(0.215f32, 0.125f32), (0.525, 0.080)] {
        let mut lens = Model::new();
        lens.add(
            lofted(&[
                ring(b, Axis::Z, [0.5, y, 0.790], r * h, 6),
                ring(b, Axis::Z, [0.5, y, 0.960], 0.9 * r * h, 6),
            ]),
            METAL,
            Look::Flat,
        );
        lens.add(
            lofted(&[
                ring(b, Axis::Z, [0.5, y, 0.945], 0.68 * r * h, 6),
                ring(b, Axis::Z, [0.5, y, 1.000], 0.55 * r * h, 6),
            ]),
            LENS,
            Look::Flat,
        );
        m.try_add(budget, lens);
    }
    let outline = [
        [0.21, 0.10],
        [0.30, 0.050],
        [0.70, 0.050],
        [0.79, 0.10],
        [0.79, 0.630],
        [0.69, 0.700],
        [0.31, 0.700],
        [0.21, 0.630],
    ]
    .map(|[x, y]| {
        let p = b.point_at([x, y, 0.0]);
        [p[0], p[1]]
    });
    let span = b.point_at([0.0, 0.0, 0.795])[2]..b.point_at([0.0, 0.0, 0.845])[2];
    if let Some(plate) = Profile::poly(&outline)
        .ok()
        .and_then(|p| Solid::extrude(&p, Axis::Z, span, Caps::Both).ok())
    {
        m.try_add_solid(budget, plate, DARK, Look::Flat);
    }
}

/// Adds the raised round reel lids on both sides of the magazine, with their hubs.
fn reels(b: Box3, budget: &mut Budget, m: &mut Model) {
    let r = (0.165 * b.height()).min(0.13 * b.length());
    for (inner, outer, hub) in [(0.345f32, 0.290f32, 0.262f32), (0.655, 0.710, 0.738)] {
        for z in [0.31f32, 0.65] {
            let lid = lofted(&[
                ring(b, Axis::X, [inner, 0.755, z], r, 10),
                ring(b, Axis::X, [outer, 0.755, z], r * 0.92, 10),
            ]);
            m.try_add_solid(budget, lid, METAL, Look::Flat);
            let cap = lofted(&[
                ring(
                    b,
                    Axis::X,
                    [f32::midpoint(inner, outer), 0.755, z],
                    r * 0.30,
                    6,
                ),
                ring(b, Axis::X, [hub, 0.755, z], r * 0.24, 6),
            ]);
            m.try_add_solid(budget, cap, DARK, Look::Flat);
        }
    }
}

/// Adds the viewfinder tube along the `+x` side and its flared eyecup at the back.
fn viewfinder(b: Box3, budget: &mut Budget, m: &mut Model) {
    let h = b.height().min(2.0 * b.width());
    let tube = [
        ring(b, Axis::Z, [0.870, 0.420, 0.060], 0.042 * h, 8),
        ring(b, Axis::Z, [0.870, 0.420, 0.740], 0.050 * h, 8),
    ];
    m.try_add_solid(budget, lofted(&tube), FITTING, Look::Flat);
    let cup = [
        ring(b, Axis::Z, [0.870, 0.420, 0.000], 0.065 * h, 8),
        ring(b, Axis::Z, [0.870, 0.420, 0.095], 0.040 * h, 8),
    ];
    m.try_add_solid(budget, lofted(&cup), DARK, Look::Flat);
}

/// Adds the base plate and the round mount under it.
fn mount(b: Box3, budget: &mut Budget, m: &mut Model) {
    let plate = block_of(b, [0.230, 0.030, 0.220], [0.770, 0.105, 0.700]);
    m.try_add_solid(budget, plate, FITTING, Look::Flat);
    let r = 0.30 * b.width().min(b.length());
    let foot = lofted(&[
        ring(b, Axis::Y, [0.5, 0.000, 0.46], r, 8),
        ring(b, Axis::Y, [0.5, 0.045, 0.46], r * 0.8, 8),
    ]);
    m.try_add_solid(budget, foot, DARK, Look::Flat);
}

/// Adds the carry handle over the humps, the crank on the `-x` side and two knobs.
fn fittings(b: Box3, budget: &mut Budget, m: &mut Model) {
    let h = b.height().min(2.0 * b.width());
    m.try_add_solid(
        budget,
        block_of(b, [0.475, 0.968, 0.305], [0.525, 0.999, 0.655]),
        DARK,
        Look::Flat,
    );
    let mut crank = Model::new();
    crank.add(
        rod(
            b.point_at([0.180, 0.300, 0.440]),
            b.point_at([0.075, 0.300, 0.440]),
            0.032 * h,
            6,
        ),
        METAL,
        Look::Flat,
    );
    crank.add(
        rod(
            b.point_at([0.085, 0.300, 0.440]),
            b.point_at([0.085, 0.170, 0.340]),
            0.018 * h,
            4,
        ),
        METAL,
        Look::Flat,
    );
    crank.add(
        rod(
            b.point_at([0.120, 0.170, 0.340]),
            b.point_at([0.000, 0.170, 0.340]),
            0.028 * h,
            6,
        ),
        DARK,
        Look::Flat,
    );
    m.try_add(budget, crank);
    for z in [0.30f32, 0.62] {
        let knob = rod(
            b.point_at([0.800, 0.220, z]),
            b.point_at([0.905, 0.220, z]),
            0.030 * h,
            6,
        );
        m.try_add_solid(budget, knob, DARK, Look::Flat);
    }
}
