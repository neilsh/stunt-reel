//! Procedural `.SOD` display-list geometry transpiler.
//!
//! Provides transpilation from raw `.SOD` bytecode into arena-allocated [`crate::contracts::shape::SodModelIr`]
//! instances adhering to Seam 3 and Invariants `[I1]`, `[I2]`, `[I3]`, `[I5]`.

mod bank;
mod collision;
mod decal;
pub mod gouraud;
mod light;
mod ramp;
mod replay;
mod seams;
mod tessellate;
mod view;
mod vm;

#[cfg(test)]
mod decal_tests;
#[cfg(test)]
mod ramp_tests;
#[cfg(test)]
mod seams_tests;
#[cfg(test)]
mod tessellate_tests;
#[cfg(test)]
mod vm_tests;

pub use crate::contracts::shape::{DecodeMode, DecodeRecord, SodHeader, SodStop, SodStopReason};
pub(crate) use bank::snorm8;
pub use bank::{AngleBank, ROLL_OPERAND, TurnedJoint, pose_joints};
pub use collision::{COLLISION_POINTER_BIAS, decode_collision};
pub use decal::{DECAL_FLAG_BIT, EPSILON_DISPLACEMENT};
pub use light::ShadeLight;
pub use ramp::PALETTE_RUNS;
pub(crate) use tessellate::push_dot;
pub use tessellate::{
    IDENTITY_MATRIX, decode_sod, decode_sod_lit, decode_sod_painted, decode_sod_posed,
    decode_sod_sealed,
};
pub use view::{draw_matrix, view_matrix};
pub use vm::{
    OP_ADDV, OP_ANIMATE, OP_BLOCK, OP_BVGT, OP_BVIS, OP_BZLT, OP_CLRV, OP_COLOR, OP_DOT, OP_GETV,
    OP_GOSUB, OP_GOTO, OP_GVPOLY, OP_GVPOLY16, OP_ID, OP_IFVIS, OP_INTV, OP_IPG, OP_LINECOL,
    OP_MOVECENTRE, OP_MOVETO, OP_NEGV, OP_PERFDISK, OP_PERS, OP_POLYZ, OP_POPCENTRE, OP_POPRELMAT,
    OP_PUSHCENTRE, OP_PUSHRELMAT, OP_PUTV, OP_REJ, OP_REJ2D, OP_REJVEC, OP_RETURN, OP_ROTX,
    OP_ROTY, OP_ROTZ, OP_SHADE1, OP_SHADE2, OP_SHADE16, OP_SHADE216, OP_SHADES, OP_SHLV, OP_SHRV,
    OP_SORT, OP_SPECS, OP_SPHERE, OP_SUBV, OP_TAP, OP_VEC, OP_VECTORS, OP_ZLINETO, OpSpec,
    Operands, RotAudit, RotUse, SOD_SCALE_TABLE, SodTrace, TraceStep, census_rotations,
    census_skip, compute_scale_factor, op_spec, opcode_mnemonic, trace_sod,
};

/// Bit of [`SodHeader::header_flags`] that turns the shape with the camera's heading.
///
/// `PLAYONE` draws such a shape through the view matrix built without the camera's yaw
/// (`work:0x809C`) instead of the whole view (`0x80C0`): scenery at image `0x21A8`, actors at
/// `0x1CFB`. In `INTRO.ALL` and `CTRY.ALL` every shape that opens with an `OP_IPG` type 8
/// quad (the flat trees) sets it
/// (`research/playone-exe/sod-vm-generators.md#model-frame-the-other-generators`).
pub const HEADER_FACES_VIEW: u8 = 0x01;

/// Whether `shape`'s header sets [`HEADER_FACES_VIEW`]; false for a shape with no decode record.
#[must_use]
pub fn faces_view(shape: &crate::contracts::SodModelIr) -> bool {
    shape
        .decode()
        .is_some_and(|record| record.header.header_flags & HEADER_FACES_VIEW != 0)
}

impl SodStop {
    /// The decode error a strict decode reports for this stop.
    pub(crate) fn into_error(self) -> SodError {
        match self.reason {
            SodStopReason::UnknownOpcode => SodError::InvalidOpcode {
                opcode: self.opcode,
                offset: self.offset,
            },
            SodStopReason::MissingAnchors => SodError::MissingAnchors {
                opcode: self.opcode,
                offset: self.offset,
            },
            SodStopReason::MalformedBranch => SodError::MalformedOpcode {
                opcode: self.opcode,
                offset: self.offset,
                reason: "branch target outside the stream or work budget spent".to_string(),
            },
            SodStopReason::MalformedPolygon => SodError::MalformedPolygon {
                reason: format!(
                    "opcode 0x{:04X} with fewer than two vertices at offset 0x{:04X}",
                    self.opcode, self.offset
                ),
            },
        }
    }
}

/// Errors that can occur during .SOD display-list parsing or transpilation.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum SodError {
    /// The input buffer was smaller than expected for reading a header or opcode payload.
    #[error("unexpected EOF: expected at least {expected} bytes, found {actual}")]
    UnexpectedEof {
        /// Buffer length the decode required at the failure point.
        expected: usize,
        /// Buffer length actually available.
        actual: usize,
    },
    /// Magic signature mismatch (expected `0x000C`).
    #[error("invalid SOD magic identifier: expected 0x{expected:04X}, found 0x{actual:04X}")]
    InvalidMagic {
        /// Opcode word the parser expected as the header sentinel.
        expected: u16,
        /// Opcode word found instead.
        actual: u16,
    },
    /// Unrecognized or invalid opcode in the bytecode stream.
    #[error("invalid SOD opcode 0x{opcode:04X} at byte offset 0x{offset:04X}")]
    InvalidOpcode {
        /// Opcode word outside the decoded table.
        opcode: u16,
        /// Byte offset of the opcode within the model payload.
        offset: usize,
    },
    /// A polygon was malformed (e.g. fewer than 2 vertices or corrupted structure).
    #[error("malformed polygon: {reason}")]
    MalformedPolygon {
        /// Human-readable description of the malformed polygon.
        reason: String,
    },
    /// An opcode carried operands that violate the established encoding.
    #[error("malformed SOD opcode 0x{opcode:04X} at byte offset 0x{offset:04X}: {reason}")]
    MalformedOpcode {
        /// Opcode whose operands failed validation.
        opcode: u16,
        /// Byte offset of the opcode within the model payload.
        offset: usize,
        /// Human-readable description of the invalid operand.
        reason: String,
    },
    /// `OP_TAP` was reached without a usable anchor table.
    #[error("SOD opcode 0x{opcode:04X} at byte offset 0x{offset:04X} requires an anchor table")]
    MissingAnchors {
        /// Opcode that requires the anchor table.
        opcode: u16,
        /// Byte offset of the opcode within the model payload.
        offset: usize,
    },
    /// The decode produced a shape that violates the shape invariants, so the decoder has
    /// a bug: dense arena, symmetric handles, one root, contained whole-triangle slices or
    /// base-before-decal order. Never a property of the input bytes.
    #[error("decoded shape violates the shape invariants: {reason}")]
    InvariantViolation {
        /// Human-readable description of the violated invariant.
        reason: String,
    },
    /// The shapes already decoded from one source fill the retained-geometry ceiling, so
    /// this chunk's shape is not kept.
    ///
    /// A resource guard, not a format limit: each shape's output is bounded per stream byte,
    /// and this bounds the sum over a source's chunks.
    #[error("archive retained-geometry limit: {retained} bytes kept, ceiling {limit} bytes")]
    ArchiveRetainedLimit {
        /// Bytes the shapes kept so far retain.
        retained: usize,
        /// Retained-geometry ceiling in bytes.
        limit: usize,
    },
}

impl From<crate::reader::Eof> for SodError {
    fn from(e: crate::reader::Eof) -> Self {
        Self::UnexpectedEof {
            expected: e.expected,
            actual: e.actual,
        }
    }
}
