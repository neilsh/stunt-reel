//! Procedural `.SOD` bytecode virtual machine and register file execution.
//!
//! Governed by architectural invariants:
//! - `[I1]` Metric right-handed coordinates (+X right, +Y up, +Z toward viewer, -Z forward)
//! - `[I2]` Flat arena layout compatibility with [`crate::contracts::shape::SodModelIr`]
//! - `[I3]` VGA Mode 13h palette index mapping (0..=255)
//!
//! Reference specs: `# [FMT-SOD-OPCODES]`, `# [FMT-SOD-IFVIS]`, historical `DECODE.C`/`SOD.H`.

use crate::anchor::AnchorPoint;
use crate::contracts::shape::{
    NO_CORNER, RegisterTape, ShapeSprite, SodHeader, SodStop, SodStopReason, TapeStep,
    VERTEX_FLAG_BLOCK, VERTEX_FLAG_DISC, VERTEX_FLAG_LINE, VERTEX_FLAG_PRESHADED,
    VERTEX_FLAG_SPHERE, VisibilityCondition,
};
use crate::reader::ByteReader;
use crate::sod::bank::{AngleBank, Mat3, RotAxis, apply3, mul3, rotation, rotz_light};
use crate::sod::light::ShadeLight;
use crate::sod::replay::TapeRecorder;
use crate::sod::{HEADER_FACES_VIEW, SodError};
use std::collections::HashMap;

// Standard .SOD Opcodes per historical SOD.H and specification
/// Clear the accumulator vertex to `[0.0, 0.0, 0.0]` (no operands).
pub const OP_CLRV: u16 = 0x0000;
/// Load `regs[reg_off / 12]` into the accumulator vertex (`reg_off: u16`).
pub const OP_GETV: u16 = 0x0009;
/// Identity/header sentinel (`0x000C`); encountered mid-stream it is ignored.
pub const OP_ID: u16 = 0x000C;
/// Store the accumulator vertex into `regs[reg_off / 12]` (`reg_off: u16`).
pub const OP_PUTV: u16 = 0x0012;
/// Interpolate the accumulator halfway toward `regs[reg_off / 12]` (`reg_off: u16`).
pub const OP_INTV: u16 = 0x001B;
/// Add `regs[reg_off / 12]` to the accumulator vertex (`reg_off: u16`).
pub const OP_ADDV: u16 = 0x0024;
/// Subtract `regs[reg_off / 12]` from the accumulator vertex (`reg_off: u16`).
pub const OP_SUBV: u16 = 0x002D;
/// Negate the accumulator vertex component-wise (no operands).
pub const OP_NEGV: u16 = 0x0036;
/// Multiply the accumulator vertex by `2^shift` (`shift: u16`).
pub const OP_SHLV: u16 = 0x003F;
/// Divide the accumulator vertex by `2^shift`, rounding toward negative infinity (`shift: u16`).
pub const OP_SHRV: u16 = 0x0048;
/// `SOD.H`'s `OP_VEC`, which has no `PLAYONE` dispatch slot: this VM consumes three operand
/// words without effect, a width the binary does not give.
pub const OP_VEC: u16 = 0x004B;
/// Procedural primitive generator (`type`, then its operands): cube, ground quad, object
/// bucket, streamer or vertical quad for types 0, 2, 4, 6 and 8.
pub const OP_IPG: u16 = 0x0063;
/// Batch-upload vectors into consecutive registers (`count, reg, count*3 words`), each stored as
/// `(-x, -y, z)`, the frame the `OP_IPG` cube and `OP_TAP` write.
pub const OP_VECTORS: u16 = 0x0075;
/// Perspective-divide a register range into screen space (`count, start_reg`).
pub const OP_PERS: u16 = 0x0099;
/// Move the pen to vertex `regs[reg_off / 12]` without drawing (`reg_off: u16`).
pub const OP_MOVETO: u16 = 0x00A2;
/// Set the active line color palette index (`color: u16`, `0..=255`).
pub const OP_LINECOL: u16 = 0x00B4;
/// Depth-tested line from the pen to `regs[reg_off / 12]` (`reg_off: u16`).
pub const OP_ZLINETO: u16 = 0x00BD;
/// Emit a depth-sorted flat polygon (`count, regs...`).
pub const OP_POLYZ: u16 = 0x00F3;
/// Emit a procedural sphere centered at `regs[center_reg]` with `radius`.
pub const OP_SPHERE: u16 = 0x00FC;
/// A filled disc (`center_reg, radius, axis_reg`), its normal `regs[center] - regs[axis]`,
/// drawn as a two-sided 64-gon in the current colour.
pub const OP_PERFDISK: u16 = 0x010E;
/// Branches (SORT pushes, `GOTO`, `GOSUB`) one walk may take before it is malformed.
const MAX_BRANCHES: usize = 4096;
/// Polygons one walk may emit per byte of its stream before it is malformed. The highest
/// ratio counted among corpus models walked in Lenient and Census mode is 1.03 (`E3TEASER.ALL`
/// `MODEL_5B0B`: 25,427 polygons from 24,688 bytes), so 16 is the smallest power of two
/// with an 8x margin; `sod_budget_corpus_test` checks no corpus model spends it. A looping
/// stream otherwise emits geometry without bound.
pub(super) const POLYGONS_PER_BYTE: usize = 16;
/// Vertex units one walk may emit per stream byte before it is malformed, where a polygon of
/// `n >= 3` vertices counts `n` and a line or dot counts 4 because tessellation draws it as a
/// quad, so the IR holds at most one vertex and three indices per unit.
/// The highest ratio counted among corpus models walked in Lenient and Census mode is 4.57
/// (`MISCELLA.RES` `CLOUD #1`: 5,132 units from 1,122 bytes, over 2,473 models), so 64 is the
/// smallest power of two with an 8x margin; `sod_budget_corpus_test` checks no corpus model
/// spends it.
pub(super) const VERTICES_PER_BYTE: usize = 64;
/// Sprite frame ids `OP_ANIMATE` tables a walk may keep per stream byte before it is malformed.
/// The highest ratio counted among corpus models walked in Lenient mode is 0.21 (`GAME.RES`
/// `000A.BIN`: 12 frames from 58 bytes, over 2,473 models), so 2 is the smallest power of two
/// with an 8x margin; Census keeps none and is not charged.
/// `sod_budget_corpus_test` checks no corpus model spends it.
pub(super) const SPRITE_FRAMES_PER_BYTE: usize = 2;
// The vertex budget, not the polygon budget, ends a disc loop.
const _: () = assert!(
    VERTICES_PER_BYTE < POLYGONS_PER_BYTE * DISC_SEGMENTS,
    "the vertex budget, not the polygon budget, ends a disc loop"
);
/// Set the active polygon fill palette index (`color: u16`, `0..=255`).
pub const OP_COLOR: u16 = 0x0129;
/// Batch-upload shading normal vectors (`first, count, ...triplets`).
pub const OP_SHADES: u16 = 0x0156;
/// Colour a following polygon from a front-facing lighting ramp (`normal, ramp base`).
pub const OP_SHADE1: u16 = 0x0144;
/// Back-facing counterpart of [`OP_SHADE1`] (`normal, ramp base`).
pub const OP_SHADE2: u16 = 0x014D;
/// Back-facing 16-level ramp (`normal, ramp base`).
pub const OP_SHADE216: u16 = 0x02C7;
/// Emit a normal-lit shaded polygon (`count, regs..., (ramp << 8) | count, shades...`).
pub const OP_GVPOLY: u16 = 0x0168;
/// Run the next section while facing flag `flag` is set (`flag, size`; `PLAYONE` `0x9BCC`).
pub const OP_IFVIS: u16 = 0x017A;
/// Run the next section while facing flag `flag` is clear (`flag, size`; `PLAYONE` `0x9BB3`).
pub const OP_BVIS: u16 = 0x0183;
/// Two branches, then the continuation (`first, second, flag`; `PLAYONE` `0x9183` orders them by facing flag `flag`, this VM runs the inline one first).
pub const OP_SORT: u16 = 0x018C;
/// End the display list or return from a bytecode subroutine (no operands).
pub const OP_RETURN: u16 = 0x0195;
/// Push the rotation-centre origin (no operands).
pub const OP_PUSHCENTRE: u16 = 0x007E;
/// Pop the rotation-centre origin (no operands).
pub const OP_POPCENTRE: u16 = 0x0087;
/// Add `regs[reg_off / 12]` to the rotation-centre origin (`reg_off: u16`).
pub const OP_MOVECENTRE: u16 = 0x0090;
/// Push the relative orientation matrix (no operands).
pub const OP_PUSHRELMAT: u16 = 0x01E6;
/// Pop the relative orientation matrix (no operands).
pub const OP_POPRELMAT: u16 = 0x01EF;
/// Draw one frame of an image table at a register's projected point (`reg_off, size,
/// selector, count, count * resource ids`); the frame comes from the angle-bank word
/// `selector` names (`PLAYONE` image `0xA9DC`).
pub const OP_ANIMATE: u16 = 0x01F8;
/// Rotate about Y by an animation variable (`var_off: u16`).
pub const OP_ROTY: u16 = 0x01DD;
/// Rotate about X by an animation variable (`var_off: u16`).
pub const OP_ROTX: u16 = 0x02E2;
/// Rotate about Z by an animation variable (`var_off: u16`).
pub const OP_ROTZ: u16 = 0x02EB;
/// Branch when an animation variable is at least a value (`var_off, val, rel`).
pub const OP_BVGT: u16 = 0x02FD;
/// Jump by a signed byte offset from the operand word (`rel_offset: i16`).
pub const OP_GOTO: u16 = 0x019E;
/// Call by a signed byte offset from the operand word; `RETURN` resumes after it.
pub const OP_GOSUB: u16 = 0x01A7;
/// Facing test (`first_flag, count, count * (reg_a, reg_b, reg_c)`): face `i` sets flag
/// `first_flag + i` when `(a - b) x (c - b)` points at the eye (`PLAYONE` `0x9567`).
pub const OP_REJ: u16 = 0x01B9;
/// Facing test (`first_flag, count, count * (reg_p, reg_b, reg_e)`): face `i` sets flag
/// `first_flag + i` when the normal `e - b` points at the eye from `p` (`PLAYONE` `0x94D8`).
pub const OP_REJVEC: u16 = 0x01B0;
/// Facing test (`first_flag, count, count * (reg_a, reg_b, reg_c)`) from the screen winding
/// of the three projected registers (`PLAYONE` `0x95C0`).
pub const OP_REJ2D: u16 = 0x01C2;
/// Run the next section only while a register is far (`reg_off, val, size`; `PLAYONE`
/// `0x9BE5`): skip it while the register's view depth is at most `val`.
pub const OP_BZLT: u16 = 0x0318;
/// Copy `count` anchor-table points into consecutive vertex registers
/// (`reg_off, count, count * anchor_byte_offsets`).
pub const OP_TAP: u16 = 0x022E;
/// Sample a 16-level directional lighting ramp (`normal_reg, ramp`); no geometry.
pub const OP_SHADE16: u16 = 0x02B5;
/// Emit a 16-level shaded polygon (`count, regs..., (ramp << 8) | count, shades...`).
pub const OP_GVPOLY16: u16 = 0x02BE;
/// Draw a single point at `regs[reg_off / 12]` (`reg_off: u16`).
pub const OP_DOT: u16 = 0x02D0;
/// Draw a solid rectangular block (`reg_off, size`).
pub const OP_BLOCK: u16 = 0x02D9;

/// The expected floor deficit, in register units, of the object origin `PLAYONE` adds to every
/// register it projects: the origin words are the object's view position shifted and rotated
/// to integers, floored (`research/playone-exe/sod-vm.md#vector-accumulator`).
const ORIGIN_FLOOR: f32 = 0.5;

/// The expected floor deficit, in register units, of a point a vertex loader (`OP_VECTORS`
/// `0x9C51`, the `OP_IPG` cube and quads) computes: the high word of `M · v`, shifted right
/// arithmetically. A corner stored as another's negation carries the negated deficit.
const LOADED_FLOOR: f32 = 0.5;

/// Power-of-2 scaling multiplier table: `sod_scale_table` from the community
/// `SODParse/SOD.H` (Dave Palmowski), 18 entries; `5 / 2^(k-1)` for `k >= 2`.
pub const SOD_SCALE_TABLE: [f32; 18] = [
    10.0,
    5.0,
    5.0 / 2.0,
    5.0 / 4.0,
    5.0 / 8.0,
    5.0 / 16.0,
    5.0 / 32.0,
    5.0 / 64.0,
    5.0 / 128.0,
    5.0 / 256.0,
    5.0 / 512.0,
    5.0 / 1024.0,
    5.0 / 2048.0,
    5.0 / 4096.0,
    5.0 / 8192.0,
    5.0 / 16384.0,
    5.0 / 32768.0,
    5.0 / 65536.0,
];

/// A VM table addressed modulo its length, as `PLAYONE` masks register and shade offsets.
#[derive(Debug)]
struct WrapTable<T, const N: usize>([T; N]);

impl<T: Copy, const N: usize> WrapTable<T, N> {
    #[expect(
        clippy::indexing_slicing,
        clippy::arithmetic_side_effects,
        reason = "`index % N` is always inside the N-entry table, and every instantiation has N > 0"
    )]
    fn get(&self, index: usize) -> T {
        self.0[index % N]
    }

    #[expect(
        clippy::indexing_slicing,
        clippy::arithmetic_side_effects,
        reason = "`index % N` is always inside the N-entry table, and every instantiation has N > 0"
    )]
    fn set(&mut self, index: usize, value: T) {
        self.0[index % N] = value;
    }
}

/// `OP_SHLV` and `OP_SHRV`: applies `shift` to each coordinate of `v` as a 32-bit integer.
#[expect(
    clippy::cast_possible_truncation,
    reason = "the shift works on the integer part: `as` truncates toward zero (OP_INTV can \n              leave a half) and saturates past i32, as the cast it replaces did"
)]
fn shift_vertex(v: [f32; 3], shift: impl Fn(i32) -> i32) -> [f32; 3] {
    v.map(|c| shift(c as i32) as f32)
}

/// Negates a shade word.
#[expect(
    clippy::arithmetic_side_effects,
    reason = "shade words are clamped to +-0x3FFF, so negation cannot overflow"
)]
fn neg_shade(s: i32) -> i32 {
    -s
}

/// The ramp step of a `SHADE*` colour: `(s >> 1 >> 8)`, minus 2 when `base == 0x10`
/// (`0xA52F..0xA53F`).
#[expect(
    clippy::arithmetic_side_effects,
    reason = "a shade word within +-0x3FFF shifted right 9 is tiny, so subtracting 2 cannot overflow"
)]
fn shade_level(s: i32, base: i32) -> i32 {
    gouraud_level(s) - if base == 0x10 { 2 } else { 0 }
}

/// The ramp step of a Gouraud vertex: `(s >> 1 >> 8)` plus `G`, which is 0, with no
/// adjustment for any base (`0x99E5..0x99F3`, `0x9AB4..0x9AC3`).
fn gouraud_level(s: i32) -> i32 {
    (s >> 1) >> 8
}

/// A Gouraud vertex's 8.8 shade, `(index << 8) | fraction`, for shade word `s` (already
/// halved for `GVPOLY16`) at ramp step `level` ([`gouraud_level`]): the index is
/// [`shade_colour`] clamped to the palette, and the fraction is the low byte of `s >> 1`,
/// zero when the level clamps at 0 (`xor ax, ax` at `0x99F1`).
fn shade_value(s: i32, base: i32, level: i32) -> u16 {
    #[expect(clippy::cast_sign_loss, reason = "clamped to the palette's 0..=255")]
    let index = shade_colour(base, level).clamp(0, 255) as u16;
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "the low byte of the halved word, as `PLAYONE` keeps it in AL"
    )]
    let fraction = if level < 0 { 0 } else { (s >> 1) as u8 };
    (index << 8) | u16::from(fraction)
}

/// The colour index of a Gouraud polygon `PLAYONE` fills flat, before clamping, from its first
/// corner's shade word `s` (already halved for `GVPOLY16`): `GVPOLY16` takes the high byte of
/// that word halved and clamped at 0 (`0x9A50..0x9A6B`), and `GVPOLY` the base, its own load of
/// the word being missing (`0x9988..0x999C`).
#[expect(
    clippy::arithmetic_side_effects,
    reason = "`base` is a byte and the shifted word is below 32, so the sum cannot overflow"
)]
fn clipped_colour(base: i32, s: i32, sixteen: bool) -> i32 {
    if sixteen {
        base + (s.max(0) >> 10)
    } else {
        base
    }
}

/// The colour index `base + max(0, level)` before clamping.
#[expect(
    clippy::arithmetic_side_effects,
    reason = "`base` is a byte and `level` is a few dozen at most, so the sum cannot overflow"
)]
fn shade_colour(base: i32, level: i32) -> i32 {
    base + level.max(0)
}

/// The ramp `[base, base + top]`, `top` the highest level its shade word reaches, ending at the
/// palette's last entry.
fn ramp_ends(base: i32, top: i32) -> [u8; 2] {
    [base, shade_colour(base, top)].map(|c| u8::try_from(c).unwrap_or(u8::MAX))
}

/// Computes the metric scale multiplier (meters per integer unit).
#[must_use]
pub fn compute_scale_factor(scale_index: usize) -> f32 {
    let scale_raw = if let Some(&scale) = SOD_SCALE_TABLE.get(scale_index) {
        scale
    } else if let Some(exponent) = scale_index.checked_sub(1) {
        // An index past `i32::MAX` gives the zero scale that any past 128 already does.
        5.0 / 2.0f32.powi(i32::try_from(exponent).unwrap_or(i32::MAX))
    } else {
        10.0
    };
    scale_raw / 10.0
}

/// Intermediate polygonal facet emitted by the bytecode VM before decal resolution and welding.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct RawPolygon {
    /// Polygon vertex coordinates in metric units `[x, y, z]` per `[I1]`.
    pub vertices: Vec<[f32; 3]>,
    /// VGA Mode 13h palette index `0..=255` per `[I3]`.
    pub palette_index: u8,
    /// 8.8 shade at each vertex of a Gouraud polygon (`GVPOLY`), one per entry of
    /// `vertices`: the palette index in the high byte and the fraction `PLAYONE`'s filler
    /// carries in the low byte (`research/playone-exe/terrain-shade.md` sections 5-6). The
    /// renderer interpolates it across the polygon; empty for a flat polygon, which is drawn
    /// at `palette_index` throughout.
    pub vertex_shade: Vec<u16>,
    /// The `SHADES` normal each vertex of a Gouraud polygon names, one per entry of
    /// `vertices`, in the model frame and of unit length; zero where no `SHADES` wrote the
    /// slot. Empty for a flat polygon. Only the modern look reads it (`[I3]` exempt).
    pub vertex_normal: Vec<[f32; 3]>,
    /// The expected floor deficit of each vertex, one per entry of `vertices`, in register
    /// units ([`SodVertex::floor_bias`](crate::contracts::SodVertex::floor_bias)); empty
    /// for none.
    pub floor_bias: Vec<f32>,
    /// Each vertex's place among the register tape's corners
    /// ([`SodModelIr::register_corners`](crate::contracts::SodModelIr::register_corners));
    /// empty for none.
    pub tape_corners: Vec<u32>,
    /// The palette ramp `[lo, hi]` a filled pre-shaded polygon's paint is taken from, its baked
    /// light being the place on it; `None` for any other. Only the modern look reads it.
    pub ramp: Option<[u8; 2]>,
    /// A Gouraud polygon's colour when clipped ([`GouraudPolygon::flat`]); `None` for a flat
    /// polygon.
    ///
    /// [`GouraudPolygon::flat`]: crate::contracts::GouraudPolygon::flat
    pub flat: Option<u8>,
    /// Outward unit surface normal `[nx, ny, nz]`.
    pub normal: [f32; 3],
    /// Bitflags (e.g. `0x01` for coplanar decal `[I5]`).
    pub flags: u8,
    /// Indicates whether this polygon is a coplanar decal.
    pub is_decal: bool,
    /// Visibility condition inherited from `OP_IFVIS` sections.
    pub visibility: VisibilityCondition,
    /// Whether this is an `OP_SPHERE`'s polygon ([`sphere_polygon`]).
    pub sphere: bool,
}

/// The corners of an `OP_SPHERE`'s tetrahedron over its radius ([`VERTEX_FLAG_SPHERE`]), in
/// the order of the screen square's corners they name, `(x, y)` signs `(+, +)`, `(+, −)`,
/// `(−, −)`, `(−, +)`: clockwise on screen, the winding the pipeline keeps (`FrontFace::Cw`).
const SPHERE_CORNERS: [[f32; 3]; 4] = [
    [1.0, 1.0, 1.0],
    [1.0, -1.0, -1.0],
    [-1.0, -1.0, 1.0],
    [-1.0, 1.0, -1.0],
];

/// An `OP_SPHERE` of `radius` about `center`: one polygon of [`SPHERE_CORNERS`], flagged
/// [`VERTEX_FLAG_SPHERE`], which the renderer draws as `PLAYONE`'s screen disc (`0x9DB5`).
///
/// `center` and `radius` are in raw register units like polygon vertices; the result is in
/// metres. Its normal is zero: the disc faces the eye and lights nothing.
pub(crate) fn sphere_polygon(
    center: [f32; 3],
    radius: f32,
    ground_y_offset: f32,
    scale_factor: f32,
    palette_index: u8,
    visibility: VisibilityCondition,
) -> RawPolygon {
    let vertices = SPHERE_CORNERS
        .iter()
        .map(|c| {
            [
                (center[0] + c[0] * radius) * scale_factor,
                (center[1] + c[1] * radius + ground_y_offset) * scale_factor,
                (center[2] + c[2] * radius) * scale_factor,
            ]
        })
        .collect();
    RawPolygon {
        vertex_shade: Vec::new(),
        vertex_normal: Vec::new(),
        ramp: None,
        flat: None,
        floor_bias: Vec::new(),
        tape_corners: Vec::new(),
        vertices,
        palette_index,
        normal: [0.0; 3],
        flags: VERTEX_FLAG_SPHERE,
        is_decal: false,
        visibility,
        sphere: true,
    }
}

/// An `OP_BLOCK` of `size` about `center` drawn as its screen square: the same tetrahedron
/// as [`sphere_polygon`] over `size`, flagged [`VERTEX_FLAG_BLOCK`], which the renderer draws
/// as the square of half-side `size`'s screen radius (`0xA405`, the block's `h`;
/// `research/playone-exe/sod-vm-screen-shapes.md#op_block-the-screen-square`). Not a sphere:
/// `sphere: false`, so it takes no list rank and no decal match.
pub(crate) fn block_polygon(
    center: [f32; 3],
    size: f32,
    ground_y_offset: f32,
    scale_factor: f32,
    palette_index: u8,
    visibility: VisibilityCondition,
) -> RawPolygon {
    RawPolygon {
        flags: VERTEX_FLAG_BLOCK,
        sphere: false,
        ..sphere_polygon(
            center,
            size,
            ground_y_offset,
            scale_factor,
            palette_index,
            visibility,
        )
    }
}

/// Outline vertices of an `OP_PERFDISK` disc. `PLAYONE` steps an ellipse's row spans
/// (`0xD11D`); with 64, the free ends of `LOCATION`'s ground disc land within a pixel of the
/// capture's, where 16 fell up to 3 px short
/// (`research/playone-exe/sod-vm-perfdisk.md#op_perfdisk-and-the-disc`).
pub(super) const DISC_SEGMENTS: usize = 64;

/// The vertex units `polygon` charges against [`VERTICES_PER_BYTE`]: its vertex count, or 4 for
/// a line or dot, which tessellation turns into a quad.
pub(super) fn vertex_units(polygon: &RawPolygon) -> usize {
    if polygon.vertices.len() < 3 {
        4
    } else {
        polygon.vertices.len()
    }
}

/// Builds an `OP_PERFDISK` disc: `DISC_SEGMENTS` vertices on a circle of `radius` about
/// `centre`, in the plane perpendicular to `normal`, emitted with both windings because
/// `PLAYONE` tests no facing (`0xA040`), and flagged [`VERTEX_FLAG_DISC`] for the renderer's
/// lens squeeze. `centre`, `normal` and `radius` are raw register units; the result is in
/// metres. A zero `normal` has no plane and yields nothing.
fn disc_polygons(
    centre: [f32; 3],
    normal: [f32; 3],
    radius: f32,
    ground_y_offset: i16,
    scale_factor: f32,
    palette_index: u8,
    visibility: VisibilityCondition,
) -> Vec<RawPolygon> {
    let len = (normal[0] * normal[0] + normal[1] * normal[1] + normal[2] * normal[2]).sqrt();
    if len < 1e-6 || radius <= 0.0 {
        return Vec::new();
    }
    let n = [normal[0] / len, normal[1] / len, normal[2] / len];
    let cross = |a: [f32; 3], b: [f32; 3]| {
        [
            a[1] * b[2] - a[2] * b[1],
            a[2] * b[0] - a[0] * b[2],
            a[0] * b[1] - a[1] * b[0],
        ]
    };
    // Any axis the normal is least aligned with gives a non-degenerate first basis vector.
    let helper = if n[0].abs() <= n[1].abs() && n[0].abs() <= n[2].abs() {
        [1.0, 0.0, 0.0]
    } else if n[1].abs() <= n[2].abs() {
        [0.0, 1.0, 0.0]
    } else {
        [0.0, 0.0, 1.0]
    };
    let u = cross(n, helper);
    let u_len = (u[0] * u[0] + u[1] * u[1] + u[2] * u[2]).sqrt();
    let u = [u[0] / u_len, u[1] / u_len, u[2] / u_len];
    let v = cross(n, u);
    // Counter-clockwise seen from `+n`, so its edge cross product points along `+n`.
    let ccw: Vec<[f32; 3]> = (0..DISC_SEGMENTS)
        .map(|i| {
            let angle = std::f32::consts::TAU * i as f32 / DISC_SEGMENTS as f32;
            let (s, c) = angle.sin_cos();
            metric_point(
                [
                    centre[0] + radius * (c * u[0] + s * v[0]),
                    centre[1] + radius * (c * u[1] + s * v[1]),
                    centre[2] + radius * (c * u[2] + s * v[2]),
                ],
                ground_y_offset,
                scale_factor,
            )
        })
        .collect();
    let mut cw = ccw.clone();
    cw.reverse();
    // The pipeline keeps clockwise faces; `normal` is the side the face looks toward, which
    // is opposite the edge cross product of a clockwise loop.
    [(cw, n), (ccw, [-n[0], -n[1], -n[2]])]
        .into_iter()
        .map(|(vertices, normal)| RawPolygon {
            vertex_shade: Vec::new(),
            vertex_normal: Vec::new(),
            ramp: None,
            flat: None,
            floor_bias: Vec::new(),
            tape_corners: Vec::new(),
            vertices,
            palette_index,
            normal,
            flags: VERTEX_FLAG_DISC,
            is_decal: false,
            visibility,
            sphere: false,
        })
        .collect()
}

/// Builds the line a `MOVETO`/`ZLINETO` segment or a two-vertex polygon draws, from `a` to `b`
/// in metres: one polygon of the two endpoints flagged [`VERTEX_FLAG_LINE`], which
/// tessellation turns into a quad the renderer draws one pixel wide at any distance
/// (`research/playone-exe/sod-vm-lines.md#polygons-of-two-vertices`). Its zero normal keeps it out
/// of decal matching. `None` when the endpoints coincide.
fn line_polygons(
    a: [f32; 3],
    b: [f32; 3],
    palette_index: u8,
    visibility: VisibilityCondition,
) -> Option<RawPolygon> {
    let d = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
    if (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt() < 1e-6 {
        return None;
    }
    Some(RawPolygon {
        vertex_shade: Vec::new(),
        vertex_normal: Vec::new(),
        ramp: None,
        flat: None,
        floor_bias: Vec::new(),
        tape_corners: Vec::new(),
        vertices: vec![a, b],
        palette_index,
        normal: [0.0; 3],
        flags: VERTEX_FLAG_LINE,
        is_decal: false,
        visibility,
        sphere: false,
    })
}

/// Builds the pixel an `OP_DOT` plots at `c` in metres: a [`VERTEX_FLAG_LINE`] polygon whose
/// two endpoints are both `c`, which the renderer draws as the one pixel under the point at any
/// distance, as `PLAYONE`'s handler `0xA3CD` plots one
/// (`research/playone-exe/sod-vm-lines.md#dots-dot`).
fn dot_polygon(c: [f32; 3], palette_index: u8, visibility: VisibilityCondition) -> RawPolygon {
    RawPolygon {
        vertex_shade: Vec::new(),
        vertex_normal: Vec::new(),
        ramp: None,
        flat: None,
        floor_bias: Vec::new(),
        tape_corners: Vec::new(),
        vertices: vec![c, c],
        palette_index,
        normal: [0.0; 3],
        flags: VERTEX_FLAG_LINE,
        is_decal: false,
        visibility,
        sphere: false,
    }
}

/// Computes the unit outward surface normal from a polygon vertex loop.
///
/// Attempts edge cross product from first three vertices, falling back to Newell's method.
#[must_use]
pub(crate) fn compute_polygon_normal(vertices: &[[f32; 3]]) -> [f32; 3] {
    // Edge cross product from first three vertices
    let &[v0, v1, v2, ..] = vertices else {
        return [0.0, 1.0, 0.0];
    };

    let e1 = [v1[0] - v0[0], v1[1] - v0[1], v1[2] - v0[2]];
    let e2 = [v2[0] - v0[0], v2[1] - v0[1], v2[2] - v0[2]];

    let c = [
        e1[1] * e2[2] - e1[2] * e2[1],
        e1[2] * e2[0] - e1[0] * e2[2],
        e1[0] * e2[1] - e1[1] * e2[0],
    ];
    let len = (c[0] * c[0] + c[1] * c[1] + c[2] * c[2]).sqrt();

    if len > 1e-12 {
        return [c[0] / len, c[1] / len, c[2] / len];
    }

    // Newell's method fallback for non-planar or collinear initial vertices
    let mut nx = 0.0f32;
    let mut ny = 0.0f32;
    let mut nz = 0.0f32;
    for (curr, nxt) in vertices.iter().zip(vertices.iter().cycle().skip(1)) {
        nx += (curr[1] - nxt[1]) * (curr[2] + nxt[2]);
        ny += (curr[2] - nxt[2]) * (curr[0] + nxt[0]);
        nz += (curr[0] - nxt[0]) * (curr[1] + nxt[1]);
    }

    let newell_len = (nx * nx + ny * ny + nz * nz).sqrt();
    if newell_len > 1e-12 {
        [nx / newell_len, ny / newell_len, nz / newell_len]
    } else {
        [0.0, 1.0, 0.0]
    }
}

/// The gate of an `OP_IFVIS` section: its operand is the byte offset of a facing flag.
///
/// `PLAYONE` (`0x9BCC`) runs the section while `work:0x7C68[flag]` is nonzero, which
/// `OP_REJ` (`0x9567`) sets when its face points at the eye. A flag this shape never set
/// holds whatever an earlier shape left there, so its section is drawn.
fn parse_visibility_condition(
    flag: u16,
    faces: &HashMap<u16, VisibilityCondition>,
) -> VisibilityCondition {
    faces
        .get(&flag)
        .copied()
        .unwrap_or(VisibilityCondition::Always)
}

/// The gate of an `OP_BVIS` section, which runs while the flag `OP_IFVIS` tests is clear
/// (`PLAYONE` `0x9BB3`): a face's gate turned to face away, its register verdict negated on
/// `tape`. A flag the shape never set stays ungated, as for `OP_IFVIS`.
fn facing_away(set: VisibilityCondition, tape: &mut TapeRecorder) -> VisibilityCondition {
    match set {
        VisibilityCondition::FacesEye {
            point,
            normal,
            replay,
        } => VisibilityCondition::FacesEye {
            point,
            normal: normal.map(|c| -c),
            replay: replay.and_then(|of| tape.away(of)),
        },
        other => other,
    }
}

/// A raw register point (rotation-centre origin included) in `[I1]` metres, converted as a
/// polygon vertex is.
fn metric_point(raw: [f32; 3], ground_y_offset: i16, scale_factor: f32) -> [f32; 3] {
    [
        raw[0] * scale_factor,
        (raw[1] + f32::from(ground_y_offset)) * scale_factor,
        raw[2] * scale_factor,
    ]
}

/// How a VM pass treats an opcode it cannot execute.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Policy {
    /// Fail the decode.
    Strict,
    /// Stop at the blocking opcode, keeping the geometry decoded so far.
    Lenient,
    /// Step over a blocking opcode whose width is known and log it; stop on one without
    /// a width.
    Census,
}

/// The VM's verdict on one opcode it cannot execute.
enum Blockage {
    /// Fail the decode.
    Fail(SodError),
    /// End the run and report the stop.
    Stop(SodStop),
    /// Log the stop and continue past the opcode's operands.
    StepOver(SodStop),
}

/// The one stop-or-step-over decision, shared by every blocking site.
///
/// `steppable` is true when the site knows how many operand words the opcode owns; only a
/// census run may then continue past it. Strict fails and lenient stops at any blockage.
fn blocked(
    policy: Policy,
    offset: usize,
    opcode: u16,
    reason: SodStopReason,
    steppable: bool,
) -> Blockage {
    let stop = SodStop {
        offset,
        opcode,
        reason,
    };
    match policy {
        Policy::Strict => Blockage::Fail(stop.into_error()),
        Policy::Census if steppable => Blockage::StepOver(stop),
        Policy::Lenient | Policy::Census => Blockage::Stop(stop),
    }
}

/// One `ROT*` instruction's opcode and bank operand (`work:0x810E + operand`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct RotUse {
    /// `OP_ROTX`, `OP_ROTY` or `OP_ROTZ`.
    pub opcode: u16,
    /// Byte offset into the angle bank.
    pub operand: u16,
}

/// What [`census_rotations`] found across a `.SOD` stream.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RotAudit {
    /// `SodHeader::header_flags` (bit 0 marks a view-facing shape).
    pub header_flags: u8,
    /// Distinct `(opcode, operand)` pairs reached, ascending by `(opcode, operand)`.
    pub rot_uses: Vec<RotUse>,
    /// First blocking opcode the walk stopped on, if any.
    pub stop: Option<SodStop>,
    /// Byte offset of the last `OP_RETURN`, or `None` if none ran.
    pub returned_at: Option<usize>,
}

impl RotAudit {
    /// Whether the shape header sets [`HEADER_FACES_VIEW`].
    #[must_use]
    pub const fn faces_view(&self) -> bool {
        self.header_flags & HEADER_FACES_VIEW != 0
    }
}

/// Everything one VM pass produced.
pub(crate) struct VmRun {
    /// The parsed 10-byte header.
    pub header: SodHeader,
    /// Polygons emitted before the stream ended, in draw order.
    pub polygons: Vec<RawPolygon>,
    /// The first blocking opcode the run stopped on.
    pub stop: Option<SodStop>,
    /// Blocking opcodes a census run stepped over, in stream order.
    pub stepped_over: Vec<SodStop>,
    /// Byte offset of the last `OP_RETURN` that ran; `None` when the stream ended without one.
    pub returned_at: Option<usize>,
    /// Images `OP_ANIMATE` drew before the stream ended, in stream order.
    pub sprites: Vec<ShapeSprite>,
    /// The bank operands the walk's `ROT*` and `BVGT` read, ascending and without repeats.
    pub bank_operands: Vec<u16>,
    /// Distinct `(opcode, operand)` pairs reached by `ROT*`, ascending and without repeats.
    pub rot_uses: Vec<RotUse>,
    /// The register program the walk's `REJ` faces read.
    pub register_tape: RegisterTape,
    /// Each `OP_SORT` the walk ran, in the order it ran: the polygon count when it ran, when
    /// its second branch began, and when its continuation began (`None` if never reached),
    /// with its flag's facing gate.
    pub sorts: Vec<(usize, Option<usize>, Option<usize>, VisibilityCondition)>,
}

/// One instruction a traced VM walk executed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TraceStep {
    /// Byte offset of the opcode word within the shape.
    pub offset: usize,
    /// The opcode word.
    pub opcode: u16,
    /// The operand words the VM consumed, in stream order.
    pub operands: Vec<u16>,
    /// Where execution continued when the instruction moved it (`GOTO`, `GOSUB`, a taken
    /// `BVGT`, a `RETURN` that resumes); `None` when it fell through.
    pub branch: Option<usize>,
}

impl TraceStep {
    /// The step for the instruction at `offset` whose operands end at `end`.
    fn new(data: &[u8], offset: usize, opcode: u16, end: usize, branch: Option<usize>) -> Self {
        let operands = data
            .get(offset.saturating_add(2)..end)
            .unwrap_or_default()
            .as_chunks::<2>()
            .0
            .iter()
            .map(|&w| u16::from_le_bytes(w))
            .collect();
        Self {
            offset,
            opcode,
            operands,
            branch,
        }
    }
}

/// Where one instruction sends the walk, read once it has run.
#[derive(Default)]
struct Flow {
    /// A branch that leaves the stream or spends the budget, or a polygon with fewer than
    /// two vertices: strict fails, lenient and census keep the geometry so far and report
    /// the stop.
    malformed: Option<SodStopReason>,
    /// Where a branch sends the walk, applied once the instruction is traced.
    jump: Option<usize>,
    /// Set by the instruction that ends the walk.
    halt: bool,
    /// A blocking opcode that ends the run with the geometry so far.
    stop: Option<SodStop>,
}

/// The state of one VM pass: the stream, the register bank, the drawing state and the
/// geometry emitted so far.
struct Vm<'a> {
    data: &'a [u8],
    r: ByteReader<'a>,
    policy: Policy,
    anchors: Option<&'a [AnchorPoint]>,
    light: [i64; 3],
    // The angle bank `ROT*` read (`work:0x810E + operand`).
    bank: AngleBank,
    // The rotation `ROT*` have post-multiplied into the draw matrix (`work:0x808A`) since the
    // walk began, in the raw frame; `None` while it is the identity.
    rel: Option<Mat3>,
    // `PUSHRELMAT` saves the matrix and the light, which `ROTZ` also turns.
    rel_stack: Vec<(Option<Mat3>, [i64; 3])>,
    bank_operands: Vec<u16>,
    rot_uses: Vec<RotUse>,
    walk_all_bvgt: bool,
    header: SodHeader,
    // 1024 3D vector registers per specification
    regs: WrapTable<[f32; 3], 1024>,
    // Each register's expected floor deficit in register units, and the current vertex's
    // (`ORIGIN_FLOOR` aside): what `PLAYONE`'s integer registers lose to the loaders, `INTV` and
    // `SHRV`.
    floors: WrapTable<f32, 1024>,
    cur_floor: f32,
    cur_vert: [f32; 3],
    cur_color: u8,
    // The ramp of a `cur_color` that came from a `SHADE*` opcode, and so already carries the
    // light; `None` for any other colour.
    cur_ramp: Option<[u8; 2]>,
    // Per-normal shade words (`PLAYONE` `work:0x7468`), indexed by byte offset / 2.
    shade_words: WrapTable<i32, 2048>,
    /// The raw stream normal `SHADES` dotted for each shade word, in the shape's raw frame;
    /// zero for a slot no `SHADES` wrote.
    shade_normals: WrapTable<[i16; 3], 2048>,
    // Line colour (`OP_LINECOL`); falls back to the fill colour until first set.
    line_color: Option<u8>,
    // Pen position in metres for `OP_MOVETO` / `OP_ZLINETO`.
    pen: [f32; 3],
    /// The pen's place among the register tape's corners.
    pen_corner: u32,
    polygons: Vec<RawPolygon>,
    stepped_over: Vec<SodStop>,
    returned_at: Option<usize>,
    sprites: Vec<ShapeSprite>,
    current_visibility: VisibilityCondition,
    visibility_scope_end: usize,
    // The gates of the sections the current one is nested in, innermost last, each with its
    // end. A polygon in a nested section takes the innermost gate only.
    outer_scopes: Vec<(VisibilityCondition, usize)>,
    // Facing flags (`PLAYONE` `work:0x7C68`) that `OP_REJ` writes and `OP_IFVIS` tests,
    // keyed by flag byte offset, each kept as the gate it opens.
    faces: HashMap<u16, VisibilityCondition>,
    // Where each pending `RETURN` resumes, with the `IFVIS` scope to restore there: a SORT
    // pushes its second branch and its continuation, a GOSUB the instruction after it.
    branch_resume: Vec<(usize, VisibilityCondition, usize)>,
    // Each SORT's (start, mid, end, gate) in polygons, and which pending resume sets which:
    // (branch_resume index, sort, true for the continuation).
    sorts: Vec<(usize, Option<usize>, Option<usize>, VisibilityCondition)>,
    sort_marks: Vec<(usize, usize, bool)>,
    // Rotation-centre origin (raw units) added to every emitted vertex, and its stack.
    relpos: [f32; 3],
    centre_stack: Vec<([f32; 3], f32)>,
    // The rotation-centre origin's expected floor deficit, as `floors`.
    relpos_floor: f32,
    // The register program for the `REJ` faces' per-draw verdicts.
    tape: TapeRecorder,
    // Branches taken (SORT pushes, GOTO, GOSUB); every target lies ahead except a GOTO or
    // GOSUB's, so this budget ends a malformed loop that emits no geometry (the polygon,
    // vertex and sprite-frame budgets end one that does).
    subs_run: usize,
    // Polygons the walk may hold: `POLYGONS_PER_BYTE` per byte of stream.
    polygon_budget: usize,
    // Vertex units the walk may hold: `VERTICES_PER_BYTE` per byte of stream.
    vertex_budget: usize,
    // Vertex units the polygons kept so far charge.
    vertices_held: usize,
    // Sprite frames the walk may keep: `SPRITE_FRAMES_PER_BYTE` per byte of stream.
    sprite_frame_budget: usize,
    // Sprite frames the sprites kept so far hold.
    sprite_frames_held: usize,
    flow: Flow,
}

impl<'a> Vm<'a> {
    /// A VM at the first opcode of `data`, its 10-byte header parsed.
    fn new(
        data: &'a [u8],
        policy: Policy,
        anchors: Option<&'a [AnchorPoint]>,
        light: ShadeLight,
        bank: AngleBank,
        walk_all_bvgt: bool,
    ) -> Result<Self, SodError> {
        let light = light.0.map(i64::from);
        if data.len() < 10 {
            return Err(SodError::UnexpectedEof {
                expected: 10,
                actual: data.len(),
            });
        }

        let mut r = ByteReader::new(data);
        let op_id = r.read_u16_le()?;
        if op_id != OP_ID {
            return Err(SodError::InvalidMagic {
                expected: OP_ID,
                actual: op_id,
            });
        }

        let bounding_size = r.read_u16_le()?;
        let ground_y_offset = r.read_i16_le()?;
        let flags_scale = r.read_u16_le()?;
        let collision_meta = r.read_u16_le()?;

        let scale_index = (flags_scale & 0xFF) as u8;
        let header_flags = (flags_scale >> 8) as u8;
        let scale_factor = compute_scale_factor(scale_index as usize);

        let header = SodHeader {
            bounding_size,
            ground_y_offset,
            scale_index,
            header_flags,
            scale_factor,
            collision_meta,
        };

        Ok(Self {
            data,
            r,
            policy,
            anchors,
            light,
            bank,
            rel: None,
            rel_stack: Vec::new(),
            bank_operands: Vec::new(),
            rot_uses: Vec::new(),
            walk_all_bvgt,
            header,
            regs: WrapTable([[0.0f32; 3]; 1024]),
            floors: WrapTable([0.0f32; 1024]),
            cur_floor: 0.0,
            cur_vert: [0.0f32; 3],
            cur_color: 0u8,
            cur_ramp: None,
            shade_words: WrapTable([0i32; 2048]),
            shade_normals: WrapTable([[0i16; 3]; 2048]),
            line_color: None,
            pen: [0.0f32; 3],
            pen_corner: NO_CORNER,
            polygons: Vec::new(),
            stepped_over: Vec::new(),
            returned_at: None,
            sprites: Vec::new(),
            current_visibility: VisibilityCondition::Always,
            visibility_scope_end: 0usize,
            outer_scopes: Vec::new(),
            faces: HashMap::new(),
            branch_resume: Vec::new(),
            sorts: Vec::new(),
            sort_marks: Vec::new(),
            relpos: [0.0f32; 3],
            centre_stack: Vec::new(),
            relpos_floor: 0.0,
            tape: TapeRecorder::default(),
            subs_run: 0usize,
            polygon_budget: data.len().saturating_mul(POLYGONS_PER_BYTE),
            vertex_budget: data.len().saturating_mul(VERTICES_PER_BYTE),
            vertices_held: 0usize,
            sprite_frame_budget: data.len().saturating_mul(SPRITE_FRAMES_PER_BYTE),
            sprite_frames_held: 0usize,
            flow: Flow::default(),
        })
    }

    /// Ends the pass, reporting `stop` as the blocking opcode it ended on.
    fn into_run(self, stop: Option<SodStop>) -> VmRun {
        VmRun {
            header: self.header,
            polygons: self.polygons,
            stop,
            stepped_over: self.stepped_over,
            returned_at: self.returned_at,
            sprites: self.sprites,
            bank_operands: self.bank_operands,
            rot_uses: self.rot_uses,
            register_tape: self.tape.finish(&self.header),
            sorts: self.sorts,
        }
    }

    /// Runs the stream to its end, a halt or a stop, tracing each instruction into `trace`.
    fn run(mut self, mut trace: Option<&mut Vec<TraceStep>>) -> Result<VmRun, SodError> {
        let total_len = self.data.len();

        while self.r.pos() < total_len {
            self.leave_sections();

            let opcode_end = self.r.pos().checked_add(2).ok_or(SodError::UnexpectedEof {
                expected: usize::MAX,
                actual: total_len,
            })?;
            if opcode_end > total_len {
                return Err(SodError::UnexpectedEof {
                    expected: opcode_end,
                    actual: total_len,
                });
            }

            let op_offset = self.r.pos();
            let opcode = self.r.read_u16_le()?;
            self.flow = Flow::default();

            self.execute(op_offset, opcode)?;
            let jump = self.flow.jump;
            if let Some(steps) = trace.as_deref_mut() {
                steps.push(TraceStep::new(
                    self.data,
                    op_offset,
                    opcode,
                    self.r.pos(),
                    jump,
                ));
            }
            if let Some(stop) = self.flow.stop.take() {
                return Ok(self.into_run(Some(stop)));
            }
            if let Some(target) = jump {
                self.r.set_pos(target);
            }
            if self.flow.halt {
                break;
            }
            if let Some(reason) = self.flow.malformed {
                match blocked(self.policy, op_offset, opcode, reason, false) {
                    Blockage::Fail(error) => return Err(error),
                    Blockage::Stop(stop) | Blockage::StepOver(stop) => {
                        return Ok(self.into_run(Some(stop)));
                    }
                }
            }
        }

        Ok(self.into_run(None))
    }

    /// Leaving a section restores the gate of the section around it, if any.
    fn leave_sections(&mut self) {
        while self.r.pos() >= self.visibility_scope_end
            && (self.current_visibility != VisibilityCondition::Always
                || !self.outer_scopes.is_empty())
        {
            (self.current_visibility, self.visibility_scope_end) = self
                .outer_scopes
                .pop()
                .unwrap_or((VisibilityCondition::Always, self.visibility_scope_end));
        }
    }

    /// Runs the instruction `opcode` at `op_offset`, its operands still unread.
    fn execute(&mut self, op_offset: usize, opcode: u16) -> Result<(), SodError> {
        let first_new = self.polygons.len();
        self.dispatch(op_offset, opcode)?;
        // A drawing opcode's polygons whose colour already carries the light
        // (`VERTEX_FLAG_PRESHADED`): a Gouraud polygon always, and a fill, line or dot in a
        // `SHADE*` colour. A pen line or dot in the `OP_LINECOL` colour is not.
        let preshaded = match opcode {
            OP_GVPOLY | OP_GVPOLY16 => true,
            OP_ZLINETO | OP_DOT => self.line_color.is_none() && self.cur_ramp.is_some(),
            OP_POLYZ | OP_PERFDISK | OP_SPHERE | OP_BLOCK => self.cur_ramp.is_some(),
            _ => false,
        };
        if preshaded {
            for polygon in self.polygons.iter_mut().skip(first_new) {
                polygon.flags |= VERTEX_FLAG_PRESHADED;
                if opcode == OP_POLYZ {
                    polygon.ramp = self.cur_ramp;
                }
            }
        }
        // One instruction adds at most 2 polygons (`OP_PERFDISK`, 128 vertices) or the
        // vertices its own operand words name (`POLYZ`, `GVPOLY`), so the overshoot is bounded.
        // Keep the longest prefix of its polygons that fits both budgets.
        let (polygon_budget, vertex_budget) = (self.polygon_budget, self.vertex_budget);
        let mut held = self.vertices_held;
        let mut keep = first_new;
        for polygon in self.polygons.iter().skip(first_new) {
            let Some(next) = held.checked_add(vertex_units(polygon)) else {
                break;
            };
            if keep >= polygon_budget || next > vertex_budget {
                break;
            }
            held = next;
            keep = keep.saturating_add(1);
        }
        self.vertices_held = held;
        if keep < self.polygons.len() {
            self.polygons.truncate(keep);
            self.flow.malformed = Some(SodStopReason::MalformedBranch);
        }
        Ok(())
    }

    /// [`Self::execute`]'s instruction dispatch.
    fn dispatch(&mut self, op_offset: usize, opcode: u16) -> Result<(), SodError> {
        match opcode {
            OP_CLRV | OP_GETV | OP_PUTV | OP_INTV | OP_ADDV | OP_SUBV | OP_NEGV | OP_SHLV
            | OP_SHRV => self.vertex_arith(opcode)?,
            OP_IPG => self.generate()?,
            OP_VECTORS => self.load_vectors()?,
            OP_COLOR => {
                self.cur_color = (self.r.read_u16_le()? & 0xFF) as u8;
                self.cur_ramp = None;
            }
            OP_LINECOL => {
                // [Hypothesis] one word: line colour index, as OP_COLOR is for fills.
                self.line_color = Some((self.r.read_u16_le()? & 0xFF) as u8);
            }
            OP_MOVETO | OP_ZLINETO | OP_DOT => self.pen_op(opcode)?,
            OP_POLYZ => self.polyz(op_offset)?,
            OP_GVPOLY | OP_GVPOLY16 => self.gvpoly(op_offset, opcode)?,
            OP_IFVIS | OP_BVIS | OP_BZLT => self.gated_section(op_offset, opcode)?,
            OP_SORT => self.sort(op_offset)?,
            OP_PUSHCENTRE | OP_POPCENTRE | OP_MOVECENTRE => self.centre_op(opcode)?,
            OP_GOTO | OP_GOSUB => self.goto(opcode)?,
            OP_ID => {
                // `OP_ID`: secondary ID sentinel in stream; safely ignored.
            }
            OP_PUSHRELMAT => self.rel_stack.push((self.rel, self.light)),
            OP_POPRELMAT => {
                // `0xA9B8` pops whatever is on the stack; an unmatched pop keeps the frame.
                if let Some((rel, light)) = self.rel_stack.pop() {
                    self.rel = rel;
                    self.light = light;
                }
            }
            OP_ROTX | OP_ROTY | OP_ROTZ => self.rotate(opcode)?,
            OP_BVGT => self.bvgt()?,
            OP_PERFDISK => self.perfdisk()?,
            OP_VEC => {
                self.r.read_u16_le()?;
                self.r.read_u16_le()?;
                self.r.read_u16_le()?;
            }
            OP_ANIMATE => self.animate()?,
            OP_SPHERE => self.sphere()?,
            OP_BLOCK => self.block()?,
            OP_PERS => {
                self.r.read_u16_le()?;
                self.r.read_u16_le()?;
            }
            OP_REJ | OP_REJ2D | OP_REJVEC => self.reject(opcode)?,
            OP_TAP => self.tap(op_offset, opcode)?,
            OP_SHADES => self.shades()?,
            OP_SHADE1 | OP_SHADE2 | OP_SHADE16 | OP_SHADE216 => self.shade(opcode)?,
            OP_RETURN => self.return_op(op_offset),
            _ => self.unknown_opcode(op_offset, opcode)?,
        }
        Ok(())
    }

    /// Reads a register-offset operand and returns that register's index.
    fn read_reg_index(&mut self) -> Result<usize, SodError> {
        let reg_off = self.r.read_u16_le()?;
        Ok(((reg_off / 12) & 1023) as usize)
    }

    /// Stores a loaded point in register `reg_idx` (modulo 1024) with the loader's expected
    /// floor deficit `floor`, in register units.
    fn load_reg(&mut self, reg_idx: usize, value: [f32; 3], floor: f32) {
        self.regs.set(reg_idx & 1023, value);
        self.floors.set(reg_idx & 1023, floor);
    }

    /// The expected floor deficit of register `reg_idx`'s point as a polygon draws it, in
    /// register units: the register's own, the rotation centre's and the object origin's.
    fn point_floor(&self, reg_idx: usize) -> f32 {
        self.floors.get(reg_idx) + self.relpos_floor + ORIGIN_FLOOR
    }

    /// Register `reg_idx` with the rotation-centre origin added, in `[I1]` metres.
    fn metric_vertex(&self, reg_idx: usize) -> [f32; 3] {
        metric_point(
            add3(self.regs.get(reg_idx), self.relpos),
            self.header.ground_y_offset,
            self.header.scale_factor,
        )
    }

    /// The current vertex register: load, store and arithmetic against the bank.
    fn vertex_arith(&mut self, opcode: u16) -> Result<(), SodError> {
        match opcode {
            OP_CLRV => {
                self.cur_vert = [0.0, 0.0, 0.0];
                self.cur_floor = 0.0;
                self.tape.clear();
            }
            OP_GETV => {
                let reg_idx = self.read_reg_index()?;
                self.tape.get(reg_idx);
                self.cur_vert = self.regs.get(reg_idx);
                self.cur_floor = self.floors.get(reg_idx);
            }
            OP_PUTV => {
                let reg_idx = self.read_reg_index()?;
                self.tape.put(reg_idx);
                self.regs.set(reg_idx, self.cur_vert);
                self.floors.set(reg_idx, self.cur_floor);
            }
            OP_INTV => {
                let reg_idx = self.read_reg_index()?;
                self.tape.combine(TapeStep::Mid, reg_idx);
                let target = self.regs.get(reg_idx);
                let cur = self.cur_vert;
                self.cur_vert = [
                    f32::midpoint(cur[0], target[0]),
                    f32::midpoint(cur[1], target[1]),
                    f32::midpoint(cur[2], target[2]),
                ];
                // `floor((cur + reg) / 2)` drops half a unit when the sum is odd.
                self.cur_floor = f32::midpoint(self.cur_floor, self.floors.get(reg_idx)) + 0.25;
            }
            OP_ADDV => {
                let reg_idx = self.read_reg_index()?;
                self.tape.combine(TapeStep::Add, reg_idx);
                let target = self.regs.get(reg_idx);
                let cur = self.cur_vert;
                self.cur_vert = [cur[0] + target[0], cur[1] + target[1], cur[2] + target[2]];
                self.cur_floor += self.floors.get(reg_idx);
            }
            OP_SUBV => {
                let reg_idx = self.read_reg_index()?;
                self.tape.combine(TapeStep::Sub, reg_idx);
                let target = self.regs.get(reg_idx);
                let cur = self.cur_vert;
                self.cur_vert = [cur[0] - target[0], cur[1] - target[1], cur[2] - target[2]];
                self.cur_floor -= self.floors.get(reg_idx);
            }
            OP_NEGV => {
                self.tape.unary(TapeStep::Neg);
                let cur = self.cur_vert;
                self.cur_vert = [-cur[0], -cur[1], -cur[2]];
                self.cur_floor = -self.cur_floor;
            }
            OP_SHLV => {
                let shift = self.r.read_u16_le()?;
                let s = u32::from(shift) & 31;
                self.tape
                    .unary(TapeStep::Shl(u8::try_from(shift & 31).unwrap_or(0)));
                self.cur_vert = shift_vertex(self.cur_vert, |c| c.wrapping_shl(s));
                self.cur_floor *= 2.0f32.powi(s.cast_signed());
            }
            _ => {
                // `OP_SHRV`
                let shift = self.r.read_u16_le()?;
                let s = u32::from(shift) & 31;
                self.tape
                    .unary(TapeStep::Shr(u8::try_from(shift & 31).unwrap_or(0)));
                self.cur_vert = shift_vertex(self.cur_vert, |c| c.wrapping_shr(s));
                // An arithmetic shift floors: it drops `(1 - 2^-s) / 2` units on average.
                let kept = 0.5f32.powi(s.cast_signed());
                self.cur_floor = self.cur_floor * kept + (1.0 - kept) / 2.0;
            }
        }
        Ok(())
    }

    /// `OP_IPG`: a procedural generator that fills registers.
    fn generate(&mut self) -> Result<(), SodError> {
        let ipg_type = self.r.read_u16_le()?;
        match ipg_type {
            0 => {
                // Cube
                let (wx, wy, wz) = (
                    self.r.read_i16_le()?,
                    self.r.read_i16_le()?,
                    self.r.read_i16_le()?,
                );
                let (dx, dy, dz) = (f32::from(wx), f32::from(wy), f32::from(wz));
                let start_reg = self.read_reg_index()?;

                // Raw corners, as `0xB275` writes them; `load` turns each into the model frame.
                let corners = [
                    [dx, dy, -dz],
                    [dx, dy, dz],
                    [-dx, dy, dz],
                    [-dx, dy, -dz],
                    [dx, -dy, -dz],
                    [dx, -dy, dz],
                    [-dx, -dy, dz],
                    [-dx, -dy, -dz],
                ];
                // `0xB275` floors corners 0..3 and stores corners 4..7 as their negations.
                let f = LOADED_FLOOR;
                self.load_run(start_reg, &corners, &[f, f, f, f, -f, -f, -f, -f]);
                // `0xB275` computes corners 0..3 and stores 4, 5, 6 and 7 as the negations of
                // 2, 3, 0 and 1 (`research/playone-exe/sod-vm-generators.md`).
                let replayable = self.rel.is_none();
                let nz = wz.wrapping_neg();
                let nx = wx.wrapping_neg();
                for (i, raw) in [[wx, wy, nz], [wx, wy, wz], [nx, wy, wz], [nx, wy, nz]]
                    .into_iter()
                    .enumerate()
                {
                    self.tape.load(start_reg.wrapping_add(i), raw, replayable);
                }
                for (i, of) in [(4usize, 2usize), (5, 3), (6, 0), (7, 1)] {
                    self.tape
                        .negate(start_reg.wrapping_add(i), start_reg.wrapping_add(of));
                }
            }
            2 => {
                // Ground quad: `0xB41E` stores raw `(+dx, 0, -dz)`, `(+dx, 0, +dz)`,
                // `(-dx, 0, +dz)`, `(-dx, 0, -dz)`, turned half a turn about z.
                let (wx, wz) = (self.r.read_i16_le()?, self.r.read_i16_le()?);
                let (dx, dz) = (f32::from(wx), f32::from(wz));
                let start_reg = self.read_reg_index()?;

                // y is -0.0 so that the turn stores +0.0, as the quad always has.
                let corners = [
                    [dx, -0.0, -dz],
                    [dx, -0.0, dz],
                    [-dx, -0.0, dz],
                    [-dx, -0.0, -dz],
                ];
                // `0xB41E` floors corners 0 and 1 and stores 2 and 3 as their negations.
                let f = LOADED_FLOOR;
                self.load_run(start_reg, &corners, &[f, f, -f, -f]);
                let replayable = self.rel.is_none();
                self.tape.ground_quad(start_reg, wx, wz, replayable);
            }
            8 => {
                // Vertical quad: `0xB4B5` stores raw `(+dx, +dy, 0)`, `(-dx, +dy, 0)`,
                // `(-dx, -dy, 0)`, `(+dx, -dy, 0)`, turned half a turn about z.
                let dx = f32::from(self.r.read_i16_le()?);
                let dy = f32::from(self.r.read_i16_le()?);
                let start_reg = self.read_reg_index()?;

                let corners = [
                    [dx, dy, 0.0],
                    [-dx, dy, 0.0],
                    [-dx, -dy, 0.0],
                    [dx, -dy, 0.0],
                ];
                // `0xB4B5` floors corners 0 and 3 and stores 2 and 1 as their negations.
                let f = LOADED_FLOOR;
                self.load_run(start_reg, &corners, &[f, -f, -f, f]);
                self.unmodelled_run(start_reg, corners.len());
            }
            4 => {
                // Object bucket (`0xB54C`): one word, the offset of a pending-object
                // list at `DGROUP:0x2346` drawn through `0x1B75`; no register written.
                // Skipping two words swallowed the following `RETURN` and
                // exposed that return word as a bogus opcode (`0x0002`).
                self.r.read_u16_le()?;
            }
            6 => {
                // Streamer (`0xB58D`): no stream operand. It writes registers 4..=10
                // from the tick and leftover CPU registers, which are not modelled.
                self.unmodelled_run(4, 7);
            }
            _ => {
                // Unrecognized IPG type arguments skipped safely
                self.r.read_u16_le()?;
                self.r.read_u16_le()?;
            }
        }
        Ok(())
    }

    /// `OP_VECTORS`: loads a run of registers from the stream.
    fn load_vectors(&mut self) -> Result<(), SodError> {
        let count = self.r.read_u16_le()?;
        let start_reg = self.read_reg_index()?;

        for i in 0..count {
            let raw = [
                self.r.read_i16_le()?,
                self.r.read_i16_le()?,
                self.r.read_i16_le()?,
            ];
            self.tape
                .load(start_reg.wrapping_add(i as usize), raw, self.rel.is_none());
            let [vx, vy, vz] = raw.map(f32::from);
            // Turned half a turn about z, as the `OP_IPG` cube and `TAP` are: `PLAYONE`
            // stores both loaders in one raw frame (`0x9C51`, `0xB275`).
            // Register numbers wrap modulo 1024, as `PLAYONE` masks them.
            self.load_reg(
                start_reg.wrapping_add(i as usize),
                self.load([vx, vy, vz]),
                LOADED_FLOOR,
            );
        }
        Ok(())
    }

    /// A raw stream vector as the vertex loaders store it: through the draw matrix's
    /// `ROT*` part, then turned half a turn about z into the model frame, `(−x, −y, z)`.
    fn load(&self, raw: [f32; 3]) -> [f32; 3] {
        let [x, y, z] = self.rel.as_ref().map_or(raw, |m| apply3(m, raw));
        [-x, -y, z]
    }

    /// A raw `SHADES` normal turned into the model frame as [`Self::load`] turns a vertex,
    /// of unit length; zero for a zero normal.
    fn model_normal(&self, raw: [i16; 3]) -> [f32; 3] {
        let [x, y, z] = self.load(raw.map(f32::from));
        let len = (x * x + y * y + z * z).sqrt();
        if len > 0.0 {
            [x / len, y / len, z / len]
        } else {
            [0.0; 3]
        }
    }

    /// Marks `count` registers from `start_reg` as written by a load the register tape cannot
    /// replay.
    fn unmodelled_run(&mut self, start_reg: usize, count: usize) {
        for i in 0..count {
            self.tape.unmodelled(start_reg.wrapping_add(i));
        }
    }

    /// Loads `raw` vectors into consecutive registers from `start_reg`, as [`Self::load`] does,
    /// each with its corner's floor deficit from `floors`.
    fn load_run(&mut self, start_reg: usize, raw: &[[f32; 3]], floors: &[f32]) {
        for (i, (&v, &floor)) in raw.iter().zip(floors).enumerate() {
            let loaded = self.load(v);
            self.load_reg(start_reg.wrapping_add(i), loaded, floor);
        }
    }

    /// `OP_ROTX`, `OP_ROTY` and `OP_ROTZ`: turn the parts loaded after it by the bank word
    /// the operand names, skipped when the word is 0 (`0xA80F`, `0xA8FB`, `0xA90F`).
    fn rotate(&mut self, opcode: u16) -> Result<(), SodError> {
        let operand = self.r.read_u16_le()?;
        if let Err(at) = self.bank_operands.binary_search(&operand) {
            self.bank_operands.insert(at, operand);
        }
        let use_ = RotUse { opcode, operand };
        if let Err(at) = self.rot_uses.binary_search(&use_) {
            self.rot_uses.insert(at, use_);
        }
        let angle = self.bank.word(operand);
        if angle == 0 {
            return Ok(());
        }
        let axis = match opcode {
            OP_ROTX => RotAxis::X,
            OP_ROTY => RotAxis::Y,
            _ => RotAxis::Z,
        };
        let turn = rotation(axis, angle);
        self.rel = Some(self.rel.as_ref().map_or(turn, |m| mul3(m, &turn)));
        if axis == RotAxis::Z {
            self.light = rotz_light(self.light, angle);
        }
        Ok(())
    }

    /// `OP_MOVETO`, `OP_ZLINETO` and `OP_DOT`: the pen and the lines and dots it draws.
    fn pen_op(&mut self, opcode: u16) -> Result<(), SodError> {
        // One word: a register's byte offset (`/12` = register), read in PLAYONE for each.
        let reg_idx = self.read_reg_index()?;
        let p = self.metric_vertex(reg_idx);
        let color = self.line_color.unwrap_or(self.cur_color);
        let corner = self.tape.corner(reg_idx);
        match opcode {
            OP_ZLINETO => {
                let tape_corners = vec![self.pen_corner, corner];
                self.polygons.extend(
                    line_polygons(self.pen, p, color, self.current_visibility).map(|line| {
                        RawPolygon {
                            tape_corners,
                            ..line
                        }
                    }),
                );
                (self.pen, self.pen_corner) = (p, corner);
            }
            OP_DOT => self.polygons.push(RawPolygon {
                tape_corners: vec![corner; 2],
                ..dot_polygon(p, color, self.current_visibility)
            }),
            _ => (self.pen, self.pen_corner) = (p, corner),
        }
        Ok(())
    }

    /// `OP_POLYZ`: a flat-coloured polygon of register vertices.
    fn polyz(&mut self, op_offset: usize) -> Result<(), SodError> {
        let count = self.r.read_u16_le()?;
        if count < 2 {
            if self.policy == Policy::Strict {
                return Err(SodError::MalformedPolygon {
                    reason: format!("OP_POLYZ with count {count} < 2 at offset 0x{op_offset:04X}"),
                });
            }
            self.flow.malformed = Some(SodStopReason::MalformedPolygon);
            return Ok(());
        }

        let mut poly_verts = Vec::with_capacity(count as usize);
        let mut floor_bias = Vec::with_capacity(count as usize);
        let mut tape_corners = Vec::with_capacity(count as usize);
        for _ in 0..count {
            let reg_idx = self.read_reg_index()?;
            // Convert to metric coordinates per Invariant [I1]
            poly_verts.push(self.metric_vertex(reg_idx));
            floor_bias.push(self.point_floor(reg_idx));
            tape_corners.push(self.tape.corner(reg_idx));
        }

        if let [a, b] = poly_verts[..] {
            // PLAYONE draws two vertices as a thin line, not an error
            // (`research/playone-exe/sod-vm-lines.md#polygons-of-two-vertices`).
            self.polygons.extend(
                line_polygons(a, b, self.cur_color, self.current_visibility).map(|line| {
                    RawPolygon {
                        tape_corners,
                        ..line
                    }
                }),
            );
        } else {
            let norm = compute_polygon_normal(&poly_verts);
            self.polygons.push(RawPolygon {
                vertex_shade: Vec::new(),
                vertex_normal: Vec::new(),
                ramp: None,
                flat: None,
                floor_bias,
                tape_corners,
                vertices: poly_verts,
                palette_index: self.cur_color,
                normal: norm,
                flags: 0,
                is_decal: false,
                visibility: self.current_visibility,
                sphere: false,
            });
        }
        Ok(())
    }

    /// `OP_GVPOLY` and `OP_GVPOLY16`: a polygon shaded per vertex from the shade words.
    fn gvpoly(&mut self, op_offset: usize, opcode: u16) -> Result<(), SodError> {
        let count = self.r.read_u16_le()?;
        if count < 2 {
            if self.policy == Policy::Strict {
                return Err(SodError::MalformedPolygon {
                    reason: format!("GVPOLY with count {count} < 2 at offset 0x{op_offset:04X}"),
                });
            }
            self.flow.malformed = Some(SodStopReason::MalformedPolygon);
            return Ok(());
        }

        let mut reg_indices = Vec::with_capacity(count as usize);
        for _ in 0..count {
            reg_indices.push(self.read_reg_index()?);
        }

        // The word after the register list is `(ramp_base << 8) | count` (`0x1004`
        // is a four-vertex polygon on the red ramp), not a normal register; one
        // shade offset per vertex follows, each a byte offset into the `SHADES` words.
        let ramp = self.r.read_u16_le()?;
        let mut vertex_shades = Vec::with_capacity(count as usize);
        for _ in 0..count {
            vertex_shades.push(usize::from(self.r.read_u16_le()?));
        }

        let mut poly_verts = Vec::with_capacity(count as usize);
        for &r_idx in &reg_indices {
            poly_verts.push(self.metric_vertex(r_idx));
        }
        let floor_bias = reg_indices.iter().map(|&r| self.point_floor(r)).collect();
        let tape_corners = reg_indices.iter().map(|&r| self.tape.corner(r)).collect();

        // Each vertex gets its own 8.8 shade, index and fraction, which the renderer
        // interpolates in screen space as the filler `0x75DB` does (`research/playone-exe/
        // terrain-shade.md` sections 5-6). The mean level is the polygon's own index, which
        // decal detection compares.
        let base = i32::from((ramp >> 8) as u8);
        let sixteen = opcode == OP_GVPOLY16;
        let words: Vec<i32> = vertex_shades
            .iter()
            .map(|&off| {
                let s = self.shade_words.get((off / 2) & 2047);
                if sixteen { s >> 1 } else { s }
            })
            .collect();
        let levels: Vec<i32> = words.iter().map(|&s| gouraud_level(s)).collect();
        let level_sum: i32 = levels.iter().sum();
        let level = level_sum
            .checked_div(i32::try_from(vertex_shades.len()).unwrap_or(1))
            .unwrap_or(0);
        #[expect(clippy::cast_sign_loss, reason = "clamped to the palette's 0..=255")]
        let palette_index = shade_colour(base, level).clamp(0, 255) as u8;

        #[expect(clippy::cast_sign_loss, reason = "clamped to the palette's 0..=255")]
        let flat = words
            .first()
            .map(|&s| clipped_colour(base, s, sixteen).clamp(0, 255) as u8);
        let vertex_shade: Vec<u16> = words
            .iter()
            .zip(&levels)
            .map(|(&s, &l)| shade_value(s, base, l))
            .collect();
        // The normal each vertex's shade was lit by, turned into the model frame as its
        // position was; the modern look's highlight follows it.
        let vertex_normal: Vec<[f32; 3]> = vertex_shades
            .iter()
            .map(|&off| self.model_normal(self.shade_normals.get((off / 2) & 2047)))
            .collect();
        if let [a, b] = poly_verts[..] {
            // Two vertices are a thin line in PLAYONE (`0x75DB` spans are inclusive);
            // one colour, the mean level, stands for its shade.
            self.polygons.extend(
                line_polygons(a, b, palette_index, self.current_visibility).map(|line| {
                    RawPolygon {
                        tape_corners,
                        ..line
                    }
                }),
            );
        } else {
            self.polygons.push(RawPolygon {
                vertex_shade,
                vertex_normal,
                ramp: Some(ramp_ends(
                    base,
                    gouraud_level(if sixteen { 0x1FFF } else { 0x3FFF }),
                )),
                floor_bias,
                tape_corners,
                flat,
                normal: compute_polygon_normal(&poly_verts),
                vertices: poly_verts,
                palette_index,
                flags: 0,
                is_decal: false,
                visibility: self.current_visibility,
                sphere: false,
            });
        }
        Ok(())
    }

    /// `OP_IFVIS`, `OP_BVIS` and `OP_BZLT`: open a section gated on a visibility condition.
    fn gated_section(&mut self, op_offset: usize, opcode: u16) -> Result<(), SodError> {
        // A gated section. PLAYONE skips it by adding the size word to that word's own
        // address (`add si, [es:si]` at `0x9BBE`, `0x9BD7` and `0x9BFB`), so it ends
        // `size` bytes from the size word.
        let gate = if opcode == OP_BZLT {
            let reg_idx = self.read_reg_index()?;
            let val = self.r.read_i16_le()?;
            VisibilityCondition::BeyondDepth {
                point: self.metric_vertex(reg_idx),
                depth: f32::from(val) * self.header.scale_factor,
            }
        } else {
            let set = parse_visibility_condition(self.r.read_u16_le()?, &self.faces);
            if opcode == OP_BVIS {
                facing_away(set, &mut self.tape)
            } else {
                set
            }
        };
        let size_at = self.r.pos();
        let size = usize::from(self.r.read_u16_le()?);
        let total_len = self.data.len();
        if let Some(scope_end) = size_at.checked_add(size).filter(|&end| end <= total_len) {
            if op_offset < self.visibility_scope_end {
                self.outer_scopes
                    .push((self.current_visibility, self.visibility_scope_end));
            }
            self.current_visibility = gate;
            self.visibility_scope_end = scope_end;
        } else {
            // The section runs past EOF: a truncated stream, which fails in every mode
            // (`decode_sod`'s contract), not a stop the caller could mistake for a whole shape.
            return Err(SodError::UnexpectedEof {
                expected: size_at.saturating_add(size),
                actual: total_len,
            });
        }
        Ok(())
    }

    /// `OP_SORT`: queue two branches to run in turn.
    fn sort(&mut self, op_offset: usize) -> Result<(), SodError> {
        // `siobj.cpp` `case 0x18c`: the three words are byte offsets from the
        // opcode; the branch after the operands runs first, the second branch is at
        // `op + 4 + second`, and the stream continues at `op + 2 + first`. Targets
        // must lie ahead; a SORT re-entered through a loop spends the branch budget.
        let first = usize::from(self.r.read_u16_le()?);
        let second = usize::from(self.r.read_u16_le()?);
        let flag = self.r.read_u16_le()?;
        let pos = self.r.pos();
        let total_len = self.data.len();
        let target = |skip: usize, delta: usize| {
            op_offset
                .checked_add(skip)
                .and_then(|p| p.checked_add(delta))
                .filter(|&at| at > pos && at < total_len)
        };
        if let (Some(second_at), Some(after_at)) = (target(4, second), target(2, first)) {
            // A counter: the branch below stops the stream once it passes MAX_BRANCHES.
            self.subs_run = self.subs_run.saturating_add(1);
            if self.subs_run > MAX_BRANCHES {
                self.flow.malformed = Some(SodStopReason::MalformedBranch);
            } else {
                let scope = (self.current_visibility, self.visibility_scope_end);
                // A mark names the pending resume whose RETURN ends a branch: the second
                // branch's sets `mid`, the continuation's sets `end`.
                let at = self.sorts.len();
                let gate = parse_visibility_condition(flag, &self.faces);
                self.sorts.push((self.polygons.len(), None, None, gate));
                self.sort_marks.push((self.branch_resume.len(), at, true));
                self.sort_marks
                    .push((self.branch_resume.len().saturating_add(1), at, false));
                self.branch_resume.push((after_at, scope.0, scope.1));
                self.branch_resume.push((second_at, scope.0, scope.1));
            }
        }
        Ok(())
    }

    /// `OP_PUSHCENTRE`, `OP_POPCENTRE` and `OP_MOVECENTRE`: the rotation-centre origin.
    fn centre_op(&mut self, opcode: u16) -> Result<(), SodError> {
        match opcode {
            OP_PUSHCENTRE => {
                self.tape.push_centre();
                self.centre_stack.push((self.relpos, self.relpos_floor));
            }
            OP_POPCENTRE => {
                self.tape.pop_centre();
                if let Some((c, floor)) = self.centre_stack.pop() {
                    self.relpos = c;
                    self.relpos_floor = floor;
                }
            }
            _ => {
                // `OP_MOVECENTRE`
                let reg_idx = self.read_reg_index()?;
                self.tape.move_centre(reg_idx);
                self.relpos = add3(self.relpos, self.regs.get(reg_idx));
                self.relpos_floor += self.floors.get(reg_idx);
            }
        }
        Ok(())
    }

    /// `OP_GOTO` and `OP_GOSUB`: a signed jump, with a resume point for `GOSUB`.
    fn goto(&mut self, opcode: u16) -> Result<(), SodError> {
        // Target = address of the operand word + signed byte offset (`siobj.cpp`).
        let operand_at = self.r.pos();
        let rel = self.r.read_i16_le()?;
        let target = operand_at
            .checked_add_signed(isize::from(rel))
            .filter(|target| (10..self.data.len()).contains(target));
        // A counter: the branch below stops the stream once it passes MAX_BRANCHES.
        self.subs_run = self.subs_run.saturating_add(1);
        if let Some(target) = target
            && self.subs_run <= MAX_BRANCHES
        {
            // A forward `GOTO` ending a facing-gated section is the shape assembler's
            // `ifvis … ifnot … ifend`: `PLAYONE` takes it only after running the section, and
            // skips the section straight onto the bytes it jumps over, so those bytes are the
            // else branch, drawn under the opposite gate (`research/formats/sod-opcodes.md`
            // § 2.5). An ungated section (a flag no `OP_REJ` set) and a `BZLT` section keep the
            // jump; a `RETURN` inside the else bytes ends the walk before the jump target, and an
            // inner section ending with its outer one gets only the inner gate's opposite.
            if opcode == OP_GOTO
                && self.r.pos() == self.visibility_scope_end
                && target > self.visibility_scope_end
                && matches!(
                    self.current_visibility,
                    VisibilityCondition::FacesEye { .. }
                )
            {
                self.current_visibility = facing_away(self.current_visibility, &mut self.tape);
                self.visibility_scope_end = target;
                return Ok(());
            }
            if opcode == OP_GOSUB {
                self.branch_resume.push((
                    self.r.pos(),
                    self.current_visibility,
                    self.visibility_scope_end,
                ));
            }
            self.flow.jump = Some(target);
        } else {
            self.flow.malformed = Some(SodStopReason::MalformedBranch);
        }
        Ok(())
    }

    /// `OP_BVGT`: branch by `rel` when `bank[var] >= val` (unsigned; `PLAYONE` `0x9C23`).
    fn bvgt(&mut self) -> Result<(), SodError> {
        let var = self.r.read_u16_le()?;
        let val = self.r.read_u16_le()?;
        let operand_at = self.r.pos();
        let rel = self.r.read_u16_le()?;
        let target = operand_at
            .checked_add(usize::from(rel))
            .filter(|&target| target < self.data.len());
        if self.walk_all_bvgt {
            if let Some(target) = target {
                self.subs_run = self.subs_run.saturating_add(1);
                if self.subs_run > MAX_BRANCHES {
                    self.flow.malformed = Some(SodStopReason::MalformedBranch);
                } else {
                    self.branch_resume.push((
                        target,
                        self.current_visibility,
                        self.visibility_scope_end,
                    ));
                }
            } else {
                self.flow.malformed = Some(SodStopReason::MalformedBranch);
            }
            return Ok(());
        }
        if let Err(at) = self.bank_operands.binary_search(&var) {
            self.bank_operands.insert(at, var);
        }
        if self.bank.word(var) >= val {
            match target {
                Some(target) => self.flow.jump = Some(target),
                None => self.flow.malformed = Some(SodStopReason::MalformedBranch),
            }
        }
        Ok(())
    }

    /// `OP_PERFDISK`: a filled disc.
    fn perfdisk(&mut self) -> Result<(), SodError> {
        // `0xA040`: a filled disc of `radius` about `regs[centre]`, its plane
        // perpendicular to `regs[centre] - regs[axis]`, drawn from both sides.
        let centre_idx = self.read_reg_index()?;
        let radius = f32::from(self.r.read_u16_le()?);
        let axis_idx = self.read_reg_index()?;
        let centre_reg = self.regs.get(centre_idx);
        let axis_reg = self.regs.get(axis_idx);
        self.polygons.extend(disc_polygons(
            add3(centre_reg, self.relpos),
            [
                centre_reg[0] - axis_reg[0],
                centre_reg[1] - axis_reg[1],
                centre_reg[2] - axis_reg[2],
            ],
            radius,
            self.header.ground_y_offset,
            self.header.scale_factor,
            self.cur_color,
            self.current_visibility,
        ));
        Ok(())
    }

    /// `OP_ANIMATE`: an image drawn at a register's projected point.
    fn animate(&mut self) -> Result<(), SodError> {
        // `0xA9DC`: a square `(size * work:0x8070 >> 8) / depth` pixels across, the
        // screen radius `OP_SPHERE` gives a sphere of radius `size`, centred on the
        // register's projected point. Frame `(count * bank word) >> 16` of the id
        // table, the word at `work:0x810E + selector`; skipped in the shadow pass.
        let reg_idx = self.read_reg_index()?;
        let size = f32::from(self.r.read_u16_le()?);
        let selector = self.r.read_u16_le()?;
        let count = self.r.read_u16_le()?;
        if self.policy == Policy::Census {
            // The census keeps no sprite: read past the table without holding it, so a
            // looping stream cannot pile up tables.
            for _ in 0..count {
                self.r.read_u16_le()?;
            }
        } else {
            let reserved = self
                .sprite_frames_held
                .checked_add(usize::from(count))
                .filter(|&held| held <= self.sprite_frame_budget);
            let Some(held) = reserved else {
                // Over budget: read past the table without keeping it, and stop.
                for _ in 0..count {
                    self.r.read_u16_le()?;
                }
                self.flow.malformed = Some(SodStopReason::MalformedBranch);
                return Ok(());
            };
            self.sprite_frames_held = held;
            let frames = std::iter::repeat_with(|| self.r.read_u16_le())
                .take(usize::from(count))
                .collect::<Result<Vec<_>, _>>()?;
            self.sprites.push(ShapeSprite {
                anchor: self.metric_vertex(reg_idx),
                size: size * self.header.scale_factor,
                selector,
                frames,
                visibility: self.current_visibility,
            });
        }
        Ok(())
    }

    /// `OP_SPHERE`: a sphere about a register.
    fn sphere(&mut self) -> Result<(), SodError> {
        let centre_idx = self.read_reg_index()?;
        let radius = f32::from(self.r.read_u16_le()?);
        let center = add3(self.regs.get(centre_idx), self.relpos);
        self.polygons.push(sphere_polygon(
            center,
            radius,
            f32::from(self.header.ground_y_offset),
            self.header.scale_factor,
            self.cur_color,
            self.current_visibility,
        ));
        Ok(())
    }

    /// `OP_BLOCK` (`reg, size`): a solid block of half-side `size` about the register, in the
    /// current colour, drawn as [`block_polygon`]'s screen square.
    fn block(&mut self) -> Result<(), SodError> {
        let centre_idx = self.read_reg_index()?;
        let half = f32::from(self.r.read_u16_le()?);
        let center = add3(self.regs.get(centre_idx), self.relpos);
        let ground_y_offset = f32::from(self.header.ground_y_offset);
        self.polygons.push(block_polygon(
            center,
            half,
            ground_y_offset,
            self.header.scale_factor,
            self.cur_color,
            self.current_visibility,
        ));
        Ok(())
    }

    /// One `REJ` corner: its register, and that register read as a metric point.
    fn reject_corner(&mut self) -> Result<(usize, [f32; 3]), SodError> {
        let reg_idx = self.read_reg_index()?;
        Ok((reg_idx, self.metric_vertex(reg_idx)))
    }

    /// `OP_REJ`, `OP_REJ2D` and `OP_REJVEC`: facing flags written as gates.
    fn reject(&mut self, opcode: u16) -> Result<(), SodError> {
        // Each face sets flag `first + i` while it points at the eye. The eye is known
        // only per frame, so the face is kept as the gate the renderer evaluates.
        // `REJ` (`0x9567`, normal by `0xB621`): the sign of ((a - b) x (c - b)) . (b - eye).
        // `REJ2D` (`0x95C0`): the sign of the screen winding of a, b and c, which is
        // the same test for points in front of the eye. `REJVEC` (`0x94D8`): the sign
        // of (e - b) . (p - eye) for the triple (p, b, e), the lens zoom undone.
        let first = self.r.read_u16_le()?;
        let num_faces = self.r.read_u16_le()?;
        for i in 0..num_faces {
            let ((ra, a), (rb, b), (rc, c)) = (
                self.reject_corner()?,
                self.reject_corner()?,
                self.reject_corner()?,
            );
            // `REJ`'s sign depends on the floors of one draw's registers, so its gate takes the
            // register tape's verdict; `REJVEC` and `REJ2D` keep the plane.
            let replay = (opcode == OP_REJ)
                .then(|| self.tape.face([ra, rb, rc]))
                .flatten();
            let (point, normal) = if opcode == OP_REJVEC {
                (a, [c[0] - b[0], c[1] - b[1], c[2] - b[2]])
            } else {
                let u = [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
                let v = [c[0] - b[0], c[1] - b[1], c[2] - b[2]];
                (
                    b,
                    [
                        u[1] * v[2] - u[2] * v[1],
                        u[2] * v[0] - u[0] * v[2],
                        u[0] * v[1] - u[1] * v[0],
                    ],
                )
            };
            self.faces.insert(
                first.wrapping_add(i),
                VisibilityCondition::FacesEye {
                    point,
                    normal,
                    replay,
                },
            );
        }
        Ok(())
    }

    /// `OP_TAP`: loads registers from the shape's anchor table.
    fn tap(&mut self, op_offset: usize, opcode: u16) -> Result<(), SodError> {
        let reg_off = self.r.read_u16_le()? as usize;
        let count = self.r.read_u16_le()? as usize;

        if !reg_off.is_multiple_of(12) {
            return Err(SodError::MalformedOpcode {
                opcode,
                offset: op_offset,
                reason: format!("TAP register offset {reg_off} is not a multiple of 12"),
            });
        }
        if count == 0 || count > 64 {
            return Err(SodError::MalformedOpcode {
                opcode,
                offset: op_offset,
                reason: format!("TAP point count {count} is outside 1..=64"),
            });
        }

        let table = match self.anchors {
            Some(points) if !points.is_empty() => points,
            _ => {
                match blocked(
                    self.policy,
                    op_offset,
                    opcode,
                    SodStopReason::MissingAnchors,
                    true,
                ) {
                    Blockage::Fail(error) => return Err(error),
                    Blockage::Stop(stop) => self.flow.stop = Some(stop),
                    Blockage::StepOver(stop) => {
                        // The point count is in the operand, so the walk can skip it.
                        for _ in 0..count {
                            self.r.read_u16_le()?;
                        }
                        self.stepped_over.push(stop);
                    }
                }
                return Ok(());
            }
        };

        self.tap_load(table, op_offset, opcode, reg_off, count)
    }

    /// The register loads of a `TAP` whose anchor `table` is present.
    fn tap_load(
        &mut self,
        table: &[AnchorPoint],
        op_offset: usize,
        opcode: u16,
        reg_off: usize,
        count: usize,
    ) -> Result<(), SodError> {
        let scale_factor = self.header.scale_factor;
        // Anchors are metres; a scale index past the table has no shape unit for
        // them, so every point would collapse onto the lift.
        if scale_factor <= 0.0 {
            return Err(SodError::MalformedOpcode {
                opcode,
                offset: op_offset,
                reason: format!(
                    "TAP in a shape whose scale index {} has no unit",
                    self.header.scale_index
                ),
            });
        }
        let units = 1.0 / scale_factor;
        let start_reg = (reg_off / 12) & 1023;
        for i in 0..count {
            let anchor_off = self.r.read_u16_le()? as usize;
            if !anchor_off.is_multiple_of(28) {
                return Err(SodError::MalformedOpcode {
                    opcode,
                    offset: op_offset,
                    reason: format!("TAP anchor offset 0x{anchor_off:04X} is not a multiple of 28"),
                });
            }

            let Some(anchor) = table.get(anchor_off / 28) else {
                // Mid-operand, so there is no width to step over: every policy ends
                // the run here (strict fails, lenient and census report a stop).
                match blocked(
                    self.policy,
                    op_offset,
                    opcode,
                    SodStopReason::MissingAnchors,
                    false,
                ) {
                    Blockage::Fail(error) => return Err(error),
                    Blockage::Stop(stop) | Blockage::StepOver(stop) => {
                        self.flow.stop = Some(stop);
                        return Ok(());
                    }
                }
            };

            // `PLAYONE` (image `0xAD88`) loads the anchor's view-space position less
            // the object's lifted origin, in the shape's units. For an unrotated shape
            // at the island origin that is the anchor in shape units less the lift;
            // `world/mod.rs` shifts the table by the placement.
            let [x, y, z] = anchor.register_position();
            self.tape.unmodelled(start_reg.wrapping_add(i));
            self.load_reg(
                start_reg.wrapping_add(i), // register numbers wrap modulo 1024
                [
                    x * units,
                    y * units - f32::from(self.header.ground_y_offset),
                    z * units,
                ],
                // `floor(A) − floor(origin)`: the origin's own floor is `ORIGIN_FLOOR`'s.
                0.0,
            );
        }
        Ok(())
    }

    /// `OP_SHADES`: fills the shade words from a list of normals.
    fn shades(&mut self) -> Result<(), SodError> {
        // `PLAYONE` 0x9481: `s = -clamp((N . L) >> 16, +-0x3FFF)` with `N`, `L` at
        // 1.0 = 32767, both in the shape's raw model frame. `L` is the light the
        // caller handed this object (`ShadeLight`).
        let first = self.r.read_u16_le()? as usize;
        let count = self.r.read_u16_le()? as usize;
        let light = self.light;
        for i in 0..count {
            let raw = [
                self.r.read_i16_le()?,
                self.r.read_i16_le()?,
                self.r.read_i16_le()?,
            ];
            let n = raw.map(i64::from);
            #[expect(
                clippy::arithmetic_side_effects,
                reason = "each n[k] and light[k] is an i16, so the i64 sum cannot overflow"
            )]
            let dot = (n[0] * light[0] + n[1] * light[1] + n[2] * light[2]) >> 16;
            #[expect(clippy::cast_possible_truncation, reason = "clamped to +-0x3FFF")]
            let shade = dot.clamp(-0x3FFF, 0x3FFF) as i32;
            // Shade offsets wrap modulo 2048, as `PLAYONE` masks them.
            let slot = (first / 2).wrapping_add(i) & 2047;
            self.shade_words.set(slot, neg_shade(shade));
            self.shade_normals.set(slot, raw);
        }
        Ok(())
    }

    /// `OP_SHADE1`, `OP_SHADE2`, `OP_SHADE16` and `OP_SHADE216`: the polygon colour.
    fn shade(&mut self, opcode: u16) -> Result<(), SodError> {
        // `PLAYONE` 0xA526 / 0xA519 / 0xA550 / 0xA55D into the shared tail 0xA52F: the
        // polygon colour is `base + max(0, (s >> 1 [>> 1 for the 16-level forms]) >> 8
        // + adj)`, `adj = -2` when `base == 0x10`; the SHADE2 forms negate `s`.
        let norm = self.r.read_u16_le()? as usize;
        let [base, _] = self.r.read_u16_le()?.to_le_bytes();
        let base = i32::from(base);
        let mut s = self.shade_words.get((norm / 2) & 2047);
        if matches!(opcode, OP_SHADE2 | OP_SHADE216) {
            s = neg_shade(s);
        }
        if matches!(opcode, OP_SHADE16 | OP_SHADE216) {
            s >>= 1;
        }
        let level = shade_level(s, base);
        // `base` is a byte and `level.max(0)` is not negative, so only the top clamps.
        self.cur_color = u8::try_from(shade_colour(base, level)).unwrap_or(u8::MAX);
        let steps = if matches!(opcode, OP_SHADE16 | OP_SHADE216) {
            0x1FFF
        } else {
            0x3FFF
        };
        self.cur_ramp = Some(ramp_ends(base, shade_level(steps, base)));
        Ok(())
    }

    /// `OP_RETURN`: resumes the next pending branch, or ends the stream.
    fn return_op(&mut self, op_offset: usize) {
        self.returned_at = Some(op_offset);
        // End of a SORT branch: run the next one; the last RETURN ends the stream.
        // Marks at or above the resume popped here are spent; the popped one's records
        // where its branch begins.
        let popped = self.branch_resume.len().checked_sub(1);
        while let Some(&(index, sort, after)) = self.sort_marks.last()
            && Some(index) >= popped
        {
            self.sort_marks.pop();
            if Some(index) == popped
                && let Some(record) = self.sorts.get_mut(sort)
            {
                let at = Some(self.polygons.len());
                if after {
                    record.2 = at;
                } else {
                    record.1 = at;
                }
            }
        }
        if let Some((resume, visibility, scope_end)) = self.branch_resume.pop() {
            self.flow.jump = Some(resume);
            self.current_visibility = visibility;
            self.visibility_scope_end = scope_end;
        } else {
            self.flow.halt = true;
        }
    }

    /// An opcode the VM has no handler for: the policy fails, stops or steps over it.
    fn unknown_opcode(&mut self, op_offset: usize, opcode: u16) -> Result<(), SodError> {
        let width = census_skip(opcode).and_then(|spec| match spec.operands {
            Operands::Words(fixed) => Some((fixed, None)),
            Operands::Counted { fixed, count_word } => Some((fixed, Some(count_word))),
            Operands::Handler => None,
        });
        match blocked(
            self.policy,
            op_offset,
            opcode,
            SodStopReason::UnknownOpcode,
            width.is_some(),
        ) {
            Blockage::Fail(error) => return Err(error),
            Blockage::Stop(stop) => self.flow.stop = Some(stop),
            Blockage::StepOver(stop) => {
                let (fixed, count_word) = width.unwrap_or_default();
                let mut words = usize::from(fixed);
                for i in 0..fixed {
                    let word = self.r.read_u16_le()?;
                    if count_word == Some(i) {
                        words = words.checked_add(usize::from(word)).ok_or_else(|| {
                            SodError::MalformedOpcode {
                                opcode,
                                offset: op_offset,
                                reason: "skipped operand count overflows".to_string(),
                            }
                        })?;
                    }
                }
                for _ in usize::from(fixed)..words {
                    self.r.read_u16_le()?;
                }
                self.stepped_over.push(stop);
            }
        }
        Ok(())
    }
}

/// Runs one pass of the VM.
///
/// The policy decides, at every blocking site, whether to fail, stop or step over;
/// header parsing, register arithmetic and geometry emission are shared by every mode.
/// With `trace`, every instruction the walk executes or steps over is appended to it, the
/// steps before an error included.
pub(crate) fn run_vm(
    data: &[u8],
    policy: Policy,
    anchors: Option<&[AnchorPoint]>,
    light: ShadeLight,
    bank: AngleBank,
    trace: Option<&mut Vec<TraceStep>>,
) -> Result<VmRun, SodError> {
    Vm::new(data, policy, anchors, light, bank, false)?.run(trace)
}

/// Audits which `ROT*` opcodes and angle-bank operands `data` can reach, walking both arms
/// of every `OP_BVGT` (`#681`).
///
/// # Errors
/// Returns [`SodError`] when the 10-byte header is invalid or truncated, or when a read fails
/// before the walk reaches [`OP_RETURN`] or a stopping opcode.
pub fn census_rotations(data: &[u8]) -> Result<RotAudit, SodError> {
    let run = Vm::new(
        data,
        Policy::Census,
        None,
        ShadeLight::WORLD_0X2D,
        AngleBank::REST,
        true,
    )?
    .run(None)?;
    Ok(RotAudit {
        header_flags: run.header.header_flags,
        rot_uses: run.rot_uses,
        stop: run.stop,
        returned_at: run.returned_at,
    })
}

/// A lenient VM walk of one shape, instruction by instruction.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SodTrace {
    /// Executed and stepped-over instructions in execution order; a jump shows as the next
    /// step's offset.
    pub steps: Vec<TraceStep>,
    /// The blocking opcode the walk stopped on, as a lenient decode reports it.
    pub stop: Option<SodStop>,
    /// The decode error that ended the walk; the steps before it are kept.
    pub error: Option<SodError>,
}

/// Walks `data` as a lenient [`crate::sod::decode_sod`] does and records every instruction.
///
/// `anchors` and `light` are as for [`crate::sod::decode_sod_lit`]. The trace never fails: a
/// decode error ends it and is kept in [`SodTrace::error`].
#[must_use]
pub fn trace_sod(data: &[u8], anchors: Option<&[AnchorPoint]>, light: ShadeLight) -> SodTrace {
    let mut steps = Vec::new();
    let (stop, error) = match run_vm(
        data,
        Policy::Lenient,
        anchors,
        light,
        AngleBank::REST,
        Some(&mut steps),
    ) {
        Ok(run) => (run.stop, None),
        Err(error) => (None, Some(error)),
    };
    SodTrace { steps, stop, error }
}

/// The mnemonic of `opcode` without the `OP_` prefix, from [`OP_SPECS`]; `None` for an
/// opcode the table does not list.
#[must_use]
pub fn opcode_mnemonic(opcode: u16) -> Option<&'static str> {
    op_spec(opcode).map(|spec| spec.mnemonic)
}

fn add3(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

/// How an opcode's operand words follow it in the stream.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Operands {
    /// Always this many words.
    Words(u16),
    /// `fixed` words, the one at index `count_word` counting further words after them.
    Counted {
        /// Words that always follow the opcode.
        fixed: u16,
        /// Index, among the fixed words, of the count.
        count_word: u16,
    },
    /// Read by the VM's handler: the width depends on the stream, or the instruction moves
    /// execution.
    Handler,
}

/// One opcode's name and operand layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OpSpec {
    /// The opcode word.
    pub opcode: u16,
    /// Mnemonic without the `OP_` prefix.
    pub mnemonic: &'static str,
    /// The operand words that follow the opcode.
    pub operands: Operands,
    /// Whether the VM has a handler; a census decode steps over the others by their width.
    pub handled: bool,
}

const fn run(opcode: u16, mnemonic: &'static str, operands: Operands) -> OpSpec {
    OpSpec {
        opcode,
        mnemonic,
        operands,
        handled: true,
    }
}

const fn skip(opcode: u16, mnemonic: &'static str, words: u16) -> OpSpec {
    OpSpec {
        opcode,
        mnemonic,
        operands: Operands::Words(words),
        handled: false,
    }
}

const HANDLER: Operands = Operands::Handler;
const fn words(n: u16) -> Operands {
    Operands::Words(n)
}

/// Every opcode the VM runs or a census decode steps over: its name, operand words and
/// whether the VM handles it, in opcode order.
///
/// A handled entry's width is what `dispatch` reads; `vm_tests` checks each against a trace
/// and fails when `dispatch` runs an opcode without a handled entry here, or has no handler
/// for one that has.
///
/// Unhandled widths come from the operand column of `research/formats/sod-opcodes.md` § 1,
/// which follows the community `SOD.H`, except `BLOKADD2D`, `CIRCLE`, `CIRCLESL` and the 2D
/// register ops, read from their Patch #3 handlers (the numbering `SOD.H` uses; `patch3.md`
/// § 4.1). A wrong entry desynchronises the census walk. Opcodes given as `...`, unknown or
/// dispatched to `int3` (`LETTER`, `HUGETAP`) are left out, and the walk ends on them.
/// Implementing an opcode means making its entry a handled one.
pub const OP_SPECS: &[OpSpec] = &[
    run(OP_CLRV, "CLRV", words(0)),
    run(OP_GETV, "GETV", words(1)),
    run(OP_ID, "ID", words(0)),
    run(OP_PUTV, "PUTV", words(1)),
    run(OP_INTV, "INTV", words(1)),
    run(OP_ADDV, "ADDV", words(1)),
    run(OP_SUBV, "SUBV", words(1)),
    run(OP_NEGV, "NEGV", words(0)),
    run(OP_SHLV, "SHLV", words(1)),
    run(OP_SHRV, "SHRV", words(1)),
    run(OP_VEC, "VEC", words(3)),
    skip(0x0051, "BLOKADD", 3),
    skip(0x005A, "BLOKNEG", 3),
    run(OP_IPG, "IPG", HANDLER),
    run(OP_VECTORS, "VECTORS", HANDLER),
    run(OP_PUSHCENTRE, "PUSHCENTRE", words(0)),
    run(OP_POPCENTRE, "POPCENTRE", words(0)),
    run(OP_MOVECENTRE, "MOVECENTRE", words(1)),
    run(OP_PERS, "PERS", words(2)),
    run(OP_MOVETO, "MOVETO", words(1)),
    skip(0x00AB, "LINETO", 1),
    run(OP_LINECOL, "LINECOL", words(1)),
    run(OP_ZLINETO, "ZLINETO", words(1)),
    skip(0x00C6, "HUGELINETO", 1),
    skip(0x00CF, "VLINETO", 1),
    skip(0x00D8, "VOTEVIS", 1),
    skip(0x00E1, "VOTEHID", 1),
    OpSpec {
        opcode: 0x00EA,
        mnemonic: "POLY",
        operands: Operands::Counted {
            fixed: 1,
            count_word: 0,
        },
        handled: false,
    },
    run(OP_POLYZ, "POLYZ", HANDLER),
    run(OP_SPHERE, "SPHERE", words(2)),
    skip(0x0105, "DISC", 2),
    run(OP_PERFDISK, "PERFDISK", words(3)),
    run(OP_COLOR, "COLOR", words(1)),
    run(OP_SHADE1, "SHADE1", words(2)),
    run(OP_SHADE2, "SHADE2", words(2)),
    run(OP_SHADES, "SHADES", HANDLER),
    run(OP_GVPOLY, "GVPOLY", HANDLER),
    run(OP_IFVIS, "IFVIS", HANDLER),
    run(OP_BVIS, "BVIS", HANDLER),
    run(OP_SORT, "SORT", HANDLER),
    run(OP_RETURN, "RETURN", HANDLER),
    run(OP_GOTO, "GOTO", HANDLER),
    run(OP_GOSUB, "GOSUB", HANDLER),
    run(OP_REJVEC, "REJVEC", HANDLER),
    run(OP_REJ, "REJ", HANDLER),
    run(OP_REJ2D, "REJ2D", HANDLER),
    run(OP_ROTY, "ROTY", words(1)),
    run(OP_PUSHRELMAT, "PUSHRELMAT", words(0)),
    run(OP_POPRELMAT, "POPRELMAT", words(0)),
    run(OP_ANIMATE, "ANIMATE", HANDLER),
    run(OP_TAP, "TAP", HANDLER),
    run(OP_SHADE16, "SHADE16", words(2)),
    run(OP_GVPOLY16, "GVPOLY16", HANDLER),
    run(OP_SHADE216, "SHADE216", words(2)),
    run(OP_DOT, "DOT", words(1)),
    run(OP_BLOCK, "BLOCK", words(2)),
    run(OP_ROTX, "ROTX", words(1)),
    run(OP_ROTZ, "ROTZ", words(1)),
    skip(0x02F4, "BVLT", 3),
    run(OP_BVGT, "BVGT", HANDLER),
    skip(0x0306, "WIDELINE", 3),
    run(OP_BZLT, "BZLT", HANDLER),
    skip(0x0321, "SCALEIT", 1),
    skip(0x032A, "SPRITE", 2),
    skip(0x0360, "CLR2D", 0),
    skip(0x0369, "GET2D", 1),
    skip(0x0372, "PUT2D", 1),
    skip(0x037B, "INT2D", 1),
    skip(0x0384, "ADD2D", 1),
    skip(0x038D, "SUB2D", 1),
    skip(0x0396, "SHL2D", 1),
    skip(0x039F, "SHR2D", 1),
    skip(0x03A8, "BLOKADD2D", 3),
    skip(0x03B1, "CIRCLE", 2),
    skip(0x03BA, "CIRCLESL", 3),
];

/// The [`OP_SPECS`] entry for `opcode`, if any.
#[must_use]
pub fn op_spec(opcode: u16) -> Option<&'static OpSpec> {
    OP_SPECS.iter().find(|spec| spec.opcode == opcode)
}

/// The [`OP_SPECS`] entry for `opcode` when the VM does not handle it, so a census decode
/// steps over it.
#[must_use]
pub fn census_skip(opcode: u16) -> Option<&'static OpSpec> {
    op_spec(opcode).filter(|spec| !spec.handled)
}
