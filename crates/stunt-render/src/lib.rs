//! `StuntReel` Modern GPU Presentation Engine (crates/stunt-render/src/lib.rs).
//!
//! Delivers hardware-accelerated presentation of Stunt Island scenes conforming
//! strictly to system architectural invariants:
//! - `[I1]` Right-handed metric coordinate basis (+X Right, +Y Up, -Z Forward).
//! - `[I2]` Flat arena allocation without self-referential pointers.
//! - `[I3]` VGA Mode 13h 256-color palette lookup texture with `@interpolate(flat)`.
//! - `[I4]` Discrete simulation ticks (50 Hz) with sub-tick interpolation.
//! - `[I5]` Dual-pipeline hardware depth bias pass for coplanar decals.
//! - `[I6]` 4:3 physical aspect ratio (320x240); the SSIM scoring itself lives in `stunt-score`'s parity module.
//!
//! Renderer is the entry point for both destinations: offscreen readback into a `PageSink` and a
//! presented window surface. Everything behind it - the pipelines, palette LUT, camera resources,
//! scene renderer and GPU mesh arena - is crate-private; the plane is the test seam.

pub mod camera;
pub mod pick;
pub mod renderer;
pub mod video;

// Renderer plumbing: crate-private; `renderer`'s module doc lists the public GPU handle types.
mod back_face;
mod backdrop;
mod coplanar;
mod eye_clip;
mod gouraud;
mod ground_cache;
mod labels;
mod mesh;
mod outline;
mod paint;
mod palette;
mod particles;
mod pipeline;
mod prewarm;
mod rotors;
mod scene_renderer;
mod shader;
mod sky;
mod sprite_atlas;
mod sprite_light;
mod stream_buffers;
mod window_wire;
mod world_instances;
mod world_stream;

pub use camera::{
    ASPECT_4_3, CameraController, CameraMode, CameraUniform, FreeCamState,
    MODE13H_PROJECTION_ASPECT, ModernUniform, Projection,
};
pub use ground_cache::GroundCacheStats;
pub use palette::{
    PALETTE_LUT_HEIGHT, PALETTE_LUT_WIDTH, build_palette_lut_bytes, build_palette_lut_bytes_from,
};
pub use pipeline::{
    LAYER_FIRST_ACTOR, LAYER_NONE, LAYER_OCEAN, LAYER_OVERLAY, LAYER_PROP, LAYER_TERRAIN,
};
pub use prewarm::Prewarm;
pub use renderer::{
    ASPECT_CORRECTED_HEIGHT, AdapterIdentity, Atmosphere, BLOOM_FIRST_DIVISOR, BLOOM_INTENSITY,
    BLOOM_LEVEL_ROWS, BLOOM_THRESHOLD_HIGH, BLOOM_THRESHOLD_LOW, DEFAULT_CLEAR_PALETTE_INDEX,
    DEFAULT_PAGE_HEIGHT, DEFAULT_PAGE_WIDTH, Explosions, GpuContext, InsetId, Look, MODE13H_HEIGHT,
    MODE13H_WIDTH, ModernEffects, Offscreen, PageSink, PageSize, RenderError, RenderOptions,
    RenderedPage, Renderer, SinkError, Smoke, SparkBlend, Sparks, SunPreset, UploadTimes,
};
pub use scene_renderer::PlannedWorld;
pub use stream_buffers::StreamBytes;
pub use video::{FfmpegVideoWriter, VideoExportError};
pub use window_wire::{WindowBytes, WindowDecode};
