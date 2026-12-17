//! Arched bridge geometry for `bridge`: a humped footbridge and an arched two-leg trestle bent.
//!
//! Both kinds build from the shared [`curved_band`] part in the final box orientation: the
//! footbridge is one closed humped deck band, and the bent is a narrower arch band under a cap
//! with two grounded legs, feet and end blocks.

use crate::parts::curved_band::curved_band;
use crate::prelude::*;

/// The olive-brown footbridge deck.
pub(super) const FOOTBRIDGE: Colour = Colour::rgb(144, 124, 76);
/// The pinkish-tan bent stone.
pub(super) const BENT: Colour = Colour::rgb(192, 150, 140);
/// The darker bent cap and end blocks.
const BENT_CAP: Colour = Colour::rgb(176, 140, 130);

/// Footbridge deck thickness, as a share of height.
pub(super) const FOOTBRIDGE_DEPTH: f32 = 0.14;

/// Bent cap height and foot height, as shares of height.
pub(super) const BENT_CAP_H: f32 = 0.09;
pub(super) const BENT_FOOT_H: f32 = 0.10;
/// Bent curved-band vertical depth, as a share of height.
pub(super) const BENT_BAND_DEPTH: f32 = 0.10;
/// Bent band inner ends above the ground, the crown overlap into the cap, all shares of height.
pub(super) const BENT_BAND_SPRING: f32 = 0.20;
pub(super) const BENT_CROWN_OVERLAP: f32 = 0.02;
/// Bent leg centre offset from mid-length, as a share of length.
pub(super) const BENT_LEG_Z: f32 = 0.34;
/// Bent leg and foot extents, as shares of the box.
pub(super) const BENT_LEG_DEPTH: f32 = 0.09;
pub(super) const BENT_LEG_WIDTH: f32 = 0.66;
const BENT_FOOT_DEPTH: f32 = 0.14;
const BENT_FOOT_WIDTH: f32 = 0.86;
/// Bent cap-end block extents, as shares of the box.
const BENT_BLOCK_WIDTH: f32 = 0.78;
const BENT_BLOCK_H: f32 = 0.12;
/// Bent curved-band width, as a share of width.
pub(super) const BENT_BAND_WIDTH: f32 = 0.30;

/// Adds the footbridge's closed humped deck band into `m`.
pub(super) fn footbridge(bounds: Box3, detail: Detail, budget: &mut Budget, m: &mut Model) {
    m.try_add(budget, footbridge_band(bounds, detail));
}

/// The footbridge's full-box humped deck band.
pub(super) fn footbridge_band(bounds: Box3, detail: Detail) -> Model {
    let thickness = bounds.height() * FOOTBRIDGE_DEPTH;
    curved_band(
        bounds,
        bounds.height() - thickness,
        thickness,
        detail,
        FOOTBRIDGE,
    )
}

/// The bent's narrower arch band between the leg centres, its crown overlapping the cap.
pub(super) fn bent_band(bounds: Box3, detail: Detail) -> Model {
    let band = bent_band_bounds(bounds);
    let thickness = bounds.height() * BENT_BAND_DEPTH;
    curved_band(band, band.height() - thickness, thickness, detail, BENT)
}

/// The bent's arch band box: narrower in x, between the leg centres in z, from the spring line
/// beneath the cap.
pub(super) fn bent_band_bounds(bounds: Box3) -> Box3 {
    let [width, height, length] = bounds.size();
    let centre = bounds.center();
    let half_width = width * BENT_BAND_WIDTH / 2.0;
    let half_length = length * BENT_LEG_Z;
    let cap_base = bounds.min()[1] + height * (1.0 - BENT_CAP_H);
    let bottom = bounds.min()[1] + height * BENT_BAND_SPRING;
    let top = cap_base + height * BENT_CROWN_OVERLAP;
    Box3::try_new(
        [centre[0] - half_width, bottom, centre[2] - half_length],
        [centre[0] + half_width, top, centre[2] + half_length],
    )
    .unwrap_or(bounds)
}

/// Adds `child` to `m` when `budget` can pay for it.
fn add(m: &mut Model, budget: &mut Budget, child: Model) {
    m.try_add(budget, child);
}

/// Adds a closed flat-shaded box from `lo` to `hi` when `budget` can pay for it.
fn add_box(m: &mut Model, budget: &mut Budget, lo: [f32; 3], hi: [f32; 3], colour: Colour) {
    let Ok(bounds) = Box3::try_new(lo, hi) else {
        return;
    };
    let mut child = Model::new();
    child.add(Solid::box_(bounds), colour, Look::Flat);
    add(m, budget, child);
}

/// Builds the arched two-leg trestle bent into `m`.
pub(super) fn pier_bent(bounds: Box3, detail: Detail, budget: &mut Budget, m: &mut Model) {
    let [width, height, length] = bounds.size();
    let centre = bounds.center();
    let y0 = bounds.min()[1];
    let y1 = bounds.max()[1];
    let z0 = bounds.min()[2];
    let z1 = bounds.max()[2];
    let cap_base = y0 + height * (1.0 - BENT_CAP_H);
    let foot_h = y0 + height * BENT_FOOT_H;
    let foot_half_w = width * BENT_FOOT_WIDTH / 2.0;
    let leg_half_w = width * BENT_LEG_WIDTH / 2.0;
    let block_half_w = width * BENT_BLOCK_WIDTH / 2.0;
    let leg_half_d = length * BENT_LEG_DEPTH / 2.0;
    let foot_half_d = length * BENT_FOOT_DEPTH / 2.0;
    let leg_offset = length * BENT_LEG_Z;
    let leg_outer = leg_offset + leg_half_d;
    let block_len = z1 - (centre[2] + leg_outer);
    let block_head = cap_base - height * BENT_BLOCK_H;

    add(m, budget, bent_band(bounds, detail));
    add_box(
        m,
        budget,
        [bounds.min()[0], cap_base, z0],
        [bounds.max()[0], y1, z1],
        BENT_CAP,
    );
    for sign in [-1.0f32, 1.0] {
        let leg_z = centre[2] + sign * leg_offset;
        add_box(
            m,
            budget,
            [centre[0] - leg_half_w, foot_h, leg_z - leg_half_d],
            [centre[0] + leg_half_w, cap_base, leg_z + leg_half_d],
            BENT,
        );
    }
    for sign in [-1.0f32, 1.0] {
        let leg_z = centre[2] + sign * leg_offset;
        add_box(
            m,
            budget,
            [centre[0] - foot_half_w, y0, leg_z - foot_half_d],
            [centre[0] + foot_half_w, foot_h, leg_z + foot_half_d],
            BENT,
        );
    }
    for sign in [-1.0f32, 1.0] {
        let (lo_z, hi_z) = if sign < 0.0 {
            (z0, z0 + block_len)
        } else {
            (z1 - block_len, z1)
        };
        add_box(
            m,
            budget,
            [centre[0] - block_half_w, block_head, lo_z],
            [centre[0] + block_half_w, cap_base, hi_z],
            BENT_CAP,
        );
    }
}
