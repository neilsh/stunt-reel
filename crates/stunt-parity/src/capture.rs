//! A capture directory's description: capture ordinals, film clocks and file names.
//!
//! The capture harness writes `meta.json` through the Python adapter; older
//! captures were written by hand, so this module also reads their legacy shape.
//! A document without `schema_version` is version 1, a document without
//! `width`/`height` was captured at the Mode 13h raster, and a frame without an
//! ordinal or file names takes the capture-order defaults. Every adapter crosses
//! this one document; the defaults live here rather than in either reader.

use std::fmt;

use schemars::JsonSchema;
use serde::{
    Deserialize, Serialize,
    ser::{SerializeSeq as _, SerializeStruct as _},
};

use crate::error::ArtifactError;
use crate::film::FilmId;
use crate::render::Geometry;

/// Width of the Mode 13h raster a legacy capture was made at.
const DEFAULT_WIDTH: u32 = 320;
/// Height of the Mode 13h raster a legacy capture was made at.
const DEFAULT_HEIGHT: u32 = 200;

/// The one subdirectory of a capture directory that file names may point into (ADR 0024).
const FRAMES_DIR: &str = "frames/";

/// One captured frame's place in a capture directory.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct CapturedFrame {
    /// Capture order, 1-based; not a time axis.
    pub ordinal: u32,
    /// Film clock the captured page shows: its tag, which reports and comparisons key on.
    pub film_tick: u32,
    /// The slot pass's clock (`DS:0x4220` on Patch 3) read as the page was kept; absent from older captures.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub slot_clock: Option<u32>,
    /// The ticks word (`DS:0x1C62` on Patch 3) read with `slot_clock`: ticks since the previous slot pass.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub slot_ticks: Option<u32>,
    /// `slot_clock` read at the emulated frame before the kept one; absent from older captures.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prev_slot_clock: Option<u32>,
    /// `slot_ticks` read with `prev_slot_clock`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prev_slot_ticks: Option<u32>,
    /// Angle-bank word `0x12` (`work:0x8120`) at the kept page's emulated frame, from the film's
    /// video log; absent from captures made before it was logged.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bank_word_12: Option<u16>,
    /// `bank_word_12` at the emulated frame before the kept one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prev_bank_word_12: Option<u16>,
    /// Raster file name: a basename inside the capture directory, optionally under `frames/`.
    pub frame_file: String,
    /// Palette file name: a basename inside the capture directory, optionally under `frames/`.
    pub palette_file: String,
}

/// The render-store tick ADR 0057 pairs a frame that is not a [`stale_read`] with:
/// `slot_clock - slot_ticks + 1`, or `film_tick` without both words or with a ticks word above
/// the clock.
#[must_use]
pub fn render_tick(film_tick: u32, slot_clock: Option<u32>, slot_ticks: Option<u32>) -> u32 {
    match (slot_clock, slot_ticks) {
        (Some(clock), Some(ticks)) => clock
            .checked_sub(ticks)
            .and_then(|state| state.checked_add(1))
            .unwrap_or(film_tick),
        _ => film_tick,
    }
}

/// The film ticks back word `0x12` takes var 10's change over for a page with these slot words
/// and the previous emulated frame's (`research/playone-exe/angle-bank.md` section 4.1).
///
/// 1 when the slot pass the page shows ran two or more passes after the previous frame's words
/// (`slot_clock - slot_ticks` above `prev_slot_clock`) or the words went back; 0 when any word is
/// missing, the ticks word exceeds the clock, the words repeat the previous frame's, or the page's
/// pass is the one after the previous frame's.
#[must_use]
pub fn bank_span(
    slot_clock: Option<u32>,
    slot_ticks: Option<u32>,
    prev_slot_clock: Option<u32>,
    prev_slot_ticks: Option<u32>,
) -> u32 {
    let (Some(clock), Some(ticks), Some(prev_clock), Some(_)) =
        (slot_clock, slot_ticks, prev_slot_clock, prev_slot_ticks)
    else {
        return 0;
    };
    let Some(pass) = clock.checked_sub(ticks) else {
        return 0;
    };
    let stale = stale_read(slot_clock, slot_ticks, prev_slot_clock, prev_slot_ticks);
    u32::from(!stale && pass != prev_clock)
}

/// Whether a page's slot words repeat the previous emulated frame's: a read after its own pass's
/// copy (`research/playone-exe/page-timing.md` section 3).
///
/// False when any word is missing or the ticks word exceeds the clock.
#[must_use]
pub fn stale_read(
    slot_clock: Option<u32>,
    slot_ticks: Option<u32>,
    prev_slot_clock: Option<u32>,
    prev_slot_ticks: Option<u32>,
) -> bool {
    match (slot_clock, slot_ticks) {
        (Some(clock), Some(ticks)) => {
            ticks <= clock && (prev_slot_clock, prev_slot_ticks) == (Some(clock), Some(ticks))
        }
        _ => false,
    }
}

impl CapturedFrame {
    /// The bank span the render tick this page is scored against is drawn at: [`bank_span`].
    #[must_use]
    pub fn bank_span(&self) -> u32 {
        bank_span(
            self.slot_clock,
            self.slot_ticks,
            self.prev_slot_clock,
            self.prev_slot_ticks,
        )
    }

    /// The render-store tick this page is scored against.
    ///
    /// The slot pass that composed the page ran one pass before the one the clock words name, so
    /// the page shows the state at `slot_clock - slot_ticks`, which the store keys one above
    /// (store tick `T` draws state `T - 1`). A [stale read](stale_read) shows the named pass's
    /// own state, `slot_clock`, so it takes `slot_clock + 1`. A frame without both words, or whose
    /// ticks word exceeds its clock, takes its tag: the state at `film_tick - 1`.
    #[must_use]
    pub fn render_tick(&self) -> u32 {
        let stale = stale_read(
            self.slot_clock,
            self.slot_ticks,
            self.prev_slot_clock,
            self.prev_slot_ticks,
        );
        match self.slot_clock {
            Some(clock) if stale => clock.checked_add(1).unwrap_or(self.film_tick),
            _ => render_tick(self.film_tick, self.slot_clock, self.slot_ticks),
        }
    }
}

/// Document written by the capture harness as `meta.json`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(try_from = "CaptureDocument")]
pub struct CaptureSet {
    /// Schema version; older captures without the field read as the current version.
    pub schema_version: u32,
    /// Film the capture shows.
    pub film: FilmId,
    /// Raster geometry of every captured frame.
    pub geometry: Geometry,
    /// Captured frames in capture order.
    pub frames: Vec<CapturedFrame>,
}

impl CaptureSet {
    /// Checks the schema version, geometry and frame identity.
    ///
    /// # Errors
    /// - [`ArtifactError::UnsupportedVersion`] if `schema_version` is not [`crate::SCHEMA_VERSION`].
    /// - [`ArtifactError::Geometry`] if the geometry fails [`Geometry::validate`] or sets
    ///   `viewport_rows`, which `meta.json` has no field for.
    /// - [`ArtifactError::Frame`] if a frame has an empty `frame_file` or `palette_file`, or
    ///   names one that is not a basename (optionally under `FRAMES_DIR`).
    pub fn validate(&self) -> Result<(), ArtifactError> {
        if self.schema_version != crate::SCHEMA_VERSION {
            return Err(ArtifactError::UnsupportedVersion {
                found: self.schema_version,
                expected: crate::SCHEMA_VERSION,
            });
        }
        self.geometry.validate()?;
        if self.geometry.viewport_rows.is_some() {
            // meta.json has no viewport field: a capture is the whole screen.
            return Err(ArtifactError::Geometry {
                reason: "a capture has no viewport_rows".into(),
            });
        }
        for frame in &self.frames {
            if frame.frame_file.is_empty() || frame.palette_file.is_empty() {
                return Err(ArtifactError::Frame {
                    ordinal: frame.ordinal,
                    reason: "frame_file and palette_file are required".into(),
                });
            }
            for (field, name) in [
                ("frame_file", &frame.frame_file),
                ("palette_file", &frame.palette_file),
            ] {
                let leaf = name.strip_prefix(FRAMES_DIR).unwrap_or(name);
                if leaf.is_empty() || leaf.contains('/') || name.contains('\\') {
                    return Err(ArtifactError::Frame {
                        ordinal: frame.ordinal,
                        reason: format!(
                            "{field} must be a basename, optionally under {FRAMES_DIR}"
                        )
                        .into(),
                    });
                }
            }
        }
        Ok(())
    }
}

/// The flat `meta.json` shape, which predates the port's nested film records.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
struct CaptureDocument {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    schema_version: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    film: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    flm_bytes: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    flm_sha256: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    all_sha256: Option<String>,
    frames: Vec<FrameDocument>,
    #[serde(default = "default_width")]
    width: u32,
    #[serde(default = "default_height")]
    height: u32,
}

/// One frame entry of the flat `meta.json`; the ordinal and names may be absent.
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
struct FrameDocument {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    ordinal: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    film_tick: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    slot_clock: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    slot_ticks: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    prev_slot_clock: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    prev_slot_ticks: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    bank_word_12: Option<u16>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    prev_bank_word_12: Option<u16>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    frame_file: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    palette_file: Option<String>,
}

/// A legacy frame has no film clock, so parity cannot pair it with a render.
#[derive(Debug)]
struct MissingFilmTick {
    /// Capture ordinal of the untagged frame.
    ordinal: u32,
}

impl fmt::Display for MissingFilmTick {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "frame {} has no film_tick", self.ordinal)
    }
}

impl std::error::Error for MissingFilmTick {}

fn default_width() -> u32 {
    DEFAULT_WIDTH
}

fn default_height() -> u32 {
    DEFAULT_HEIGHT
}

fn default_frame_file(ordinal: u32) -> String {
    format!("tick_{ordinal:04}.idx")
}

fn default_palette_file(ordinal: u32) -> String {
    format!("palettes_{ordinal:04}.json")
}

impl TryFrom<CaptureDocument> for CaptureSet {
    type Error = MissingFilmTick;

    fn try_from(document: CaptureDocument) -> Result<Self, Self::Error> {
        let mut frames = Vec::with_capacity(document.frames.len());
        for (index, frame) in document.frames.into_iter().enumerate() {
            let ordinal = u32::try_from(index.saturating_add(1)).unwrap_or(u32::MAX);
            let Some(film_tick) = frame.film_tick else {
                return Err(MissingFilmTick { ordinal });
            };
            frames.push(CapturedFrame {
                ordinal,
                film_tick,
                slot_clock: frame.slot_clock,
                slot_ticks: frame.slot_ticks,
                prev_slot_clock: frame.prev_slot_clock,
                prev_slot_ticks: frame.prev_slot_ticks,
                bank_word_12: frame.bank_word_12,
                prev_bank_word_12: frame.prev_bank_word_12,
                frame_file: frame
                    .frame_file
                    .unwrap_or_else(|| default_frame_file(ordinal)),
                palette_file: frame
                    .palette_file
                    .unwrap_or_else(|| default_palette_file(ordinal)),
            });
        }
        Ok(Self {
            schema_version: document.schema_version.unwrap_or(crate::SCHEMA_VERSION),
            film: FilmId {
                name: document.film,
                flm_bytes: document.flm_bytes,
                flm_sha256: document.flm_sha256,
                all_sha256: document.all_sha256,
            },
            geometry: Geometry {
                width: document.width,
                height: document.height,
                viewport_rows: None,
            },
            frames,
        })
    }
}

/// The frames of a capture as a borrowed sequence, so serializing clones nothing.
struct CapturedFramesRef<'a>(&'a [CapturedFrame]);

impl Serialize for CapturedFramesRef<'_> {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut seq = serializer.serialize_seq(Some(self.0.len()))?;
        for frame in self.0 {
            seq.serialize_element(&CapturedFrameRef(frame))?;
        }
        seq.end()
    }
}

/// One frame of the flat `meta.json` shape as written by [`CaptureSet`]'s `Serialize`.
struct CapturedFrameRef<'a>(&'a CapturedFrame);

impl Serialize for CapturedFrameRef<'_> {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let frame = self.0;
        let optional: usize = [
            frame.slot_clock.is_some(),
            frame.slot_ticks.is_some(),
            frame.prev_slot_clock.is_some(),
            frame.prev_slot_ticks.is_some(),
            frame.bank_word_12.is_some(),
            frame.prev_bank_word_12.is_some(),
        ]
        .into_iter()
        .map(usize::from)
        .sum();
        let mut state =
            serializer.serialize_struct("FrameDocument", 4usize.saturating_add(optional))?;
        state.serialize_field("ordinal", &frame.ordinal)?;
        state.serialize_field("film_tick", &frame.film_tick)?;
        if let Some(value) = frame.slot_clock {
            state.serialize_field("slot_clock", &value)?;
        }
        if let Some(value) = frame.slot_ticks {
            state.serialize_field("slot_ticks", &value)?;
        }
        if let Some(value) = frame.prev_slot_clock {
            state.serialize_field("prev_slot_clock", &value)?;
        }
        if let Some(value) = frame.prev_slot_ticks {
            state.serialize_field("prev_slot_ticks", &value)?;
        }
        if let Some(value) = frame.bank_word_12 {
            state.serialize_field("bank_word_12", &value)?;
        }
        if let Some(value) = frame.prev_bank_word_12 {
            state.serialize_field("prev_bank_word_12", &value)?;
        }
        state.serialize_field("frame_file", &frame.frame_file)?;
        state.serialize_field("palette_file", &frame.palette_file)?;
        state.end()
    }
}

impl Serialize for CaptureSet {
    /// Writes the flat `meta.json` shape, refusing a viewport it has no field for.
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        if self.geometry.viewport_rows.is_some() {
            return Err(serde::ser::Error::custom(
                "a capture has no viewport_rows; meta.json has no field for one",
            ));
        }
        let optional: usize = [
            self.film.name.is_some(),
            self.film.flm_bytes.is_some(),
            self.film.flm_sha256.is_some(),
            self.film.all_sha256.is_some(),
        ]
        .into_iter()
        .map(usize::from)
        .sum();
        let mut state =
            serializer.serialize_struct("CaptureDocument", 4usize.saturating_add(optional))?;
        state.serialize_field("schema_version", &self.schema_version)?;
        if let Some(film) = &self.film.name {
            state.serialize_field("film", film)?;
        }
        if let Some(value) = self.film.flm_bytes {
            state.serialize_field("flm_bytes", &value)?;
        }
        if let Some(value) = &self.film.flm_sha256 {
            state.serialize_field("flm_sha256", value)?;
        }
        if let Some(value) = &self.film.all_sha256 {
            state.serialize_field("all_sha256", value)?;
        }
        state.serialize_field("frames", &CapturedFramesRef(&self.frames))?;
        state.serialize_field("width", &self.geometry.width)?;
        state.serialize_field("height", &self.geometry.height)?;
        state.end()
    }
}
