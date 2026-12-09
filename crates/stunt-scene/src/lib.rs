//! File-free film loading shared by the `stuntreel` CLI and the web player.
//!
//! Everything here reads its inputs through an [`AssetSource`], never the file system, the
//! environment or a wall clock, so the crate builds and runs on `wasm32-unknown-unknown`.
//! The CLI backs the source with a directory; the web backs it with fetched bytes
//! ([`MemSource`], or a zip through [`MemSource::from_zip`]).
//!
//! Not to be confused with `stunt_core::scene`, the film scene this crate's callers build.

pub mod clock;
mod mem;
mod source;
mod zip_source;

pub use mem::MemSource;
pub use source::{AssetError, AssetSource};
