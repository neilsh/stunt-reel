//! Where the lamps of the world's placed open models stand, and behind which gates, for a
//! renderer that lights the surfaces near them.

use crate::contracts::VisibilityCondition;
use crate::scene::{GateView, OpenGates};

use super::GateNode;

/// One lamp of a placed open model.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WorldLamp {
    /// Where its dot stands, in `[I1]` metres.
    pub position: [f32; 3],
    /// The palette index it glows in.
    pub index: u8,
    /// The innermost [`WorldLamps::gates`] entry it stands behind, or [`GateNode::ROOT`].
    pub node: u32,
    /// The [`VisibilityCondition::ScaleReach`] `PLAYONE`'s distance cut tests on its placement,
    /// when that may drop it.
    pub reach: Option<VisibilityCondition>,
}

/// The lamps of the world's drawn placements, in walk order, with their own gate tree; a shape
/// that faces the view has none here.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct WorldLamps {
    /// The lamps.
    pub lamps: Vec<WorldLamp>,
    /// The `SP_1NODE` branches the lamps stand behind, each after its parent.
    pub gates: Vec<GateNode>,
}

impl WorldLamps {
    /// The lamps `view` leaves standing: those whose gate branch is open and whose distance
    /// cut holds, in walk order. No frustum test.
    pub fn open(&self, view: &GateView) -> impl Iterator<Item = &WorldLamp> {
        let open = OpenGates::new(view, &self.gates);
        let view = *view;
        self.lamps
            .iter()
            .filter(move |l| open.is_open(l.node) && l.reach.is_none_or(|reach| view.holds(&reach)))
    }
}
