//! File-free film loading shared by the `stuntreel` CLI and the web player.
//!
//! Everything here reads its inputs through an [`AssetSource`], never the file system, the
//! environment or a wall clock, so the crate builds and runs on `wasm32-unknown-unknown`.
//! Fetched bytes go in a [`MemSource`], or a zip through [`MemSource::from_zip`]; the open-model
//! loader and the scene assembly live here.
//!
//! Not to be confused with `stunt_core::scene`, the film scene this crate's callers build.

#![cfg_attr(
    test,
    allow(
        clippy::disallowed_methods,
        clippy::disallowed_types,
        reason = "tests read the repository's committed assets from disk"
    )
)]
#![allow(
    clippy::missing_errors_doc,
    clippy::must_use_candidate,
    clippy::too_long_first_doc_paragraph,
    reason = "the loader and assembly moved here unchanged from stunt-cli's crate-private modules, \
              where these public-API lints did not apply (#2226); documenting each item is a follow-up"
)]

pub mod assemble;
pub mod assets;
pub mod clock;
pub mod glb_import;
pub mod handoff;
pub mod island_features;
mod mem;
pub mod open_model_cels;
pub mod packs;
pub mod prop_assets;
mod source;
#[cfg(test)]
mod test_support;
mod zip_source;

pub use assets::OpenAssets;
pub use mem::MemSource;
pub use packs::{PackOrder, PackOrderError};
pub use source::{AssetError, AssetSource, LoadError};
