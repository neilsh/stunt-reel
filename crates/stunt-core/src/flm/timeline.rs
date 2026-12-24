//! Time-based `.FLM` sampling across authored slices.
//!
//! A film is a sequence of slices. Each slice carries the number of 50 Hz ticks elapsed
//! since the previous slice, so slice `i` is reached at the cumulative tick
//! `sum(tick_duration[0..=i])`. Playback and export sample this timeline at arbitrary
//! wall-clock times and interpolate between adjacent keyframes per `[I4]`.

use crate::contracts::trajectory::{AudioCue, CameraTransform, TrajectoryRecord};
use crate::credits::{CreditLines, CreditsChange};
use crate::flm::FlmError;
use crate::flm::interpolate::{blend_camera, interpolate_trajectory};

/// Authored simulation clock: 50 Hz (`PLAYONE.EXE` PIT divisor `0x5D38`).
pub const TIMELINE_HZ: f32 = 50.0;

/// Seconds per authored simulation tick (`1 / 50`).
pub const TIMELINE_TICK_SECONDS: f32 = 0.02;

/// Slots a film can view through as its numbered cameras: the handbook's cameras 1 to 8.
pub const FILM_CAMERA_SLOTS: u8 = 8;

/// Ceiling on the logical bytes a parsed film retains, in every caller.
///
/// A resource guard, not a format limit: a 2-byte `CREATE` that activates a slot with
/// no shape, position or rotation lets a tiny film fan 64 actors and 8 cameras out over
/// every 4-byte slice, retaining kilobytes per slice. The count is logical bytes (the
/// `size_of` layouts and heap lengths the player accounts), so `Vec` growth can
/// transiently allocate more, and `size_of` is per target: a wasm32 build counts its
/// own smaller layouts against the same ceiling.
///
/// Calibrated against the corpus: the largest accounted total over 407 distinct corpus
/// films was 15,405,087 bytes (`siarchive/Films/MultiFLM/PittJet/PITTJET1.FLM`), so this
/// ceiling at 128 MiB is the smallest power of two leaving it at least an 8x margin.
pub const FILM_RETAINED_BYTES_LIMIT: usize = 128 * 1024 * 1024;

/// One slice's cameras: its view slot and the camera each live slot below
/// [`FILM_CAMERA_SLOTS`] gives, in slot order.
#[derive(Debug, Clone, PartialEq, Default)]
pub(crate) struct SliceCameras {
    pub(crate) view_obj: u8,
    pub(crate) slots: Vec<(u8, CameraTransform)>,
}

impl SliceCameras {
    fn camera(&self, slot: u8) -> Option<CameraTransform> {
        self.slots
            .iter()
            .find(|&&(s, _)| s == slot)
            .map(|&(_, camera)| camera)
    }
}

/// One authored slice positioned on the 50 Hz timeline.
#[derive(Debug, Clone, PartialEq)]
pub struct SliceKeyframe {
    /// Evaluated state at this slice's authored timestamp.
    pub record: TrajectoryRecord,
    /// Cumulative tick at which this slice's pose is reached.
    pub tick: u32,
    /// Ticks elapsed since the previous slice (the slice's authored `tick_duration`).
    pub tick_duration: u8,
}

/// Slice keyframes plus the cumulative authored length of a film.
#[derive(Debug, Clone, PartialEq)]
pub struct FilmTimeline {
    slices: Vec<SliceKeyframe>,
    total_ticks: u32,
    warnings: Vec<String>,
    stop_reason: Option<FlmError>,
    /// `0x99` sets and `0x98` clears in film order, so same-tick changes keep their order.
    credits: Vec<CreditsChange>,
    /// One entry per slice when the timeline came from a film; empty otherwise.
    cameras: Vec<SliceCameras>,
    /// Logical retained bytes the player accounted, when built from a film.
    retained_bytes: usize,
}

impl FilmTimeline {
    /// Build a timeline from evaluated slice keyframes.
    ///
    /// `slices` must be ordered by non-decreasing `tick`; `total_ticks` is the last
    /// keyframe's timestamp.
    #[must_use]
    pub fn new(slices: Vec<SliceKeyframe>, warnings: Vec<String>) -> Self {
        let total_ticks = slices.last().map_or(0, |slice| slice.tick);
        Self {
            slices,
            total_ticks,
            warnings,
            stop_reason: None,
            credits: Vec::new(),
            cameras: Vec::new(),
            retained_bytes: 0,
        }
    }

    /// Attach each slice's cameras, one entry per slice.
    #[must_use]
    pub(crate) fn with_cameras(mut self, cameras: Vec<SliceCameras>) -> Self {
        debug_assert_eq!(cameras.len(), self.slices.len(), "one entry per slice");
        self.cameras = cameras;
        self
    }

    /// Attach the film's credits changes, in film order.
    #[must_use]
    pub fn with_credits(mut self, credits: Vec<CreditsChange>) -> Self {
        self.credits = credits;
        self
    }

    /// Record why slice decoding stopped before the film's epilogue.
    #[must_use]
    pub(crate) fn with_stop_reason(mut self, reason: FlmError) -> Self {
        self.stop_reason = Some(reason);
        self
    }

    /// Record the logical retained bytes the player accounted.
    #[must_use]
    pub(crate) fn with_retained_bytes(mut self, retained_bytes: usize) -> Self {
        self.retained_bytes = retained_bytes;
        self
    }

    /// The logical retained bytes the player accounted for this timeline.
    #[doc(hidden)]
    #[must_use]
    pub fn retained_bytes(&self) -> usize {
        self.retained_bytes
    }

    /// Keep this timeline only when it did not stop on the retained-state ceiling.
    ///
    /// # Errors
    /// Returns [`FlmError::RetainedStateLimit`] when that is the stop reason, and
    /// `Ok(self)` otherwise, including for every other stop reason.
    pub fn within_limit(self) -> Result<Self, FlmError> {
        match self.stop_reason {
            Some(reason @ FlmError::RetainedStateLimit { .. }) => Err(reason),
            _ => Ok(self),
        }
    }

    /// Parse and evaluate a `.FLM` buffer into a sampled timeline.
    ///
    /// Only an unreadable film header is an error. A slice that fails to decode stops the walk:
    /// the slices before it are kept and [`Self::stop_reason`] reports why, as does a slice
    /// that would take the retained state past [`FILM_RETAINED_BYTES_LIMIT`].
    ///
    /// # Errors
    /// Returns [`FlmError::UnexpectedEof`] if `data` is shorter than the 4-byte signature, and
    /// [`FlmError::InvalidSignature`] if it does not begin with `b"FILM"`.
    pub fn from_bytes(data: &[u8]) -> Result<Self, FlmError> {
        Self::from_bytes_within(data, FILM_RETAINED_BYTES_LIMIT)
    }

    /// Like [`Self::from_bytes`], with an injectable retained-state ceiling in bytes.
    ///
    /// # Errors
    /// Returns [`FlmError::UnexpectedEof`] if `data` is shorter than the 4-byte signature, and
    /// [`FlmError::InvalidSignature`] if it does not begin with `b"FILM"`.
    pub fn from_bytes_within(data: &[u8], limit: usize) -> Result<Self, FlmError> {
        let mut player = super::player::FlmPlayer::new_within(data, limit)?;
        let mut slices = Vec::new();
        while let Some(slice) = player.step_slice() {
            slices.push(slice);
        }
        let timeline = Self::new(slices, player.warnings().to_vec())
            .with_credits(player.take_credits())
            .with_cameras(player.take_cameras())
            .with_retained_bytes(player.retained_bytes());
        Ok(match player.take_last_error() {
            Some(reason) => timeline.with_stop_reason(reason),
            None => timeline,
        })
    }

    /// Authored slice keyframes in film order.
    #[inline]
    #[must_use]
    pub fn slices(&self) -> &[SliceKeyframe] {
        &self.slices
    }

    /// Total authored length in 50 Hz ticks.
    #[inline]
    #[must_use]
    pub fn total_ticks(&self) -> u32 {
        self.total_ticks
    }

    /// True when the film ever sets credits text (`0x99`).
    #[must_use]
    pub fn has_credits(&self) -> bool {
        self.credits.iter().any(|change| change.lines.is_some())
    }

    /// The credits on screen at `tick`: the last change at or before it, if it set text.
    #[must_use]
    pub fn credits_at(&self, tick: f32) -> Option<&CreditLines> {
        // The changes are in film order, so their ticks never decrease.
        let shown = self
            .credits
            .partition_point(|change| change.tick as f32 <= tick);
        let last = shown.checked_sub(1)?;
        self.credits.get(last)?.lines.as_ref()
    }

    /// Every credits change (`0x99` sets, `0x98` clears) in film order.
    #[must_use]
    pub fn credits_changes(&self) -> &[CreditsChange] {
        &self.credits
    }

    /// Total authored length in seconds.
    #[inline]
    #[must_use]
    pub fn duration_seconds(&self) -> f32 {
        self.total_ticks as f32 * TIMELINE_TICK_SECONDS
    }

    /// Parser warnings collected while evaluating the film.
    #[inline]
    #[must_use]
    pub fn warnings(&self) -> &[String] {
        &self.warnings
    }

    /// Why decoding stopped before the epilogue, or `None` for a complete film.
    #[inline]
    #[must_use]
    pub fn stop_reason(&self) -> Option<&FlmError> {
        self.stop_reason.as_ref()
    }

    /// Sample the interpolated state at an authored tick.
    ///
    /// Returns `None` for an empty timeline. Ticks before the first keyframe clamp to
    /// the first slice; ticks at or beyond the final keyframe clamp to the last slice.
    /// Audio cues are only carried when the sample lands exactly on a slice timestamp;
    /// use [`Self::cues_between`] to collect every cue across an interval.
    #[must_use]
    #[expect(
        clippy::float_cmp,
        reason = "an exact keyframe or endpoint hit is a sentinel, not a computed result"
    )]
    pub fn sample(&self, tick: f32) -> Option<TrajectoryRecord> {
        let first = self.slices.first()?;
        if !tick.is_finite() || tick < first.tick as f32 {
            return Some(first.record.clone());
        }

        let last = self.slices.last()?;
        if tick >= last.tick as f32 {
            return Some(last.record.clone());
        }

        // Last keyframe at or before the requested tick. `partition_point` keeps all
        // same-tick slices together, so the returned keyframe is the final state at
        // that timestamp.
        let index = self
            .slices
            .partition_point(|slice| slice.tick as f32 <= tick);
        // `first.tick <= tick < last.tick`, so the keyframe pair always exists.
        let [previous, next] = index
            .checked_sub(1)
            .and_then(|i| self.slices.get(i..))
            .and_then(<[_]>::first_chunk::<2>)?;
        if tick == previous.tick as f32 {
            // An exact keyframe hit is that slice's own state, keeping its camera cut
            // flag and audio cues rather than blending toward the next slice.
            return Some(previous.record.clone());
        }

        let span = next.tick.checked_sub(previous.tick)? as f32;
        let alpha = if span > 0.0 {
            ((tick - previous.tick as f32) / span).clamp(0.0, 1.0)
        } else {
            0.0
        };

        let mut record = interpolate_trajectory(&previous.record, &next.record, alpha);
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "`tick` lies between two keyframe ticks, both u32"
        )]
        let tick = tick.round() as u32;
        record.tick = tick;
        Some(record)
    }

    /// The slots below [`FILM_CAMERA_SLOTS`] the film ever views through, ascending.
    #[must_use]
    pub fn camera_slots(&self) -> Vec<u8> {
        let mut slots: Vec<u8> = self
            .cameras
            .iter()
            .filter(|cameras| cameras.camera(cameras.view_obj).is_some())
            .map(|cameras| cameras.view_obj)
            .collect();
        slots.sort_unstable();
        slots.dedup();
        slots
    }

    /// The camera `slot` gives at `tick`, whether or not the film views through it then:
    /// the film camera's own keyframes and blend, with no cut flag. A slot keeps moving
    /// across a slice however far it goes, as the film camera does without a view switch.
    ///
    /// `None` while the slot holds no live object, or for a slot at or past
    /// [`FILM_CAMERA_SLOTS`]. Ticks clamp to the film's ends as [`Self::sample`] does.
    #[must_use]
    #[expect(
        clippy::float_cmp,
        reason = "an exact keyframe hit is a sentinel, not a computed result"
    )]
    pub fn slot_camera(&self, slot: u8, tick: f32) -> Option<CameraTransform> {
        let first = self.slices.first()?;
        let last_tick = self.slices.last()?.tick as f32;
        if !tick.is_finite() || tick < first.tick as f32 {
            return self.cameras.first()?.camera(slot);
        }
        if tick >= last_tick {
            return self.cameras.last()?.camera(slot);
        }
        let index = self
            .slices
            .partition_point(|slice| slice.tick as f32 <= tick)
            .checked_sub(1)?;
        let [previous, next] = self.slices.get(index..)?.first_chunk::<2>()?;
        let [from, to] = self.cameras.get(index..)?.first_chunk::<2>()?;
        let from = from.camera(slot)?;
        if tick == previous.tick as f32 {
            return Some(from);
        }
        let Some(to) = to.camera(slot) else {
            return Some(from);
        };
        let span = next.tick.checked_sub(previous.tick)? as f32;
        let alpha = if span > 0.0 {
            ((tick - previous.tick as f32) / span).clamp(0.0, 1.0)
        } else {
            0.0
        };
        Some(blend_camera(&from, &to, alpha))
    }

    /// Audio cues authored at ticks in the half-open interval `[start_tick, end_tick)`.
    ///
    /// Cues from same-tick slices are returned in film order.
    #[must_use]
    pub fn cues_between(&self, start_tick: u32, end_tick: u32) -> Vec<AudioCue> {
        if end_tick <= start_tick {
            return Vec::new();
        }
        self.slices
            .iter()
            .filter(|slice| slice.tick >= start_tick && slice.tick < end_tick)
            .flat_map(|slice| slice.record.audio_cues.iter().cloned())
            .collect()
    }
}
