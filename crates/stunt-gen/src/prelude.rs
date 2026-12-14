//! The crate's common surface: `use stunt_gen::prelude::*;`.

pub use crate::colour::{Colour, swatch};
pub use crate::model::{Canopy, FitMode, Joint, JointError, Look, Model};
pub use crate::rng::{Rng, mix};
pub use crate::solid::{BallTier, Solid};
pub use crate::space::{
    Axis, Box3, BoxError, BoxFace, Detail, DetailTier, FaceFrame, Frame, Layout, Side,
};
pub use crate::template::{Budget, Site, TEMPLATES, Template, budget, build_row, check_row};
