//! The crate's common surface: `use stunt_gen::prelude::*;`.

pub use crate::canvas::{Canvas, LAMP_HEIGHT_M};
pub use crate::colour::{Colour, swatch};
pub use crate::curve::{CurvePoint, cubic, quadratic};
pub use crate::model::{Canopy, FitMode, Joint, JointError, Look, Model};
pub use crate::profile::{Profile, ProfileError};
pub use crate::recipe::{Budget, RECIPES, Recipe, RecipeError, Site, budget, build_row, check_row};
pub use crate::rng::{Rng, mix};
pub use crate::solid::{BallTier, Caps, Ends, ExtrudeError, LoftError, Round, SlopeAxis, Solid};
pub use crate::space::{
    Axis, Box3, BoxError, BoxFace, Detail, DetailTier, FaceFrame, Frame, Layout, Path, PathSample,
    Side,
};
pub use stunt_core::contracts::{GroundKind, Sheen};
