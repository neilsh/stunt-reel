//! Parts that templates share (#2519).
//!
//! Each is a plain function over [`crate::space::Box3`], [`crate::space::FaceFrame`] and
//! [`crate::colour::Colour`] returning [`crate::model::Model`] (or a small typed struct such as
//! [`roof::RoofModel`]). A part enters here only when a template uses it.

pub mod bands;
pub mod curved_band;
pub mod front;
pub mod ramp;
pub mod roof;
pub mod sawtooth;
pub mod stilts;
pub mod symbol;
pub mod text;
pub mod tiers;
pub mod tone;
pub mod wall;
