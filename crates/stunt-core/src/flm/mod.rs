//! Native `.FLM` choreography evaluator and its oracle-trajectory check.
//!
//! Evaluates binary `.FLM` film streams into [`crate::contracts::trajectory::TrajectoryRecord`]
//! time-series streams adhering to Seam 2 and Invariants `[I1]`, `[I4]`.
//!
//! Slots are authored in DOS axes (GLOSSARY.md); [`SlotState::position_meters`],
//! [`SlotState::rotation_quat`] (the view) and [`SlotState::actor_rotation_quat`] (drawn
//! shapes) convert them to `[I1]`, so every evaluated record, camera included, is already
//! `[I1]` and consumers apply no further axis heuristic.

mod document;
mod interpolate;
mod oracle;
mod player;
mod timeline;

pub use document::{Create, Epilogue, FlmDocument, Interp, Op, Slice};
#[cfg(test)]
pub(crate) use interpolate::blend_camera;
pub(crate) use interpolate::rotate_quat;
pub use oracle::{GATE_G04_RMSE_THRESHOLD_METERS, compute_position_rmse};
#[cfg(test)]
pub(crate) use player::rotation_quat_dos_from_bam;
pub use player::{
    SIF_ANIMATES, SIF_DRAW, SIF_EXISTS, SIF_MOVES, SIF_ROTATES, SIF_SHADOW, SIFILM_MAX_OBJ,
    SlotState,
};
pub(crate) use player::{dos_to_i1_actor_quat, dos_to_i1_position};
pub use timeline::{
    FILM_CAMERA_SLOTS, FILM_RETAINED_BYTES_LIMIT, FilmTimeline, SliceKeyframe, TIMELINE_HZ,
    TIMELINE_TICK_SECONDS,
};

/// Camera-space viewing axis that the film's view-slot rotation maps into world space.
///
/// `.FLM` stores each slot's orientation as BAM angles whose rotation maps camera space
/// to world space with `+Z` pointing into the screen, so rotating `+Z` by the view slot's
/// `[I1]` quaternion yields the `[I1]` look direction (research/formats/concepts/coordinates-and-units.md). That equals
/// the DOS-axes look direction with the (-x, -y, z) map applied, because the quaternion
/// already carries `q_z180` ([`SlotState::rotation_quat`]).
pub const CAMERA_FORWARD: [f32; 3] = [0.0, 0.0, 1.0];

/// Distance in meters from the view slot to its look-at point.
///
/// The film stream stores view orientation as a BAM rotation with no range, so the
/// camera target is an arbitrary point along the rotated forward axis.
pub const CAMERA_LOOKAHEAD_METERS: f32 = 1000.0;

/// Errors that can occur during `.FLM` choreography parsing and evaluation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum FlmError {
    /// Magic signature mismatch (expected `b"FILM"`).
    #[error("invalid FILM signature: expected {:?}, found {:?}", .expected.map(|b| b as char), .actual.map(|b| b as char))]
    InvalidSignature {
        /// Signature the parser expected (`b"FILM"`).
        expected: [u8; 4],
        /// Signature bytes found in the stream.
        actual: [u8; 4],
    },
    /// The input buffer was smaller than expected.
    #[error("unexpected EOF: expected at least {expected} bytes, found {actual}")]
    UnexpectedEof {
        /// Buffer length the parse required at the failure point.
        expected: usize,
        /// Buffer length actually available.
        actual: usize,
    },
    /// A slice's `tick_duration` is above `0x7F`, which reads as the end-of-film marker.
    #[error(
        "invalid slice: tick_duration 0x{tick_duration:02X} is above 0x7F and reads as the \
         end-of-film marker"
    )]
    TickDurationTooLarge {
        /// The tick duration that is too large.
        tick_duration: u8,
    },
    /// A slice in a document carries `0xFF`, the epilogue marker, as its `tick_duration`.
    #[error("invalid slice: slice {slice} has tick_duration 0xFF, the epilogue marker")]
    EpilogueTickDuration {
        /// Index of the slice in the document.
        slice: usize,
    },
    /// A document's stream ends inside a slice, without its `0xFF` terminator.
    #[error("invalid slice: slice at 0x{offset:04X} ends without a 0xFF terminator")]
    MissingTerminator {
        /// Byte offset of the slice's header.
        offset: usize,
    },
    /// The player's stream ends inside a slice, without its `0xFF` terminator.
    #[error(
        "invalid slice: slice starting at offset 0x{offset:04X} ended abruptly without 0xFF \
         terminator"
    )]
    UnterminatedSlice {
        /// Byte offset of the slice's header.
        offset: usize,
    },
    /// The cumulative tick count overflowed `u32`.
    #[error("invalid slice: cumulative tick count overflows u32")]
    TickCountOverflow,
    /// The reader stands before the slice it is measuring the length of.
    #[error("invalid slice: reader moved before the slice start")]
    ReaderMovedBackwards,
    /// Fewer than four bytes for the `FILM` magic.
    #[error("invalid slice: short magic")]
    ShortMagic,
    /// An epilogue marker other than `0xFF` is followed by filler, so it reads back as a slice.
    #[error(
        "invalid slice: an epilogue marker 0x{marker:02X} followed by filler reads back as a \
         slice"
    )]
    EpilogueMarkerWithFiller {
        /// The epilogue marker byte.
        marker: u8,
    },
    /// A slice is too long for the `u16` back-pointer that reaches back to the previous one.
    #[error("invalid slice: a {len} byte slice overflows prev_slice_len")]
    SliceTooLong {
        /// The encoded slice's length in bytes.
        len: usize,
    },
    /// An opcode's payload does not fit the slot masks threaded from the `create`s before it.
    #[error("invalid slice: slice {slice} op {op}: {defect}")]
    InvalidOp {
        /// Index of the slice in the document.
        slice: usize,
        /// Index of the opcode in its slice.
        op: usize,
        /// What does not fit.
        #[source]
        defect: FlmOpError,
    },
    /// Retained timeline state reached the resource ceiling before the epilogue.
    ///
    /// This is a resource guard, not a format limit: a small film can retain far more
    /// than its own bytes (64 cheaply activated slots fanned out over every slice), so
    /// the walk stops here and keeps only the slices that fit.
    #[error("retained film state limit: {slices} slices kept, ceiling {limit} bytes")]
    RetainedStateLimit {
        /// Keyframes kept before the stop.
        slices: usize,
        /// Retained-state ceiling in bytes.
        limit: usize,
    },
    /// Unrecognized or invalid opcode in the slice stream.
    #[error("invalid FLM opcode 0x{opcode:02X} at byte offset 0x{offset:04X}")]
    InvalidOpcode {
        /// Opcode byte outside the decoded table.
        opcode: u8,
        /// Byte offset of the opcode within the file.
        offset: usize,
    },
}

/// Why one opcode of a document does not fit the slot masks threaded from the `create`s
/// before it; [`FlmError::InvalidOp`] names the slice and opcode carrying it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum FlmOpError {
    /// The opcode addresses a slot above 63.
    #[error("slot {slot} is above 63")]
    SlotTooLarge {
        /// The slot addressed.
        slot: u8,
    },
    /// A payload is present but the flags omit it.
    #[error("{field} is present but the flags omit it")]
    PresentButOmitted {
        /// The payload's field (`shape_id`, `position`, `rotation` or `animate`).
        field: &'static str,
    },
    /// A payload is missing but the flags call for it.
    #[error("{field} is missing but the flags call for it")]
    MissingButRequired {
        /// The payload's field (`shape_id`, `position`, `rotation` or `animate`).
        field: &'static str,
    },
    /// A `var_set` index is above 15.
    #[error("var_set index {var} is above 15")]
    VarSetIndexTooLarge {
        /// The variable index.
        var: u8,
    },
    /// A `view_obj` value is above 7.
    #[error("view_obj {view} is above 7")]
    ViewObjTooLarge {
        /// The view slot.
        view: u8,
    },
    /// A `before` index is above 31.
    #[error("before index {var} is above 31")]
    BeforeIndexTooLarge {
        /// The variable index.
        var: u8,
    },
    /// A credits line holds a NUL byte.
    #[error("a credits line holds a NUL")]
    CreditsLineNul,
}

impl From<crate::reader::Eof> for FlmError {
    fn from(e: crate::reader::Eof) -> Self {
        Self::UnexpectedEof {
            expected: e.expected,
            actual: e.actual,
        }
    }
}
