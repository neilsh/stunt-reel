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
pub mod canvas;
pub mod colour;
pub mod model;
pub mod parts;
pub mod prelude;
pub mod profile;
pub mod rng;
pub mod solid;
pub mod space;
pub mod template;
pub mod templates;
pub mod tree;

#[cfg(test)]
pub(crate) mod testing;

pub use canvas::{Canvas, LAMP_HEIGHT_M};
pub use colour::{Colour, swatch};
pub use model::{Canopy, FitMode, Joint, JointError, Look, Model};
pub use profile::{Profile, ProfileError};
pub use rng::{Rng, mix};
pub use solid::{BallTier, Caps, ExtrudeError, SlopeAxis, Solid};
pub use space::{
    Axis, Box3, BoxError, BoxFace, Detail, DetailTier, FaceFrame, Frame, Layout, Path, PathSample,
    Side,
};
pub use template::{Budget, Site, TEMPLATES, Template, budget, build_row, check_row};
