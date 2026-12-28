//! Films written as TOML scripts (`docs/film-script.md`, ADR 0084): the script types, loading,
//! checks and the build into a film.
//!
//! The crate takes text: it reads no file, environment or clock, and builds for
//! `wasm32-unknown-unknown`.

mod build;
mod check;
mod curve;
mod load;
mod model;
mod pose;
mod problem;
mod slices;
mod slots;
mod time;

pub use build::{BuildError, build};
pub use check::{Names, check};
pub use load::{FORMAT_VERSION, LoadError, load};
pub use model::{
    Actor, Camera, Caption, Explosion, Gun, PathRow, Scene, Script, Sound, trailing_id,
};
pub use problem::{Problem, Severity};
pub use time::{Heading, Time, Value};
