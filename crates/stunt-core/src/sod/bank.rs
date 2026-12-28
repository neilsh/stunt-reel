//! `PLAYONE`'s angle bank and the part rotations `OP_ROTX`, `OP_ROTY` and `OP_ROTZ` build
//! from it.
//!
//! Each `ROT*` reads its angle from the word at `work:0x810E + operand` and, when it is
//! nonzero, post-multiplies the draw matrix `work:0x808A` that the vertex loaders apply, so a
//! part loaded after it turns about the shape's current origin
//! (`research/playone-exe/sod-vm-generators.md#model-frame-cube-corners-and-op_vectors`). The
//! bank's words are filled per frame and per actor (`research/playone-exe/angle-bank.md`).

use crate::contracts::{JointTurn, SodModelIr};

/// First operand the bank defines, `work:0x811E`.
const FIRST: u16 = 0x10;
/// Number of words the bank holds: the game's, at operands `0x10` to `0x1A`, and ours.
const WORDS: usize = 7;

/// Our own word, not one of `PLAYONE`'s: how far an actor's wheels have rolled, which only an
/// authored joint reads ([`JointTurn`]).
pub const ROLL_OPERAND: u16 = 0x1C;

/// The angle-bank words a shape reads, by `ROT*` or `OP_ANIMATE` operand or a [`JointTurn`]'s.
///
/// Operands `0x10` to `0x1A` (`work:0x811E..0x8128`) hold the words `PLAYONE` fills and
/// [`ROLL_OPERAND`] holds ours; every other operand reads as 0, a rotation it skips.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct AngleBank([u16; WORDS]);

impl AngleBank {
    /// Every word 0: each `ROT*` is skipped and the shape decodes in its rest pose.
    pub const REST: Self = Self([0; WORDS]);

    /// The bank holding `words` at operands `0x10`, `0x12`, `0x14`, `0x16`, `0x18` and `0x1A`,
    /// and 0 at [`ROLL_OPERAND`].
    #[must_use]
    pub const fn new(words: [u16; 6]) -> Self {
        let [a, b, c, d, e, f] = words;
        Self([a, b, c, d, e, f, 0])
    }

    /// The word at `operand`, 0 outside `0x10..=0x1C` or at an odd operand.
    #[must_use]
    pub fn word(&self, operand: u16) -> u16 {
        slot(operand)
            .and_then(|i| self.0.get(i))
            .copied()
            .unwrap_or(0)
    }

    /// This bank with `word` at `operand`; unchanged when `operand` names no word.
    #[must_use]
    pub fn with(mut self, operand: u16, word: u16) -> Self {
        if let Some(to) = slot(operand).and_then(|i| self.0.get_mut(i)) {
            *to = word;
        }
        self
    }

    /// This bank with every word but those at `operands` cleared.
    ///
    /// Two draws of a shape whose `ROT*` read only `operands` decode alike exactly when
    /// their banks agree there.
    #[must_use]
    pub fn only(self, operands: &[u16]) -> Self {
        let mut kept = Self::REST;
        for i in operands.iter().filter_map(|&op| slot(op)) {
            if let (Some(to), Some(&from)) = (kept.0.get_mut(i), self.0.get(i)) {
                *to = from;
            }
        }
        kept
    }
}

/// The index of `operand` in the bank's words, if it names one.
fn slot(operand: u16) -> Option<usize> {
    let offset = operand.checked_sub(FIRST)?;
    (offset % 2 == 0)
        .then_some(usize::from(offset / 2))
        .filter(|&i| i < WORDS)
}

/// The axis a `ROT*` turns about.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum RotAxis {
    /// `OP_ROTX` (`0xA8F3`): the builder `0x8725` with the angle as its pitch, `Rx(a)`.
    X,
    /// `OP_ROTY` (`0xA906`): the builder with the angle as its yaw, `Ry(-a)`.
    Y,
    /// `OP_ROTZ` (`0xA807`): in place on the matrix's first two columns, `Rz(a)`.
    Z,
}

/// A 3×3 matrix in the shape's raw frame, rows of three, applied to column vectors.
pub(crate) type Mat3 = [[f32; 3]; 3];

/// Sine and cosine of a bank angle as `PLAYONE` looks it up: `angle >> 4` into a table of
/// 4,096 entries a turn (`work:0x19AA`, cosine a quarter turn on at `0x21AA`).
fn sin_cos(angle: u16) -> (f64, f64) {
    let turn = f64::from(angle >> 4) / 4096.0;
    (turn * std::f64::consts::TAU).sin_cos()
}

/// The rotation a `ROT*` about `axis` by `angle` post-multiplies into the draw matrix, in
/// the raw frame (`research/formats/concepts/coordinates-and-units.md` section 3.4 for the
/// builder's matrices).
#[expect(
    clippy::cast_possible_truncation,
    reason = "sine and cosine lie in -1..=1, which f32 holds"
)]
pub(crate) fn rotation(axis: RotAxis, angle: u16) -> Mat3 {
    let (s, c) = sin_cos(angle);
    let (s, c) = (s as f32, c as f32);
    match axis {
        RotAxis::X => [[1.0, 0.0, 0.0], [0.0, c, -s], [0.0, s, c]],
        RotAxis::Y => [[c, 0.0, -s], [0.0, 1.0, 0.0], [s, 0.0, c]],
        RotAxis::Z => [[c, -s, 0.0], [s, c, 0.0], [0.0, 0.0, 1.0]],
    }
}

/// The rotation by bank `angle` about unit `axis`, counter-clockwise looking down the axis, as
/// [`rotation`] builds it for an axis of the raw frame (`Rx(a)` for `+x`, `Rz(a)` for `+z`,
/// [`RotAxis::Y`]'s `Ry(-a)` for `-y`).
#[expect(
    clippy::cast_possible_truncation,
    reason = "sine and cosine lie in -1..=1, which f32 holds"
)]
fn rotation_about(axis: [f32; 3], angle: u16) -> Mat3 {
    let (s, c) = sin_cos(angle);
    let (s, c) = (s as f32, c as f32);
    let [x, y, z] = axis;
    let t = 1.0 - c;
    [
        [
            t.mul_add(x * x, c),
            t.mul_add(x * y, -s * z),
            t.mul_add(x * z, s * y),
        ],
        [
            t.mul_add(x * y, s * z),
            t.mul_add(y * y, c),
            t.mul_add(y * z, -s * x),
        ],
        [
            t.mul_add(x * z, -s * y),
            t.mul_add(y * z, s * x),
            t.mul_add(z * z, c),
        ],
    ]
}

/// `shape` with each [`JointTurn`] part turned about its pivot by its word of `bank`.
///
/// Normals and corner `smooth_normal`s turn with it. `None` when the shape has no joint turns. A
/// part whose word is 0 stays at rest, as a `ROT*` on a zero word is skipped.
#[must_use]
pub fn pose_joints(shape: &SodModelIr, bank: AngleBank) -> Option<SodModelIr> {
    let turns: Vec<JointTurn> = shape.joint_turns().copied().collect();
    if turns.is_empty() {
        return None;
    }
    let mut posed = shape.clone();
    for turn in turns {
        let angle = bank.word(turn.operand);
        if angle == 0 {
            continue;
        }
        let turned = TurnedJoint::new(&turn, angle);
        let start = turn.vertex_offset as usize;
        let end = start.saturating_add(turn.vertex_count as usize);
        for v in posed.vertices.get_mut(start..end).into_iter().flatten() {
            v.position = turned.point(v.position);
            v.normal = turned.direction(v.normal);
            v.smooth_normal = turned.smooth_normal(v.smooth_normal);
        }
    }
    Some(posed)
}

/// A [`JointTurn`] turned by one word, as [`pose_joints`] turns its part.
#[derive(Debug, Clone, Copy)]
pub struct TurnedJoint {
    pivot: [f32; 3],
    matrix: Mat3,
}

impl TurnedJoint {
    /// `turn` turned by `angle`.
    #[must_use]
    pub fn new(turn: &JointTurn, angle: u16) -> Self {
        Self {
            pivot: turn.pivot,
            matrix: rotation_about(turn.axis, angle),
        }
    }

    /// Where the part's point `p` goes.
    #[must_use]
    pub fn point(&self, p: [f32; 3]) -> [f32; 3] {
        let [px, py, pz] = self.pivot;
        let [x, y, z] = apply3(&self.matrix, [p[0] - px, p[1] - py, p[2] - pz]);
        [x + px, y + py, z + pz]
    }

    /// The part's direction `d`, turned.
    #[must_use]
    pub fn direction(&self, d: [f32; 3]) -> [f32; 3] {
        apply3(&self.matrix, d)
    }

    /// The `smooth_normal` `n`, its direction turned and its fourth byte kept.
    #[must_use]
    pub fn smooth_normal(&self, n: [i8; 4]) -> [i8; 4] {
        let [x, y, z, w] = n;
        if [x, y, z] == [0; 3] {
            return n;
        }
        let [x, y, z] = self
            .direction([x, y, z].map(|c| f32::from(c) / 127.0))
            .map(snorm8);
        [x, y, z, w]
    }
}

/// `a · b`.
pub(crate) fn mul3(a: &Mat3, b: &Mat3) -> Mat3 {
    let [b0, b1, b2] = *b;
    a.map(|[x, y, z]| {
        let mut row = [0.0f32; 3];
        for (((out, p), q), s) in row.iter_mut().zip(b0).zip(b1).zip(b2) {
            *out = x.mul_add(p, y.mul_add(q, z * s));
        }
        row
    })
}

/// `m · v`.
pub(crate) fn apply3(m: &Mat3, v: [f32; 3]) -> [f32; 3] {
    m.map(|row| row[0].mul_add(v[0], row[1].mul_add(v[1], row[2] * v[2])))
}

/// `v` in `-1..=1` as a signed 8-bit unit, over 127.
#[expect(
    clippy::cast_possible_truncation,
    reason = "the value is clamped to -127..=127 first"
)]
pub(crate) fn snorm8(v: f32) -> i8 {
    (v.clamp(-1.0, 1.0) * 127.0).round() as i8
}

/// The light `OP_ROTZ` leaves for `OP_SHADES`: `ROTZ` also turns the light's x and y words
/// (`work:0x8072`, `0x8074`) by `(x c + y s, y c − x s)` in Q15 (`0xA8BC..0xA8EB`), which
/// `ROTX` and `ROTY` do not.
#[expect(
    clippy::cast_possible_truncation,
    reason = "a Q15 sine is within ±32767, and the product sums shifted right 15 fit in i64"
)]
pub(crate) fn rotz_light(light: [i64; 3], angle: u16) -> [i64; 3] {
    let (s, c) = sin_cos(angle);
    let (s, c) = ((s * 32767.0).round() as i64, (c * 32767.0).round() as i64);
    let [x, y, z] = light;
    #[expect(
        clippy::arithmetic_side_effects,
        reason = "i16 light words times Q15 table words stay far inside i64"
    )]
    let turned = [(x * c + y * s) >> 15, (y * c - x * s) >> 15, z];
    turned
}

#[cfg(test)]
mod pose_tests {
    use super::*;
    use crate::contracts::{NodeKind, SodVertex, VisibilityCondition};

    /// One shape of two vertices, the second a part turning on `0x14` about `axis` through
    /// `pivot`.
    fn shape(axis: [f32; 3], pivot: [f32; 3]) -> SodModelIr {
        let mut ir = SodModelIr::new("POSE");
        let vertex = |position| SodVertex {
            position,
            normal: [1.0, 0.0, 0.0],
            palette_index: 1,
            flags: 0,
            scenery_class: 0,
            decal_tie: 0,
            list_rank: 0,
            floor_bias: 0.0,
            true_colour: [0; 4],
            smooth_normal: [0; 4],
        };
        ir.vertices = vec![vertex([3.0, 0.0, 0.0]), vertex([3.0, 0.0, 0.0])];
        ir.allocate_node(
            "PART",
            None,
            [0.0; 16],
            VisibilityCondition::Always,
            NodeKind::ArticulatedJoint {
                joint_tag: String::new(),
                rest_matrix: [0.0; 16],
                turn: Some(JointTurn {
                    operand: 0x14,
                    pivot,
                    axis,
                    vertex_offset: 1,
                    vertex_count: 1,
                }),
            },
        );
        ir
    }

    fn close(a: [f32; 3], b: [f32; 3]) -> bool {
        a.iter().zip(b).all(|(x, y)| (x - y).abs() < 1e-4)
    }

    /// A quarter turn on the part's word turns only the part's vertex and normal, about the
    /// pivot, counter-clockwise down `+z`.
    #[test]
    fn a_quarter_turn_moves_only_the_part_about_its_pivot() {
        let ir = shape([0.0, 0.0, 1.0], [2.0, 0.0, 0.0]);
        let posed = pose_joints(&ir, AngleBank::REST.with(0x14, 0x4000)).expect("posable");
        let [rest, part] = posed.vertices.as_slice() else {
            panic!("two vertices");
        };
        assert_eq!(rest.position, [3.0, 0.0, 0.0]);
        assert!(close(part.position, [2.0, 1.0, 0.0]), "{:?}", part.position);
        assert!(close(part.normal, [0.0, 1.0, 0.0]), "{:?}", part.normal);
    }

    /// A joint turns as the matching `ROT*` does: about `+x` as `ROTX`, `+z` as `ROTZ`, and
    /// `-y` as `ROTY`, whose builder takes the angle negated.
    #[test]
    fn joint_axes_turn_as_the_rot_ops_do() {
        let angle = 0x2A00;
        for (axis, rot) in [
            ([1.0, 0.0, 0.0], RotAxis::X),
            ([0.0, -1.0, 0.0], RotAxis::Y),
            ([0.0, 0.0, 1.0], RotAxis::Z),
        ] {
            let ir = shape(axis, [0.0; 3]);
            let mut ir = ir;
            for v in &mut ir.vertices {
                v.position = [0.3, 0.7, -0.4];
            }
            let posed = pose_joints(&ir, AngleBank::REST.with(0x14, angle)).expect("posable");
            let want = apply3(&rotation(rot, angle), [0.3, 0.7, -0.4]);
            let got = posed.vertices.get(1).map_or([0.0; 3], |v| v.position);
            assert!(close(got, want), "{rot:?}: {got:?} vs {want:?}");
        }
    }

    /// A zero word leaves the part at rest, and a shape without joint turns has no pose.
    #[test]
    fn a_zero_word_rests_and_a_plain_shape_has_no_pose() {
        let ir = shape([0.0, 0.0, 1.0], [2.0, 0.0, 0.0]);
        assert_eq!(pose_joints(&ir, AngleBank::REST), Some(ir));
        assert_eq!(
            pose_joints(&SodModelIr::new("PLAIN"), AngleBank::REST),
            None
        );
    }

    /// A mirrored quarter-turn joint turns both the facet normal and a packed smooth normal,
    /// preserving the smooth normal's fourth byte, and leaves zero smooth normals alone.
    #[test]
    fn a_mirrored_quarter_turn_rotates_normal_and_smooth_normal() {
        let mut ir = shape([0.0, 0.0, -1.0], [0.0; 3]);
        for v in &mut ir.vertices {
            v.normal = [1.0, 0.0, 0.0];
            v.smooth_normal = [127, 0, 0, 7];
        }
        if let Some(rest) = ir.vertices.first_mut() {
            rest.smooth_normal = [0, 0, 0, 3];
        }
        let posed = pose_joints(&ir, AngleBank::REST.with(0x14, 0x4000)).expect("posable");
        let [rest, part] = posed.vertices.as_slice() else {
            panic!("two vertices");
        };
        assert!(close(part.normal, [0.0, -1.0, 0.0]), "{:?}", part.normal);
        assert_eq!(part.smooth_normal, [0, -127, 0, 7]);
        assert_eq!(rest.normal, [1.0, 0.0, 0.0]);
        assert_eq!(rest.smooth_normal, [0, 0, 0, 3]);
    }
}
