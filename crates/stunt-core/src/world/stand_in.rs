//! Shapes supplied from outside the game archives when a shape id is missing.

use std::fmt::Debug;

use crate::anchor::AnchorPoint;
use crate::contracts::SodModelIr;

/// What a stand-in provider answers for a placed `OP_TAP` hill.
#[derive(Clone, Debug)]
pub enum HillModel {
    /// Draw this model at the placement.
    Model(Box<SodModelIr>),
    /// The shape is a known hill with no geometry at this placement; drop it silently.
    Dropped,
}

/// Stand-in shapes supplied to the decoder when a film or scenery tree names a shape id the
/// shape source lacks.
///
/// Calls are lazy: the decoder asks only for ids missing from its decoded shapes.
pub trait ShapeStandIns: Debug + Send + Sync {
    /// Model for a missing actor shape `id` (`!= 0`), posed by the film's world matrices `poses`.
    fn actor(&self, _id: u16, _poses: &[[f32; 16]]) -> Option<SodModelIr> {
        None
    }

    /// Model for a missing scenery shape `id` when no shape source is given.
    fn placed(&self, _id: u16, _anchors: &[AnchorPoint]) -> Option<SodModelIr> {
        None
    }

    /// Per-placement model for a missing `OP_TAP` hill shape `id` at `position`.
    fn hill(&self, _id: u16, _anchors: &[AnchorPoint], _position: [f32; 3]) -> Option<HillModel> {
        None
    }

    /// Game bounding extent for a headerless stand-in sprite shape `id`.
    fn sprite_extent(&self, _id: u16) -> Option<i32> {
        None
    }

    /// Bytes held by this provider for memory reporting.
    fn retained_bytes(&self) -> usize {
        0
    }
}
