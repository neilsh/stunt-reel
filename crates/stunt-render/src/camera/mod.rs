//! Camera Controller: projection on the Mode 13h raster, 4:3 presentation, widened for a wide
//! page in the viewer looks (Hor+, [`CameraController::widen`]).
//!
//! Complies with Architectural Invariants:
//! - `[I1]` Metric right-handed coordinate basis (+X right, +Y up, -Z forward, +Z backward).
//! - `[I6]` VGA 4:3 physical aspect ratio ($320 \times 240$ base), applied after a
//!   square-pixel projection on the $320 \times 200$ raster.

use stunt_core::contracts::trajectory::PLAYONE_FOV_Y_DEGREES;

mod controller;
mod gpu;
mod modern;

pub use controller::{
    CameraController, CameraMode, CameraUniform, FreeCamState, Projection, TERRAIN_RANK_ROWS,
    eye_relative_matrix, terrain_ranks,
};
pub(crate) use controller::{edge_brush_instances, prop_draw_words, raster_columns};
pub(crate) use gpu::{CameraGpuResources, SUN_MAP_FORMAT, SunMap, material_buffer};
pub use modern::ModernUniform;
pub(crate) use modern::{SUN_CASCADES, SunShadows};

/// Standard 4:3 physical aspect ratio for VGA Mode 13h ($320 \times 240$): the window's
/// letterbox, not the projection (see [`MODE13H_PROJECTION_ASPECT`]).
pub const ASPECT_4_3: f32 = 4.0 / 3.0;

/// Aspect ratio of PLAYONE's projection.
///
/// Square pixels on the $320 \times 200$ raster, so equal horizontal and vertical focal lengths in
/// raster pixels. The CRT's 1.2x vertical stretch happens after projection, at presentation
/// (research/parity/drawing/framing-and-actors.md section 2).
pub const MODE13H_PROJECTION_ASPECT: f32 = 320.0 / 200.0;

/// Free-Cam vertical field of view in degrees: PLAYONE's default lens, as authored cameras.
pub const DEFAULT_FOV_DEGREES: f32 = PLAYONE_FOV_Y_DEGREES;

/// Default near plane distance in meters, the Mode 13h and diagnostic looks'.
///
/// A sweep pick that keeps a car beside the camera drawn, not a value read from PLAYONE
/// (`research/parity/surveys/attribution.md`).
pub const DEFAULT_NEAR_CLIP: f32 = 0.1;

/// Near plane distance in meters of a modern-look perspective view.
///
/// An eighth of [`DEFAULT_NEAR_CLIP`]: a power of two scales an unclipped vertex's reversed
/// `Depth32Float` depth exactly (`docs/adr/0082-the-modern-look-takes-32-bit-depth.md`).
pub const MODERN_NEAR_CLIP: f32 = DEFAULT_NEAR_CLIP / 8.0;

/// Least near plane distance in meters the parity look lowers a frame's camera to when a visible
/// game actor has vertices in front of the eye closer than [`DEFAULT_NEAR_CLIP`].
pub const MIN_CLOSE_NEAR_CLIP: f32 = 0.02;

/// Far clipping plane distance in meters, for the orthographic projection only: the perspective
/// projection has no far plane.
pub const DEFAULT_FAR_CLIP: f32 = 25_000.0;
