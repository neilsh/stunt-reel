//! Records a shape's [`RegisterTape`] during the decode walk: the register program its `REJ`
//! faces read, so a facing gate can be decided per draw on `PLAYONE`'s integer registers
//! (`research/playone-exe/sod-vm-facing.md#facing-flags-op_rej-and-op_ifvis`).

use crate::contracts::shape::{NO_CORNER, RegisterTape, SodHeader, TapeStep};

/// The tape under construction, with which registers it models.
///
/// A register is modelled once a step the tape can replay wrote it; one a load the tape
/// cannot replay wrote (`OP_TAP`, a vertical quad, a point turned by `ROT*`), or that nothing wrote,
/// is not, and neither is a value computed from it. A face with an unmodelled corner or
/// origin gets no verdict.
#[derive(Debug)]
pub(crate) struct TapeRecorder {
    steps: Vec<TapeStep>,
    modelled: Box<[bool; 1024]>,
    cur: bool,
    centre: bool,
    centres: Vec<bool>,
    verdicts: u16,
    /// The tape's length at its last verdict or corner: the steps after it give nothing.
    decided: usize,
    corners: u32,
}

impl Default for TapeRecorder {
    fn default() -> Self {
        Self {
            steps: Vec::new(),
            modelled: Box::new([false; 1024]),
            cur: false,
            centre: true,
            centres: Vec::new(),
            verdicts: 0,
            decided: 0,
            corners: 0,
        }
    }
}

/// A register number as the tape keeps it, modulo 1024.
fn tape_reg(reg: usize) -> u16 {
    u16::try_from(reg & 1023).unwrap_or(0)
}

impl TapeRecorder {
    fn is_modelled(&self, reg: usize) -> bool {
        self.modelled.get(reg & 1023).copied().unwrap_or(false)
    }

    fn mark(&mut self, reg: usize, modelled: bool) {
        if let Some(slot) = self.modelled.get_mut(reg & 1023) {
            *slot = modelled;
        }
    }

    /// A loader wrote `raw` to `reg`; `replayable` is false when the tape cannot replay that
    /// load.
    pub(crate) fn load(&mut self, reg: usize, raw: [i16; 3], replayable: bool) {
        self.mark(reg, replayable);
        if replayable {
            self.steps.push(TapeStep::Load {
                reg: tape_reg(reg),
                raw,
            });
        }
    }

    /// The ground quad loader wrote registers `reg..reg + 4`; `replayable` as in [`Self::load`].
    pub(crate) fn ground_quad(&mut self, reg: usize, dx: i16, dz: i16, replayable: bool) {
        for i in 0..4 {
            self.mark(reg.wrapping_add(i), replayable);
        }
        if replayable {
            self.steps.push(TapeStep::GroundQuad {
                reg: tape_reg(reg),
                dx,
                dz,
            });
        }
    }

    /// A loader stored `reg` as the negation of `of`.
    pub(crate) fn negate(&mut self, reg: usize, of: usize) {
        let modelled = self.is_modelled(of);
        self.mark(reg, modelled);
        if modelled {
            self.steps.push(TapeStep::Negate {
                reg: tape_reg(reg),
                of: tape_reg(of),
            });
        }
    }

    /// A load the tape cannot replay wrote `reg`.
    pub(crate) fn unmodelled(&mut self, reg: usize) {
        self.mark(reg, false);
    }

    /// `OP_CLRV`.
    pub(crate) fn clear(&mut self) {
        self.cur = true;
        self.steps.push(TapeStep::Clear);
    }

    /// `OP_GETV`.
    pub(crate) fn get(&mut self, reg: usize) {
        self.cur = self.is_modelled(reg);
        self.steps.push(TapeStep::Get(tape_reg(reg)));
    }

    /// `OP_PUTV`.
    pub(crate) fn put(&mut self, reg: usize) {
        self.mark(reg, self.cur);
        self.steps.push(TapeStep::Put(tape_reg(reg)));
    }

    /// `OP_INTV`, `OP_ADDV` or `OP_SUBV` against `reg`, as `step`.
    pub(crate) fn combine(&mut self, step: fn(u16) -> TapeStep, reg: usize) {
        self.cur &= self.is_modelled(reg);
        self.steps.push(step(tape_reg(reg)));
    }

    /// `OP_NEGV`, `OP_SHLV` or `OP_SHRV`, which read only the current vertex.
    pub(crate) fn unary(&mut self, step: TapeStep) {
        self.steps.push(step);
    }

    /// `OP_PUSHCENTRE`.
    pub(crate) fn push_centre(&mut self) {
        self.centres.push(self.centre);
        self.steps.push(TapeStep::PushCentre);
    }

    /// `OP_POPCENTRE`.
    pub(crate) fn pop_centre(&mut self) {
        if let Some(centre) = self.centres.pop() {
            self.centre = centre;
        }
        self.steps.push(TapeStep::PopCentre);
    }

    /// `OP_MOVECENTRE` by `reg`.
    pub(crate) fn move_centre(&mut self, reg: usize) {
        self.centre &= self.is_modelled(reg);
        self.steps.push(TapeStep::MoveCentre(tape_reg(reg)));
    }

    /// A corner of a polygon, pen line or dot at `reg`: its place among the tape's corners, or
    /// [`NO_CORNER`](crate::contracts::NO_CORNER) when the tape does not model it.
    pub(crate) fn corner(&mut self, reg: usize) -> u32 {
        let next = self.corners.checked_add(1);
        let (true, Some(next)) = (self.centre && self.is_modelled(reg), next) else {
            return NO_CORNER;
        };
        self.steps.push(TapeStep::Corner(tape_reg(reg)));
        self.decided = self.steps.len();
        std::mem::replace(&mut self.corners, next)
    }

    /// One `REJ` face on registers `a`, `b` and `c`: the index of its verdict, or `None` when
    /// the tape does not model them.
    pub(crate) fn face(&mut self, [a, b, c]: [usize; 3]) -> Option<u16> {
        if !(self.centre && self.is_modelled(a) && self.is_modelled(b) && self.is_modelled(c))
            || self.verdicts == u16::MAX
        {
            return None;
        }
        self.steps.push(TapeStep::Face {
            corners: [tape_reg(a), tape_reg(b), tape_reg(c)],
        });
        self.verdict()
    }

    /// The verdict of face `of` negated, for a `BVIS` or else-branch gate.
    pub(crate) fn away(&mut self, of: u16) -> Option<u16> {
        if self.verdicts == u16::MAX {
            return None;
        }
        self.steps.push(TapeStep::Away { of });
        self.verdict()
    }

    /// The index of the verdict of the step just pushed.
    fn verdict(&mut self) -> Option<u16> {
        let index = self.verdicts;
        self.verdicts = self.verdicts.checked_add(1)?;
        self.decided = self.steps.len();
        Some(index)
    }

    /// The tape of a shape with `header`, without the steps after its last verdict or corner.
    pub(crate) fn finish(mut self, header: &SodHeader) -> RegisterTape {
        self.steps.truncate(self.decided);
        RegisterTape {
            steps: self.steps,
            scale_index: header.scale_index,
            ground_y_offset: header.ground_y_offset,
        }
    }
}
