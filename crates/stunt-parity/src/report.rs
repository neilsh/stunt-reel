//! The `report.json` schema, shared by the writer, the comparator and Python.

use std::collections::BTreeMap;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::error::ArtifactError;
use crate::render::RenderAdapter;

/// Whether the scored mean SSIM reaches each I6 threshold.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct I6Gate {
    /// The initial acceptance threshold was reached.
    pub initial: bool,
    /// The sign-off threshold was reached.
    pub sign_off: bool,
}

/// One matched frame's measurements.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct FrameReport {
    /// 1-based capture order.
    #[serde(default)]
    pub ordinal: usize,
    /// Film clock the frame was matched on.
    pub film_tick: u64,
    /// Structural similarity against the capture.
    pub ssim: f32,
    /// Mask `IoU` against the capture.
    pub iou: f32,
    /// Fraction of pixels whose palette index agrees.
    #[serde(default)]
    pub index_agreement: Option<f32>,
    /// SSIM loss split by layer class.
    #[serde(default)]
    pub loss_by_class: Option<BTreeMap<String, f32>>,
    /// Fade level measured from the captured palette.
    #[serde(default)]
    pub fade_level: Option<f32>,
    /// Fade level the film authored at this tick, when a sidecar was present.
    #[serde(default)]
    pub authored_fade_level: Option<f32>,
    /// Whether the frame reached the fade floor and has at least one SSIM window.
    #[serde(default)]
    pub scored: Option<bool>,
}

/// The `report.json` document.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct Report {
    /// Reference frames the capture held.
    #[serde(default)]
    pub reference_frames: usize,
    /// Matched frames.
    #[serde(default)]
    pub frames: usize,
    /// Captured frames left unmatched: a frame or palette file is missing, or the render holds no planes at their tick.
    #[serde(default)]
    pub unmatched: usize,
    /// Inclusive palette-index range of the capture's sky.
    #[serde(default)]
    pub sky_indices: [u8; 2],
    /// Mean SSIM over every matched frame.
    #[serde(default)]
    pub mean_ssim: f32,
    /// Lowest SSIM over every matched frame.
    #[serde(default)]
    pub min_ssim: f32,
    /// Mean `IoU` over every matched frame.
    #[serde(default)]
    pub mean_iou: f32,
    /// Fade floor the run used.
    #[serde(default)]
    pub min_fade_level: f32,
    /// Mean SSIM over scored frames; null when none scored.
    #[serde(default)]
    pub mean_ssim_scored: Option<f32>,
    /// Whether the scored mean reached each I6 threshold.
    #[serde(default)]
    pub i6_gate: I6Gate,
    /// Mean `IoU` over scored frames.
    #[serde(default)]
    pub mean_iou_scored: Option<f32>,
    /// Mean index agreement over scored frames.
    #[serde(default)]
    pub mean_index_agreement_scored: Option<f32>,
    /// Mean SSIM loss per class over scored frames.
    #[serde(default)]
    pub mean_loss_by_class_scored: Option<BTreeMap<String, f32>>,
    /// Mean SSIM loss of the `props` class per prop shape over scored frames, keyed by shape id
    /// (`unattributed` for props pixels with no shape); the values sum to
    /// `mean_loss_by_class_scored.props`. Null when the render stored no shape plane or no
    /// frame is scored; a report older than the field reads as null.
    #[serde(default)]
    pub mean_loss_by_shape_scored: Option<BTreeMap<String, f32>>,
    /// Scored frames.
    #[serde(default)]
    pub scored_frames: usize,
    /// Matched frames left out of the scored means: below the fade floor or with no SSIM window.
    #[serde(default)]
    pub excluded_frames: usize,
    /// Matched frames whose render record expects credits but whose render drew none
    /// (no font, or a drawing fault); their captured ink is still scored.
    #[serde(default)]
    pub credits_missing_frames: usize,
    /// Adapter the render was drawn on, from its `render.json`; null when it does not say.
    #[serde(default)]
    pub adapter: Option<RenderAdapter>,
    /// The render read another archive than the capture played, and the run waived that
    /// conflict; absent (false) when the archives agree or were not checked.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub archive_conflict_waived: bool,
    /// The `crates/` git tree the render was built from, as its scorer was told
    /// (`stuntreel parity --crates`); null when it was not, as for a `crates/` with uncommitted
    /// changes. A report older than the field reads as null.
    #[serde(default)]
    pub crates: Option<String>,
    /// The reference capture's content hash (`references.toml` `sha256`) the score was made
    /// against, as its scorer was told (`stuntreel parity --sha256`); null when it was not told
    /// or the report predates the field.
    #[serde(default)]
    pub sha256: Option<String>,
    /// The reference film's archive pin (`references.toml` `all_sha256`) the score was made
    /// against; null when the row pins no archive or the scorer was not told.
    #[serde(default)]
    pub all_sha256: Option<String>,
    /// Per-frame measurements, in capture order.
    pub per_frame: Vec<FrameReport>,
}

impl Report {
    /// Checks the arithmetic identities the report promises.
    ///
    /// # Errors
    /// Returns [`ArtifactError::ReportInconsistent`] if `reference_frames` is not
    /// `frames + unmatched`, `frames` is not `scored_frames + excluded_frames`, the SSIM or
    /// `IoU` scored mean is missing while `scored_frames` is non-zero or present while it is
    /// zero, or `i6_gate.initial` is true with no scored frame.
    pub fn validate(&self) -> Result<(), ArtifactError> {
        if self.frames.checked_add(self.unmatched) != Some(self.reference_frames) {
            return Err(ArtifactError::report(
                "reference_frames must equal frames + unmatched",
            ));
        }
        if self.scored_frames.checked_add(self.excluded_frames) != Some(self.frames) {
            return Err(ArtifactError::report(
                "frames must equal scored_frames + excluded_frames",
            ));
        }
        if (self.mean_ssim_scored.is_none() || self.mean_iou_scored.is_none())
            && self.scored_frames != 0
        {
            return Err(ArtifactError::report(
                "scored means must be present when scored_frames is non-zero",
            ));
        }
        if self.scored_frames == 0
            && (self.mean_ssim_scored.is_some() || self.mean_iou_scored.is_some())
        {
            return Err(ArtifactError::report(
                "scored means must be null when no frame scored",
            ));
        }
        if self.credits_missing_frames > self.frames {
            return Err(ArtifactError::report(
                "credits_missing_frames cannot exceed frames",
            ));
        }
        if self.scored_frames == 0 && self.i6_gate.initial {
            return Err(ArtifactError::report(
                "the I6 gate cannot pass with no scored frame",
            ));
        }
        Ok(())
    }
}
