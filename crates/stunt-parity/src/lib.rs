//! The parity artifact port: the typed documents exchanged by the renderer,
//! the comparator and the Python tooling.
//!
//! This crate is the schema and nothing else: no filesystem, no image decoding,
//! no GPU. The Rust adapter lives in `stunt-score` (`parity_artifacts`)
//! and the Python adapter in `python/stunt_reel/parity_artifacts/`; both
//! speak the types defined here.
//!
//! The document types derive `schemars::JsonSchema`; the schemas they emit are committed in
//! `schema/` and the Python adapter's tests validate against them (ADR 0048). A field change
//! regenerates them with
//! `STUNT_UPDATE_SCHEMA=1 mise exec -- cargo test -p stunt-parity --test it schema`.
//!
//! `render.json` carries [`RENDER_SCHEMA_VERSION`] and a capture's `meta.json`
//! [`SCHEMA_VERSION`]; the render moved to version 2 alone when its planes moved
//! into per-second zstd chunks (ADR 0027), to version 3 when each tick gained
//! its `credits` flag, and to version 4 when it began listing each optional plane
//! file with its chunk spans and digest (ADR 0052, #813). A capture
//! written before the field existed reads as the current version, and a legacy
//! capture's ordinals, file names and 320x200 geometry are defaulted here rather
//! than in either adapter. Reports stay readable across versions through
//! `serde(default)` optional fields; making a field required is a schema bump.
//! The adapter a render was drawn on is optional in both `render.json` and
//! `report.json`, so recording it moved no version.

// Counts and offsets come from deserialized artifact JSON, so validator
// arithmetic must be checked instead of panicking on overflow.
#![warn(clippy::arithmetic_side_effects)]

pub mod capture;
pub mod error;
pub mod film;
pub mod render;
pub mod report;
pub mod video;
pub mod video_derived;

pub use capture::{CaptureSet, CapturedFrame, bank_span, render_tick, stale_read};
pub use error::ArtifactError;
pub use film::{ArchiveWaiver, FilmCheck, FilmField, FilmId};
pub use render::{
    AdapterClass, CORE_FILES, CameraPose, Geometry, PALETTE_BYTES, PlaneListing,
    RENDER_CHUNK_TICKS, RenderAdapter, RenderChunk, RenderPalette, RenderRecord, RenderTick,
    RotorArm, StoreSpan, TickSlot,
};
pub use report::{FrameReport, I6Gate, Report};
pub use video::{
    CaptureEnd, EmulatorInfo, LayoutOffsets, PaletteChange, PaletteLog, TickLog, VIDEO_FILE,
    VideoCapture, VideoFileInfo,
};
pub use video_derived::{
    DERIVED_FILE, DerivedColumns, DerivedRules, DerivedSource, PaletteStepRule, PixelEqual,
    ReferenceCheck, RenderTickRule, VideoDerived,
};

/// Version carried by a capture's `meta.json`, frame or video.
pub const SCHEMA_VERSION: u32 = 1;

/// Version carried by `render.json`.
pub const RENDER_SCHEMA_VERSION: u32 = 4;
