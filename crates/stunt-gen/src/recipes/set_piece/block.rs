//! The block: one grey solid with small chamfers, a plain cube at any distance.

use super::lofted;
use crate::prelude::*;

/// The chamfer's share of each side.
const CHAMFER: f32 = 0.03;

/// Builds the block into `m`.
pub(super) fn build(b: Box3, budget: &mut Budget, m: &mut Model) {
    let c = CHAMFER;
    let rings: Vec<_> = [(0.0, c), (c, 0.0), (1.0 - c, 0.0), (1.0, c)]
        .iter()
        .map(|&(y, inset)| {
            let (lo, hi) = (inset, 1.0 - inset);
            [
                [lo + c, lo],
                [hi - c, lo],
                [hi, lo + c],
                [hi, hi - c],
                [hi - c, hi],
                [lo + c, hi],
                [lo, hi - c],
                [lo, lo + c],
            ]
            .iter()
            .map(|&[x, z]| b.point_at([x, y, z]))
            .collect::<Vec<_>>()
        })
        .collect();
    m.try_add_solid(budget, lofted(&rings), swatch::GREY, Look::Flat);
}
