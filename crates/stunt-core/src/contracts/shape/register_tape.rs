//! A shape's register tape: the vector program `PLAYONE` runs on its integer registers before
//! a `REJ`, kept so a facing gate can be decided per draw on the registers of that draw
//! (`research/playone-exe/sod-vm-facing.md#facing-flags-op_rej-and-op_ifvis`).

/// One step of a shape's register program, on `PLAYONE`'s 16-bit registers (`work:0x4450`).
///
/// Register numbers are the stream's byte offsets divided by 12, modulo 1024.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum TapeStep {
    /// An `OP_VECTORS` point or a computed `OP_IPG` cube corner (`0x9C51`, `0xB275`): register
    /// `reg` is the high word of `M · raw`, shifted right arithmetically by `work:0x806F`.
    Load {
        /// The register written.
        reg: u16,
        /// The stream vector, in the shape's raw frame.
        raw: [i16; 3],
    },
    /// An `OP_IPG` ground quad (`0xB41E`): registers `reg..reg + 4` from the high words of
    /// `M · (dx, 0, 0)` and `M · (0, 0, dz)`, each taken apart before the two are combined.
    GroundQuad {
        /// The first of the four registers written.
        reg: u16,
        /// The quad's half width.
        dx: i16,
        /// The quad's half depth.
        dz: i16,
    },
    /// A cube corner the loader stores as another corner's negation (`neg` at `0xB2EA`).
    Negate {
        /// The register written.
        reg: u16,
        /// The register negated.
        of: u16,
    },
    /// `OP_CLRV`: the current vertex cleared.
    Clear,
    /// `OP_GETV`: the current vertex loaded from a register.
    Get(u16),
    /// `OP_PUTV`: the current vertex stored in a register.
    Put(u16),
    /// `OP_INTV`: the current vertex becomes the floored midpoint of itself and a register.
    Mid(u16),
    /// `OP_ADDV`: a register added to the current vertex.
    Add(u16),
    /// `OP_SUBV`: a register subtracted from the current vertex.
    Sub(u16),
    /// `OP_NEGV`: the current vertex negated.
    Neg,
    /// `OP_SHLV`: the current vertex shifted left.
    Shl(u8),
    /// `OP_SHRV`: the current vertex shifted right arithmetically, so floored.
    Shr(u8),
    /// `OP_PUSHCENTRE`: the origin saved.
    PushCentre,
    /// `OP_POPCENTRE`: the last saved origin restored.
    PopCentre,
    /// `OP_MOVECENTRE`: a register added to the origin.
    MoveCentre(u16),
    /// A corner of a polygon, pen line or dot: a register plus the origin, the view-space point `PLAYONE` draws.
    Corner(u16),
    /// One `REJ` face (`0x9567`): its verdict is whether `(a − b) × (c − b)` points at the eye.
    Face {
        /// The registers of `a`, `b` and `c`.
        corners: [u16; 3],
    },
    /// A `BVIS` gate on an earlier face: its verdict is that face's, negated.
    Away {
        /// The index of the face's verdict.
        of: u16,
    },
}

/// The [`SodModelIr::register_corners`](crate::contracts::SodModelIr::register_corners) of a
/// vertex no tape corner places.
pub const NO_CORNER: u32 = u32::MAX;

/// The integer words one draw of a shape runs with: `PLAYONE`'s draw matrix, register shift
/// and object origin.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DrawWords {
    /// The Q15 draw matrix `work:0x808A`, rows `x` (right), `y` (down) and `z` (forward),
    /// the lens's zoom included, taking a raw-frame vector to view space.
    pub matrix: [[i16; 3]; 3],
    /// The loaders' right shift `work:0x806F`.
    pub shift: u8,
    /// The object's origin in view space, in register units (`work:0x8084..0x8088`).
    pub origin: [i16; 3],
}

/// A shape's register program up to its last `REJ` or corner, in decode order, and the faces whose
/// gates it decides ([`crate::contracts::VisibilityCondition::FacesEye`]'s `replay`).
///
/// A face whose registers or origin came from a load the tape cannot model (`OP_TAP`, a
/// vertical quad, a part turned by `ROT*`) is left out, and its gate keeps the float test.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct RegisterTape {
    /// The steps, in the order the decode walk ran them.
    pub steps: Vec<TapeStep>,
    /// The shape's scale index, which with the object's distance sets `work:0x806F`
    /// ([`SodHeader::scale_index`](crate::contracts::SodHeader::scale_index)).
    pub scale_index: u8,
    /// The shape's ground offset in raw units, by which `PLAYONE` lifts the object's origin
    /// ([`SodHeader::ground_y_offset`](crate::contracts::SodHeader::ground_y_offset)).
    pub ground_y_offset: i16,
}

/// The registers and saved origins of a replay, reused so one draw after another allocates
/// nothing.
#[derive(Debug, Clone)]
pub struct ReplayScratch {
    regs: Box<[[i16; 3]; 1024]>,
    centres: Vec<[i16; 3]>,
}

impl Default for ReplayScratch {
    fn default() -> Self {
        Self {
            regs: Box::new([[0; 3]; 1024]),
            centres: Vec::new(),
        }
    }
}

/// The registers and the current vertex the tape runs on.
struct Bank<'a> {
    regs: &'a mut [[i16; 3]; 1024],
    cur: [i16; 3],
    origin: [i16; 3],
    centres: &'a mut Vec<[i16; 3]>,
}

impl Bank<'_> {
    fn reg(&self, reg: u16) -> [i16; 3] {
        self.regs
            .get(usize::from(reg & 1023))
            .copied()
            .unwrap_or([0; 3])
    }

    fn set(&mut self, reg: u16, value: [i16; 3]) {
        if let Some(slot) = self.regs.get_mut(usize::from(reg & 1023)) {
            *slot = value;
        }
    }
}

/// `a + b` word by word, wrapping as 16-bit registers do.
fn add(a: [i16; 3], b: [i16; 3]) -> [i16; 3] {
    [
        a[0].wrapping_add(b[0]),
        a[1].wrapping_add(b[1]),
        a[2].wrapping_add(b[2]),
    ]
}

/// `a - b` word by word, wrapping.
fn sub(a: [i16; 3], b: [i16; 3]) -> [i16; 3] {
    [
        a[0].wrapping_sub(b[0]),
        a[1].wrapping_sub(b[1]),
        a[2].wrapping_sub(b[2]),
    ]
}

/// The loaders' register for `raw`: the high word of the 32-bit `M · raw`, shifted right
/// arithmetically by `shift`.
#[expect(
    clippy::cast_possible_truncation,
    reason = "the high word of a 32-bit sum fits 16 bits, and an arithmetic shift keeps it there"
)]
fn load(words: &DrawWords, raw: [i16; 3]) -> [i16; 3] {
    words.matrix.map(|row| {
        let sum = row.iter().zip(raw).fold(0i32, |acc, (&m, v)| {
            acc.wrapping_add(i32::from(m).wrapping_mul(i32::from(v)))
        });
        let high = i32::from((sum >> 16) as i16);
        (high >> u32::from(words.shift).min(31)) as i16
    })
}

/// The four registers `0xB41E` writes: the high words of `M · (dx, 0, 0)` and
/// `M · (0, 0, dz)` taken separately, their difference and sum shifted right by `shift`, then
/// both negated.
#[expect(
    clippy::cast_possible_truncation,
    reason = "a 16-bit register keeps the low word of a shifted difference or sum"
)]
fn ground_quad(words: &DrawWords, dx: i16, dz: i16) -> [[i16; 3]; 4] {
    let shift = u32::from(words.shift).min(31);
    let high = |m: i16, v: i16| (i32::from(m).wrapping_mul(i32::from(v)) >> 16) as i16;
    let near = words.matrix.map(|row| {
        let value = high(row[0], dx).wrapping_sub(high(row[2], dz));
        (i32::from(value) >> shift) as i16
    });
    let far = words.matrix.map(|row| {
        let value = high(row[0], dx).wrapping_add(high(row[2], dz));
        (i32::from(value) >> shift) as i16
    });
    [
        near,
        far,
        near.map(i16::wrapping_neg),
        far.map(i16::wrapping_neg),
    ]
}

/// `REJ`'s verdict (`0x9567`, normal by `0xB621`): the normal `(a − b) × (c − b)` in 32 bits,
/// shifted right by one more than the bit length of its largest magnitude's high word, dotted
/// with `b + o`; the face points at the eye when that is negative.
#[expect(
    clippy::cast_possible_truncation,
    reason = "the shift leaves each normal component within 15 bits"
)]
fn faces_eye(a: [i16; 3], b: [i16; 3], c: [i16; 3], origin: [i16; 3]) -> bool {
    let u = sub(a, b).map(i32::from);
    let v = sub(c, b).map(i32::from);
    let n = [
        u[1].wrapping_mul(v[2])
            .wrapping_sub(u[2].wrapping_mul(v[1])),
        u[2].wrapping_mul(v[0])
            .wrapping_sub(u[0].wrapping_mul(v[2])),
        u[0].wrapping_mul(v[1])
            .wrapping_sub(u[1].wrapping_mul(v[0])),
    ];
    let high = n.iter().map(|x| x.unsigned_abs()).max().unwrap_or(0) >> 16;
    let shift = 32u32
        .saturating_sub(high.leading_zeros())
        .saturating_add(1)
        .min(31);
    let n = n.map(|x| i32::from((x >> shift) as i16));
    let at = add(b, origin).map(i32::from);
    let dot = n
        .iter()
        .zip(at)
        .fold(0i32, |acc, (&n, p)| acc.wrapping_add(n.wrapping_mul(p)));
    dot < 0
}

impl RegisterTape {
    /// Whether the tape decides no gate.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        !self
            .steps
            .iter()
            .any(|step| matches!(step, TapeStep::Face { .. } | TapeStep::Away { .. }))
    }

    /// How many verdicts [`Self::replay`] returns: one per [`TapeStep::Face`] and
    /// [`TapeStep::Away`].
    #[must_use]
    pub fn verdicts(&self) -> usize {
        self.steps
            .iter()
            .filter(|step| matches!(step, TapeStep::Face { .. } | TapeStep::Away { .. }))
            .count()
    }

    /// Runs the tape on 16-bit registers with one draw's words and returns, per face in tape
    /// order, whether `PLAYONE`'s `REJ` sets its flag: whether the face is drawn.
    #[must_use]
    pub fn replay(&self, words: &DrawWords) -> Vec<bool> {
        let mut verdicts = Vec::with_capacity(self.verdicts());
        self.replay_into(words, &mut ReplayScratch::default(), &mut verdicts);
        verdicts
    }

    /// [`Self::replay`] into `verdicts`, which it clears first, on `scratch`'s registers.
    pub fn replay_into(
        &self,
        words: &DrawWords,
        scratch: &mut ReplayScratch,
        verdicts: &mut Vec<bool>,
    ) {
        self.run(words, scratch, verdicts, None);
    }

    /// Runs the tape like [`Self::replay`] and returns, per [`TapeStep::Corner`] in tape order,
    /// its point in view space, in register units.
    #[must_use]
    pub fn corners(&self, words: &DrawWords) -> Vec<[i16; 3]> {
        let mut corners = Vec::new();
        let mut verdicts = Vec::with_capacity(self.verdicts());
        self.run(
            words,
            &mut ReplayScratch::default(),
            &mut verdicts,
            Some(&mut corners),
        );
        corners
    }

    #[expect(
        clippy::cast_possible_truncation,
        reason = "a midpoint of two 16-bit words fits 16 bits, and a shift is truncated to the \
                  register's 16 bits as the 16-bit `shl` does"
    )]
    fn run(
        &self,
        words: &DrawWords,
        scratch: &mut ReplayScratch,
        verdicts: &mut Vec<bool>,
        mut corners: Option<&mut Vec<[i16; 3]>>,
    ) {
        verdicts.clear();
        scratch.regs.fill([0; 3]);
        scratch.centres.clear();
        let mut bank = Bank {
            regs: &mut scratch.regs,
            cur: [0; 3],
            origin: words.origin,
            centres: &mut scratch.centres,
        };
        for step in &self.steps {
            match *step {
                TapeStep::Load { reg, raw } => bank.set(reg, load(words, raw)),
                TapeStep::GroundQuad { reg, dx, dz } => {
                    for (i, value) in (0u16..).zip(ground_quad(words, dx, dz)) {
                        bank.set(reg.wrapping_add(i), value);
                    }
                }
                TapeStep::Negate { reg, of } => {
                    let value = bank.reg(of).map(i16::wrapping_neg);
                    bank.set(reg, value);
                }
                TapeStep::Clear => bank.cur = [0; 3],
                TapeStep::Get(reg) => bank.cur = bank.reg(reg),
                TapeStep::Put(reg) => bank.set(reg, bank.cur),
                TapeStep::Mid(reg) => {
                    let other = bank.reg(reg);
                    for (c, o) in bank.cur.iter_mut().zip(other) {
                        *c = (i32::from(*c).wrapping_add(i32::from(o)) >> 1) as i16;
                    }
                }
                TapeStep::Add(reg) => bank.cur = add(bank.cur, bank.reg(reg)),
                TapeStep::Sub(reg) => bank.cur = sub(bank.cur, bank.reg(reg)),
                TapeStep::Neg => bank.cur = bank.cur.map(i16::wrapping_neg),
                TapeStep::Shl(s) => {
                    let s = u32::from(s & 31);
                    bank.cur = bank.cur.map(|c| (i32::from(c) << s) as i16);
                }
                TapeStep::Shr(s) => {
                    let s = u32::from(s & 31);
                    bank.cur = bank.cur.map(|c| (i32::from(c) >> s) as i16);
                }
                TapeStep::PushCentre => bank.centres.push(bank.origin),
                TapeStep::PopCentre => {
                    if let Some(origin) = bank.centres.pop() {
                        bank.origin = origin;
                    }
                }
                TapeStep::MoveCentre(reg) => bank.origin = add(bank.origin, bank.reg(reg)),
                TapeStep::Corner(reg) => {
                    if let Some(corners) = corners.as_deref_mut() {
                        corners.push(add(bank.reg(reg), bank.origin));
                    }
                }
                TapeStep::Face { corners: [a, b, c] } => verdicts.push(faces_eye(
                    bank.reg(a),
                    bank.reg(b),
                    bank.reg(c),
                    bank.origin,
                )),
                TapeStep::Away { of } => {
                    let set = verdicts.get(usize::from(of)).copied().unwrap_or(false);
                    verdicts.push(!set);
                }
            }
        }
    }
}
