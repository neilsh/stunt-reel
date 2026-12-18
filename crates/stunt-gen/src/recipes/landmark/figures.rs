//! The models of the landmark kinds.

use core::f32::consts::FRAC_PI_4;

use crate::prelude::*;
use crate::solid::{BottomCap, PrismSpec, SideShading, prism};

use super::{add, add_box, part};

/// The bulldog's tan jowls: a likeness colour no role names.
const MUZZLE: Colour = Colour::hex(0xe0_c8_a0);

/// A unit faceted, capped prism of `sides` sides, apex up when `top_radius` is zero.
fn prism_solid(sides: usize, top_radius: f32) -> Solid {
    prism(PrismSpec {
        sides,
        top_radius,
        phase_radians: FRAC_PI_4,
        side_shading: SideShading::Faceted,
        bottom_cap: BottomCap::Capped,
    })
}

/// Adds `solid` fitted to the shares `lo`..`hi` of `b` in `colour` when `budget` can pay.
fn add_fitted(
    m: &mut Model,
    budget: &mut Budget,
    b: Box3,
    lo: [f32; 3],
    hi: [f32; 3],
    solid: Solid,
    colour: Colour,
) {
    if let Some(piece) = part(b, lo, hi) {
        add(m, budget, solid.fit_box(piece), colour);
    }
}

/// Builds the Bulldog Cafe in `b`, spending `budget` in piece order.
pub(super) fn bulldog_cafe(b: Box3, budget: &mut Budget, m: &mut Model) {
    add_box(
        m,
        budget,
        b,
        [0.0, 0.0, 0.0],
        [1.0, 0.03, 1.0],
        swatch::CONCRETE,
    );
    add_box(
        m,
        budget,
        b,
        [0.14, 0.03, 0.0],
        [0.86, 0.60, 0.66],
        swatch::WALL,
    );
    add_box(
        m,
        budget,
        b,
        [0.24, 0.03, 0.56],
        [0.76, 0.72, 0.82],
        swatch::WALL,
    );
    add_box(
        m,
        budget,
        b,
        [0.16, 0.52, 0.62],
        [0.84, 0.90, 0.92],
        swatch::WALL,
    );
    add_box(m, budget, b, [0.27, 0.50, 0.84], [0.73, 0.70, 0.96], MUZZLE);
    add_box(
        m,
        budget,
        b,
        [0.42, 0.03, 0.82],
        [0.58, 0.36, 0.832],
        swatch::BLACK,
    );
    add_box(
        m,
        budget,
        b,
        [0.64, 0.20, 0.82],
        [0.74, 0.34, 0.832],
        swatch::GLASS,
    );
    add_box(
        m,
        budget,
        b,
        [0.30, 0.74, 0.92],
        [0.41, 0.82, 0.932],
        swatch::GLASS,
    );
    add_box(
        m,
        budget,
        b,
        [0.59, 0.74, 0.92],
        [0.70, 0.82, 0.932],
        swatch::GLASS,
    );
    add_fitted(
        m,
        budget,
        b,
        [0.18, 0.88, 0.66],
        [0.30, 1.0, 0.80],
        prism_solid(4, 0.0),
        swatch::WOOD,
    );
    add_fitted(
        m,
        budget,
        b,
        [0.70, 0.88, 0.66],
        [0.82, 1.0, 0.80],
        prism_solid(4, 0.0),
        swatch::WOOD,
    );
    add_box(
        m,
        budget,
        b,
        [0.44, 0.70, 0.92],
        [0.56, 0.76, 0.932],
        swatch::BLACK,
    );
    add_box(
        m,
        budget,
        b,
        [0.12, 0.50, 0.60],
        [0.88, 0.58, 0.86],
        swatch::DARK_RED,
    );
    add_box(
        m,
        budget,
        b,
        [0.60, 0.58, 0.90],
        [0.68, 0.63, 1.0],
        swatch::WOOD,
    );
    add_fitted(
        m,
        budget,
        b,
        [0.60, 0.63, 0.93],
        [0.68, 0.74, 1.0],
        prism_solid(6, 1.0),
        swatch::WOOD,
    );
    add_box(
        m,
        budget,
        b,
        [0.06, 0.03, 0.04],
        [0.22, 0.40, 0.46],
        swatch::WALL,
    );
    add_box(
        m,
        budget,
        b,
        [0.78, 0.03, 0.04],
        [0.94, 0.40, 0.46],
        swatch::WALL,
    );
}
