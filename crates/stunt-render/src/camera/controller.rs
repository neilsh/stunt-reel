//! The camera uniform, the free camera and [`CameraController`].

use glam::{DMat4, DVec3, Mat4, Vec3, camera::rh};
use stunt_core::contracts::trajectory::{CameraTransform, PLAYONE_FOV_Y_DEGREES};
use stunt_core::contracts::{DrawWords, RegisterTape};
use stunt_core::scene::ViewCamera;
use stunt_core::sod::ShadeLight;

use super::{DEFAULT_FAR_CLIP, DEFAULT_FOV_DEGREES, DEFAULT_NEAR_CLIP, MODE13H_PROJECTION_ASPECT};
use crate::sky::{SkyCamera, SkyLayout};

/// GPU uniform buffer structure for camera uniforms matching WGSL `@group(0) @binding(0)`.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
pub struct CameraUniform {
    /// The view's rotation, then the projection, column-major: eye-relative space to clip
    /// space. It carries no translation; each draw's matrix arrives eye-relative
    /// ([`eye_relative_matrix`]).
    pub rotation_proj: [f32; 16],
    /// Half a Mode 13h pixel of the view in NDC, `[x, y]`: the offset that widens a line
    /// vertex (`SodVertex::flags` bit 3) to a one-pixel line.
    pub line_half_ndc: [f32; 2],
    /// The lens zoom over `PLAYONE`'s default lens: the factor a disc's rim vertex
    /// (`SodVertex::flags` bit 6) has its depth offset from the disc's centre scaled by.
    pub disc_depth_scale: f32,
    /// The eye-relative height of the ground plane (world height 0), which painted actors
    /// are not hidden by (`mode13h.wgsl` `painted_depth`).
    pub ground_y: f32,
    /// The sky band walk's step in columns a row (`sky.rs` `SkyWalk::step`): its integer part
    /// and its 16-bit fraction.
    pub sky_step: [u32; 2],
    /// How many sky band edges are drawn.
    pub sky_edge_count: u32,
    /// Bit 0: the sun disc is drawn; bit 1: the last band fill covers it; bit 2: the band
    /// past an edge lies left of the walk; bit 3: the view is upside down.
    pub sky_flags: u32,
    /// The sky index above the first edge, then below each drawn edge.
    pub sky_colours: [u32; 16],
    /// The sun disc's centre pixel `[x, y]` and radius, then padding.
    pub sun_disc: [i32; 4],
    /// Each drawn band edge's clipped segment (`sky.rs` `SkyLayout::spans`), then padding.
    pub sky_spans: [[i32; 4]; 16],
    /// The eye-relative direction a shape vertex moves by per register unit of its
    /// `SodVertex::floor_bias`, `[x, y, z, 0]`: one unit left, one up and one nearer in view
    /// space, as `PLAYONE`'s floors move its integer registers, in a default lens's units
    /// scaled by the lens's zoom of each axis; zero for a parallel view. `w` is 1 for an
    /// authored camera's perspective, whose discs `PLAYONE`'s eye-plane skip drops, else 0.
    pub floor_step: [f32; 4],
    /// Each terrain patch's place in the scenery walk's paint order at this frame's eye, one
    /// per `MAP.BIN` area by index, four to a row ([`terrain_ranks`]); 0 for an area with no
    /// place, and all 0 before a frame sets them.
    pub terrain_ranks: [[u32; 4]; TERRAIN_RANK_ROWS],
}

/// Rows of [`CameraUniform::terrain_ranks`]: room for 256 areas, more than `MAP.BIN`'s 179
/// records.
pub const TERRAIN_RANK_ROWS: usize = 64;

/// `ranks` (one per area, [`stunt_core::scene::SceneFrame::terrain_ranks`]) laid out as
/// [`CameraUniform::terrain_ranks`] holds them; an area past its room gets no place.
#[must_use]
pub fn terrain_ranks(ranks: &[u16]) -> [[u32; 4]; TERRAIN_RANK_ROWS] {
    let mut rows = [[0; 4]; TERRAIN_RANK_ROWS];
    for (slot, &rank) in rows.as_flattened_mut().iter_mut().zip(ranks) {
        *slot = u32::from(rank);
    }
    rows
}

/// Half a Mode 13h pixel in NDC, `[x, y]`, for a view `320 * widen` raster pixels wide
/// ([`CameraController::widen`]) whose projection squeezes its vertical scale by `y_scale` into
/// `MODE13H_HEIGHT / y_scale` rows (`CameraController::projection_y_scale`).
#[must_use]
fn line_half_ndc(y_scale: f32, widen: f32) -> [f32; 2] {
    [1.0 / raster_columns(widen), y_scale / 200.0]
}

/// The width in raster pixels of a view `widen` times as wide as the Mode 13h raster: exactly 320
/// at a `widen` of 1.
#[must_use]
pub(crate) fn raster_columns(widen: f32) -> f32 {
    320.0 * widen
}

impl Default for CameraUniform {
    fn default() -> Self {
        Self {
            rotation_proj: Mat4::IDENTITY.to_cols_array(),
            line_half_ndc: line_half_ndc(1.0, 1.0),
            disc_depth_scale: 1.0,
            ground_y: 0.0,
            sky_step: [0; 2],
            sky_edge_count: 0,
            sky_flags: 0,
            sky_colours: [238; 16],
            sun_disc: [0; 4],
            sky_spans: [[0; 4]; 16],
            floor_step: [0.0; 4],
            terrain_ranks: [[0; 4]; TERRAIN_RANK_ROWS],
        }
    }
}

/// `model` moved to eye-relative space: `translate(-eye) * model`, computed in `f64` and
/// rounded once to `f32`.
///
/// The camera uniform's `rotation_proj` then takes the result to clip space. The only
/// world-scale arithmetic left on the GPU is a world vertex's `position - eye`, whose identity
/// matrix rounds it once in any evaluation order; every other step works on values on the
/// scale of the vertex's distance from the eye (`research/parity/lavapipe/lavapipe-depth-ties.md`).
#[must_use]
pub fn eye_relative_matrix(eye: Vec3, model: &[f32; 16]) -> [f32; 16] {
    let model = DMat4::from_cols_array(&model.map(f64::from));
    (DMat4::from_translation(-DVec3::from(eye)) * model)
        .as_mat4()
        .to_cols_array()
}

/// Operational mode of the presentation camera.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CameraMode {
    /// Tracking the authored cinematic camera track from `.FLM` trajectory stream.
    Authored,
    /// Detached 6-DOF Free-Cam for interactive scene exploration.
    FreeCam,
}

/// Dynamic 6-DOF Free-Cam orientation and position state.
#[derive(Debug, Clone, PartialEq)]
#[expect(
    missing_copy_implementations,
    reason = "navigation state the controller mutates in place; an implicit copy would fork it"
)]
pub struct FreeCamState {
    /// World position in meters.
    pub position: Vec3,
    /// Yaw angle in radians around world +Y axis (0 = looking down -Z).
    pub yaw: f32,
    /// Pitch angle in radians (-PI/2 to PI/2).
    pub pitch: f32,
    /// Movement speed in meters per second.
    pub move_speed: f32,
    /// Mouse look sensitivity in radians per pixel.
    pub look_sensitivity: f32,
}

impl Default for FreeCamState {
    fn default() -> Self {
        Self {
            position: Vec3::new(0.0, 15.0, 60.0),
            yaw: 0.0,
            pitch: -0.15, // Slight downward tilt towards horizon
            move_speed: 30.0,
            look_sensitivity: 0.003,
        }
    }
}

impl FreeCamState {
    /// Computes the normalized forward view direction vector (-Z forward at yaw=0).
    #[must_use]
    pub fn forward(&self) -> Vec3 {
        let cp = self.pitch.cos();
        Vec3::new(self.yaw.sin() * cp, self.pitch.sin(), -self.yaw.cos() * cp).normalize()
    }

    /// Computes the normalized right vector (+X right at yaw=0).
    #[must_use]
    pub fn right(&self) -> Vec3 {
        self.forward().cross(Vec3::Y).normalize()
    }

    /// Computes the normalized up vector (+Y up).
    #[must_use]
    pub fn up(&self) -> Vec3 {
        self.right().cross(self.forward()).normalize()
    }

    /// Translates position along forward/backward axis.
    pub fn move_forward(&mut self, distance: f32) {
        self.position += self.forward() * distance;
    }

    /// Translates position along right/left strafe axis.
    pub fn move_right(&mut self, distance: f32) {
        self.position += self.right() * distance;
    }

    /// Translates position along world vertical axis.
    pub fn move_up(&mut self, distance: f32) {
        self.position += Vec3::Y * distance;
    }

    /// Rotates camera by yaw and pitch deltas (in radians).
    pub fn rotate(&mut self, delta_yaw: f32, delta_pitch: f32) {
        self.yaw += delta_yaw;
        self.pitch = (self.pitch + delta_pitch).clamp(-1.55, 1.55);
    }
}

/// How a [`CameraController`] maps view space onto the target.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Projection {
    /// Perspective at the active camera's vertical field of view.
    Perspective,
    /// Parallel projection spanning `half_height` metres above and below the view axis,
    /// and `half_height * aspect_ratio` to either side; the field of view is ignored.
    Orthographic {
        /// Half the visible height in metres; must be positive.
        half_height: f32,
    },
}

/// Unified presentation camera controller.
#[derive(Debug, Clone)]
pub struct CameraController {
    /// Active camera mode.
    pub mode: CameraMode,
    /// Current authored transform received from trajectory streamer.
    pub authored: ViewCamera,
    /// Detached Free-Cam navigation state.
    pub free_cam: FreeCamState,
    /// Perspective or orthographic projection (defaults to perspective).
    pub projection: Projection,
    /// Projection aspect ratio (defaults to [`MODE13H_PROJECTION_ASPECT`]; the 4:3
    /// presentation of `[I6]` is applied after projection).
    pub aspect_ratio: f32,
    /// Factor applied to the projection's vertical focal scale; above 1.0 squeezes the same
    /// view into a shorter viewport (see `Offscreen::viewport_rows`).
    pub projection_y_scale: f32,
    /// How many times wider than the Mode 13h raster's 320 columns the view is, at the same
    /// vertical field (Hor+): it widens the projection's aspect, [`CameraUniform::line_half_ndc`]'s
    /// raster and the sky's. 1 (the default) everywhere but a viewer look's page wider than 4:3,
    /// where the renderer sets it from the page (`Offscreen::widening`).
    pub widen: f32,
    /// Near clip plane in meters.
    pub near_clip: f32,
    /// Far clip plane in meters, for [`Projection::Orthographic`] only; the perspective
    /// projection is infinite.
    pub far_clip: f32,
}

impl Default for CameraController {
    fn default() -> Self {
        Self {
            mode: CameraMode::Authored,
            authored: ViewCamera::default(),
            free_cam: FreeCamState::default(),
            projection: Projection::Perspective,
            aspect_ratio: MODE13H_PROJECTION_ASPECT,
            projection_y_scale: 1.0,
            widen: 1.0,
            near_clip: DEFAULT_NEAR_CLIP,
            far_clip: DEFAULT_FAR_CLIP,
        }
    }
}

/// Squared sine of the angle between the view direction and `+Y` below which `+Y` cannot be
/// the up vector: `look_at` normalises their cross product, which is not finite there.
const VERTICAL_SIN2: f32 = 1e-6;

/// The up vector of an authored camera: [`authored_up`] rolled about `forward`, unless the
/// view matrix disagrees, as it does straight down or up with a heading, or past vertical.
fn camera_up(camera: &ViewCamera, forward: Vec3) -> Vec3 {
    let mut up = authored_up(forward);
    if camera.roll_radians.abs() > 1e-4 && forward.length_squared() > 1e-4 {
        up = glam::Quat::from_axis_angle(forward, camera.roll_radians) * up;
    }
    camera
        .matrix_up(forward.to_array(), up.to_array())
        .map_or(up, Vec3::from)
}

/// The up vector of an authored camera before roll: `+Y`, or `+Z` when `forward` runs along
/// `+Y` or `-Y`, where `+Y` leaves the view's side axis undefined.
///
/// A camera with a view matrix overrides this ([`ViewCamera::matrix_up`]).
///
/// `+Z` is the orientation of the `vault-balloon` capture at tick 606 (gondola right of the
/// envelope, tree upper left); a straight-up view has no capture, so it takes the same vector.
/// A view within about 0.057 degrees of vertical (`VERTICAL_SIN2`) snaps to `+Z` too, so the
/// picture's turn jumps at that threshold; other views are unchanged.
fn authored_up(forward: Vec3) -> Vec3 {
    if forward.cross(Vec3::Y).length_squared() < VERTICAL_SIN2 && forward.length_squared() > 0.5 {
        Vec3::Z
    } else {
        Vec3::Y
    }
}

/// `PLAYONE`'s words for drawing a scenery object at `pos` (`[I1]` metres) seen from `eye`
/// under `view`, the camera's view matrix (`0x2152..0x21D8`, `0x220B..0x2270`): the matrix is
/// the view's own, and the eye-relative position in `DOS` axes, lifted by the ground offset,
/// is normalised by the bit length `s` of its largest whole metres (`0x31CF`), rotated, and
/// shifted as `0x1B0C` does. `None` where a word does not fit, and, unlike the game, for
/// scale index 0 where the shift would be negative, so that its gates keep their planes.
pub(crate) fn prop_draw_words(
    view: [[i16; 3]; 3],
    eye: Vec3,
    pos: [f32; 3],
    scale_index: u8,
    ground_y_offset: i16,
) -> Option<DrawWords> {
    let lift = f32::from(ground_y_offset) * (-f32::from(scale_index)).exp2();
    let at = [eye.x - pos[0], eye.y - pos[1] - lift, pos[2] - eye.z];
    if !at.iter().all(|v| v.abs() < 65536.0) {
        return None;
    }
    let largest = at.iter().fold(0.0f32, |acc, v| acc.max(v.abs()));
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "below 65536 and not negative, PLAYONE's 16-bit high word"
    )]
    let high = largest as u16;
    // A u16 has at most 16 leading zeros, so this is 1..=17.
    let s = 17u32.saturating_sub(high.leading_zeros());
    // The 16.16 position shifted right by `s` leaves a 16-bit word.
    let word = |v: f32| {
        #[expect(
            clippy::cast_possible_truncation,
            reason = "below 65536 m in magnitude, so 16.16 fits 64 bits"
        )]
        let fixed = (f64::from(v) * 65536.0).floor() as i64;
        i16::try_from(fixed >> s).ok()
    };
    let norm = [word(at[0])?, word(at[1])?, word(at[2])?];
    let mut origin = view.map(|row| {
        let dot = row.iter().zip(norm).fold(0i64, |acc, (&m, v)| {
            acc.saturating_add(i64::from(m).saturating_mul(i64::from(v)))
        });
        #[expect(
            clippy::cast_possible_truncation,
            reason = "the register keeps the high word, as `0824:06B0` does"
        )]
        let high = (dot >> 16) as i16;
        high
    });
    let exponent = i32::from(scale_index)
        .saturating_add(i32::try_from(s).ok()?)
        .saturating_sub(16);
    let shift = if exponent < 0 && scale_index != 0 {
        let down = exponent.unsigned_abs().min(15);
        origin = origin.map(|v| v >> down);
        0
    } else {
        u8::try_from(exponent).ok().filter(|&s| s < 16)?
    };
    Some(DrawWords {
        matrix: view,
        shift,
        origin,
    })
}

/// One actor draw's words, with the register unit in metres and the float view they are of.
struct ActorWords {
    words: DrawWords,
    /// Whether the shape's own unit is coarser than the distance's.
    coarse: bool,
    unit: f32,
    /// World offsets from the eye to view space: the screen rows zoomed and the depth row
    /// shifted as the lens words do.
    lensed: glam::Mat3,
}

/// `v`, a whole number, as a 16-bit word, `None` where it does not fit.
fn whole_word(v: f32) -> Option<i16> {
    #[expect(
        clippy::cast_possible_truncation,
        reason = "the range check keeps the value inside i16"
    )]
    (f32::from(i16::MIN)..=f32::from(i16::MAX))
        .contains(&v)
        .then_some(v as i16)
}

impl CameraController {
    /// Draws through the authored camera: the mode returns to
    /// [`CameraMode::Authored`], leaving the free camera's state untouched for a
    /// later [`Self::use_free_cam`] to reseed.
    pub fn use_authored(&mut self) {
        self.mode = CameraMode::Authored;
    }

    /// Enters free-camera mode from the authored eye and seeds yaw and pitch from its target.
    /// Sets `move_speed` in metres per second and `look_sensitivity` in radians per dragged pixel.
    pub fn use_free_cam(&mut self, move_speed: f32, look_sensitivity: f32) {
        self.seed_free_cam();
        self.mode = CameraMode::FreeCam;
        self.free_cam.move_speed = move_speed;
        self.free_cam.look_sensitivity = look_sensitivity;
    }

    /// Enters the free camera without reseeding it, for a caller that places the
    /// free camera itself before the next draw.
    pub fn enter_free_cam(&mut self) {
        self.mode = CameraMode::FreeCam;
    }

    /// Toggles between authored trajectory playback and interactive Free-Cam.
    pub fn toggle_mode(&mut self) {
        self.mode = match self.mode {
            CameraMode::Authored => {
                self.seed_free_cam();
                CameraMode::FreeCam
            }
            CameraMode::FreeCam => CameraMode::Authored,
        };
    }

    /// Puts the free camera at the authored eye, facing its target.
    fn seed_free_cam(&mut self) {
        self.free_cam.position = Vec3::from(self.authored.eye);
        let to_target = (Vec3::from(self.authored.target) - self.free_cam.position).normalize();
        self.free_cam.pitch = to_target.y.asin().clamp(-1.55, 1.55);
        self.free_cam.yaw = to_target.x.atan2(-to_target.z);
    }

    /// Updates the authored camera transform from a simulation tick.
    pub fn set_authored_transform(&mut self, transform: ViewCamera) {
        self.authored = transform;
    }

    /// Computes the 4x4 view matrix for the active camera state.
    #[must_use]
    pub fn compute_view_matrix(&self) -> Mat4 {
        match self.mode {
            CameraMode::Authored => {
                let eye = Vec3::from(self.authored.eye);
                let target = Vec3::from(self.authored.target);
                let forward = (target - eye).normalize_or_zero();

                let up = camera_up(&self.authored, forward);

                rh::view::look_at_mat4(eye, target, up)
            }
            CameraMode::FreeCam => {
                let eye = self.free_cam.position;
                let target = eye + self.free_cam.forward();
                rh::view::look_at_mat4(eye, target, self.free_cam.up())
            }
        }
    }

    /// Computes the 4x4 projection matrix of [`Self::projection`] at [`Self::aspect_ratio`]
    /// times [`Self::widen`],
    /// with reversed depth: the near plane maps to depth 1 and the far one to 0
    /// (`docs/adr/0054-depth-is-reversed-and-infinite.md`). The perspective projection
    /// has no far plane: its clip z is `near_clip`, so depth is `near_clip / w`.
    #[must_use]
    pub fn compute_proj_matrix(&self) -> Mat4 {
        let mut proj = match self.projection {
            Projection::Perspective => {
                let fov_deg = match self.mode {
                    CameraMode::Authored => self.authored.fov_degrees.clamp(1.0, 160.0),
                    CameraMode::FreeCam => DEFAULT_FOV_DEGREES,
                };
                rh::proj::directx::perspective_infinite_reverse(
                    fov_deg.to_radians(),
                    self.aspect_ratio * self.widen,
                    self.near_clip,
                )
            }
            Projection::Orthographic { half_height } => {
                let half_width = half_height * self.aspect_ratio * self.widen;
                rh::proj::directx::orthographic(
                    -half_width,
                    half_width,
                    -half_height,
                    half_height,
                    // Swapped, so the near plane maps to depth 1 and the far one to 0.
                    self.far_clip,
                    self.near_clip,
                )
            }
        };
        proj.y_axis.y *= self.projection_y_scale;
        proj
    }

    /// Returns the active eye position in world meters.
    #[must_use]
    pub fn eye_position(&self) -> Vec3 {
        match self.mode {
            CameraMode::Authored => Vec3::from(self.authored.eye),
            CameraMode::FreeCam => self.free_cam.position,
        }
    }

    /// The view matrix without its translation: eye-relative space to view space.
    #[must_use]
    pub fn compute_view_rotation(&self) -> Mat4 {
        let mut view = self.compute_view_matrix();
        view.w_axis = glam::Vec4::W;
        view
    }

    /// World space to clip space, `proj * view`, for CPU-side tests of world points; the GPU
    /// takes eye-relative points through [`CameraUniform::rotation_proj`] instead.
    #[must_use]
    pub fn world_view_proj(&self) -> Mat4 {
        self.compute_proj_matrix() * self.compute_view_matrix()
    }

    /// The lens zoom over `PLAYONE`'s default lens, `tan(base / 2) / tan(fov / 2)` of the
    /// perspective's field of view: 1 for the free camera and for an orthographic view.
    #[must_use]
    pub fn disc_depth_scale(&self) -> f32 {
        let fov_deg = match (self.projection, self.mode) {
            (Projection::Perspective, CameraMode::Authored) => {
                self.authored.fov_degrees.clamp(1.0, 160.0)
            }
            _ => return 1.0,
        };
        let zoom =
            (PLAYONE_FOV_Y_DEGREES.to_radians() / 2.0).tan() / (fov_deg.to_radians() / 2.0).tan();
        if zoom.is_finite() && zoom > 0.0 {
            zoom
        } else {
            1.0
        }
    }

    /// The view as `PLAYONE`'s sky code sees it, on the Mode 13h raster widened by
    /// [`Self::widen`]: `320 * widen` pixels wide and `200 / projection_y_scale` rows. An
    /// orthographic view has none.
    pub(super) fn sky_camera(&self) -> Option<SkyCamera> {
        if !matches!(self.projection, Projection::Perspective) {
            return None;
        }
        let view = self.compute_view_rotation().as_dmat4();
        let rows = 200.0 / f64::from(self.projection_y_scale);
        let columns = f64::from(raster_columns(self.widen));
        let proj = self.compute_proj_matrix();
        Some(SkyCamera {
            right: view.row(0).truncate(),
            up: view.row(1).truncate(),
            forward: -view.row(2).truncate(),
            focal: [
                f64::from(proj.x_axis.x) * columns / 2.0,
                f64::from(proj.y_axis.y) * rows / 2.0,
            ],
            centre: [columns / 2.0, rows / 2.0],
            size: [columns, rows],
            zoom: f64::from(self.disc_depth_scale()),
            matrix: match self.mode {
                CameraMode::Authored => self.authored.view_matrix,
                CameraMode::FreeCam => None,
            },
        })
    }

    /// One register unit left, up and nearer in view space, in eye-relative world axes
    /// (`CameraUniform::floor_step`), in units of a default lens's register unit, so longer under
    /// a zoomed lens ([`lens_unit_scales`]); zero for a parallel projection.
    fn floor_step(&self) -> [f32; 4] {
        if !matches!(self.projection, Projection::Perspective) {
            return [0.0; 4];
        }
        let view = self.compute_view_rotation();
        let (screen, depth) = lens_unit_scales(self.disc_depth_scale());
        // The view's rows are its right, up and backward axes in eye-relative world space.
        let step = (view.row(1).truncate() - view.row(0).truncate()) * screen
            + view.row(2).truncate() * depth;
        let authored = self.mode == CameraMode::Authored;
        [step.x, step.y, step.z, f32::from(u8::from(authored))]
    }

    /// `PLAYONE`'s integer words for drawing a shape whose register program is `tape` at
    /// `world` (its model matrix) under the lens word `lens`: the draw matrix `work:0x808A`,
    /// the loaders' shift `work:0x806F` and the object's origin `work:0x8084..0x8088`;
    /// `None` for a parallel view or the free camera, or where a word does not fit.
    ///
    /// The matrix is [`stunt_core::sod::draw_matrix`] of the camera's view matrix and the
    /// actor's `rotation`. Without either (a camera no slot drives, a draw no slot turns) it
    /// is rounded from the float view and `world`, and then the view rows are `PLAYONE`'s right, down and forward, the screen rows scaled by the
    /// lens's Q15 factor and the depth row shifted right by its shift (`0x12DC`), taken back
    /// to the shape's raw frame, half a turn about z from the model's
    /// (`research/playone-exe/sod-vm-generators.md`). `0x31CF` shifts the eye-relative
    /// position right by `s`, one more than the bit length of the whole metres of its largest
    /// coordinate, so a register unit is `2^(s − 15)` m and a raw unit (`2^−scale_index` m)
    /// loads as `2^(16 − scale_index − s)` registers' worth of the matrix's high word, the
    /// shift `scale_index + s − 16`. Where that would be negative, the unit stays the shape's
    /// own, `2^(1 − scale_index)` m, and the shift 0
    /// (`research/playone-exe/scene-walk-actors.md`); scale index 0 is not held, so a close
    /// shape carrying it has no words. The origin is the object's view position in register
    /// units, lifted by the shape's ground offset as `OP_TAP`'s origin is, floored
    /// (`research/playone-exe/sod-vm.md#vector-accumulator`).
    #[must_use]
    pub(crate) fn draw_words(
        &self,
        lens: u16,
        world: &[f32; 16],
        rotation: Option<[f32; 4]>,
        tape: &RegisterTape,
    ) -> Option<DrawWords> {
        self.actor_words(lens, world, rotation, tape)
            .map(|actor| actor.words)
    }

    /// The camera's view matrix, for the perspective view a film slot drives; `None`
    /// otherwise.
    pub(crate) fn authored_view_matrix(&self) -> Option<[[i16; 3]; 3]> {
        matches!(
            (self.projection, self.mode),
            (Projection::Perspective, CameraMode::Authored)
        )
        .then_some(self.authored.view_matrix)
        .flatten()
    }

    /// The bit count `s` of the register unit `2^(s − 15)` m a shape of `scale_index` at
    /// `world` is drawn in, and whether that is the shape's own unit, coarser than the one
    /// its distance gives.
    pub(crate) fn register_unit(&self, world: &[f32; 16], scale_index: u8) -> (u32, bool) {
        let offset = Mat4::from_cols_array(world).w_axis.truncate() - self.eye_position();
        let largest = offset.abs().max_element().clamp(0.0, 65535.0);
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "clamped to 0..=65535 first, PLAYONE's 16-bit high word"
        )]
        let high = largest as u16;
        // A u16 has at most 16 leading zeros, so this is 1..=17.
        let s = 17 - high.leading_zeros();
        // The unit is no finer than the shape's own (`0x1B15..0x1B21`). A shape with no `.SOD`
        // header carries scale index 0, which names no unit, as in the vertex shader.
        let own = 16u32.saturating_sub(u32::from(scale_index));
        if scale_index == 0 || own <= s {
            (s, false)
        } else {
            (own, true)
        }
    }

    /// Where `PLAYONE` puts each of `tape`'s corners on this draw, in the model space of
    /// `world`: `None` unless the shape's own unit is coarser than the one its distance gives
    /// (`research/playone-exe/scene-walk-actors.md` § 7), for a camera no slot drives, a draw
    /// no slot turns (`rotation`), and where [`Self::draw_words`] is.
    ///
    /// Each point is the corner's register plus origin, taken back through this camera's
    /// lensed view, so that the projection puts it where `PLAYONE`'s does.
    #[must_use]
    pub(crate) fn whole_number_corners(
        &self,
        lens: u16,
        world: &[f32; 16],
        rotation: Option<[f32; 4]>,
        tape: &RegisterTape,
    ) -> Option<Vec<[f32; 3]>> {
        // Words rounded from floats are not `PLAYONE`'s.
        self.authored.view_matrix.zip(rotation)?;
        let actor = self.actor_words(lens, world, rotation, tape)?;
        if !actor.coarse {
            return None;
        }
        let back = actor.lensed.inverse();
        let to_model = Mat4::from_cols_array(world).inverse();
        let eye = self.eye_position();
        Some(
            tape.corners(&actor.words)
                .into_iter()
                .map(|point| {
                    let view = Vec3::from_array(point.map(f32::from)) * actor.unit;
                    to_model.transform_point3(back * view + eye).to_array()
                })
                .collect(),
        )
    }

    /// [`Self::draw_words`] with what [`Self::whole_number_corners`] needs beside them.
    fn actor_words(
        &self,
        lens: u16,
        world: &[f32; 16],
        rotation: Option<[f32; 4]>,
        tape: &RegisterTape,
    ) -> Option<ActorWords> {
        if !matches!(
            (self.projection, self.mode),
            (Projection::Perspective, CameraMode::Authored)
        ) {
            return None;
        }
        let (scale, depth_shift) = CameraTransform {
            lens,
            ..CameraTransform::default()
        }
        .lens_words();
        let screen = f32::from(scale) / 32768.0;
        let depth = 1.0 / f32::from(1u16 << depth_shift);
        // Our view rows are right, up and backward; `PLAYONE`'s right, down and forward.
        let view = glam::Mat3::from_mat4(self.compute_view_rotation());
        let lensed = glam::Mat3::from_cols(
            view.row(0) * screen,
            -view.row(1) * screen,
            -view.row(2) * depth,
        )
        .transpose();
        let world = Mat4::from_cols_array(world);
        let turned = glam::Mat3::from_mat4(world);
        let offset = world.w_axis.truncate() - self.eye_position();
        let (s, coarse) = self.register_unit(&world.to_cols_array(), tape.scale_index);
        let shift = u32::from(tape.scale_index)
            .checked_add(s)?
            .checked_sub(16)?;
        let view_words = self.authored.view_matrix.zip(rotation);
        let matrix = if let Some((view, quat)) = view_words {
            stunt_core::sod::draw_matrix(view, quat)
        } else {
            // The model frame is the raw frame turned half a turn about z.
            let turn = glam::Mat3::from_diagonal(Vec3::new(-1.0, -1.0, 1.0));
            let raw = lensed * turned * turn;
            let word = |v: f32| whole_word(v.round());
            let row = |r: Vec3| {
                Some([
                    word(r.x * 32768.0)?,
                    word(r.y * 32768.0)?,
                    word(r.z * 32768.0)?,
                ])
            };
            [row(raw.row(0))?, row(raw.row(1))?, row(raw.row(2))?]
        };
        let unit = (s as f32 - 15.0).exp2();
        let lift = turned
            * Vec3::new(
                0.0,
                f32::from(tape.ground_y_offset) * (-f32::from(tape.scale_index)).exp2(),
                0.0,
            );
        // The origin is turned by the view matrix the draw matrix is built from (`0x1AC4`).
        let origin = match view_words {
            Some((view, _)) => {
                // `DOS` axes: `x` and `y` of `[I1]` negated.
                let at = (offset + lift) / unit * Vec3::new(-1.0, -1.0, 1.0);
                Vec3::from_array(view.map(|row| Vec3::from_array(row.map(f32::from)).dot(at)))
                    / 32768.0
            }
            None => lensed * (offset + lift) / unit,
        };
        let floor = |v: f32| whole_word(v.floor());
        Some(ActorWords {
            words: DrawWords {
                matrix,
                shift: u8::try_from(shift).ok().filter(|&s| s < 16)?,
                origin: [floor(origin.x)?, floor(origin.y)?, floor(origin.z)?],
            },
            coarse,
            unit,
            lensed,
        })
    }

    /// Builds the `CameraUniform` data ready for GPU buffer upload, the sun at film variable
    /// 13 = `0x002D` (the observed films' value).
    #[must_use]
    pub fn build_uniform(&self) -> CameraUniform {
        self.build_uniform_with_sky(0x002D)
    }

    /// Builds the `CameraUniform` for a film frame whose variable 13 is `variable_13`: the
    /// sky bands and sun disc `PLAYONE` draws for this view (`sky.rs`).
    #[must_use]
    pub fn build_uniform_with_sky(&self, variable_13: u16) -> CameraUniform {
        let rotation_proj = self.compute_proj_matrix() * self.compute_view_rotation();
        let disc_direction = DVec3::from(
            ShadeLight::world(variable_13)
                .sun_direction()
                .map(f64::from),
        );
        // A parallel projection (the shape views) has no horizon: one fill of the horizon index.
        let sky = self.sky_camera().map_or(SkyLayout::fill(238), |camera| {
            camera.layout(Some(disc_direction))
        });
        let mut sky_spans = [[0; 4]; 16];
        for (slot, [column, top, bottom]) in sky_spans.iter_mut().zip(sky.spans) {
            *slot = [column, top, bottom, 0];
        }
        let mut sky_colours = [0; 16];
        for (slot, colour) in sky_colours.iter_mut().zip(sky.colours) {
            *slot = colour;
        }
        let (sun_flags, sun_disc) = sky.disc.map_or((0, [0; 4]), |disc| {
            (
                1 | (u32::from(disc.under_last_band) << 1),
                [disc.centre[0], disc.centre[1], disc.radius, 0],
            )
        });
        let sky_flags = sun_flags
            | (u32::from(sky.walk.past_left) << 2)
            | (u32::from(sky.walk.upside_down) << 3);

        CameraUniform {
            rotation_proj: rotation_proj.to_cols_array(),
            line_half_ndc: line_half_ndc(self.projection_y_scale, self.widen),
            disc_depth_scale: self.disc_depth_scale(),
            ground_y: -self.eye_position().y,
            sky_step: [sky.walk.step >> 16, sky.walk.step & 0xFFFF],
            sky_edge_count: sky.edge_count,
            sky_flags,
            sky_colours,
            sun_disc,
            sky_spans,
            floor_step: self.floor_step(),
            terrain_ranks: [[0; 4]; TERRAIN_RANK_ROWS],
        }
    }
}

/// How many brush stamps an outline line-list draw takes on a view `view_width` page pixels
/// and `columns` raster pixels wide ([`raster_columns`]), as `edge_brush` in `mode13h.wgsl`
/// reads them: 1 under 1.5 page pixels to a column, else `2s` for `s`, `view_width / columns`
/// rounded half up.
#[must_use]
pub(crate) fn edge_brush_instances(view_width: f32, columns: f32) -> u32 {
    // `floor(x + 0.5)`, not `round`: WGSL rounds a half to even, so the two would part at 800.
    let s = (view_width / columns + 0.5).floor();
    if s <= 1.0 {
        1
    } else {
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "s is a whole number above 1 that a page width bounds far below u32::MAX"
        )]
        let s = s as u32;
        s.saturating_mul(2)
    }
}

/// How much larger than a default lens's a register unit is along the view's screen axes and
/// along its depth under a lens of `zoom`: `0x12DC` multiplies the view matrix's two screen rows
/// by the lens mantissa `zoom / 2^c` and shifts its depth row right by the shift count `c`
/// (`research/playone-exe/lod.md` section 2.2), so a register unit spans `2^c / zoom` default
/// units across the screen and `2^c` along depth.
fn lens_unit_scales(zoom: f32) -> (f32, f32) {
    let shifts = (zoom.log2() - 1e-4).ceil().clamp(0.0, 3.0);
    let depth = shifts.exp2();
    (depth / zoom, depth)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::camera::ModernUniform;
    use crate::renderer::ModernEffects;

    /// The words of the far town `0x06C8` on `TRAINTNL` tick 12 and `LAND` tick 12: the view
    /// matrix as it is, the origin normalised by the distance and rotated, the shift from the
    /// shape's scale; nothing past 65,536 m.
    #[test]
    fn prop_draw_words_normalise_the_position_as_playone_does() {
        let town = |words: [u16; 3], lens: u16, eye: [f32; 3]| {
            let view = stunt_core::sod::view_matrix(words, lens);
            let drawn =
                prop_draw_words(view, Vec3::from(eye), [3860.0, 0.0, 7556.0], 6, 0).expect("words");
            assert_eq!(drawn.matrix, view);
            (drawn.shift, drawn.origin)
        };
        assert_eq!(
            town(
                [0, 0xFCD0, 0x43F0],
                24576,
                [-1599.156, 23.944_742, 7_302.598_6]
            ),
            (4, [1168, -599, 2697])
        );
        assert_eq!(
            town([0, 0xF630, 0xC000], 8192, [5_879.643_6, 24.239_302, 6888.4]),
            (2, [-5341, -3664, 15735])
        );
        let identity = [[0x7FFF, 0, 0], [0, 0x7FFF, 0], [0, 0, 0x7FFF]];
        assert!(prop_draw_words(identity, Vec3::ZERO, [70_000.0, 0.0, 0.0], 6, 0).is_none());
    }

    #[test]
    fn a_widened_view_keeps_its_vertical_field_and_raster_pixel_and_widens_the_rest() {
        let widen = (16.0f32 / 9.0) / (4.0 / 3.0);
        let base = CameraController::default();
        let wide = CameraController {
            widen,
            ..base.clone()
        };
        let (p, q) = (base.compute_proj_matrix(), wide.compute_proj_matrix());
        assert_eq!(p.y_axis.y, q.y_axis.y, "the vertical field is kept");
        assert!((p.x_axis.x / q.x_axis.x - widen).abs() < 1e-5);
        let (u, v) = (base.build_uniform(), wide.build_uniform());
        assert_eq!(u.line_half_ndc, [1.0 / 320.0, 1.0 / 200.0]);
        assert!((v.line_half_ndc[0] * 320.0 * widen - 1.0).abs() < 1e-6);
        assert_eq!(u.line_half_ndc[1], v.line_half_ndc[1]);
        // The same raster pixel: one column's NDC width over the projection's x scale.
        let column = |c: &CameraController, h: [f32; 2]| h[0] / c.compute_proj_matrix().x_axis.x;
        assert!((column(&base, u.line_half_ndc) - column(&wide, v.line_half_ndc)).abs() < 1e-7);
        let (sky, wide_sky) = (
            base.sky_camera().expect("perspective"),
            wide.sky_camera().expect("perspective"),
        );
        assert_eq!(sky.size, [320.0, 200.0]);
        assert!((wide_sky.size[0] - 320.0 * f64::from(widen)).abs() < 1e-3);
        assert!((wide_sky.centre[0] - wide_sky.size[0] / 2.0).abs() < 1e-9);
        assert!(
            (wide_sky.focal[0] - sky.focal[0]).abs() < 1e-3,
            "the focal length is kept"
        );
        let modern = ModernUniform::for_view(0x002D, &wide, ModernEffects::default(), 0.0);
        assert!((modern.raster[1] - 320.0 * widen).abs() < 1e-4);
        assert_eq!(
            ModernUniform::for_view(0x002D, &base, ModernEffects::default(), 0.0).raster[1],
            320.0
        );
    }

    #[test]
    fn a_widened_squeezed_view_composes_both_scales() {
        let widen = 1.5;
        let squeezed = CameraController {
            projection_y_scale: 200.0 / 185.0,
            widen,
            ..CameraController::default()
        };
        let base = CameraController::default();
        let (p, q) = (base.compute_proj_matrix(), squeezed.compute_proj_matrix());
        assert!((q.y_axis.y / p.y_axis.y - 200.0 / 185.0).abs() < 1e-6);
        assert!((p.x_axis.x / q.x_axis.x - widen).abs() < 1e-6);
        let h = squeezed.build_uniform().line_half_ndc;
        assert!((h[0] - 1.0 / 480.0).abs() < 1e-9 && (h[1] - 1.0 / 185.0).abs() < 1e-7);
        let sky = squeezed.sky_camera().expect("perspective");
        assert!((sky.size[0] - 480.0).abs() < 1e-9 && (sky.size[1] - 185.0).abs() < 1e-4);
    }

    #[test]
    fn a_close_coarse_shape_is_measured_in_its_own_unit() {
        let controller = CameraController::default();
        let lens = CameraTransform::default().lens;
        let view = glam::Mat3::from_mat4(controller.compute_view_rotation());
        // Half a unit of 1/8 m right and down, so no origin word sits on a floor's edge.
        let (forward, aside) = (-view.row(2), (view.row(0) - view.row(1)) * 0.0625);
        let tape = RegisterTape {
            scale_index: 4,
            ..RegisterTape::default()
        };
        let words = |metres: f32| {
            let at = controller.eye_position() + forward * metres + aside;
            let world = Mat4::from_translation(at).to_cols_array();
            controller
                .draw_words(lens, &world, None, &tape)
                .expect("a perspective authored view")
        };
        // The unit stays 2^(1 - 4) m where the distance alone would make it finer: at 1 m,
        // and at 1000 m, the last distance band short of the 1024 m where both agree.
        for (metres, units) in [(1.0625, 8), (1000.0625, 8000), (1100.0625, 8800)] {
            let got = words(metres);
            assert_eq!(got.shift, 0, "{metres} m");
            assert_eq!(got.origin, [0, 0, units], "{metres} m");
        }
    }

    #[test]
    fn edge_brush_stamps_twice_the_page_pixels_per_column_rounded_half_up() {
        for (width, stamps) in [
            (64.0, 1),
            (320.0, 1),
            (480.0, 4),
            (640.0, 4),
            (800.0, 6),
            (1280.0, 8),
        ] {
            assert_eq!(edge_brush_instances(width, 320.0), stamps, "{width} wide");
        }
        // A 16:9 view 720 rows tall has a 4:3 one's 3 page pixels to a column.
        let widen = (16.0 / 9.0) / (4.0 / 3.0);
        assert_eq!(edge_brush_instances(1280.0, raster_columns(widen)), 6);
        assert_eq!(edge_brush_instances(960.0, 320.0), 6);
    }

    #[test]
    fn edge_brush_instances_saturates_instead_of_wrapping() {
        // `f32::MAX as u32` is `u32::MAX`, whose doubled count used to overflow.
        assert_eq!(edge_brush_instances(f32::MAX, 1.0), u32::MAX);
    }

    #[test]
    fn projection_y_scale_multiplies_only_the_vertical_focal_scale() {
        let base = CameraController::default().compute_proj_matrix();
        let squeezed = CameraController {
            projection_y_scale: 200.0 / 185.0,
            ..CameraController::default()
        }
        .compute_proj_matrix();
        assert_eq!(squeezed.x_axis.x, base.x_axis.x);
        assert!((squeezed.y_axis.y / base.y_axis.y - 200.0 / 185.0).abs() < 1e-6);
    }

    /// A default lens keeps the register unit; `BALLOON`'s 5.4x lens (mantissa 0.675, shift 3)
    /// makes it 8/5.4 across the screen and 8 along depth, as #1682's trace read it.
    #[test]
    fn lens_unit_scales_follow_the_zoomed_view_rows() {
        assert_eq!(lens_unit_scales(1.0), (1.0, 1.0));
        let (screen, depth) = lens_unit_scales(5.4);
        assert!((depth - 8.0).abs() < f32::EPSILON, "{depth}");
        assert!((screen - 8.0 / 5.4).abs() < 1e-6, "{screen}");
        let (screen, depth) = lens_unit_scales(0.82);
        assert!((depth - 1.0).abs() < f32::EPSILON && (screen - 1.0 / 0.82).abs() < 1e-6);
    }

    /// The default lens draws a disc unsqueezed; a wider lens squeezes it by its zoom, and the
    /// free camera and an orthographic view never do.
    #[test]
    fn disc_depth_scale_is_the_lens_zoom_of_an_authored_perspective() {
        let at = |fov_degrees: f32| CameraController {
            authored: ViewCamera {
                fov_degrees,
                ..ViewCamera::default()
            },
            ..CameraController::default()
        };
        assert!((at(PLAYONE_FOV_Y_DEGREES).disc_depth_scale() - 1.0).abs() < 1e-6);
        let wide = at(50.946_854).disc_depth_scale();
        assert!((wide - 0.82).abs() < 0.005, "{wide}");
        let free = CameraController {
            mode: CameraMode::FreeCam,
            ..at(50.946_854)
        };
        assert!((free.disc_depth_scale() - 1.0).abs() < f32::EPSILON);
        let ortho = CameraController {
            projection: Projection::Orthographic { half_height: 2.0 },
            ..at(50.946_854)
        };
        assert!((ortho.disc_depth_scale() - 1.0).abs() < f32::EPSILON);
    }

    /// The shader's `squeeze_disc` scales clip `z` and `w` of a rim vertex's offset from the
    /// centre: on this symmetric projection, the point whose view depth offset is scaled.
    #[test]
    fn squeezing_clip_depth_scales_the_view_depth_offset() {
        let camera = CameraController {
            projection_y_scale: 200.0 / 185.0,
            ..CameraController::default()
        };
        let proj = camera.compute_proj_matrix();
        let k = 0.82;
        let centre = Vec3::new(3.0, -8.0, -60.0);
        let rim = Vec3::new(-5.0, -8.5, -48.0);
        let clip = |p: Vec3| proj * p.extend(1.0);
        let offset = clip(rim) - clip(centre);
        let squeezed = clip(centre) + offset * glam::Vec4::new(1.0, 1.0, k, k);
        let moved = clip(centre + (rim - centre) * Vec3::new(1.0, 1.0, k));
        assert!(
            (squeezed - moved).abs().max_element() < 1e-4,
            "{squeezed} {moved}"
        );
    }

    #[test]
    fn orthographic_projection_keeps_size_at_any_depth() {
        let camera = CameraController {
            projection: Projection::Orthographic { half_height: 2.0 },
            aspect_ratio: 1.5,
            near_clip: 1.0,
            far_clip: 100.0,
            ..CameraController::default()
        };
        let proj = camera.compute_proj_matrix();
        for depth in [-2.0, -50.0, -99.0] {
            let corner = proj.project_point3(Vec3::new(3.0, 2.0, depth));
            assert!((corner.x - 1.0).abs() < 1e-6 && (corner.y - 1.0).abs() < 1e-6);
            assert!((0.0..=1.0).contains(&corner.z), "{corner}");
        }
        // Reversed, like the perspective: the near plane at depth 1, the far one at 0.
        assert!((proj.project_point3(Vec3::new(0.0, 0.0, -1.0)).z - 1.0).abs() < 1e-6);
        assert!(proj.project_point3(Vec3::new(0.0, 0.0, -100.0)).z.abs() < 1e-6);
    }

    #[test]
    fn perspective_depth_is_near_over_w() {
        let camera = CameraController::default();
        let proj = camera.compute_proj_matrix();
        for distance in [0.5f32, 1.0, 80.0, 1500.0, 25_000.0, 1.0e7] {
            let clip = proj * glam::Vec4::new(3.0, -2.0, -distance, 1.0);
            assert_eq!(clip.z, camera.near_clip, "clip z at {distance} m");
            assert_eq!(clip.w, distance, "clip w at {distance} m");
            let depth = clip.z / clip.w;
            assert!(
                (depth - camera.near_clip / distance).abs() <= f32::EPSILON * depth,
                "{distance} m: {depth}"
            );
        }
        // The near plane is depth 1, and nearer is larger.
        let at = |d: f32| proj.project_point3(Vec3::new(0.0, 0.0, -d)).z;
        assert_eq!(at(camera.near_clip), 1.0);
        assert!(at(80.0) > at(80.001));
    }

    #[test]
    fn the_far_limit_maps_to_depth_zero() {
        let proj = CameraController::default().compute_proj_matrix();
        // A direction (w = 0) is the limit of points going away along it: no far plane clips it.
        let infinity = proj * glam::Vec4::new(0.2, 0.1, -1.0, 0.0);
        assert_eq!(infinity.z, 0.0);
        assert!(infinity.w > 0.0);
        let far = proj.project_point3(Vec3::new(0.0, 0.0, -1.0e30)).z;
        assert!(far > 0.0 && far < 1.0e-30, "{far}");
    }

    /// An authored camera over the far corner of a large world, where the eye's coordinates
    /// are in the thousands of metres.
    fn far_camera() -> CameraController {
        let mut camera = CameraController::default();
        camera.set_authored_transform(ViewCamera {
            eye: [3200.25, 12.5, -4100.75],
            target: [3260.0, 2.0, -4180.0],
            fov_degrees: PLAYONE_FOV_Y_DEGREES,
            roll_radians: 0.1,
            view_matrix: None,
        });
        camera
    }

    #[test]
    fn straight_down_and_straight_up_authored_views_are_finite() {
        for dy in [-1000.0f32, 1000.0] {
            for roll_radians in [0.0, 0.3] {
                let mut camera = CameraController::default();
                camera.set_authored_transform(ViewCamera {
                    eye: [-2211.7, 159.9, 2073.1],
                    target: [-2211.7, 159.9 + dy, 2073.1],
                    fov_degrees: PLAYONE_FOV_Y_DEGREES,
                    roll_radians,
                    view_matrix: None,
                });
                let view = camera.compute_view_matrix();
                assert!(view.is_finite(), "dy {dy} roll {roll_radians}: {view}");
                // The target lies on the view axis, `-Z` in view space.
                let at = view.transform_point3(Vec3::new(-2211.7, 159.9 + dy, 2073.1));
                assert!(at.x.abs() < 0.01 && at.y.abs() < 0.01, "{at}");
                assert!((at.z + dy.abs()).abs() < 0.01, "{at}");
            }
        }
    }

    #[test]
    fn straight_down_view_puts_world_plus_z_up_the_picture() {
        let mut camera = CameraController::default();
        camera.set_authored_transform(ViewCamera {
            eye: [0.0, 100.0, 0.0],
            target: [0.0, 0.0, 0.0],
            fov_degrees: PLAYONE_FOV_Y_DEGREES,
            roll_radians: 0.0,
            view_matrix: None,
        });
        let view = camera.compute_view_matrix();
        let north = view.transform_point3(Vec3::new(0.0, 0.0, 10.0));
        assert!(north.y > 9.99 && north.x.abs() < 1e-3, "{north}");
        // Seen from above with `+Z` up, `+X` falls on the left.
        let east = view.transform_point3(Vec3::new(10.0, 0.0, 0.0));
        assert!(east.x < -9.99 && east.y.abs() < 1e-3, "{east}");
    }

    #[test]
    fn straight_down_view_keeps_the_heading_of_its_view_words() {
        let turned = |words: [u16; 3]| {
            let mut camera = CameraController::default();
            camera.set_authored_transform(ViewCamera {
                eye: [0.0, 100.0, 0.0],
                target: [0.0, 0.0, 0.0],
                fov_degrees: PLAYONE_FOV_Y_DEGREES,
                roll_radians: 0.0,
                view_matrix: Some(stunt_core::sod::view_matrix(words, 0x0100)),
            });
            let view = camera.compute_view_matrix();
            (
                view.transform_vector3(Vec3::X),
                view.transform_vector3(Vec3::Z),
            )
        };
        // Pitched down with no heading: `+Z` up the picture, as without a matrix.
        let (_, north) = turned([0, 0xC000, 0]);
        assert!(north.y > 0.99, "{north}");
        // A quarter turn of heading puts the world `X` axis upright instead.
        let (east, _) = turned([0, 0xC000, 0x4000]);
        assert!(east.y > 0.99, "{east}");
        // Past vertical the camera is upside down, which `+Y` cannot say.
        let mut camera = CameraController::default();
        let past = [0, 0xA000, 0];
        camera.set_authored_transform(ViewCamera {
            eye: [0.0, 100.0, 0.0],
            target: [0.0, 29.3, -70.7],
            fov_degrees: PLAYONE_FOV_Y_DEGREES,
            roll_radians: 0.0,
            view_matrix: Some(stunt_core::sod::view_matrix(past, 0x0100)),
        });
        let up = camera.compute_view_matrix().transform_vector3(Vec3::Y);
        assert!(up.y < -0.5, "{up}");
    }

    #[test]
    fn tilted_authored_view_keeps_world_y_up() {
        let mut camera = CameraController::default();
        camera.set_authored_transform(ViewCamera {
            eye: [0.0, 100.0, 0.0],
            target: [0.0, 0.0, -50.0],
            fov_degrees: PLAYONE_FOV_Y_DEGREES,
            roll_radians: 0.0,
            view_matrix: None,
        });
        let view = camera.compute_view_matrix();
        let up = view.transform_vector3(Vec3::Y);
        assert!(up.y > 0.0 && up.x.abs() < 1e-5, "{up}");
    }

    #[test]
    fn eye_relative_matrix_takes_the_eye_off_the_translation_only() {
        let model = (Mat4::from_translation(Vec3::new(3210.5, 0.0, -4090.125))
            * Mat4::from_rotation_y(0.7))
        .to_cols_array();
        let eye = Vec3::new(3200.25, 12.5, -4100.75);
        let relative = Mat4::from_cols_array(&eye_relative_matrix(eye, &model));
        let model = Mat4::from_cols_array(&model);
        assert_eq!(relative.x_axis, model.x_axis);
        assert_eq!(relative.y_axis, model.y_axis);
        assert_eq!(relative.z_axis, model.z_axis);
        assert_eq!(relative.w_axis, glam::Vec4::new(10.25, -12.5, 10.625, 1.0));
    }

    #[test]
    fn rotation_proj_after_eye_relative_matches_view_proj_after_model() {
        let camera = far_camera();
        let rotation_proj =
            DMat4::from_cols_array(&camera.build_uniform().rotation_proj.map(f64::from));
        let world_view_proj = camera.world_view_proj().as_dmat4();
        let model = (Mat4::from_translation(Vec3::new(3230.0, 4.0, -4150.0))
            * Mat4::from_rotation_y(-1.2))
        .to_cols_array();
        let relative = DMat4::from_cols_array(
            &eye_relative_matrix(camera.eye_position(), &model).map(f64::from),
        );
        let model = DMat4::from_cols_array(&model.map(f64::from));
        for local in [
            DVec3::ZERO,
            DVec3::new(5.0, 2.0, -3.0),
            DVec3::new(-8.0, 0.5, 6.0),
        ] {
            let point = local.extend(1.0);
            let expected = world_view_proj * model * point;
            let actual = rotation_proj * relative * point;
            let error = (actual - expected).abs().max_element();
            assert!(
                error < 1e-4 * expected.w.abs(),
                "{local}: {actual} vs {expected}"
            );
        }
    }

    /// The layout `mode13h.wgsl` declares: 1,472 bytes, with each member at the offset its
    /// WGSL alignment gives it.
    #[test]
    fn test_camera_uniform_size_and_alignment() {
        assert_eq!(size_of::<CameraUniform>(), 1472);
        assert_eq!(std::mem::offset_of!(CameraUniform, terrain_ranks), 448);
        assert_eq!(size_of::<CameraUniform>() % 16, 0);
        assert_eq!(std::mem::offset_of!(CameraUniform, rotation_proj), 0);
        assert_eq!(std::mem::offset_of!(CameraUniform, line_half_ndc), 64);
        assert_eq!(std::mem::offset_of!(CameraUniform, disc_depth_scale), 72);
        assert_eq!(std::mem::offset_of!(CameraUniform, ground_y), 76);
        assert_eq!(std::mem::offset_of!(CameraUniform, sky_step), 80);
        assert_eq!(std::mem::offset_of!(CameraUniform, sky_edge_count), 88);
        assert_eq!(std::mem::offset_of!(CameraUniform, sky_flags), 92);
        assert_eq!(std::mem::offset_of!(CameraUniform, sky_colours), 96);
        assert_eq!(std::mem::offset_of!(CameraUniform, sun_disc), 160);
        assert_eq!(std::mem::offset_of!(CameraUniform, sky_spans), 176);
        assert_eq!(std::mem::offset_of!(CameraUniform, floor_step), 432);
    }

    /// A perspective view's floor step is one unit along its left, up and backward axes; a
    /// parallel view has none.
    #[test]
    fn the_floor_step_points_left_up_and_toward_the_eye() {
        let camera = CameraController::default();
        let view = camera.compute_view_rotation();
        let step = Vec3::from_slice(&camera.build_uniform().floor_step[..3]);
        let in_view = view.transform_vector3(step);
        assert!(
            (in_view - Vec3::new(-1.0, 1.0, 1.0)).length() < 1e-5,
            "{in_view}"
        );
        let parallel = CameraController {
            projection: Projection::Orthographic { half_height: 10.0 },
            ..CameraController::default()
        };
        assert_eq!(parallel.build_uniform().floor_step, [0.0; 4]);
        assert_eq!(camera.build_uniform().floor_step[3], 1.0);
        let free = CameraController {
            mode: CameraMode::FreeCam,
            ..CameraController::default()
        };
        assert_eq!(free.build_uniform().floor_step[3], 0.0);
    }

    #[test]
    fn test_free_cam_navigation_vectors() {
        let cam = FreeCamState {
            yaw: 0.0,
            pitch: 0.0,
            ..Default::default()
        };

        let fwd = cam.forward();
        assert!((fwd.x).abs() < 1e-4);
        assert!((fwd.y).abs() < 1e-4);
        assert!((fwd.z - (-1.0)).abs() < 1e-4, "yaw=0 must look down -Z");

        let right = cam.right();
        assert!((right.x - 1.0).abs() < 1e-4, "yaw=0 right must be +X");
        assert!((right.y).abs() < 1e-4);
        assert!((right.z).abs() < 1e-4);

        let up = cam.up();
        assert!((up.x).abs() < 1e-4);
        assert!((up.y - 1.0).abs() < 1e-4, "up must be +Y");
        assert!((up.z).abs() < 1e-4);
    }

    #[test]
    fn test_camera_mode_toggle() {
        let mut controller = CameraController::default();
        assert_eq!(controller.mode, CameraMode::Authored);
        controller.toggle_mode();
        assert_eq!(controller.mode, CameraMode::FreeCam);
        controller.toggle_mode();
        assert_eq!(controller.mode, CameraMode::Authored);
    }

    #[test]
    fn use_free_cam_seeds_from_the_authored_camera_and_sets_the_tuning() {
        let mut controller = CameraController::default();
        controller.set_authored_transform(ViewCamera {
            eye: [10.0, 20.0, 30.0],
            target: [10.0, 20.0, 20.0],
            ..ViewCamera::default()
        });
        // From the free camera too: reseeding puts it back on the authored eye.
        controller.enter_free_cam();
        controller.free_cam.position = Vec3::ZERO;
        controller.use_free_cam(12.0, 0.25);
        assert_eq!(controller.mode, CameraMode::FreeCam);
        assert_eq!(controller.free_cam.position, Vec3::new(10.0, 20.0, 30.0));
        assert_eq!(controller.free_cam.move_speed, 12.0);
        assert_eq!(controller.free_cam.look_sensitivity, 0.25);
        assert!(controller.free_cam.forward().dot(-Vec3::Z) > 0.9999);
        controller.use_authored();
        assert_eq!(controller.mode, CameraMode::Authored);
        // The free camera keeps its place for the next seeding decision.
        assert_eq!(controller.free_cam.position, Vec3::new(10.0, 20.0, 30.0));
    }
}
