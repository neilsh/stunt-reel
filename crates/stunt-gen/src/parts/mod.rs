//! Parts that recipes share (#2519).
//!
//! Each is a plain function over plain numbers and crate types, such as [`crate::space::Box3`],
//! [`crate::space::FaceFrame`], [`crate::colour::Colour`], [`bands::Patch`], [`wall::Plan`] and
//! [`roof::Roof`].
//! It returns a [`crate::model::Model`], a typed value or a list of values, such as a list of
//! [`bands::Patch`]es or [`crate::space::FaceFrame`]s, or a [`roof::RoofModel`].
//! A part enters here when a recipe uses it, or when a decided plan names the recipes that will
//! (the structural parts, #2755).

pub mod arcade;
pub mod bands;
pub mod body;
pub mod cable;
pub mod curved_band;
pub mod front;
pub mod limb;
pub mod mark;
pub mod paint;
pub mod planks;
pub mod post;
pub mod railing;
pub mod ramp;
pub mod rock;
pub mod roof;
pub mod sawtooth;
pub mod stilts;
pub mod symbol;
pub mod text;
pub mod tiers;
pub mod truss;
pub mod wall;
pub mod wheel;

/// Asserts that every triangle edge of `model` meets exactly one reversed partner.
#[cfg(test)]
pub(crate) fn assert_closed(model: &crate::model::Model) {
    let mesh = model
        .clone()
        .finish_with([1.0; 3], crate::model::FitMode::Exact);
    assert!(crate::testing::is_closed(&mesh), "the part is not closed");
}
