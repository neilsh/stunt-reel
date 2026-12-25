//! A thin clipped hedge from corner to corner of its box, with a bush beside it.

use crate::prelude::*;
use crate::recipes::tree::Run;

/// Draws the hedge along `run`, and the bush by the side `bush` names.
pub(super) fn build(
    _m: &mut Model,
    _budget: &mut Budget,
    _bounds: Box3,
    _run: Run,
    _bush: Option<Side>,
    _site: &Site,
) {
}
