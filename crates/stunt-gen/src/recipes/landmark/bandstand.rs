//! The bandstand landmark.

use core::f32::consts::TAU;

use crate::prelude::*;
use crate::solid::{Caps, SideShading, rod};

use super::{add, add_box};

/// The roof's eave.
const ROOF: Colour = swatch::DARK_RED;
/// The roof cap, a lighter red.
const ROOF_CAP: Colour = swatch::RED;

/// The octagon's corner shares at `scale` of full size, flat sides facing the box axes.
#[expect(clippy::cast_precision_loss, reason = "eight octagon corners")]
fn oct_corners(scale: f32) -> Vec<[f32; 2]> {
    // A corner sits 22.5 degrees from a face normal, so its radius is the apothem over cos(22.5°).
    let inv_cos = 1.0 / (TAU / 16.0).cos();
    (0..8)
        .map(|k| {
            let theta = TAU * (k as f32 + 0.5) / 8.0;
            let (sin, cos) = theta.sin_cos();
            [
                0.5 + scale * 0.5 * inv_cos * sin,
                0.46 + scale * 0.46 * inv_cos * cos,
            ]
        })
        .collect()
}

/// The octagon ring at height share `y` and `scale` of full size, in metres.
fn oct_ring(b: Box3, y: f32, scale: f32) -> Vec<[f32; 3]> {
    oct_corners(scale)
        .into_iter()
        .map(|[x, z]| b.point_at([x, y, z]))
        .collect()
}

/// Adds a closed octagonal tier between height shares `y`, `scale[0]` at the foot to `scale[1]` at the head.
fn add_tier(
    m: &mut Model,
    budget: &mut Budget,
    b: Box3,
    y: [f32; 2],
    scale: [f32; 2],
    colour: Colour,
) {
    let rings = [oct_ring(b, y[0], scale[0]), oct_ring(b, y[1], scale[1])];
    if let Ok(solid) = Solid::loft(&rings, Caps::Both, SideShading::Faceted) {
        add(m, budget, solid, colour);
    }
}

/// The bandstand landmark in `b`, spending `budget` piece by piece so the last drop first.
pub(super) fn bandstand(b: Box3, budget: &mut Budget, m: &mut Model) {
    // 1. Stone base.
    add_tier(m, budget, b, [0.0, 0.14], [1.0, 1.0], swatch::GREY);
    // 2. Roof eave.
    add_tier(m, budget, b, [0.68, 0.79], [1.0, 0.6], ROOF);
    // 3. Roof cap, to an apex.
    let apex = b.point_at([0.5, 0.94, 0.46]);
    let cap_rings = [oct_ring(b, 0.79, 0.6), vec![apex; 8]];
    if let Ok(solid) = Solid::loft(&cap_rings, Caps::Both, SideShading::Faceted) {
        add(m, budget, solid, ROOF_CAP);
    }
    // 4. Finial: a small four-sided spike.
    let dx = 0.03;
    let dz = dx * b.width() / b.length();
    let finial_base: Vec<[f32; 3]> = [
        [0.5 - dx, 0.46 - dz],
        [0.5 + dx, 0.46 - dz],
        [0.5 + dx, 0.46 + dz],
        [0.5 - dx, 0.46 + dz],
    ]
    .into_iter()
    .map(|[x, z]| b.point_at([x, 0.93, z]))
    .collect();
    let finial_rings = [finial_base, vec![b.point_at([0.5, 1.0, 0.46]); 4]];
    if let Ok(solid) = Solid::loft(&finial_rings, Caps::Both, SideShading::Faceted) {
        add(m, budget, solid, swatch::GOLD);
    }
    // 5. Eight slim posts at the inset corners.
    let corners = oct_corners(0.86);
    let post_r = 0.014 * b.width();
    for &[x, z] in &corners {
        add(
            m,
            budget,
            rod(
                b.point_at([x, 0.14, z]),
                b.point_at([x, 0.69, z]),
                post_r,
                3,
            ),
            swatch::WHITE,
        );
    }
    // 6. Front steps.
    add_box(
        m,
        budget,
        b,
        [0.38, 0.0, 0.92],
        [0.62, 0.05, 1.0],
        swatch::WOOD,
    );
    add_box(
        m,
        budget,
        b,
        [0.38, 0.05, 0.89],
        [0.62, 0.10, 0.96],
        swatch::WOOD,
    );
    // 7. Top rail on seven bays, leaving the front bay (corners 7 to 0) open; all or none, so a
    // lean build is never lopsided.
    let rail_r = 0.009 * b.width();
    let mut rails = Model::new();
    for (&[ax, az], &[bx, bz]) in corners.iter().zip(corners.iter().skip(1)) {
        rails.add(
            rod(
                b.point_at([ax, 0.31, az]),
                b.point_at([bx, 0.31, bz]),
                rail_r,
                3,
            ),
            swatch::WHITE,
            Look::Flat,
        );
    }
    m.try_add(budget, rails);
    // 8. Wooden deck.
    add_tier(m, budget, b, [0.14, 0.155], [0.92, 0.92], swatch::WOOD);
    // 9. Trim band under the eave.
    add_tier(m, budget, b, [0.65, 0.68], [0.97, 0.97], swatch::WHITE);
}
