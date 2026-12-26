//! Open models built at load time from a recipe's parameters (#2449): a [`recipe`] turns a row's
//! parameters (what the model is: a kind, a few shares and colours, a seed) into an
//! [`stunt_core::world::OpenModelMesh`] at the prop's true size, from `ShadedSolid`s and [`parts`]
//! helpers placed in a [`model::Model`].
//!
//! The crate is pure: no I/O, no clock, no globals; a mesh is a function of its row, its box and
//! its triangle budget. Colours are true sRGB: the caller snaps them to the palette (`[I3]`) and
//! recolours them as it does a baked model's.

pub mod canvas;
pub mod colour;
pub mod curve;
mod decal;
pub mod fit;
pub mod model;
pub mod parts;
pub mod prelude;
pub mod profile;
pub mod recipe;
pub mod recipes;
pub mod rng;
pub mod solid;
pub mod space;
#[cfg(test)]
mod test_overlap;

#[cfg(test)]
pub(crate) mod testing;

pub use canvas::{Canvas, LAMP_HEIGHT_M};
pub use colour::{Colour, swatch};
pub use curve::{CurvePoint, cubic, quadratic};
pub use model::{Canopy, FitMode, Joint, JointError, Look, Model};
pub use profile::{Profile, ProfileError};
pub use recipe::{
    Budget, RECIPES, Recipe, RecipeError, Site, budget, build_params, build_row, check_row,
};
pub use recipes::{building, tree};
pub use rng::{Rng, mix};
pub use solid::{BallTier, Caps, Ends, ExtrudeError, LoftError, Round, SlopeAxis, Solid};
pub use space::{
    Axis, Box3, BoxError, BoxFace, Detail, DetailTier, FaceFrame, Frame, Layout, Path, PathSample,
    Side,
};
