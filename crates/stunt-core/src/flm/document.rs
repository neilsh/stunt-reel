//! Lossless `.FLM` document and encoder.
//!
//! [`FlmDocument`] keeps every opcode of every slice in file order with its whole payload, the
//! stored back-pointers and the epilogue's marker and filler, so a film read and written unedited
//! is byte-identical.
//! The slice grammar is `research/formats/flm.md` § 2 and the opcode table § 3.3
//! (`[FMT-FLM-OPCODES]`); `interp` payload widths come from the slot masks threaded from each
//! slot's latest `create`, as `flm_slice.ksy` and `python/stunt_reel/flm_walk.py` thread them.
//! [`FlmDocument::to_bytes`] re-walks the masks and refuses a document whose payloads no longer
//! match them, so an edit to a `create`'s `type_flags` is checked against every later `interp`.
#![expect(
    clippy::arithmetic_side_effects,
    reason = "lengths are sums of small payload widths inside a Vec that already holds them"
)]

use super::player::{SIF_ANIMATES, SIF_DRAW, SIF_EXISTS, SIF_MOVES, SIF_ROTATES};
use super::{FlmError, FlmOpError};
use crate::reader::ByteReader;

const MAGIC: &[u8; 4] = b"FILM";
const SLICE_END: u8 = 0xFF;
/// The `tick_duration` byte that marks the epilogue (`flm.md` § 2.2 rule 2).
const EPILOGUE_MARKER: u8 = 0xFF;
/// Durations above this read as the end-of-film marker in `PLAYONE.EXE` (`flm.md` § 2.2).
const MAX_TICK_DURATION: u8 = 0x7F;

/// One `create` (`0x00`-`0x3F`): binds a slot's flags and, when it exists, its static pose.
///
/// The payload is present exactly as the flags say: `shape_id` iff `SIF_EXISTS | SIF_DRAW`,
/// `position` iff `SIF_EXISTS` without `SIF_MOVES`, `rotation` iff `SIF_EXISTS` without
/// `SIF_ROTATES`; [`FlmDocument::to_bytes`] refuses any other combination.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Create {
    /// Slot `0..=63`.
    pub slot: u8,
    /// `SIF_*` flag byte.
    pub type_flags: u8,
    /// Shape id.
    pub shape_id: Option<u16>,
    /// Static `x, y, z` in 16.16 fixed point, DOS axes.
    pub position: Option<[i32; 3]>,
    /// Static BAM words in file order (`rz, rx, ry`).
    pub rotation: Option<[u16; 3]>,
}

impl Create {
    /// A `create` with the payload its flags call for, zero-filled.
    #[must_use]
    pub fn new(slot: u8, type_flags: u8) -> Self {
        let exists = type_flags & SIF_EXISTS != 0;
        Self {
            slot,
            type_flags,
            shape_id: (exists && type_flags & SIF_DRAW != 0).then_some(0),
            position: (exists && type_flags & SIF_MOVES == 0).then_some([0; 3]),
            rotation: (exists && type_flags & SIF_ROTATES == 0).then_some([0; 3]),
        }
    }
}

/// One `interp` (`0x40`-`0x7F`): the slot's moving channels, present as its masks say.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Interp {
    /// Slot `0..=63`.
    pub slot: u8,
    /// `x, y, z` in 16.16 fixed point, DOS axes; present iff the slot has `SIF_MOVES`.
    pub position: Option<[i32; 3]>,
    /// BAM words in file order (`rz, rx, ry`); present iff the slot has `SIF_ROTATES`.
    pub rotation: Option<[u16; 3]>,
    /// Animate value; present iff the slot has `SIF_ANIMATES`.
    pub animate: Option<u16>,
}

/// One opcode of a slice, with its whole payload (`flm.md` § 3.3).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Op {
    /// `0x00`-`0x3F`.
    Create(Create),
    /// `0x40`-`0x7F`.
    Interp(Interp),
    /// `0x80`-`0x8F`: variable `0..=15` and its value.
    VarSet {
        /// Variable index `0..=15`.
        var: u8,
        /// New value.
        value: u16,
    },
    /// `0x90`-`0x97`: the view slot `0..=7`.
    ViewObj(u8),
    /// `0x98`.
    CreditsClear,
    /// `0x99`: two lines, each written NUL-terminated; neither may hold a NUL.
    CreditsSet {
        /// First line.
        line1: Vec<u8>,
        /// Second line.
        line2: Vec<u8>,
    },
    /// `0x9B`.
    MaxObj(u8),
    /// `0x9C`: `arg1` flags, `arg2` sample id.
    Sound {
        /// Flag byte: loop, channel and volume bits (flm.md § 3.6).
        arg1: u8,
        /// Sample resource id.
        arg2: u16,
    },
    /// `0xA0`-`0xBF`: variable `0..=31` and its prior value.
    Before {
        /// Variable index `0..=31`.
        var: u8,
        /// Prior value.
        value: u16,
    },
}

/// One time slice: its duration and opcodes, terminator implied.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Slice {
    tick_duration: u8,
    ops: Vec<Op>,
    /// The back-pointer as read, and the previous slice's length then (`None` for slice 0).
    stored_back: Option<(u16, Option<usize>)>,
}

impl Slice {
    /// An empty slice lasting `tick_duration` ticks.
    ///
    /// # Errors
    /// [`FlmError::TickDurationTooLarge`] when `tick_duration` is above `0x7F`, which reads as
    /// the end-of-film marker.
    pub fn new(tick_duration: u8) -> Result<Self, FlmError> {
        check_duration(tick_duration)?;
        Ok(Self {
            tick_duration,
            ops: Vec::new(),
            stored_back: None,
        })
    }

    /// Opcodes in file order.
    #[must_use]
    pub fn ops(&self) -> &[Op] {
        &self.ops
    }

    /// Opcodes to edit; [`FlmDocument::to_bytes`] validates their payloads.
    pub fn ops_mut(&mut self) -> &mut Vec<Op> {
        &mut self.ops
    }

    /// Ticks since the previous slice.
    #[must_use]
    pub fn tick_duration(&self) -> u8 {
        self.tick_duration
    }

    /// Set the ticks since the previous slice.
    ///
    /// # Errors
    /// [`FlmError::TickDurationTooLarge`] when `ticks` is above `0x7F`.
    pub fn set_tick_duration(&mut self, ticks: u8) -> Result<(), FlmError> {
        check_duration(ticks)?;
        self.tick_duration = ticks;
        Ok(())
    }
}

fn check_duration(ticks: u8) -> Result<(), FlmError> {
    if ticks > MAX_TICK_DURATION {
        return Err(FlmError::TickDurationTooLarge {
            tick_duration: ticks,
        });
    }
    Ok(())
}

/// The header-only end-of-film record and whatever follows it (`flm.md` § 2.2-2.3).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Epilogue {
    marker: u8,
    filler: Vec<u8>,
    stored_back: Option<(u16, Option<usize>)>,
}

impl Epilogue {
    /// A `0xFF` epilogue with no filler.
    #[must_use]
    pub fn new() -> Self {
        Self {
            marker: EPILOGUE_MARKER,
            filler: Vec::new(),
            stored_back: None,
        }
    }

    /// End-of-stream marker: `0xFF`, or `0x00` in `MAMMOTH.FLM`.
    #[must_use]
    pub fn marker(&self) -> u8 {
        self.marker
    }

    /// Set the marker; [`FlmDocument::to_bytes`] refuses one other than `0xFF` with filler.
    pub fn set_marker(&mut self, marker: u8) {
        self.marker = marker;
    }

    /// Bytes after the marker, kept as they were.
    #[must_use]
    pub fn filler(&self) -> &[u8] {
        &self.filler
    }

    /// Replace the bytes after the marker.
    pub fn set_filler(&mut self, filler: Vec<u8>) {
        self.filler = filler;
    }
}

impl Default for Epilogue {
    fn default() -> Self {
        Self::new()
    }
}

/// A whole `.FLM` film, lossless.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct FlmDocument {
    slices: Vec<Slice>,
    epilogue: Option<Epilogue>,
    warnings: Vec<String>,
}

/// Slot flag masks, one bit per slot.
#[derive(Debug, Clone, Copy, Default)]
struct Masks {
    moves: u64,
    rotates: u64,
    animates: u64,
}

impl Masks {
    fn apply_create(&mut self, slot: u8, flags: u8) {
        let bit = 1u64 << (slot & 0x3F);
        for (mask, flag) in [
            (&mut self.moves, SIF_MOVES),
            (&mut self.rotates, SIF_ROTATES),
            (&mut self.animates, SIF_ANIMATES),
        ] {
            if flags & flag != 0 {
                *mask |= bit;
            } else {
                *mask &= !bit;
            }
        }
    }

    fn has(mask: u64, slot: u8) -> bool {
        (mask >> (slot & 0x3F)) & 1 != 0
    }
}

impl FlmDocument {
    /// Parse a film, keeping every byte.
    ///
    /// A back-pointer that disagrees with the previous slice's length is kept as written and
    /// reported in [`Self::warnings`]; slice 0's is kept without a check (`flm.md` § 2.1).
    /// Its retained state is linear in the input length: at most one `Op` per opcode byte,
    /// and one `Slice` plus at most one warning per 4 bytes, so it needs no retained-state
    /// ceiling.
    ///
    /// # Errors
    /// [`FlmError::InvalidSignature`] without the `FILM` magic, [`FlmError::InvalidOpcode`] for an
    /// opcode the table cannot size, [`FlmError::UnexpectedEof`] for a stream that ends inside
    /// a slice header, and [`FlmError::MissingTerminator`] for one that ends inside a slice.
    pub fn from_bytes(data: &[u8]) -> Result<Self, FlmError> {
        let mut r = ByteReader::new(data);
        let magic: [u8; 4] = r.take(4)?.try_into().map_err(|_| FlmError::ShortMagic)?;
        if &magic != MAGIC {
            return Err(FlmError::InvalidSignature {
                expected: *MAGIC,
                actual: magic,
            });
        }
        let mut doc = Self::default();
        let mut masks = Masks::default();
        let mut prev_len: Option<usize> = None;
        while r.has_more() {
            let start = r.pos();
            let back = r.read_u16_le()?;
            let tick = r.read_u8()?;
            let stored_back = Some((back, prev_len));
            if let Some(expected) = prev_len
                && usize::from(back) != expected
            {
                doc.warnings.push(format!(
                    "header at 0x{start:04X} has prev_slice_len {back} (expected {expected})"
                ));
            }
            if !r.has_more() || tick == EPILOGUE_MARKER {
                let filler = r.take(r.remaining())?.to_vec();
                doc.epilogue = Some(Epilogue {
                    marker: tick,
                    filler,
                    stored_back,
                });
                break;
            }
            let mut ops = Vec::new();
            loop {
                let offset = r.pos();
                let c = r
                    .read_u8()
                    .map_err(|_| FlmError::MissingTerminator { offset: start })?;
                if c == SLICE_END {
                    break;
                }
                ops.push(read_op(&mut r, c, offset, &mut masks)?);
            }
            doc.slices.push(Slice {
                tick_duration: tick,
                ops,
                stored_back,
            });
            prev_len = Some(r.pos() - start);
        }
        Ok(doc)
    }

    /// Slices in film order.
    #[must_use]
    pub fn slices(&self) -> &[Slice] {
        &self.slices
    }

    /// Slices to edit, insert or remove; [`Self::to_bytes`] validates the result.
    pub fn slices_mut(&mut self) -> &mut Vec<Slice> {
        &mut self.slices
    }

    /// The epilogue; `None` when the file ends on a slice terminator.
    #[must_use]
    pub fn epilogue(&self) -> Option<&Epilogue> {
        self.epilogue.as_ref()
    }

    /// The epilogue to edit, add or drop.
    pub fn epilogue_mut(&mut self) -> &mut Option<Epilogue> {
        &mut self.epilogue
    }

    /// Back-pointer mismatches found by [`Self::from_bytes`].
    #[must_use]
    pub fn warnings(&self) -> &[String] {
        &self.warnings
    }

    /// Check that every payload matches the masks threaded from the `create`s before it, and
    /// that the stream would read back as the same slices and epilogue.
    ///
    /// # Errors
    /// [`FlmError::EpilogueTickDuration`] for a slice carrying the epilogue marker,
    /// [`FlmError::InvalidOp`] naming the first slice and opcode that does not fit, and
    /// [`FlmError::EpilogueMarkerWithFiller`] for an epilogue that would read back as a slice.
    pub fn validate(&self) -> Result<(), FlmError> {
        let mut masks = Masks::default();
        for (i, slice) in self.slices.iter().enumerate() {
            if slice.tick_duration == EPILOGUE_MARKER {
                return Err(FlmError::EpilogueTickDuration { slice: i });
            }
            for (j, op) in slice.ops.iter().enumerate() {
                check_op(op, &mut masks).map_err(|defect| FlmError::InvalidOp {
                    slice: i,
                    op: j,
                    defect,
                })?;
            }
        }
        if let Some(epilogue) = &self.epilogue
            && epilogue.marker != EPILOGUE_MARKER
            && !epilogue.filler.is_empty()
        {
            return Err(FlmError::EpilogueMarkerWithFiller {
                marker: epilogue.marker,
            });
        }
        Ok(())
    }

    /// Encode the film.
    ///
    /// Each back-pointer is the previous slice's encoded length, except that one read from the
    /// file is written back as it was while the slice now before it has the length read for
    /// it (an edit, insert or removal can change that), so an unedited film is byte-identical.
    ///
    /// # Errors
    /// What [`Self::validate`] reports, or a slice longer than a `u16` back-pointer can reach.
    pub fn to_bytes(&self) -> Result<Vec<u8>, FlmError> {
        self.validate()?;
        let mut out = MAGIC.to_vec();
        let mut prev_len: Option<usize> = None;
        for slice in &self.slices {
            let start = out.len();
            push_back(&mut out, slice.stored_back, prev_len)?;
            out.push(slice.tick_duration);
            for op in &slice.ops {
                write_op(&mut out, op);
            }
            out.push(SLICE_END);
            prev_len = Some(out.len() - start);
        }
        if let Some(epilogue) = &self.epilogue {
            push_back(&mut out, epilogue.stored_back, prev_len)?;
            out.push(epilogue.marker);
            out.extend_from_slice(&epilogue.filler);
        }
        Ok(out)
    }

    /// Apply `edit` to a copy and keep it only if the result validates, so a `create` flag
    /// change and the `interp`s it resizes land together or not at all.
    ///
    /// # Errors
    /// What [`Self::validate`] reports for the edited copy; `self` is then unchanged.
    pub fn edit(&mut self, edit: impl FnOnce(&mut Self)) -> Result<(), FlmError> {
        let mut copy = self.clone();
        edit(&mut copy);
        copy.validate()?;
        *self = copy;
        Ok(())
    }
}

/// Write a header's back-pointer: the stored one while the slice now before it has the length
/// read for it, otherwise that slice's length (`0` before the first slice).
fn push_back(
    out: &mut Vec<u8>,
    stored: Option<(u16, Option<usize>)>,
    prev_len: Option<usize>,
) -> Result<(), FlmError> {
    let back = match (stored, prev_len) {
        (Some((back, was)), len) if was == len => back,
        (_, len) => u16::try_from(len.unwrap_or(0)).map_err(|_| FlmError::SliceTooLong {
            len: len.unwrap_or(0),
        })?,
    };
    out.extend_from_slice(&back.to_le_bytes());
    Ok(())
}

fn read_i32x3(r: &mut ByteReader<'_>) -> Result<[i32; 3], FlmError> {
    Ok([r.read_i32_le()?, r.read_i32_le()?, r.read_i32_le()?])
}

fn read_u16x3(r: &mut ByteReader<'_>) -> Result<[u16; 3], FlmError> {
    Ok([r.read_u16_le()?, r.read_u16_le()?, r.read_u16_le()?])
}

fn read_op(
    r: &mut ByteReader<'_>,
    c: u8,
    offset: usize,
    masks: &mut Masks,
) -> Result<Op, FlmError> {
    let slot = c & 0x3F;
    Ok(match c >> 6 {
        0 => {
            let type_flags = r.read_u8()?;
            masks.apply_create(slot, type_flags);
            let exists = type_flags & SIF_EXISTS != 0;
            let shape_id = if exists && type_flags & SIF_DRAW != 0 {
                Some(r.read_u16_le()?)
            } else {
                None
            };
            let position = if exists && type_flags & SIF_MOVES == 0 {
                Some(read_i32x3(r)?)
            } else {
                None
            };
            let rotation = if exists && type_flags & SIF_ROTATES == 0 {
                Some(read_u16x3(r)?)
            } else {
                None
            };
            Op::Create(Create {
                slot,
                type_flags,
                shape_id,
                position,
                rotation,
            })
        }
        1 => Op::Interp(Interp {
            slot,
            position: if Masks::has(masks.moves, slot) {
                Some(read_i32x3(r)?)
            } else {
                None
            },
            rotation: if Masks::has(masks.rotates, slot) {
                Some(read_u16x3(r)?)
            } else {
                None
            },
            animate: if Masks::has(masks.animates, slot) {
                Some(r.read_u16_le()?)
            } else {
                None
            },
        }),
        2 => match c {
            0x80..=0x8F => Op::VarSet {
                var: c & 0x0F,
                value: r.read_u16_le()?,
            },
            0x90..=0x97 => Op::ViewObj(c & 0x0F),
            0x98 => Op::CreditsClear,
            0x99 => Op::CreditsSet {
                line1: r.read_cstring()?.to_vec(),
                line2: r.read_cstring()?.to_vec(),
            },
            0x9B => Op::MaxObj(r.read_u8()?),
            0x9C => Op::Sound {
                arg1: r.read_u8()?,
                arg2: r.read_u16_le()?,
            },
            0xA0..=0xBF => Op::Before {
                var: c & 0x1F,
                value: r.read_u16_le()?,
            },
            _ => return Err(FlmError::InvalidOpcode { opcode: c, offset }),
        },
        _ => return Err(FlmError::InvalidOpcode { opcode: c, offset }),
    })
}

fn presence(field: &'static str, has: bool, want: bool) -> Result<(), FlmOpError> {
    match (has, want) {
        (true, false) => Err(FlmOpError::PresentButOmitted { field }),
        (false, true) => Err(FlmOpError::MissingButRequired { field }),
        _ => Ok(()),
    }
}

fn check_op(op: &Op, masks: &mut Masks) -> Result<(), FlmOpError> {
    match op {
        Op::Create(c) => {
            if c.slot > 0x3F {
                return Err(FlmOpError::SlotTooLarge { slot: c.slot });
            }
            let exists = c.type_flags & SIF_EXISTS != 0;
            presence(
                "shape_id",
                c.shape_id.is_some(),
                exists && c.type_flags & SIF_DRAW != 0,
            )?;
            presence(
                "position",
                c.position.is_some(),
                exists && c.type_flags & SIF_MOVES == 0,
            )?;
            presence(
                "rotation",
                c.rotation.is_some(),
                exists && c.type_flags & SIF_ROTATES == 0,
            )?;
            masks.apply_create(c.slot, c.type_flags);
        }
        Op::Interp(i) => {
            if i.slot > 0x3F {
                return Err(FlmOpError::SlotTooLarge { slot: i.slot });
            }
            let slot = i.slot;
            presence(
                "position",
                i.position.is_some(),
                Masks::has(masks.moves, slot),
            )?;
            presence(
                "rotation",
                i.rotation.is_some(),
                Masks::has(masks.rotates, slot),
            )?;
            presence(
                "animate",
                i.animate.is_some(),
                Masks::has(masks.animates, slot),
            )?;
        }
        Op::VarSet { var, .. } if *var > 0x0F => {
            return Err(FlmOpError::VarSetIndexTooLarge { var: *var });
        }
        Op::ViewObj(v) if *v > 0x07 => {
            return Err(FlmOpError::ViewObjTooLarge { view: *v });
        }
        Op::Before { var, .. } if *var > 0x1F => {
            return Err(FlmOpError::BeforeIndexTooLarge { var: *var });
        }
        Op::CreditsSet { line1, line2 } if line1.contains(&0) || line2.contains(&0) => {
            return Err(FlmOpError::CreditsLineNul);
        }
        _ => {}
    }
    Ok(())
}

fn write_op(out: &mut Vec<u8>, op: &Op) {
    match op {
        Op::Create(c) => {
            out.push(c.slot);
            out.push(c.type_flags);
            if let Some(shape) = c.shape_id {
                out.extend_from_slice(&shape.to_le_bytes());
            }
            for v in c.position.iter().flatten() {
                out.extend_from_slice(&v.to_le_bytes());
            }
            for v in c.rotation.iter().flatten() {
                out.extend_from_slice(&v.to_le_bytes());
            }
        }
        Op::Interp(i) => {
            out.push(0x40 | i.slot);
            for v in i.position.iter().flatten() {
                out.extend_from_slice(&v.to_le_bytes());
            }
            for v in i.rotation.iter().flatten() {
                out.extend_from_slice(&v.to_le_bytes());
            }
            if let Some(a) = i.animate {
                out.extend_from_slice(&a.to_le_bytes());
            }
        }
        Op::VarSet { var, value } => {
            out.push(0x80 | var);
            out.extend_from_slice(&value.to_le_bytes());
        }
        Op::ViewObj(v) => out.push(0x90 | v),
        Op::CreditsClear => out.push(0x98),
        Op::CreditsSet { line1, line2 } => {
            out.push(0x99);
            out.extend_from_slice(line1);
            out.push(0);
            out.extend_from_slice(line2);
            out.push(0);
        }
        Op::MaxObj(n) => {
            out.push(0x9B);
            out.push(*n);
        }
        Op::Sound { arg1, arg2 } => {
            out.push(0x9C);
            out.push(*arg1);
            out.extend_from_slice(&arg2.to_le_bytes());
        }
        Op::Before { var, value } => {
            out.push(0xA0 | var);
            out.extend_from_slice(&value.to_le_bytes());
        }
    }
}
