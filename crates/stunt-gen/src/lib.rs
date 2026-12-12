//! Open models built from parts at load time (#2449): a [`template`] turns a row's parameters
//! (what the model is: a kind, a few shares and colours, a seed) into an
//! [`stunt_core::world::OpenModelMesh`] at the prop's true size, from [`solid`] parts placed in
//! a [`model::Model`].
//!
//! The crate is pure: no I/O, no clock, no globals; a mesh is a function of its row, its box and
//! its triangle budget. Colours are true sRGB: the caller snaps them to the palette (`[I3]`) and
//! recolours them as it does a baked model's.

pub mod building;
pub mod building_kind;
pub mod model;
pub mod parts;
pub mod rng;
pub mod solid;
pub mod template;
pub mod tree;

pub use model::{Canopy, Look, Model};
pub use rng::{Rng, mix};
pub use solid::{BallTier, Solid};
pub use template::{Site, TEMPLATES, Template, budget, build_row, check_row};
