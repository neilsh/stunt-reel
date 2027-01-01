//! Seam 3: Shape IR, the intermediate representation of one decoded shape (GLOSSARY.md: **Shape**)
//!
//! Reference specs: `[fmt sod]`, `[R-SOD-IFVIS-01]`, `[I1]`, `[I2]`, `[I5]`
//! Governed by architectural invariants:
//! - `[I1]` Metric right-handed coordinate basis (+Y up, +Z toward viewer, -Z forward)
//! - `[I2]` Flat contiguous arena allocation (`Vec<SodNode>` indexed by `NodeId(u32)`)
//! - `[I5]` Coplanar decal identification (decals keep their position)

use std::fmt;

mod collision;
mod material;
mod register_tape;

pub use collision::*;
pub use material::*;
pub use register_tape::*;

/// Scenery class of an ocean vertex, stored in `SodVertex::scenery_class`.
pub const SCENERY_OCEAN: u8 = 1;
/// Scenery class of a terrain vertex, stored in `SodVertex::scenery_class`.
pub const SCENERY_TERRAIN: u8 = 2;
/// Scenery class of a prop vertex, stored in `SodVertex::scenery_class`.
pub const SCENERY_PROP: u8 = 3;

/// `SodVertex::flags` bit of a line vertex, a corner of a one-pixel screen line.
///
/// The renderer draws the segment one Mode 13h pixel wide whatever its distance
/// (`research/playone-exe/sod-vm-lines.md#polygons-of-two-vertices`). The vertex's `position` is
/// its endpoint and its `normal` the vector to the segment's other endpoint.
pub const VERTEX_FLAG_LINE: u8 = 0x08;
/// `SodVertex::flags` bit of a line vertex on the positive side of its segment, which the
/// renderer offsets half a pixel along the segment's minor screen axis (negative without it).
pub const VERTEX_FLAG_LINE_SIDE: u8 = 0x10;
/// `SodVertex::flags` bit of a line vertex at the segment's second endpoint.
pub const VERTEX_FLAG_LINE_END: u8 = 0x20;
/// `SodVertex::flags` bit of a filled polygon's corner that takes no outline
/// ([`EmissiveMaterial::crisp`]): [`VERTEX_FLAG_LINE_END`]'s bit, with neither
/// [`VERTEX_FLAG_LINE`] nor [`VERTEX_FLAG_DISC`].
pub const VERTEX_FLAG_NO_OUTLINE: u8 = VERTEX_FLAG_LINE_END;
/// `SodVertex::flags` bit of an `OP_PERFDISK` disc's rim vertex, whose `normal` is the vector
/// from the vertex to the disc's centre.
///
/// The renderer squeezes the disc along the view's depth about its centre by the lens zoom,
/// as `PLAYONE`'s outline does
/// (`research/playone-exe/sod-vm-perfdisk.md#op_perfdisk-and-the-disc`).
pub const VERTEX_FLAG_DISC: u8 = 0x40;
/// `SodVertex::flags` value, under the mask of the same bits, of an `OP_SPHERE` corner:
/// [`VERTEX_FLAG_DISC`] with [`VERTEX_FLAG_LINE_SIDE`], a pair no other vertex carries.
///
/// A sphere is one four-corner polygon, a regular tetrahedron about the sphere's centre whose
/// corners lie at `centre + R · (±1, ±1, ±1)` with an even count of minus signs, so its
/// vertices bound the sphere's box. A corner's `normal` is the vector from it to the centre,
/// `R·√3` long, and the signs of its `x` and `y` name the corner of the screen square the
/// renderer moves it to. The renderer draws the sphere as `PLAYONE`'s filled screen disc
/// (`0x9DB5`, `0xCF39`; `research/playone-exe/sod-vm-screen-shapes.md#op_sphere-the-screen-disc`),
/// not as the tetrahedron.
pub const VERTEX_FLAG_SPHERE: u8 = VERTEX_FLAG_DISC | VERTEX_FLAG_LINE_SIDE;
/// `SodVertex::flags` value, under the mask of the same bits, of an `OP_BLOCK` corner:
/// [`VERTEX_FLAG_SPHERE`] with [`VERTEX_FLAG_LINE_END`], a combination no line corner carries.
///
/// A line corner always has [`VERTEX_FLAG_LINE`], and `LINE_END` appears only under it.
/// A block polygon is the same regular tetrahedron as a sphere's ([`VERTEX_FLAG_SPHERE`]), over
/// the block's `size`, so [`is_sphere_corner`] holds for its corners and the tessellator,
/// the world mesh and the render mesh treat them as sphere corners. The renderer draws it as
/// the axis-aligned screen square of half-side `h` pixels about the centre pixel that
/// `PLAYONE`'s `0x7FFB`/`0xBECE` fill
/// (`research/playone-exe/sod-vm-screen-shapes.md#op_block-the-screen-square`), and glTF export
/// emits a cube of half-side `size`. [`is_block_corner`] tells the two apart.
pub const VERTEX_FLAG_BLOCK: u8 = VERTEX_FLAG_SPHERE | VERTEX_FLAG_LINE_END;

/// Whether `flags` (`SodVertex::flags`) mark an `OP_SPHERE` corner ([`VERTEX_FLAG_SPHERE`]),
/// which a [`VERTEX_FLAG_BLOCK`] corner also is.
#[must_use]
pub const fn is_sphere_corner(flags: u8) -> bool {
    flags & VERTEX_FLAG_SPHERE == VERTEX_FLAG_SPHERE
}

/// Whether `flags` (`SodVertex::flags`) mark an `OP_BLOCK` corner ([`VERTEX_FLAG_BLOCK`]).
#[must_use]
pub const fn is_block_corner(flags: u8) -> bool {
    flags & VERTEX_FLAG_BLOCK == VERTEX_FLAG_BLOCK
}
/// `SodVertex::flags` bit of a vertex whose palette index already carries its light.
///
/// A polygon coloured by `OP_SHADE1`, `OP_SHADE2`, `OP_SHADE16` or `OP_SHADE216`, or shaded per
/// vertex by `OP_GVPOLY` or `OP_GVPOLY16`, was lit by `OP_SHADES` against the world light on
/// the CPU (`research/playone-exe/terrain-shade.md` section 3).
/// An `OP_ANIMATE` sprite's quads carry it too, being drawn art.
/// So does a filled `OP_COLOR` polygon in a shade of the ramp of a pre-shaded polygon it shares an
/// edge with, which takes that ramp.
/// The parity look ignores it.
/// A renderer that adds its own lighting draws such a vertex unlit, so its light is not applied
/// twice, or lights its [`SodVertex::ramp`], by the baked shade under the film's own sun and by its
/// normal under a chosen one.
/// The decoder's weld key leaves it out, so it changes no filled polygon's weld.
pub const VERTEX_FLAG_PRESHADED: u8 = 0x80;

/// Single vertex structure packed for direct upload to GPU vertex buffers.
///
/// Formatted to guarantee standard 4-byte struct alignment and compatibility
/// with `bytemuck::Pod` and `bytemuck::Zeroable` without padding gaps.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct SodVertex {
    /// Vertex position in metric units `[x, y, z]` per `[I1]`.
    pub position: [f32; 3],
    /// Computed unit surface normal `[nx, ny, nz]`; for a [`VERTEX_FLAG_LINE`] vertex, the
    /// vector to its segment's other endpoint, and for a [`VERTEX_FLAG_DISC`] vertex (a
    /// [`VERTEX_FLAG_SPHERE`] or [`VERTEX_FLAG_BLOCK`] corner included), the vector to its
    /// disc's, sphere's or block's centre.
    pub normal: [f32; 3],
    /// Authentic 8-bit VGA Mode 13h palette index (`0..=255`) per `[fmt mtl]`.
    pub palette_index: u8,
    /// Bitflags:
    /// - Bit 0: Coplanar decal face, matched by the decoder and kept in place (`[I5]`); the
    ///   mesh node's `is_decal`, not this bit, decides the decal pass and the glTF-export lift
    /// - Bit 1: Two-sided polygon
    /// - Bit 2: Unshaded ground marker (the ocean quad, terrain and open-model flat ground); no
    ///   shader reads it, so a lighting look still lights it unless bit 7 is set
    /// - Bits 3..=5: Screen-space line corner ([`VERTEX_FLAG_LINE`], [`VERTEX_FLAG_LINE_SIDE`],
    ///   [`VERTEX_FLAG_LINE_END`])
    /// - Bit 6: `OP_PERFDISK` rim vertex ([`VERTEX_FLAG_DISC`]); with bit 4, an `OP_SPHERE`
    ///   corner ([`VERTEX_FLAG_SPHERE`]); with bits 4 and 5, an `OP_BLOCK` corner
    ///   ([`VERTEX_FLAG_BLOCK`]), whose bit 5 is a line end only under bit 3; bit 5 with
    ///   neither bit 3 nor bit 6 is a polygon corner with no outline ([`VERTEX_FLAG_NO_OUTLINE`])
    /// - Bit 7: Palette index already lit on the CPU ([`VERTEX_FLAG_PRESHADED`])
    pub flags: u8,
    /// Scenery class of a world vertex (`SCENERY_OCEAN`, `SCENERY_TERRAIN`, `SCENERY_PROP`),
    /// zero for every other vertex. The renderer adds it to the draw's base layer id.
    pub scenery_class: u8,
    /// 1 for a vertex of a filled polygon in a decal tie: a decal, or an earlier polygon
    /// coplanar with a decal that overlaps it within their plane; 0 otherwise. A world prop's
    /// vertex with it slides in its facet's plane where any other world-mesh vertex slides
    /// horizontally, so the decal keeps its tie on a steep facet
    /// (`research/playone-exe/sod-vm-spans.md#projected-points-are-truncated-toward-the-centre`).
    ///
    /// Bit 0 alone is that flag: in the copy it uploads for the modern look, the renderer keeps
    /// the width of a part of ours in bits 1..=6, and in bit 7 that [`Self::smooth_normal`] holds
    /// the part's long axis (`stamp_widths` in `stunt-render`'s `outline.rs`).
    pub decal_tie: u8,
    /// The vertex's polygon's place in its shape's display list, from 1, when the shape
    /// is drawn in list order ([`SodModelIr::rank_spheres`]); 0, depth-tested by its own
    /// depth, otherwise.
    pub list_rank: u32,
    /// What `PLAYONE`'s integer registers are expected to lose to floors at this vertex, in
    /// the object's register unit: the vertex loader's own floor, the `OP_INTV` midpoints and
    /// `OP_SHRV` shifts that built it, and the object origin
    /// (`research/playone-exe/sod-vm.md#vector-accumulator`). The renderer moves the vertex that
    /// many register units left, up and nearer in view space; 0 moves nothing.
    pub floor_bias: f32,
    /// The modern look's own paint for the vertex, tagged by alpha, all zero for none. A true
    /// colour, sRGB `[r, g, b, 255]`, is interpolated across the triangle in place of
    /// `palette_index`; only open models set it. A palette ramp, `[hi, lo, 0, 1]`
    /// ([`Self::ramp`]), is the ramp a filled pre-shaded polygon's paint is taken from. Only
    /// `Look::Modern` reads either, so a scored look still draws the palette index (`[I3]`).
    pub true_colour: [u8; 4],
    /// The smooth normal the modern look lights a [`Self::true_colour`] vertex by, as signed
    /// 8-bit `[x, y, z]` over 127, all zero to light by the facet; then the slot of the face's
    /// material in a [`MaterialTable`], `0..=127` ([`Self::surface`]). An `OP_PERFDISK` rim
    /// vertex, whose [`Self::normal`] points at its centre, holds its disc's plane normal here.
    /// A `ZLINETO` corner, whose [`Self::normal`] runs along it, holds the normal of the lit face
    /// it is drawn on, all zero for none.
    pub smooth_normal: [i8; 4],
}

/// The [`SodVertex::true_colour`] alpha that tags a palette ramp.
const RAMP_TAG: u8 = 1;

impl SodVertex {
    /// The palette ramp `[lo, hi]` the vertex's paint is taken from, or `None` for none.
    #[must_use]
    pub const fn ramp(&self) -> Option<[u8; 2]> {
        match self.true_colour {
            [hi, lo, _, RAMP_TAG] => Some([lo, hi]),
            _ => None,
        }
    }

    /// Sets [`Self::ramp`], replacing any true colour.
    pub const fn set_ramp(&mut self, [lo, hi]: [u8; 2]) {
        self.true_colour = [hi, lo, 0, RAMP_TAG];
    }

    /// Whether [`Self::true_colour`] holds a colour of its own, not a ramp or nothing.
    #[must_use]
    pub const fn is_true_colour(&self) -> bool {
        self.true_colour[3] == u8::MAX
    }
}

// Manual bytemuck trait implementations to eliminate mandatory crate dependencies
// while preserving compile-time safety and GPU buffer alignment.
#[cfg(feature = "bytemuck")]
#[expect(
    unsafe_code,
    reason = "bytemuck is an optional feature, so the trait is implemented by hand"
)]
// SAFETY: `SodVertex` is `#[repr(C)]`, and its explicit `u8` padding leaves no implicit padding bytes.
unsafe impl bytemuck::Pod for SodVertex {}
#[cfg(feature = "bytemuck")]
#[expect(
    unsafe_code,
    reason = "bytemuck is an optional feature, so the trait is implemented by hand"
)]
// SAFETY: every field is a plain integer or float, so the all-zero bit pattern is a valid value.
unsafe impl bytemuck::Zeroable for SodVertex {}

/// Lightweight, typed handle indexing into a flat arena vector per `[I2]`.
///
/// Self-referential pointers (`Rc<RefCell<T>>`, `Arc<Mutex<T>>`) are prohibited
/// by system invariant `[I2]` to maintain borrow-checker safety.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct NodeId(pub u32);

impl fmt::Display for NodeId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "NodeId({})", self.0)
    }
}

/// Dynamic visibility gate evaluated at presentation time.
///
/// Complies with behavioral contract `[R-SOD-IFVIS-01]`.
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum VisibilityCondition {
    /// Unconditionally visible.
    Always,
    /// Level-of-Detail threshold: visible only if squared distance to camera <= `max_distance_sq`.
    ///
    /// The SOD decoder no longer emits it: `OP_IFVIS` is a facing gate ([`Self::FacesEye`]).
    LodDistanceSq(f32),
    /// Facing gate of `OP_IFVIS`: visible while the eye is on the side of the plane through
    /// `point` that `normal` points to, i.e. `normal · (point - eye) < 0`, unless `replay`
    /// names a verdict of the draw's [`RegisterTape`], which then decides it.
    ///
    /// Both vectors are in the space of the model that owns the node; `normal` need not be
    /// unit length.
    FacesEye {
        /// A point on the face's plane.
        point: [f32; 3],
        /// The face normal; the gate opens when it points toward the eye.
        normal: [f32; 3],
        /// The index of the [`RegisterTape::replay`] verdict that decides this gate per draw
        /// on `PLAYONE`'s integer registers, in the owning shape's
        /// [`SodModelIr::register_tape`]; `None` tests the plane above.
        #[cfg_attr(feature = "serde", serde(default))]
        replay: Option<u16>,
    },
    /// Actor state bitmask gate: visible if `(state_mask & mask) == expected`.
    ActorState {
        /// Bitmask selecting the actor state bits this gate observes.
        mask: u16,
        /// Value those masked bits must equal for the node to be visible.
        expected: u16,
    },
    /// One branch of a scenery `SP_1NODE`'s level-of-detail switch (image `0x2121`), tested
    /// per frame by [`crate::contracts::CameraTransform::lod_keeps_subtree`]: the subtree
    /// (`near`) is visible while that test holds, the stand-in (`!near`) while it fails.
    LodBranch {
        /// The node's position in the space of the model that owns the gate.
        point: [f32; 3],
        /// The node's extent word.
        ext: i32,
        /// The node's signed split distance, scaled by the world's scenery detail
        /// (`WorldInputs::scenery_detail`) unless the gate keeps `PLAYONE`'s.
        splitdist: i32,
        /// True for the subtree, false for the stand-in.
        near: bool,
    },
    /// The section an `OP_BZLT` runs only when far (image `0x9BE5`): visible while `point`'s
    /// depth along the view axis exceeds `depth` scaled by the lens, as tested by
    /// [`crate::contracts::CameraTransform::view_depth_exceeds`].
    ///
    /// `point` is in the space of the model that owns the node.
    BeyondDepth {
        /// The register whose depth the gate tests.
        point: [f32; 3],
        /// The threshold in metres at the default lens, before PLAYONE's halving.
        depth: f32,
    },
    /// The distance cut of PLAYONE's scenery cull (image `0x1B28`): visible while a scenery
    /// object of `scale_index` at `point` stays near enough for its scale, as tested by
    /// [`crate::contracts::CameraTransform::scale_reach_keeps`].
    ///
    /// `point` is in the space of the model that owns the node.
    ScaleReach {
        /// The object's origin.
        point: [f32; 3],
        /// The `scale_index` of the object's shape.
        scale_index: u8,
    },
    /// Viewing angle cone threshold (used for prop disc blurs or landing lights).
    AngleCone {
        /// Cone axis in world space; must be a unit vector.
        normal: [f32; 3],
        /// Visibility threshold on the dot product between `normal` and the view direction.
        max_dot: f32,
    },
    /// Visible only under the renderer's modern look: an open-model dressing such as the stones
    /// scattered over a sand mesa (issue #1965), which the parity look never draws.
    ModernLook,
}

/// Functional classification of an intermediate scene graph node.
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum NodeKind {
    /// Pure transform group aggregating children.
    TransformGroup,
    /// Renderable polygonal geometry slice referencing parent vertex/index buffers.
    Mesh {
        /// First vertex of this slice within the parent model's consolidated vertex buffer.
        vertex_offset: u32,
        /// Number of vertices owned by this slice.
        vertex_count: u32,
        /// First index of this slice within the parent model's consolidated index buffer.
        index_offset: u32,
        /// Number of indices owned by this slice (three per triangle).
        index_count: u32,
        /// Set to true if polygons are coplanar decals requiring depth-bias per `[I5]`.
        is_decal: bool,
    },
    /// Articulated joint or dynamic component (propeller, rudder, landing gear).
    ArticulatedJoint {
        /// Authoring tag naming the animatable joint (e.g. `"PROPELLER"`).
        joint_tag: String,
        /// Column-major 4x4 rest-pose transform applied before animation.
        rest_matrix: [f32; 16],
        /// The angle-bank word that turns the joint's vertices, for an authored shape; `None`
        /// for a joint nothing turns. A decoded shape's `ROT*` turn its parts as it decodes
        /// instead.
        #[cfg_attr(feature = "serde", serde(default))]
        turn: Option<JointTurn>,
    },
}

/// How an authored shape's part turns with the angle bank, as a decoded shape's part turns
/// under `OP_ROTX`, `OP_ROTY` or `OP_ROTZ` (`crate::sod::pose_joints`).
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct JointTurn {
    /// The bank operand whose word is the angle: `0x10` to `0x1A` (`0x14` spins propellers), or
    /// [`crate::sod::ROLL_OPERAND`], which rolls wheels.
    pub operand: u16,
    /// The point the part turns about, in model metres (`[I1]`).
    pub pivot: [f32; 3],
    /// Unit axis the part turns about, right-handed: a word of a quarter turn turns it a quarter
    /// turn counter-clockwise looking down the axis toward the pivot.
    pub axis: [f32; 3],
    /// First vertex of the part in the model's vertex buffer.
    pub vertex_offset: u32,
    /// Number of vertices the part owns.
    pub vertex_count: u32,
}

/// A single node in the flat arena-allocated scene hierarchy.
///
/// Invariant `[I2]` mandates all parent/child links resolve via `NodeId`.
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct SodNode {
    /// Unique arena identifier for this node.
    pub id: NodeId,
    /// Authoring or procedural node name (e.g. `"PROPELLER_BLUR"`, `"GEAR_LEFT"`).
    pub name: String,
    /// Parent node handle, or `None` if this is a root node.
    pub parent: Option<NodeId>,
    /// Child node handles owned by this group.
    pub children: Vec<NodeId>,
    /// Affine transform matrix relative to parent coordinate frame.
    pub local_matrix: [f32; 16],
    /// Dynamic visibility filter evaluated per frame.
    pub visibility: VisibilityCondition,
    /// Geometry payload or structural role.
    pub kind: NodeKind,
}

/// Parsed 10-byte header of a `.SOD` procedural model.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SodHeader {
    /// Bounding volume diameter in model units (`u16`), used for coarse culling.
    pub bounding_size: u16,
    /// Signed vertical offset of the model origin above its ground plane, in model units.
    pub ground_y_offset: i16,
    /// Index into the scale table selecting the integer-to-meter multiplier.
    pub scale_index: u8,
    /// High byte of the header's flags/scale word, preserved verbatim for consumers.
    pub header_flags: u8,
    /// Metric multiplier (meters per integer unit) derived from `scale_index`.
    pub scale_factor: f32,
    /// The shape-segment offset of the collision list, copied verbatim from the header; 0 for
    /// none. [`DecodeRecord::collision`] holds the decoded lists.
    pub collision_meta: u16,
}

/// Why a decode stopped before the end of the bytecode stream.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum SodStopReason {
    /// The opcode is outside the decoded table.
    UnknownOpcode,
    /// `OP_TAP` was reached without a usable anchor table.
    MissingAnchors,
    /// A branch (`GOTO`, `GOSUB`, `BVGT`) targets outside the stream, or the walk exceeded
    /// its branch, polygon, vertex or sprite-frame budget.
    MalformedBranch,
    /// A polygon opcode (`POLYZ`, `GVPOLY`) with fewer than two vertices.
    MalformedPolygon,
}

impl fmt::Display for SodStopReason {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnknownOpcode => f.write_str("unknown opcode"),
            Self::MissingAnchors => f.write_str("missing anchor table"),
            Self::MalformedBranch => {
                f.write_str("branch target outside the stream or work budget spent")
            }
            Self::MalformedPolygon => f.write_str("polygon with fewer than two vertices"),
        }
    }
}

/// Location, opcode, and reason of a bytecode stream that stopped early.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct SodStop {
    /// Byte offset of the stopping opcode within the model payload.
    pub offset: usize,
    /// The stopping opcode word.
    pub opcode: u16,
    /// Why decoding stopped.
    pub reason: SodStopReason,
}

/// How a decode handles an opcode outside the decoded execution table.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DecodeMode {
    /// A blocked stream is an error; only a stream that reaches its end or `OP_RETURN`
    /// decodes.
    Strict,
    /// A blocked stream stops the decode and the geometry decoded so far is kept.
    Lenient,
    /// Blocked opcodes whose width is known are stepped over and recorded; geometry is
    /// not built.
    Census,
}

/// What a decode did with one `.SOD` bytecode stream (GLOSSARY.md: **Decode record**).
///
/// Present only on shapes a decode produced: authored shapes (the world IR, the synthetic
/// aircraft) carry none and never claim a completeness they do not have.
#[derive(Debug, Clone, PartialEq)]
pub struct DecodeRecord {
    /// The stream's parsed header.
    pub header: SodHeader,
    /// The first blocking opcode, where the decode stopped early.
    pub stop: Option<SodStop>,
    /// Blocking opcodes a census decode stepped over, in stream order: the first is the
    /// blocking opcode and the rest were masked behind it.
    pub stepped_over: Vec<SodStop>,
    /// Byte offset of the last `OP_RETURN` that ran; `None` when the stream ended without one.
    pub returned_at: Option<usize>,
    /// The angle-bank operands the walk's `OP_ROTX`, `OP_ROTY`, `OP_ROTZ` and `OP_BVGT` read,
    /// ascending and without repeats; empty for a shape with no articulated parts. A draw
    /// whose bank agrees with the decode's at these operands draws the same pose.
    pub bank_operands: Vec<u16>,
    /// The collision lists the header's word `+8` (`collision_meta`) reaches, decoded in
    /// every mode; empty when it is 0.
    pub collision: ShapeCollision,
}

/// Axis-aligned extent of a shape's vertices in `[I1]` metres, plus its bounding radius.
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct ShapeExtent {
    /// Smallest vertex coordinate on each of `X`, `Y`, `Z`.
    pub min: [f32; 3],
    /// Largest vertex coordinate on each of `X`, `Y`, `Z`.
    pub max: [f32; 3],
    /// Maximum distance from the model origin to any vertex.
    ///
    /// A sphere radius, not an AABB-corner distance: consumers cull props with it, and the
    /// corner distance would cull them differently.
    pub radius: f32,
}

/// A screen-aligned image an `OP_ANIMATE` draws at one of the shape's points.
///
/// `PLAYONE` blits the chosen frame as a square `size` across, centred on the projected
/// point, with palette index 0 transparent, and skips it in the shadow pass
/// (`research/playone-exe/sod-animate.md`).
#[derive(Debug, Clone, PartialEq)]
pub struct ShapeSprite {
    /// Centre in the shape's model space, in `[I1]` metres like a mesh vertex.
    pub anchor: [f32; 3],
    /// Side of the drawn square in metres; the image is stretched to it on both axes.
    pub size: f32,
    /// Word of `PLAYONE`'s angle bank (`work:0x810E + selector`) that picks the frame.
    pub selector: u16,
    /// Image resource ids, one per frame.
    pub frames: Vec<u16>,
    /// Visibility gate of the `OP_IFVIS` section the opcode sits in.
    pub visibility: VisibilityCondition,
}

impl ShapeSprite {
    /// The image resource drawn when the bank word is `phase`: frame `(count × phase) >> 16`,
    /// so `phase` sweeps the frames once per 65,536; `None` when there are no frames.
    #[must_use]
    pub fn frame(&self, phase: u16) -> Option<u16> {
        let index = self.frames.len().saturating_mul(usize::from(phase)) >> 16;
        self.frames.get(index).copied()
    }
}

/// One mesh slice of a shape, borrowing the node that owns it and its two windows.
#[derive(Debug, Clone, Copy)]
pub struct ShapeMesh<'a> {
    /// The arena node that owns the slice.
    pub node: &'a SodNode,
    /// The node's vertices, in draw order.
    pub vertices: &'a [SodVertex],
    /// The node's triangle indices, into the shape's consolidated vertex buffer.
    pub indices: &'a [u32],
    /// First vertex of the slice in the shape's consolidated vertex buffer.
    pub vertex_offset: u32,
    /// First index of the slice in the shape's consolidated index buffer.
    pub index_offset: u32,
}

impl ShapeMesh<'_> {
    /// Whether this slice is a coplanar decal drawn with depth bias (`[I5]`).
    #[must_use]
    pub fn is_decal(&self) -> bool {
        matches!(self.node.kind, NodeKind::Mesh { is_decal: true, .. })
    }
}

/// Transpiled procedural 3D model intermediate representation.
///
/// Implements `Seam 3: SodModelIr` per `docs/ARCHITECTURE.md`.
/// Emitted by `.SOD` bytecode interpreters and consumed by glTF export and `wgpu`.
#[derive(Debug, Clone, PartialEq)]
#[expect(
    clippy::partial_pub_fields,
    reason = "`decode` is set only by the decoder and read through an accessor"
)]
pub struct SodModelIr {
    /// Model identifier (e.g. `"FOKKER"`, `"JENNY"`).
    pub name: String,
    /// Contiguous flat arena storing all scene nodes per `[I2]`.
    pub nodes: Vec<SodNode>,
    /// Root node handles indexing into `self.nodes`.
    pub root_nodes: Vec<NodeId>,
    /// Consolidated vertex buffer for the entire model.
    pub vertices: Vec<SodVertex>,
    /// Consolidated index buffer (32-bit indices for modern GPU hardware).
    pub indices: Vec<u32>,
    /// Images the shape draws in screen space (`OP_ANIMATE`), in stream order. They are
    /// not geometry: [`Self::meshes`] and [`Self::extent`] leave them out.
    pub sprites: Vec<ShapeSprite>,
    /// The bounds each run of list-ranked vertices ([`SodVertex::list_rank`]) takes its
    /// depth from, one per ranked shape, runs not overlapping.
    pub rank_spheres: Vec<RankSphere>,
    /// Each Gouraud polygon of three or more corners, in decode order, with its 8.8 corner
    /// shades, which `PLAYONE`'s edge walk interpolates (`crate::sod::gouraud`). A shape's
    /// decode fills it; a world built from shapes leaves it empty, and the renderer reads it
    /// only for shapes it places per frame.
    pub gouraud: Vec<GouraudPolygon>,
    /// The vector program its `REJ` faces are computed by, which decides each facing gate
    /// with a `replay` per draw. A shape's decode fills it; a world built from shapes leaves
    /// it empty, and the renderer reads it only for shapes it places per frame.
    pub register_tape: RegisterTape,
    /// Each vertex's place among [`Self::register_tape`]'s corners
    /// ([`RegisterTape::corners`]), [`NO_CORNER`] for a vertex the tape does not model; it may
    /// be shorter than [`Self::vertices`], the rest having none. A shape's decode fills it.
    pub register_corners: Vec<u32>,
    /// How the renderer paints the shape in display-list order: `Some` for a shape decoded
    /// painted (`crate::sod::decode_sod_painted`), `None` for one drawn by depth.
    pub paint: Option<ListPaint>,
    /// The materials its vertices' [`SodVertex::surface`] slots name; empty for a decoded shape,
    /// and for one whose slots a scene's table holds ([`MaterialTable::adopt`]).
    pub materials: MaterialTable,
    /// The box, by its minimum and maximum corner in the shape's own space, that an actor's body
    /// is not drawn while the eye is in; `None` for a decoded shape, which is always drawn.
    pub hide_inside: Option<[[f32; 3]; 2]>,
    /// Provenance of the decode that produced this shape; `None` for authored shapes.
    decode: Option<DecodeRecord>,
}

/// How a shape painted in display-list order orders its triangles
/// (`docs/adr/0066-actor-shapes-are-painted-in-list-order-in-the-parity-look.md`).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ListPaint {
    /// Each triangle of [`SodModelIr::indices`]' polygon's place in the display list, from 0.
    pub places: Vec<u32>,
    /// Each `OP_SORT` the walk ran, in the order it ran.
    pub sorts: Vec<SortBranches>,
}

/// One `OP_SORT`: its inline branch emits places `start..mid`, its second `mid..end`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SortBranches {
    /// The inline branch's first place.
    pub start: u32,
    /// The second branch's first place.
    pub mid: u32,
    /// The first place after both branches.
    pub end: u32,
    /// The facing gate of its flag: the inline branch runs first while it holds.
    pub gate: VisibilityCondition,
}

/// A list-ranked shape's bounds, which its vertices take their depth from.
///
/// A ranked vertex draws at the depth of the sphere's point nearest the eye, one step
/// further per rank, so the shape's polygons cover each other in display-list order as
/// `PLAYONE` paints them (`docs/adr/0056-sphere-shapes-are-drawn-in-list-order.md`).
#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct RankSphere {
    /// The vertices it covers, as indices into [`SodModelIr::vertices`].
    pub vertices: std::ops::Range<u32>,
    /// The centre of the ranked vertices' bounding box, in the model's frame.
    pub centre: [f32; 3],
    /// The distance from `centre` to the farthest point the ranked vertices cover (an `OP_SPHERE` corner stands for its whole sphere), at least 1 mm.
    pub radius: f32,
}

/// One Gouraud polygon of a shape, as decoded or as a stand-in builds it: its corners, their
/// shades and normals, and its fan.
#[derive(Debug, Clone, PartialEq)]
pub struct GouraudPolygon {
    /// The corners in stream order, as indices into [`SodModelIr::vertices`]; welded
    /// vertices may be shared with other polygons.
    pub corners: Vec<u32>,
    /// Each corner's 8.8 shade, `(palette index << 8) | fraction`.
    pub values: Vec<u16>,
    /// Each corner's normal its shade was lit by, in the model frame and of unit length (zero
    /// where none was written): a decoded shape's `SHADES` normal, a stand-in's smooth body
    /// normal; empty when a decode wrote none.
    /// Only the modern look reads it: for the polygon's sky fill, for its sun under a chosen sun,
    /// and for its highlight (`[I3]` exempt).
    pub normals: Vec<[f32; 3]>,
    /// The palette index `PLAYONE` fills the whole polygon with when a corner is clipped
    /// (`research/playone-exe/terrain-shade.md` section 5); `None` for a polygon without the
    /// rule, which keeps its fan.
    pub flat: Option<u8>,
    /// The polygon's triangle fan, as a range of [`SodModelIr::indices`].
    pub indices: std::ops::Range<u32>,
}

/// A length or position in a shape's node, vertex or index arena, as the `u32` that
/// [`NodeId`], [`NodeKind::Mesh`] and the GPU index buffer store.
#[must_use]
#[expect(
    clippy::cast_possible_truncation,
    reason = "shape and world arenas stay far below u32::MAX entries; the u32 is the \
              GPU index format"
)]
pub const fn arena_index(len: usize) -> u32 {
    debug_assert!(len <= u32::MAX as usize, "arena passes the u32 index range");
    len as u32
}

impl SodModelIr {
    /// Instantiates an empty model intermediate representation.
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            nodes: Vec::new(),
            root_nodes: Vec::new(),
            vertices: Vec::new(),
            indices: Vec::new(),
            sprites: Vec::new(),
            rank_spheres: Vec::new(),
            gouraud: Vec::new(),
            register_tape: RegisterTape::default(),
            register_corners: Vec::new(),
            paint: None,
            materials: MaterialTable::default(),
            hide_inside: None,
            decode: None,
        }
    }

    /// The record of the decode that produced this shape, or `None` when it was authored.
    ///
    /// A record with `stop` set means the shape is partial: it holds the geometry decoded
    /// up to that opcode. A census record carries the opcodes a walk stepped over instead.
    #[must_use]
    pub fn decode(&self) -> Option<&DecodeRecord> {
        self.decode.as_ref()
    }

    /// Each [`JointTurn`] of the shape's joints, in node order.
    pub fn joint_turns(&self) -> impl Iterator<Item = &JointTurn> {
        self.nodes.iter().filter_map(|node| match &node.kind {
            NodeKind::ArticulatedJoint {
                turn: Some(turn), ..
            } => Some(turn),
            _ => None,
        })
    }

    /// The bank operands the shape's part turns read, ascending and once each: its decode's
    /// `ROT*` operands, else its [`JointTurn`]s'.
    #[must_use]
    pub fn bank_operands(&self) -> Vec<u16> {
        if let Some(decode) = &self.decode {
            return decode.bank_operands.clone();
        }
        let mut operands: Vec<u16> = self.joint_turns().map(|t| t.operand).collect();
        operands.sort_unstable();
        operands.dedup();
        operands
    }

    /// The collision lists of the decoded stream; `None` for an authored shape.
    #[must_use]
    pub fn collision(&self) -> Option<&ShapeCollision> {
        self.decode.as_ref().map(|record| &record.collision)
    }

    /// Attaches the record of the decode that produced this shape.
    pub(crate) fn set_decode(&mut self, record: DecodeRecord) {
        self.decode = Some(record);
    }

    /// Allocates a new node in the arena and returns its immutable handle `[I2]`.
    pub fn allocate_node(
        &mut self,
        name: impl Into<String>,
        parent: Option<NodeId>,
        local_matrix: [f32; 16],
        visibility: VisibilityCondition,
        kind: NodeKind,
    ) -> NodeId {
        let id = NodeId(arena_index(self.nodes.len()));
        let node = SodNode {
            id,
            name: name.into(),
            parent,
            children: Vec::new(),
            local_matrix,
            visibility,
            kind,
        };
        self.nodes.push(node);

        if let Some(p_id) = parent {
            if let Some(p_node) = self.nodes.get_mut(p_id.0 as usize) {
                p_node.children.push(id);
            }
        } else {
            self.root_nodes.push(id);
        }

        id
    }

    /// Looks up a node by its handle.
    #[must_use]
    pub fn node(&self, id: NodeId) -> Option<&SodNode> {
        self.nodes.get(id.0 as usize)
    }

    /// The vertex at `index` in [`Self::vertices`], or `None` when `index` is past them.
    #[must_use]
    pub fn vertex(&self, index: u32) -> Option<&SodVertex> {
        self.vertices.get(index as usize)
    }

    /// Every mesh slice of the shape, in arena order.
    ///
    /// One item per mesh node, empty slices included. A node whose windows leave the
    /// consolidated buffers, or whose index count is not whole triangles, is skipped rather
    /// than handed out as an unsafe slice: `decode_sod` rejects such a shape as a defect,
    /// and authored shapes are trusted, so this guard only keeps a hand-built IR from
    /// producing a slice that panics a consumer.
    pub fn meshes(&self) -> impl Iterator<Item = ShapeMesh<'_>> {
        self.nodes.iter().filter_map(|node| self.mesh_slice(node))
    }

    /// The slice owned by `node`, or `None` when it is not a mesh node or not contained.
    fn mesh_slice<'a>(&'a self, node: &'a SodNode) -> Option<ShapeMesh<'a>> {
        let NodeKind::Mesh {
            vertex_offset,
            vertex_count,
            index_offset,
            index_count,
            ..
        } = node.kind
        else {
            return None;
        };
        if index_count % 3 != 0 {
            return None;
        }
        let vertices = self.vertices.get(
            vertex_offset as usize..(vertex_offset as usize).checked_add(vertex_count as usize)?,
        )?;
        let indices = self.indices.get(
            index_offset as usize..(index_offset as usize).checked_add(index_count as usize)?,
        )?;
        Some(ShapeMesh {
            node,
            vertices,
            indices,
            vertex_offset,
            index_offset,
        })
    }

    /// The extent of every vertex of the shape, or `None` when it has no vertices.
    ///
    /// One pass over the vertices; the bounds and the radius in `[I1]` metres. Nothing is
    /// cached, so there is no stored extent that can disagree with the geometry.
    #[must_use]
    pub fn extent(&self) -> Option<ShapeExtent> {
        let mut min = [f32::INFINITY; 3];
        let mut max = [f32::NEG_INFINITY; 3];
        let mut radius = 0.0f32;
        for v in &self.vertices {
            for ((lo, hi), p) in min.iter_mut().zip(&mut max).zip(v.position) {
                *lo = lo.min(p);
                *hi = hi.max(p);
            }
            let [x, y, z] = v.position;
            radius = radius.max((x * x + y * y + z * z).sqrt());
        }
        if self.vertices.is_empty() {
            return None;
        }
        Some(ShapeExtent { min, max, radius })
    }
}

#[cfg(test)]
mod tests;
