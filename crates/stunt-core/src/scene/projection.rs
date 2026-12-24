//! Camera projection: the view camera, facing and lifted matrices, LOD gates and bounds.

use std::collections::HashSet;

use crate::contracts::trajectory::PLAYONE_FOV_Y_DEGREES;
use crate::contracts::{CameraTransform, SodModelIr, VisibilityCondition};
use crate::flm::FilmTimeline;
use crate::world::{GateNode, LodSpan, SceneryTree, place_props_among};

/// Column-major identity matrix.
pub(super) const IDENTITY_MATRIX: [f32; 16] = [
    1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0,
];

/// The lens-zoomed camera used to draw a [`super::SceneFrame`].
///
/// This is a **view** camera, not the authored [`CameraTransform`] a trajectory
/// record carries: [`Self::from_authored`] is the only place the lens zoom is
/// applied, so a record never holds a final field of view.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ViewCamera {
    /// Camera world position in meters `[x, y, z]` per `[I1]`.
    pub eye: [f32; 3],
    /// Look-at point in meters `[x, y, z]`.
    pub target: [f32; 3],
    /// Vertical field of view in degrees after the lens zoom.
    pub fov_degrees: f32,
    /// View roll about the forward axis in radians.
    pub roll_radians: f32,
    /// `PLAYONE`'s zoomed view matrix for the view slot's angle words and lens
    /// ([`crate::sod::view_matrix`]); `None` for a camera no slot drives.
    pub view_matrix: Option<[[i16; 3]; 3]>,
}

/// Cosine of the angle past which [`ViewCamera::matrix_up`] takes the matrix's up vector:
/// about 2.6 degrees, above the matrix's own 12-bit rounding.
const UP_AGREES_COS: f32 = 0.999;

fn dot(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn normalized(v: [f32; 3]) -> Option<[f32; 3]> {
    let length = dot(v, v).sqrt();
    (length > 0.0).then(|| v.map(|c| c / length))
}

impl ViewCamera {
    /// Applies the authored lens zoom to a trajectory record's camera.
    #[must_use]
    pub fn from_authored(camera: &CameraTransform) -> Self {
        Self {
            eye: camera.eye,
            target: camera.target,
            fov_degrees: camera.lens_fov_degrees(camera.fov_degrees),
            roll_radians: camera.roll_radians,
            view_matrix: camera
                .view_bam
                .map(|words| crate::sod::view_matrix(words, camera.lens)),
        }
    }

    /// The up vector `view_matrix` gives where it disagrees with `derived`, the one the look-at
    /// point and roll give about the unit `forward`: straight down or up with a heading, or past
    /// vertical. `None` keeps `derived`.
    #[must_use]
    pub fn matrix_up(&self, forward: [f32; 3], derived: [f32; 3]) -> Option<[f32; 3]> {
        // Screen up in `[I1]` axes: the matrix's screen-down `DOS` row negated, then `x` and `y`.
        let [x, y, z] = self.view_matrix?[1].map(f32::from);
        let own = normalized([x, y, -z])?;
        let along = dot(derived, forward);
        let [dx, dy, dz] = derived;
        let [fx, fy, fz] = forward;
        let across = normalized([dx - along * fx, dy - along * fy, dz - along * fz]);
        if across.is_some_and(|a| dot(own, a) >= UP_AGREES_COS) {
            None
        } else {
            Some(own)
        }
    }
}

impl Default for ViewCamera {
    fn default() -> Self {
        Self::from_authored(&CameraTransform::default())
    }
}

/// `point` taken through the column-major affine `matrix`.
pub(super) fn transform_point(matrix: &[f32; 16], point: [f32; 3]) -> [f32; 3] {
    let [x, y, z] = point;
    [
        matrix[0] * x + matrix[4] * y + matrix[8] * z + matrix[12],
        matrix[1] * x + matrix[5] * y + matrix[9] * z + matrix[13],
        matrix[2] * x + matrix[6] * y + matrix[10] * z + matrix[14],
    ]
}

/// The column-major product `a * b`.
pub(super) fn mat4_mul(a: &[f32; 16], b: &[f32; 16]) -> [f32; 16] {
    let (a_cols, _) = a.as_chunks::<4>();
    let (b_cols, _) = b.as_chunks::<4>();
    let mut out = [0.0; 16];
    let (out_cols, _) = out.as_chunks_mut::<4>();
    for (out_col, b_col) in out_cols.iter_mut().zip(b_cols) {
        for (a_col, &weight) in a_cols.iter().zip(b_col) {
            for (o, &v) in out_col.iter_mut().zip(a_col) {
                *o += v * weight;
            }
        }
    }
    out
}

/// A camera's LOD-gate words, computed once for every gate tested against it in a frame.
///
/// [`Self::holds`] and [`Self::view_depth_exceeds`] agree with
/// [`CameraTransform::lod_keeps_subtree`], [`CameraTransform::scale_reach_keeps`] and
/// [`CameraTransform::view_depth_exceeds`] bit for bit: they repeat those methods' operations in
/// their order on words those methods recompute per call.
#[derive(Clone, Copy, Debug)]
pub struct GateView {
    eye: [f32; 3],
    forward: [f32; 3],
    /// The length of `forward`, `<= 0.0` for a camera with no view direction.
    len: f32,
    /// The lens words of [`CameraTransform::lod_lens_words`].
    mantissa: u16,
    shift: u8,
    /// `2 << shift`, the divisor of the zoomed depth.
    depth_scale: f32,
}

impl GateView {
    /// The gate words of `camera`.
    #[must_use]
    pub fn new(camera: &CameraTransform) -> Self {
        let (mantissa, shift) = camera.lod_lens_words();
        let forward = [
            camera.target[0] - camera.eye[0],
            camera.target[1] - camera.eye[1],
            camera.target[2] - camera.eye[2],
        ];
        let len =
            (forward[0] * forward[0] + forward[1] * forward[1] + forward[2] * forward[2]).sqrt();
        Self {
            eye: camera.eye,
            forward,
            len,
            mantissa,
            shift,
            depth_scale: f32::from(2u16 << shift),
        }
    }

    /// Whether the camera draws what stands behind `gate`: a `LodBranch` or `ScaleReach` holds
    /// as the world's gate nodes do in the renderer; any other condition holds. Test a
    /// `BeyondDepth` gate with [`Self::view_depth_exceeds`] instead.
    #[must_use]
    pub fn holds(&self, gate: &VisibilityCondition) -> bool {
        match *gate {
            VisibilityCondition::LodBranch {
                point,
                ext,
                splitdist,
                near,
            } => self.lod_keeps_subtree(point, ext, splitdist) == near,
            VisibilityCondition::ScaleReach { point, scale_index } => {
                self.scale_reach_keeps(point, scale_index)
            }
            _ => true,
        }
    }

    /// `point`'s distance along the view axis; the caller has ruled out `len <= 0.0`.
    fn along(&self, point: [f32; 3]) -> f32 {
        ((point[0] - self.eye[0]) * self.forward[0]
            + (point[1] - self.eye[1]) * self.forward[1]
            + (point[2] - self.eye[2]) * self.forward[2])
            / self.len
    }

    /// [`CameraTransform::lod_keeps_subtree`] on the stored words.
    #[expect(
        clippy::arithmetic_side_effects,
        reason = "ext is a 16-bit word, splitdist at most 255 times one and the mantissa a u16, so the i64 maths cannot overflow"
    )]
    fn lod_keeps_subtree(&self, point: [f32; 3], ext: i32, splitdist: i32) -> bool {
        if self.len <= 0.0 {
            return true;
        }
        let depth = (self.along(point) / self.depth_scale).floor();
        let half = i64::from(ext >> 1);
        let split = i64::from(splitdist);
        let threshold = if split < half {
            split
        } else {
            half + (((split - half) * i64::from(self.mantissa)) >> 16)
        };
        depth <= threshold as f32
    }

    /// [`CameraTransform::view_depth_exceeds`] on the stored words.
    #[must_use]
    pub fn view_depth_exceeds(&self, point: [f32; 3], depth: f32) -> bool {
        if self.len <= 0.0 {
            return true;
        }
        self.along(point) / self.depth_scale > depth
    }

    /// [`CameraTransform::scale_reach_keeps`] on the stored words.
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "the coordinate is clamped to 0..=65535 first, PLAYONE's 16-bit high word"
    )]
    fn scale_reach_keeps(&self, point: [f32; 3], scale_index: u8) -> bool {
        let largest = point
            .iter()
            .zip(&self.eye)
            .map(|(p, e)| (p - e).abs())
            .fold(0.0f32, f32::max);
        let high = largest.clamp(0.0, 65535.0) as u16;
        let s = 17u32.saturating_sub(high.leading_zeros());
        let gap = (u32::from(scale_index).saturating_add(s)).saturating_sub(16);
        gap <= u32::from(self.shift).saturating_add(7)
    }
}

/// Which of the world's [`GateNode`]s a camera leaves open on one frame.
#[derive(Debug, Default)]
pub(super) struct OpenGates(Vec<bool>);

impl OpenGates {
    /// The nodes of `nodes` open under `view`.
    pub(super) fn new(view: &GateView, nodes: &[GateNode]) -> Self {
        Self(open_nodes(nodes, |gate| view.holds(gate)))
    }

    /// Whether the branch at `node` is open; [`GateNode::ROOT`] always is, and a node past the
    /// tree never is.
    pub(super) fn is_open(&self, node: u32) -> bool {
        node == GateNode::ROOT || self.0.get(node as usize).copied().unwrap_or(false)
    }
}

/// One forward pass over `nodes`, each after its parent: a node is open when its parent is and
/// `holds` accepts its gate, which a closed parent spares.
fn open_nodes(
    nodes: &[GateNode],
    mut holds: impl FnMut(&VisibilityCondition) -> bool,
) -> Vec<bool> {
    let mut open: Vec<bool> = Vec::with_capacity(nodes.len());
    for node in nodes {
        let parent_open = node.parent == GateNode::ROOT
            || open.get(node.parent as usize).copied().unwrap_or(false);
        open.push(parent_open && holds(&node.gate));
    }
    open
}

/// The camera's heading: the angle about `+Y` from `+Z` to its look direction.
///
/// `PLAYONE` builds the matrix a view-facing shape is drawn through (`work:0x809C`) from the
/// view slot's roll and pitch with the yaw zeroed (image `0x12C2`), so the shape turns with
/// the yaw alone (`research/playone-exe/sod-vm-generators.md#model-frame-the-other-generators`).
/// The look direction's heading is taken to equal that yaw; past vertical it is half a turn off,
/// and a camera looking straight down gets heading 0 where `PLAYONE` still has its yaw word.
pub(super) fn camera_heading(camera: &CameraTransform) -> f32 {
    let [fx, _, fz] = [
        camera.target[0] - camera.eye[0],
        camera.target[1] - camera.eye[1],
        camera.target[2] - camera.eye[2],
    ];
    fx.atan2(fz)
}

/// Column-major matrix that turns a model by `heading` about `+Y` and stands it at
/// `position`: the model's `+Z` lies along the camera's look direction seen from above.
pub(super) fn facing_matrix(heading: f32, position: [f32; 3]) -> [f32; 16] {
    let (sin, cos) = heading.sin_cos();
    let [x, y, z] = position;
    [
        cos, 0.0, -sin, 0.0, 0.0, 1.0, 0.0, 0.0, sin, 0.0, cos, 0.0, x, y, z, 1.0,
    ]
}

/// An actor's model-to-world `matrix`, with its shape's ground offset taken back out.
///
/// The decoder lifts every vertex by the header's `ground_y_offset`, which stands a world
/// prop on the ground it is placed at. Heuristic: a film actor's position is taken as its
/// model origin, so the lift is undone along the actor's own +Y. Drawing actors with the
/// lift put them about 10 rows above the capture on `CTRY.FLM`, and a sweep of the removed
/// fraction peaks at exactly one offset on both films. `PLAYONE.EXE` applies the lift only
/// when it places scene-tree shapes; its actor draw `0x1D5F` does not read it
/// (research/formats/auxiliary/scenery.md section 3.3).
pub(super) fn lifted(mut matrix: [f32; 16], shape: &SodModelIr) -> [f32; 16] {
    if let Some(header) = shape.decode().map(|record| record.header) {
        let lift = -f32::from(header.ground_y_offset) * header.scale_factor;
        let [_, _, _, _, ux, uy, uz, _, _, _, _, _, tx, ty, tz, _] = &mut matrix;
        *tx += *ux * lift;
        *ty += *uy * lift;
        *tz += *uz * lift;
    }
    matrix
}

pub(super) fn distance(a: [f32; 3], b: [f32; 3]) -> f32 {
    let d = [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
    (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt()
}

/// Widest display aspect the corner-depth bound allows for: 32:9. The viewer looks widen the
/// 4:3 frame Hor+ (`letterbox::widening` in stunt-render), so its half-width over half-height in
/// raster units is 1.2 times the display aspect (1.6 at 4:3). `widening` has no cap: in a
/// wider window a gate open only in the side margins shows its far stand-in.
const WIDEST_FRAME_ASPECT: f32 = 32.0 / 9.0;

/// Smallest view-space depth over distance inside any frame `cameras` draw: at the corner of
/// the widest one, whose half-width is 1.2 times its half-height at
/// [`WIDEST_FRAME_ASPECT`], so `1 / sqrt(1 + (1 + (1.2 * WIDEST_FRAME_ASPECT)^2) *
/// tan(fov / 2)^2)`, about 0.504 for the default frame. Each interval is bounded by its wider
/// base under either endpoint's lens, as [`max_magnification`] bounds the narrowest. 1.0 with no
/// cameras.
pub(super) fn min_corner_depth(cameras: &[CameraTransform]) -> f32 {
    let widest_squared = 1.0 + (1.2 * WIDEST_FRAME_ASPECT).powi(2);
    cameras
        .iter()
        .zip(cameras.iter().skip(1).chain(cameras.last()))
        .flat_map(|(a, b)| {
            let base = a.fov_degrees.max(b.fov_degrees);
            [a, b].map(|lens| {
                let bound = CameraTransform {
                    fov_degrees: base,
                    ..*lens
                };
                let half = (ViewCamera::from_authored(&bound).fov_degrees.to_radians() / 2.0).tan();
                1.0 / (1.0 + widest_squared * half * half).sqrt()
            })
        })
        .filter(|ratio| ratio.is_finite())
        .fold(1.0, f32::min)
}

/// The level-of-detail stretches of a film's camera path through the slice cameras `cameras`
/// (time order).
///
/// A segment to the next camera unless that one cuts from it
/// (`cut_from_previous`), with the larger lens shift and the [`min_corner_depth`] of its two
/// ends; and a point span for a camera no segment touches. The eye moves on a straight lerp
/// and the lens on a monotone one between slices, so each span bounds every tick between.
#[expect(
    clippy::arithmetic_side_effects,
    reason = "`i` comes from enumerating a slice, so `i + 1` cannot overflow, and `i - 1` is guarded by `i == 0 ||`"
)]
pub(super) fn lod_spans(cameras: &[CameraTransform]) -> Vec<LodSpan> {
    let joined = |i: usize| {
        cameras
            .get(i + 1)
            .is_some_and(|next| !next.cut_from_previous)
    };
    let mut spans = Vec::with_capacity(cameras.len());
    for (i, camera) in cameras.iter().enumerate() {
        if let Some(next) = cameras.get(i + 1).filter(|_| joined(i)) {
            spans.push(LodSpan {
                a: camera.eye,
                b: next.eye,
                shift: camera.lod_lens_words().1.max(next.lod_lens_words().1),
                corner_depth: min_corner_depth(&[*camera, *next]),
            });
        } else if i == 0 || !joined(i - 1) {
            spans.push(LodSpan {
                a: camera.eye,
                b: camera.eye,
                shift: camera.lod_lens_words().1,
                corner_depth: min_corner_depth(&[*camera]),
            });
        }
    }
    spans
}

/// How many props the scenery walk places along `timeline`'s camera path through `scenery`, at
/// `detail` times `PLAYONE`'s level of detail with only the shape ids `models` placeable; `None`
/// for a film with no slices.
///
/// Taken before the sub-pixel cull, so it is at least the [`super::WorldStats::props_placed`]
/// of a scene loaded with these models at this detail.
#[expect(
    clippy::implicit_hasher,
    reason = "the walk's `place_props_among` takes the default hasher's set, so a generic one would not reach it"
)]
#[must_use]
pub fn film_prop_count(
    timeline: &FilmTimeline,
    scenery: SceneryTree<'_>,
    models: &HashSet<u16>,
    detail: u8,
) -> Option<usize> {
    let cameras: Vec<CameraTransform> = timeline
        .slices()
        .iter()
        .map(|slice| slice.record.camera)
        .collect();
    prop_count(&cameras, scenery, models, detail)
}

/// [`film_prop_count`] for the slice cameras `cameras` (time order).
fn prop_count(
    cameras: &[CameraTransform],
    scenery: SceneryTree<'_>,
    models: &HashSet<u16>,
    detail: u8,
) -> Option<usize> {
    if cameras.is_empty() {
        return None;
    }
    Some(
        place_props_among(scenery, models, &lod_spans(cameras), detail)
            .props
            .len(),
    )
}

/// Largest magnification over PLAYONE's default lens that `cameras` draw, at least 1.0,
/// so a caller-built timeline with a narrow base is covered too. Base and lens interpolate
/// separately between slices, so each interval is bounded by its narrower base under
/// either endpoint's lens: a zero lens keeps the base field of view, so the stronger lens
/// is not always the larger `lens_zoom()`.
pub(super) fn max_magnification(cameras: &[CameraTransform]) -> f32 {
    let default_half = (PLAYONE_FOV_Y_DEGREES.to_radians() / 2.0).tan();
    cameras
        .iter()
        .zip(cameras.iter().skip(1).chain(cameras.last()))
        .flat_map(|(a, b)| {
            let base = a.fov_degrees.min(b.fov_degrees);
            [a, b].map(|lens| {
                let bound = CameraTransform {
                    fov_degrees: base,
                    ..*lens
                };
                let fov = ViewCamera::from_authored(&bound).fov_degrees;
                default_half / (fov.to_radians() / 2.0).tan()
            })
        })
        .filter(|zoom| zoom.is_finite())
        .fold(1.0, f32::max)
}

#[cfg(test)]
pub(in crate::scene) mod tests {
    use super::*;
    use crate::contracts::trajectory::DEFAULT_CAMERA_LENS;
    use crate::flm::blend_camera;

    /// The default authored camera with this field of view and lens.
    fn camera(fov_degrees: f32, lens: u16) -> CameraTransform {
        CameraTransform {
            fov_degrees,
            lens,
            ..CameraTransform::default()
        }
    }

    fn drawn_magnification(camera: &CameraTransform) -> f32 {
        let fov = ViewCamera::from_authored(camera).fov_degrees;
        (PLAYONE_FOV_Y_DEGREES.to_radians() / 2.0).tan() / (fov.to_radians() / 2.0).tan()
    }

    /// The fine shape of [`one_node`]'s `SP_1NODE`.
    pub(in crate::scene) const LEAF: u16 = 0x0105;
    /// The stand-in shape of [`one_node`]'s `SP_1NODE`.
    pub(in crate::scene) const STAND_IN: u16 = 0x0200;

    /// A byte pointer to word `word` in a `SCENERY.scn` buffer.
    fn ptr(word: usize) -> i32 {
        i32::try_from(word.saturating_mul(2)).unwrap()
    }

    /// `words` as `SCENERY.scn` bytes.
    pub(in crate::scene) fn scn(words: &[i32]) -> Vec<u8> {
        words.iter().flat_map(|w| w.to_le_bytes()).collect()
    }

    /// An `SP_POS` at `[I1]` (300, 0, 0) over an `SP_1NODE` of extent 10 and split 105.
    pub(in crate::scene) fn one_node() -> Vec<i32> {
        vec![
            0,
            0,
            -300,
            0,
            0,
            ptr(6),
            2,
            i32::from(STAND_IN),
            10,
            105,
            ptr(11),
            10,
            i32::from(LEAF),
        ]
    }

    /// A `LodBranch` whose `near` flag the tests below read back as its verdict.
    fn branch(near: bool) -> VisibilityCondition {
        VisibilityCondition::LodBranch {
            point: [0.0; 3],
            ext: 0,
            splitdist: 0,
            near,
        }
    }

    #[test]
    fn a_closed_branch_closes_every_branch_under_it_and_spares_their_tests() {
        // Node 0 is closed; 1 and 2 hang under it, 3 under the root, 4 under 3.
        let node = |near, parent| GateNode {
            gate: branch(near),
            parent,
        };
        let nodes = [
            node(false, GateNode::ROOT),
            node(true, 0),
            node(true, 1),
            node(true, GateNode::ROOT),
            node(true, 3),
        ];
        let mut tested = Vec::new();
        let open = open_nodes(&nodes, |gate| {
            tested.push(*gate);
            matches!(gate, VisibilityCondition::LodBranch { near: true, .. })
        });
        assert_eq!(open, [false, false, false, true, true]);
        assert_eq!(tested.len(), 3, "only nodes 0, 3 and 4 are tested");
    }

    #[test]
    fn open_gates_treat_the_root_as_open_and_a_stray_node_as_closed() {
        let view = GateView::new(&CameraTransform::default());
        let open = OpenGates::new(&view, &[]);
        assert!(open.is_open(GateNode::ROOT));
        assert!(!open.is_open(0));
    }

    #[test]
    fn a_zero_lens_beside_a_nonzero_lens_bounds_at_its_full_base() {
        // Lens 0 draws at the full 20 degree base (about 2.22x); lens 4096 widens it.
        let cameras = [camera(20.0, 0), camera(20.0, 4096)];
        let zero = drawn_magnification(&cameras[0]);
        assert!(zero > 2.0, "zero-lens magnification {zero}");
        let bound = max_magnification(&cameras);
        assert!(bound >= zero - 1e-4, "bound {bound} below {zero}");
    }

    #[test]
    fn an_interval_takes_its_narrower_base_under_its_stronger_lens() {
        let cameras = [camera(50.0, DEFAULT_CAMERA_LENS), camera(140.0, u16::MAX)];
        let mixed = drawn_magnification(&camera(50.0, u16::MAX));
        assert!(max_magnification(&cameras) >= mixed - 1e-4);
    }

    /// The hoisted gate words give the verdicts of the camera's own three gate tests, on a
    /// spread of eyes, lenses and points either side of each cut.
    #[test]
    fn a_gate_view_agrees_with_the_camera_gate_tests() {
        let eyes = [[0.0, 0.0, 0.0], [10.5, -3.25, 800.0], [-9000.0, 40.0, 17.0]];
        let targets = [
            [0.0, 0.0, 100.0],
            [10.5, -3.25, 800.0],
            [300.0, 50.0, -20.0],
        ];
        let lenses = [0u16, 1, 4096, 12288, 20480, 44236, 65535];
        let coords = [
            -70_000.0f32,
            -8192.0,
            -1200.0,
            -1.0,
            0.0,
            0.5,
            199.0,
            200.0,
            204.0,
            1198.0,
            1200.0,
            8191.9,
            8192.0,
            16_383.0,
            16_384.0,
            30_000.0,
            70_000.0,
        ];
        let mut cameras = Vec::new();
        for (eye, target) in eyes.iter().zip(&targets).chain([(&eyes[0], &targets[1])]) {
            for lens in lenses {
                cameras.push(CameraTransform {
                    eye: *eye,
                    target: *target,
                    lens,
                    ..CameraTransform::default()
                });
            }
        }
        // A camera with no view direction keeps every depth gate.
        cameras.push(CameraTransform {
            eye: [1.0, 2.0, 3.0],
            target: [1.0, 2.0, 3.0],
            ..CameraTransform::default()
        });
        let mut checked = 0u32;
        for camera in &cameras {
            let view = GateView::new(camera);
            for &x in &coords {
                for &z in &coords {
                    let point = [x, x * 0.5 - z, z];
                    for (ext, splitdist) in
                        [(400, 600), (400, 100), (0, 0), (65535, 65535), (30, 30)]
                    {
                        let tested = camera.lod_keeps_subtree(point, ext, splitdist);
                        assert_eq!(
                            view.lod_keeps_subtree(point, ext, splitdist),
                            tested,
                            "{point:?} {ext} {splitdist} {camera:?}"
                        );
                        for near in [true, false] {
                            let gate = VisibilityCondition::LodBranch {
                                point,
                                ext,
                                splitdist,
                                near,
                            };
                            assert_eq!(view.holds(&gate), tested == near, "{point:?} {camera:?}");
                            checked += 1;
                        }
                    }
                    for depth in [-50.0f32, 0.0, 50.0, 100.0, 800.0] {
                        assert_eq!(
                            view.view_depth_exceeds(point, depth),
                            camera.view_depth_exceeds(point, depth),
                            "{point:?} {depth} {camera:?}"
                        );
                        checked += 1;
                    }
                    for scale_index in 0..=24 {
                        let gate = VisibilityCondition::ScaleReach { point, scale_index };
                        assert_eq!(
                            view.scale_reach_keeps(point, scale_index),
                            camera.scale_reach_keeps(point, scale_index),
                            "{point:?} {scale_index} {camera:?}"
                        );
                        assert_eq!(
                            view.holds(&gate),
                            camera.scale_reach_keeps(point, scale_index),
                            "{point:?} {scale_index} {camera:?}"
                        );
                        checked += 1;
                    }
                }
            }
            assert!(view.holds(&VisibilityCondition::Always));
        }
        assert!(checked > 50_000, "{checked}");
    }

    #[test]
    fn the_default_lens_bounds_at_one() {
        let cameras = [camera(PLAYONE_FOV_Y_DEGREES, DEFAULT_CAMERA_LENS)];
        assert!((max_magnification(&cameras) - 1.0).abs() < 1e-4);
        assert_eq!(max_magnification(&[]), 1.0);
        let default_frame = min_corner_depth(&[CameraTransform::default()]);
        assert!((default_frame - 0.504).abs() < 1e-3, "{default_frame}");
        let wide = CameraTransform {
            fov_degrees: 120.0,
            ..CameraTransform::default()
        };
        assert!(min_corner_depth(&[CameraTransform::default(), wide]) < 0.3);
    }

    #[test]
    fn lod_spans_breaks_at_cuts_and_covers_every_camera_once() {
        let zoomed_lens = 44236;
        let camera = |eye: [f32; 3], lens: u16, cut_from_previous: bool| CameraTransform {
            eye,
            cut_from_previous,
            lens,
            ..CameraTransform::default()
        };
        let cameras = [
            camera([0.0, 0.0, 0.0], DEFAULT_CAMERA_LENS, false),
            camera([10.0, 0.0, 0.0], zoomed_lens, false),
            camera([20.0, 0.0, 0.0], DEFAULT_CAMERA_LENS, true),
            camera([30.0, 0.0, 0.0], DEFAULT_CAMERA_LENS, false),
        ];
        assert!(cameras[1].lod_lens_words().1 > cameras[0].lod_lens_words().1);
        let spans = lod_spans(&cameras);
        assert_eq!(spans.len(), 2, "{spans:?}");
        assert_eq!(
            spans[0],
            LodSpan {
                a: cameras[0].eye,
                b: cameras[1].eye,
                shift: cameras[1].lod_lens_words().1,
                corner_depth: min_corner_depth(&cameras[0..2]),
            }
        );
        assert_eq!(
            spans[1],
            LodSpan {
                a: cameras[2].eye,
                b: cameras[3].eye,
                shift: cameras[3].lod_lens_words().1,
                corner_depth: min_corner_depth(&cameras[2..4]),
            }
        );

        let single = lod_spans(&cameras[..1]);
        assert_eq!(
            single,
            [LodSpan {
                a: cameras[0].eye,
                b: cameras[0].eye,
                shift: cameras[0].lod_lens_words().1,
                corner_depth: min_corner_depth(&cameras[..1]),
            }]
        );
        assert!(lod_spans(&[]).is_empty());
    }

    /// Camera paths that open [`one_node`]'s gate, one of them across a cut.
    pub(in crate::scene) fn gate_timelines() -> [Vec<CameraTransform>; 4] {
        let aimed = |eye: [f32; 3], lens: u16, cut_from_previous: bool| CameraTransform {
            eye,
            target: [300.0, 0.0, 0.0],
            lens,
            cut_from_previous,
            ..CameraTransform::default()
        };
        let off_axis = |z: f32| CameraTransform {
            eye: [-200.0, 0.0, z],
            target: [-200.0, 0.0, 0.0],
            fov_degrees: 120.0,
            ..CameraTransform::default()
        };
        [
            vec![
                aimed([300.0, 0.0, 6000.0], DEFAULT_CAMERA_LENS, false),
                aimed([300.0, 0.0, 4300.0], 20480, false),
                aimed([300.0, 0.0, 2600.0], 44236, false),
                aimed([300.0, 0.0, 900.0], 44236, false),
            ],
            vec![
                aimed([300.0, 0.0, 1000.0], 44236, false),
                aimed([300.0, 0.0, 150.0], DEFAULT_CAMERA_LENS, false),
                aimed([5000.0, 0.0, 5000.0], DEFAULT_CAMERA_LENS, true),
                aimed([5000.0, 0.0, 4900.0], DEFAULT_CAMERA_LENS, false),
            ],
            vec![off_axis(200.0), off_axis(600.0)],
            // Only the zoomed end's lens reaches the node: a segment bounded by its first
            // end's lens alone would miss it.
            vec![
                aimed([300.0, 0.0, 1300.0], DEFAULT_CAMERA_LENS, false),
                aimed([300.0, 0.0, 1100.0], 44236, false),
            ],
        ]
    }

    #[test]
    fn every_gate_a_sampled_camera_opens_has_both_branches_placed() {
        let timelines = gate_timelines();
        let words = scn(&one_node());
        let models = HashSet::from([LEAF, STAND_IN]);
        let gate = VisibilityCondition::LodBranch {
            point: [300.0, 0.0, 0.0],
            ext: 10,
            splitdist: 105,
            near: true,
        };
        for (index, cameras) in timelines.iter().enumerate() {
            let spans = lod_spans(cameras);
            let placements = place_props_among(words.as_slice().into(), &models, &spans, 1);
            let placed: Vec<u16> = placements.props.iter().map(|p| p.shape).collect();
            let mut opened = 0u32;
            for pair in cameras.windows(2) {
                let [a, b] = pair else { continue };
                for k in 0..=100 {
                    let alpha = k as f32 / 100.0;
                    let sampled = if b.cut_from_previous && alpha < 1.0 {
                        *a
                    } else {
                        blend_camera(a, b, alpha)
                    };
                    if GateView::new(&sampled).holds(&gate) {
                        opened += 1;
                        assert!(
                            placed.contains(&LEAF),
                            "timeline {index} camera {sampled:?} opened the gate but placed {placed:?}"
                        );
                    }
                }
            }
            assert!(opened > 0, "timeline {index} opened no gate");
        }
    }

    #[test]
    fn film_prop_count_follows_the_camera_path_and_the_placeable_shapes() {
        let words = scn(&one_node());
        let tree = || SceneryTree::Scn(&words);
        let at = |eye: [f32; 3]| CameraTransform {
            eye,
            target: [300.0, 0.0, 0.0],
            lens: DEFAULT_CAMERA_LENS,
            ..CameraTransform::default()
        };
        let both = HashSet::from([LEAF, STAND_IN]);
        // 20 m from the node: inside its reach, so both branches are placed.
        assert_eq!(
            prop_count(&[at([300.0, 0.0, 20.0])], tree(), &both, 1),
            Some(2)
        );
        // About 6.9 km away: only the stand-in.
        assert_eq!(
            prop_count(&[at([5000.0, 0.0, 5000.0])], tree(), &both, 1),
            Some(1)
        );
        // A shape with no model is not placed.
        let stand_in_only = HashSet::from([STAND_IN]);
        assert_eq!(
            prop_count(&[at([300.0, 0.0, 20.0])], tree(), &stand_in_only, 1),
            Some(1)
        );
        // No cameras, no count.
        assert_eq!(prop_count(&[], tree(), &both, 1), None);
    }

    /// The facing matrix stands the model at its position with `+Y` up and turns its `+Z`
    /// onto the camera's look direction seen from above.
    #[test]
    fn a_view_facing_matrix_turns_model_z_onto_the_look_direction_from_above() {
        let camera = CameraTransform {
            eye: [10.0, 50.0, 10.0],
            target: [13.0, -20.0, 14.0],
            ..CameraTransform::default()
        };
        let m = facing_matrix(camera_heading(&camera), [1.0, 2.0, 3.0]);
        let near = |a: &[f32], b: &[f32]| a.iter().zip(b).all(|(x, y)| (x - y).abs() < 1e-6);
        assert!(near(&m[8..12], &[0.6, 0.0, 0.8, 0.0]), "+Z {:?}", &m[8..12]);
        assert!(near(&m[4..8], &[0.0, 1.0, 0.0, 0.0]), "+Y {:?}", &m[4..8]);
        assert!(near(&m[0..4], &[0.8, 0.0, -0.6, 0.0]), "+X {:?}", &m[0..4]);
        assert_eq!(&m[12..], &[1.0, 2.0, 3.0, 1.0]);
    }
}
