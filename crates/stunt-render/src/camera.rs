//! Camera Controller: projection on the Mode 13h raster, 4:3 presentation, widened for a wide
//! page in the viewer looks (Hor+, [`CameraController::widen`]).
//!
//! Complies with Architectural Invariants:
//! - `[I1]` Metric right-handed coordinate basis (+X right, +Y up, -Z forward, +Z backward).
//! - `[I6]` VGA 4:3 physical aspect ratio ($320 \times 240$ base), applied after a
//!   square-pixel projection on the $320 \times 200$ raster.

use std::mem::offset_of;

use glam::{DMat4, DVec3, Mat4, Vec3, camera::rh};
use stunt_core::contracts::trajectory::{CameraTransform, PLAYONE_FOV_Y_DEGREES};
use stunt_core::contracts::{
    Activation, DrawWords, GroundKind, MATERIAL_SLOTS, MaterialTable, PaletteControls,
    RegisterTape, Sheen, WindowMode,
};
use stunt_core::scene::ViewCamera;
use stunt_core::sod::ShadeLight;

use crate::renderer::{Atmosphere, Look, ModernEffects, SunPreset};
use crate::sky::{SkyCamera, SkyLayout};
use crate::sprite_light::{SPRITE_LIGHTS, SpriteLights};

/// Standard 4:3 physical aspect ratio for VGA Mode 13h ($320 \times 240$): the window's
/// letterbox, not the projection (see [`MODE13H_PROJECTION_ASPECT`]).
pub const ASPECT_4_3: f32 = 4.0 / 3.0;

/// Aspect ratio of PLAYONE's projection.
///
/// Square pixels on the $320 \times 200$ raster, so equal horizontal and vertical focal lengths in
/// raster pixels. The CRT's 1.2x vertical stretch happens after projection, at presentation
/// (research/parity/drawing/framing-and-actors.md section 2).
pub const MODE13H_PROJECTION_ASPECT: f32 = 320.0 / 200.0;

/// Free-Cam vertical field of view in degrees: PLAYONE's default lens, as authored cameras.
pub const DEFAULT_FOV_DEGREES: f32 = PLAYONE_FOV_Y_DEGREES;

/// Near clipping plane distance in meters: a sweep pick that keeps a car beside the camera
/// drawn, not a value read from PLAYONE (`research/parity/surveys/attribution.md`).
pub const DEFAULT_NEAR_CLIP: f32 = 0.1;

/// Far clipping plane distance in meters, for the orthographic projection only: the perspective
/// projection has no far plane.
pub const DEFAULT_FAR_CLIP: f32 = 25_000.0;

/// The modern look's lighting, fog, sky and optional finish, matching WGSL `@group(0) @binding(1)` (`ModernUniform`).
///
/// Only the `vs_modern`/`fs_modern`, `fs_sky_modern` and diagnostic entry points read it; the parity look's pipelines carry the
/// same bind group and never touch it.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
pub struct ModernUniform {
    /// The unit direction toward the sun in `[I1]` axes (`ShadeLight::sun_direction`), then
    /// [`SUN`](Self::SUN): the share of full brightness a facet facing the sun gains.
    pub sun: [f32; 4],
    /// Fog start and end distance from the eye in metres, then 1 when the atmosphere is
    /// [`Atmosphere::Off`] and 0 when it fades. The fog colour mixes in linearly between the two
    /// distances; off, neither the fog nor the haze takes a fragment.
    pub fog: [f32; 4],
    /// The sky fill: [`FILL_UP`](Self::FILL_UP), [`FILL_DOWN`](Self::FILL_DOWN) and
    /// [`FILL_TINT`](Self::FILL_TINT), then the share, `0.0..=1.0`, by which faces in palette
    /// entries 213 and 214 glow as night lights, and by which lamps grow and brighten: rising
    /// with the night term, 1 at dusk, and 0 by day, where the shader leaves them.
    pub fill: [f32; 4],
    /// The sky's view ray at raster pixel `(x, y)` is `sky_ray[0] + x * sky_ray[1] + y * sky_ray[2]`
    /// (xyz, unnormalised, `[I1]` axes) on the Mode 13h raster; `sky_ray[0].w` is 1 when the view
    /// is a perspective one and 0 otherwise, where the sky is the horizon colour throughout.
    pub sky_ray: [[f32; 4]; 3],
    /// The sun's glow: the cosine of its inner angle (full strength inside), the cosine of its
    /// outer angle (none outside), [`GLOW`](Self::GLOW), then what level ground takes of its
    /// colour, 0 at dawn and dusk.
    pub glow: [f32; 4],
    /// The colour grade: [`GRADE_SATURATION`](Self::GRADE_SATURATION),
    /// [`GRADE_CONTRAST`](Self::GRADE_CONTRAST), [`GRADE_WARM`](Self::GRADE_WARM), then 1 when
    /// the grade is on and 0 when it is off, where the shader skips it.
    pub grade: [f32; 4],
    /// The vignette: [`VIGNETTE`](Self::VIGNETTE) (0 when off), then
    /// [`VIGNETTE_START`](Self::VIGNETTE_START) and [`VIGNETTE_END`](Self::VIGNETTE_END), then
    /// 1 when cel shading is on and 0 when it is off.
    pub vignette: [f32; 4],
    /// The eye's world position `x, y, z` (`[I1]` axes), then padding: the diagnostic grid adds
    /// it to an eye-relative position.
    pub eye: [f32; 4],
    /// The surface detail: 1 when it is on and 0 when it is off, where the shader skips it, then
    /// the amplitude scale ([`DETAIL_SCALE`](Self::DETAIL_SCALE)), then the frame's film tick
    /// (fractional between ticks), which the ocean's ripples move by, then where the ocean
    /// glint's sun stands ([`glint_sun`](Self::glint_sun)).
    pub detail: [f32; 4],
    /// How the vertices are rasterised: 1 when they are drawn where they project, as the viewer
    /// looks draw them ([`for_view`](Self::for_view)), and 0 when they are moved to the Mode 13h
    /// pixels `PLAYONE` puts them on, as the parity look, which never writes this buffer, draws
    /// them; then the view's width in raster columns, `320 * widen`
    /// ([`CameraController::widen`]), which the parity look leaves 0 for 320; then 1 when an
    /// `OP_DOT` is drawn as a glowing lamp, as the modern look alone draws it, and 0 when it is
    /// the one pixel `PLAYONE` plots, the 1 also telling `widen_line` (`mode13h.wgsl`)
    /// to move a line strip's depth; then how far in metres a surface occludes another's sky
    /// (`--ambient-occlusion`), 0 when off.
    pub raster: [f32; 4],
    /// The sun shadow maps' matrices (`--sun-shadows`), near to far: eye-relative
    /// position to each map's clip space, columns, orthographic along the sun, its texels
    /// snapped to the world (`SunShadows::view_matrix`); zero when sun shadows are off.
    pub sun_view: [[[f32; 4]; 4]; SUN_CASCADES],
    /// The sun shadows: 1 when on and 0 when off, where the shader skips them; then the share
    /// of the colour a facet keeps in a cast shadow (and turned from a dawn or dusk sun); then the maps' depth per metre toward the sun; then
    /// padding.
    pub sun_shadow: [f32; 4],
    /// Each sun map's texel size in metres, near to far, then padding.
    pub sun_texel: [f32; 4],
    /// The modern look's explosion lights (#1715, `crate::sprite_light`): light `i`'s
    /// eye-relative position and reach in metres at `2 * i`, its colour times its strength at
    /// `2 * i + 1`; the kept lights first, then a reach of 0. All zero in every other look.
    pub sprite_lights: [[f32; 4]; 2 * SPRITE_LIGHTS],
    /// The clouds (`--clouds`): 1 when on and 0 when off, where the shader skips them; then the
    /// layer's height in metres ([`CLOUD_HEIGHT`](Self::CLOUD_HEIGHT)), its base cell in metres
    /// ([`CLOUD_CELL`](Self::CLOUD_CELL)), and the share of the colour a cloud's shadow takes
    /// away ([`CLOUD_SHADOW`](Self::CLOUD_SHADOW)).
    pub clouds: [f32; 4],
    /// The time of day ([`SunPreset`]): `tod[0]` the sun's colour, then 1 when a preset is on and
    /// 0 for the film's own sun, where the shader skips the rest but the lit windows; `tod[1]` the
    /// zenith sky's colour multiplier, then the share of window panes lit, which the film's own
    /// sun sets at night; `tod[2]` the horizon's warm colour toward the sun, then its strength;
    /// `tod[3]` the sky fill's colour multiplier, then the lamps' strength (below 1 is 1).
    pub tod: [[f32; 4]; 4],
    /// The film's fades ([`PaletteControls::film_tone`]): scene brightness, plain brightness,
    /// saturation, then the plain brightness as linear light; all 1 changes nothing.
    pub film: [f32; 4],
    /// The view rectangle the scene is drawn into, in target pixels: the top-left corner `x, y`,
    /// then the width and height; zero until the renderer writes it where it sets the viewport,
    /// and the vignette is skipped while it is. Last, so the rest of the uniform is written
    /// without it.
    pub view: [f32; 4],
}

/// A [`SunPreset`]'s constants ([`ModernUniform::with_sun_preset`]).
struct TimeOfDay {
    place: SunPlace,
    /// The sun's strength.
    strength: f32,
    /// The fill on a facet facing up, then down.
    fill_up_down: [f32; 2],
    /// What level ground takes, or 0 where light is not scaled to it (`modern_sun_fill`).
    level: f32,
    /// The sun glow's outer angle in degrees.
    glow_outer: f32,
    sun: [f32; 3],
    zenith: [f32; 3],
    horizon: [f32; 4],
    fill: [f32; 3],
    warm: f32,
    windows: f32,
    lamps: f32,
    /// The night lights' share at least ([`night_lights`]), or `None` for none even at night.
    night_lights: Option<f32>,
}

/// Where a [`TimeOfDay`]'s sun stands.
enum SunPlace {
    /// [`ModernUniform::PRESET_SUN_ELEVATION_DEGREES`] up toward `+x` (`side` 1) or `-x`
    /// (`side` -1), keeping the film sun's `z`.
    Low { side: f32 },
    /// Where the film's sun stands at this variable 13.
    Path { variable_13: u16 },
}

/// `PLAYONE`'s night term for `variable_13`: `|variable 13| - 0x2000`, clamped to `0..=0x4000`
/// (`PaletteControls::film_palette`).
fn night_term(variable_13: u16) -> i32 {
    // The absolute value of an i16 is at most 0x8000, so the difference stays inside i32.
    (i32::from(variable_13.cast_signed()).abs() - 0x2000).clamp(0, 0x4000)
}

/// The share, `0.0..=1.0`, by which the modern look lights the faces `PLAYONE` paints in palette
/// entries 213 and 214 for `variable_13`: 0 by day, rising smoothly with the night term to 1 at
/// [`ModernUniform::NIGHT_WINDOWS_FROM`], where `PLAYONE` switches those entries to its night
/// lights at once.
fn night_lights(variable_13: u16) -> f32 {
    #[expect(
        clippy::cast_precision_loss,
        reason = "the night term is at most 0x4000"
    )]
    let t = (night_term(variable_13) as f32 / ModernUniform::NIGHT_WINDOWS_FROM as f32).min(1.0);
    t * t * (3.0 - 2.0 * t)
}

/// The sRGB level `v`, `0.0..=1.0`, as linear light; 1 stays exactly 1, so a film at full
/// brightness leaves a material's light as it came.
fn linear_light(v: f32) -> f32 {
    if v >= 1.0 {
        1.0
    } else if v <= 0.04045 {
        v / 12.92
    } else {
        ((v + 0.055) / 1.055).powf(2.4)
    }
}

impl ModernUniform {
    /// The grade's saturation: the colour's distance from its luma, scaled.
    pub const GRADE_SATURATION: f32 = 1.10;
    /// The grade's contrast: the colour's distance from mid-grey, scaled.
    pub const GRADE_CONTRAST: f32 = 1.05;
    /// The grade's warm shift: added to red, 0.35 of it to green, taken from blue.
    pub const GRADE_WARM: f32 = 0.010;
    /// The vignette's darkening at and beyond [`VIGNETTE_END`](Self::VIGNETTE_END): the share of
    /// the colour it takes away.
    pub const VIGNETTE: f32 = 0.25;
    /// Where the vignette starts, a share of the view's half-diagonal from its centre.
    pub const VIGNETTE_START: f32 = 0.5;
    /// Where the vignette is full, a share of the view's half-diagonal from its centre; past
    /// [`VIGNETTE_START`](Self::VIGNETTE_START), which `smoothstep` needs.
    pub const VIGNETTE_END: f32 = 1.0;

    /// The cloud layer's height above the ground, in metres.
    pub const CLOUD_HEIGHT: f32 = 1_500.0;
    /// The cloud noise's base cell, in metres: larger is fewer, larger clouds.
    pub const CLOUD_CELL: f32 = 1_200.0;
    /// The share of a lit facet's colour the thickest cloud's shadow takes away.
    pub const CLOUD_SHADOW: f32 = 0.3;

    /// The amplitude scale of the ground materials (times `GROUND_AMP` in `mode13h.wgsl`) and of
    /// the ocean ripples' shading.
    pub const DETAIL_SCALE: f32 = 2.0;

    /// The elevation in degrees of the sun the ocean glint reflects: on the camera's heading
    /// ([`GLINT_ON_HEADING`](Self::GLINT_ON_HEADING)) exactly this, otherwise the real sun lowered
    /// to it when it stands higher.
    pub const GLINT_SUN_ELEVATION_DEGREES: f32 = 15.0;
    /// Whether the glint's sun stands on the camera's heading rather than on the real sun's
    /// bearing.
    pub const GLINT_ON_HEADING: bool = true;

    /// `detail[3]`: the sine of [`GLINT_SUN_ELEVATION_DEGREES`](Self::GLINT_SUN_ELEVATION_DEGREES),
    /// negative when [`GLINT_ON_HEADING`](Self::GLINT_ON_HEADING) (`glint_sun` in `mode13h.wgsl`).
    #[must_use]
    pub fn glint_sun() -> f32 {
        let sine = Self::GLINT_SUN_ELEVATION_DEGREES.to_radians().sin();
        if Self::GLINT_ON_HEADING { -sine } else { sine }
    }

    /// The angle in degrees from the sun inside which its glow is at full strength. The glow
    /// falls off by `smoothstep` to [`GLOW_OUTER_DEGREES`](Self::GLOW_OUTER_DEGREES), so its
    /// visible size is near `PLAYONE`'s disc (a radius of about 3 degrees at the default lens).
    pub const GLOW_INNER_DEGREES: f32 = 1.0;
    /// The angle in degrees from the sun beyond which the sky has no glow.
    pub const GLOW_OUTER_DEGREES: f32 = 5.0;
    /// How far the sky colour reaches toward the sun colour (index 239) at the glow's centre.
    pub const GLOW: f32 = 0.9;
    /// The share of full brightness a facet facing the film's sun gains from it, before the
    /// scaling to level ground ([`LEVEL_LOW_SUN`](Self::LEVEL_LOW_SUN)).
    pub const SUN: f32 = 0.35;
    /// The brightness the sky fill gives a facet facing straight up, before that scaling.
    pub const FILL_UP: f32 = 0.65;
    /// The fill on a facet facing straight down; a wall takes the mean.
    pub const FILL_DOWN: f32 = 0.55;
    /// What level ground takes of its colour under a sun on the horizon;
    /// [`LEVEL_SUN_GAIN`](Self::LEVEL_SUN_GAIN) times the sine of the sun's elevation is added,
    /// up to full. All light is scaled so
    /// that level ground takes exactly this.
    pub const LEVEL_LOW_SUN: f32 = 0.92;
    /// What a sun straight overhead adds to [`LEVEL_LOW_SUN`](Self::LEVEL_LOW_SUN), before the
    /// cap.
    pub const LEVEL_SUN_GAIN: f32 = 0.4;
    /// How far the fill's colour leans from white toward the sky's, `0.0..=1.0`.
    pub const FILL_TINT: f32 = 0.2;
    /// Where the fog starts, in metres.
    pub const FOG_START: f32 = 1_000.0;
    /// Where the fog is the whole colour, in metres.
    pub const FOG_END: f32 = 8_000.0; // past `FOG_START`, which the shader divides by

    /// The uniform for a film whose variable 13 is `variable_13`: the sun `PLAYONE` lights
    /// shapes with and draws the sun disc at.
    #[must_use]
    pub fn for_sun(variable_13: u16) -> Self {
        let [x, y, z] = ShadeLight::world(variable_13).sun_direction();
        Self {
            sun: [x, y, z, Self::SUN],
            fog: [Self::FOG_START, Self::FOG_END, 0.0, 0.0],
            fill: [
                Self::FILL_UP,
                Self::FILL_DOWN,
                Self::FILL_TINT,
                night_lights(variable_13),
            ],
            sky_ray: [[0.0; 4]; 3],
            glow: [
                Self::GLOW_INNER_DEGREES.to_radians().cos(),
                Self::GLOW_OUTER_DEGREES.to_radians().cos(),
                Self::GLOW,
                (Self::LEVEL_LOW_SUN + Self::LEVEL_SUN_GAIN * y.max(0.0)).min(1.0),
            ],
            grade: [1.0, 1.0, 0.0, 0.0],
            vignette: [0.0, Self::VIGNETTE_START, Self::VIGNETTE_END, 0.0],
            eye: [0.0; 4],
            detail: [0.0, Self::DETAIL_SCALE, 0.0, Self::glint_sun()],
            raster: [0.0; 4],
            sun_view: [[[0.0; 4]; 4]; SUN_CASCADES],
            sun_shadow: [0.0; 4],
            sun_texel: [0.0; 4],
            sprite_lights: [[0.0; 4]; 2 * SPRITE_LIGHTS],
            clouds: [
                0.0,
                Self::CLOUD_HEIGHT,
                Self::CLOUD_CELL,
                Self::CLOUD_SHADOW,
            ],
            tod: [[0.0; 4]; 4],
            film: [1.0; 4],
            view: [0.0; 4],
        }
    }

    /// This uniform with the `effects` that are on: the grade's constants and flag, the
    /// vignette's strength, the surface detail's and the clouds' flags, and the fog flag when the
    /// atmosphere is [`Atmosphere::Off`]. Off leaves the identity grade, a vignette of zero, no
    /// detail, no clouds and the atmosphere's fog and haze on.
    #[must_use]
    pub fn with_effects(mut self, effects: ModernEffects) -> Self {
        if effects.atmosphere == Atmosphere::Off {
            self.fog[2] = 1.0;
        }
        if effects.grade {
            self.grade = [
                Self::GRADE_SATURATION,
                Self::GRADE_CONTRAST,
                Self::GRADE_WARM,
                1.0,
            ];
        }
        if effects.vignette {
            self.vignette[0] = Self::VIGNETTE;
        }
        if effects.cel {
            self.vignette[3] = 1.0;
        }
        if effects.detail {
            self.detail[0] = 1.0;
        }
        if effects.clouds {
            self.clouds[0] = 1.0;
        }
        self.with_sun_preset(effects.sun)
    }

    /// How far, in metres, a surface occludes another's sky (`modern.raster.w`).
    pub const OCCLUSION_RADIUS: f32 = 3.0;
    /// The elevation in degrees of the [`SunPreset::Dawn`] and [`SunPreset::Dusk`] sun.
    pub const PRESET_SUN_ELEVATION_DEGREES: f32 = 10.0;
    /// The strength of the dawn and dusk sun, in place of [`SUN`](Self::SUN).
    pub const PRESET_SUN: f32 = 0.55;
    /// The fill on a facet facing up and down at dawn and dusk, whose light is not scaled to
    /// level ground.
    pub const PRESET_FILL: [f32; 2] = [0.92, 0.72];
    /// Variable 13 whose sun [`SunPreset::Afternoon`] stands at, whatever the film's: 40 degrees
    /// up toward `-x`.
    pub const AFTERNOON_VARIABLE_13: u16 = 0xDC72;
    /// The fill on a facet facing up and down in the afternoon.
    pub const AFTERNOON_FILL: [f32; 2] = [0.60, 0.50];
    /// The strength of the afternoon sun.
    pub const AFTERNOON_SUN: f32 = 0.6;
    /// What level ground takes of its colour in the afternoon.
    pub const AFTERNOON_LEVEL: f32 = 0.92;
    /// The sun glow's outer angle in degrees at dawn and dusk, in place of
    /// [`GLOW_OUTER_DEGREES`](Self::GLOW_OUTER_DEGREES).
    pub const PRESET_GLOW_OUTER_DEGREES: f32 = 12.0;
    /// The share of window panes lit at dusk, and under a film's own sun at night
    /// ([`NIGHT_WINDOWS_FROM`](Self::NIGHT_WINDOWS_FROM)).
    pub const LIT_WINDOWS: f32 = 0.4;
    /// The lamps' share of white at dusk, a multiple of their own, capped at white.
    pub const DUSK_LAMPS: f32 = 1.5;
    /// The night term (`|variable 13| - 0x2000`) from which a film's own sun lights the windows:
    /// where `PLAYONE` turns its lights on (`PaletteControls::film_palette`).
    pub const NIGHT_WINDOWS_FROM: i32 = 0x2000;

    /// The dawn sun's colour, zenith sky and fill multipliers, warm horizon colour and its
    /// strength, and the grade's warm shift.
    const DAWN: TimeOfDay = TimeOfDay {
        place: SunPlace::Low { side: 1.0 },
        strength: Self::PRESET_SUN,
        fill_up_down: Self::PRESET_FILL,
        level: 0.0,
        glow_outer: Self::PRESET_GLOW_OUTER_DEGREES,
        sun: [1.0, 0.78, 0.62],
        zenith: [0.70, 0.72, 0.92],
        horizon: [1.0, 0.72, 0.62, 0.55],
        fill: [0.62, 0.64, 0.80],
        warm: 0.020,
        windows: 0.0,
        lamps: 0.0,
        night_lights: Some(0.0),
    };
    /// A slightly warm sun on the game's own path with a neutral fill, the film's sky, glow and
    /// grade, and nothing lit.
    const AFTERNOON: TimeOfDay = TimeOfDay {
        place: SunPlace::Path {
            variable_13: Self::AFTERNOON_VARIABLE_13,
        },
        strength: Self::AFTERNOON_SUN,
        fill_up_down: Self::AFTERNOON_FILL,
        level: Self::AFTERNOON_LEVEL,
        glow_outer: Self::GLOW_OUTER_DEGREES,
        sun: [1.0, 0.96, 0.88],
        zenith: [1.0; 3],
        horizon: [1.0, 1.0, 1.0, 0.0],
        fill: [1.0; 3],
        warm: Self::GRADE_WARM,
        windows: 0.0,
        lamps: 0.0,
        night_lights: None,
    };
    /// The dusk counterpart of [`DAWN`](Self::DAWN), with lit windows, brighter lamps and the
    /// night lights on.
    const DUSK: TimeOfDay = TimeOfDay {
        place: SunPlace::Low { side: -1.0 },
        strength: Self::PRESET_SUN,
        fill_up_down: Self::PRESET_FILL,
        level: 0.0,
        glow_outer: Self::PRESET_GLOW_OUTER_DEGREES,
        sun: [1.0, 0.62, 0.34],
        zenith: [0.48, 0.52, 0.82],
        horizon: [1.0, 0.55, 0.28, 0.75],
        fill: [0.55, 0.58, 0.78],
        warm: 0.030,
        windows: Self::LIT_WINDOWS,
        lamps: Self::DUSK_LAMPS,
        night_lights: Some(1.0),
    };

    /// This uniform under the time of day `preset`: its sun (a low one toward `+x` or `-x`
    /// keeping the film sun's `z`, or the afternoon's), colour, fill, sky and haze, glow, grade and
    /// lit things. [`SunPreset::Film`] leaves it.
    #[must_use]
    pub fn with_sun_preset(mut self, preset: SunPreset) -> Self {
        let tod = match preset {
            SunPreset::Film => return self,
            SunPreset::Dawn => Self::DAWN,
            SunPreset::Afternoon => Self::AFTERNOON,
            SunPreset::Dusk => Self::DUSK,
        };
        let [x, y, z] = match tod.place {
            SunPlace::Low { side } => {
                let elevation = Self::PRESET_SUN_ELEVATION_DEGREES.to_radians();
                let across = side * elevation.cos();
                let (y, z) = (elevation.sin(), self.sun[2]);
                let length = (across * across + y * y + z * z).sqrt();
                [across / length, y / length, z / length]
            }
            SunPlace::Path { variable_13 } => ShadeLight::world(variable_13).sun_direction(),
        };
        self.sun = [x, y, z, tod.strength];
        [self.fill[0], self.fill[1]] = tod.fill_up_down;
        self.glow[3] = tod.level;
        let [r, g, b] = tod.sun;
        let [zr, zg, zb] = tod.zenith;
        let [fr, fg, fb] = tod.fill;
        self.tod = [
            [r, g, b, 1.0],
            [zr, zg, zb, tod.windows],
            tod.horizon,
            [fr, fg, fb, tod.lamps],
        ];
        self.fill[3] = tod
            .night_lights
            .map_or(0.0, |least| self.fill[3].max(least));
        self.glow[1] = tod.glow_outer.to_radians().cos();
        if self.grade[3] != 0.0 {
            self.grade[2] = tod.warm;
        }
        self
    }

    /// [`for_sun`](Self::for_sun) for the view `camera` at film tick `tick`, with `effects`: its
    /// sky's per-pixel ray basis, from the same `SkyCamera` the parity sky bands are laid out
    /// from, and its vertices drawn unsnapped (`raster`).
    #[must_use]
    pub fn for_view(
        variable_13: u16,
        camera: &CameraController,
        effects: ModernEffects,
        tick: f32,
    ) -> Self {
        let mut uniform = Self::for_sun(variable_13).with_effects(effects);
        if effects.sun == SunPreset::Film
            && effects.detail
            && night_term(variable_13) >= Self::NIGHT_WINDOWS_FROM
        {
            uniform.tod[1][3] = Self::LIT_WINDOWS;
        }
        uniform.detail[2] = tick;
        uniform.raster[0] = 1.0;
        uniform.raster[1] = raster_columns(camera.widen);
        let eye = camera.eye_position();
        uniform.eye = [eye.x, eye.y, eye.z, 0.0];
        if let Some(sky) = camera.sky_camera() {
            let [cx, cy] = sky.centre;
            let [fx, fy] = sky.focal;
            let origin = sky.forward - sky.right * (cx / fx) + sky.up * (cy / fy);
            let step_x = sky.right / fx;
            let step_y = -sky.up / fy;
            #[expect(
                clippy::cast_possible_truncation,
                reason = "a unit-scale ray for the GPU"
            )]
            let row = |v: DVec3, w: f32| [v.x as f32, v.y as f32, v.z as f32, w];
            uniform.sky_ray = [row(origin, 1.0), row(step_x, 0.0), row(step_y, 0.0)];
        }
        uniform
    }
}

/// The sun shadow maps of the modern look (`--sun-shadows`, [`ModernEffects::sun_shadows`]): three
/// orthographic depth maps from the film's sun, each centred half its range (a quarter of its
/// width) ahead of the eye along the view, a near one for the actors the camera follows, a middle
/// one and a far one for hills and buildings.
///
/// Viewer-only, like the rest of the modern look: never scored or stored (`docs/SPEC.md` `[I3]`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct SunShadows {
    /// Each map's width and height in texels.
    pub(crate) size: u32,
    /// Half each map's width in metres, near to far.
    pub(crate) ranges: [f32; SUN_CASCADES],
}

/// How many sun maps there are, near to far.
pub(crate) const SUN_CASCADES: usize = 3;

/// Each sun map's layer of the maps' texture, near to far.
const SUN_LAYERS: [u32; SUN_CASCADES] = [0, 1, 2];

impl SunShadows {
    /// How far toward or away from the sun the maps hold casters and receivers, in metres either
    /// side of the eye.
    const DEPTH_RANGE: f32 = 4_000.0;
    /// The share of the colour a facet keeps in a cast shadow, and at dawn and dusk turned away
    /// from the sun.
    const KEEP: f32 = 0.6;
    /// The lowest sun, as the sine of its elevation, that casts: below it the maps are off.
    const LOWEST_SUN: f32 = 0.05;
    /// How far ahead of the eye along the view each map's centre stands, a share of its range.
    const AHEAD: f32 = 0.5;

    /// The fewest and most texels across a map: a map's raster cost grows with its area, so a
    /// small page draws small maps (#1788).
    const SIZES: (u32, u32) = (1024, 2048);
    /// Half the near map's width in metres; the middle and far maps reach 5 and 25 times as far.
    const NEAR: f32 = 30.0;

    /// The maps `--sun-shadows` draws for a page `page_height` rows tall: the power of two at or
    /// above four texels a row, within [`Self::SIZES`], reaching [`Self::NEAR`] and 5 and 25
    /// times as far.
    #[must_use]
    pub(crate) fn new(page_height: u32) -> Self {
        let (least, most) = Self::SIZES;
        Self {
            size: page_height
                .saturating_mul(4)
                .checked_next_power_of_two()
                .unwrap_or(most)
                .clamp(least, most),
            ranges: [Self::NEAR, 5.0 * Self::NEAR, 25.0 * Self::NEAR],
        }
    }

    /// Map `cascade`'s texel size in metres.
    #[must_use]
    pub(crate) fn texel(self, cascade: usize) -> f32 {
        #[expect(clippy::cast_precision_loss, reason = "a texel count far below 2^24")]
        let size = self.size as f32;
        2.0 * self.ranges.get(cascade).copied().unwrap_or(1.0) / size
    }

    /// The matrix from eye-relative position to map `cascade`'s clip space for a sun toward
    /// `sun` (unit, `[I1]` axes), an eye at `eye` and a view toward `forward` (unit), or `None`
    /// when the sun is too low to cast. Clip `x` runs along the map's right axis, `y` its up
    /// axis, both `-1..1` over its range either side of its centre, [`Self::AHEAD`] of its range
    /// along `forward`, offset by under a texel so that texels keep their place in the world as
    /// the eye moves; depth is `0.5` at the eye's height along the sun, less toward it.
    #[must_use]
    pub(crate) fn view_matrix(
        self,
        cascade: usize,
        sun: [f32; 3],
        eye: Vec3,
        forward: Vec3,
    ) -> Option<Mat4> {
        let s = DVec3::from(Vec3::from_array(sun)).normalize_or_zero();
        if s.y < f64::from(Self::LOWEST_SUN) {
            return None;
        }
        let travel = -s;
        let hint = if travel.y.abs() > 0.99 {
            DVec3::Z
        } else {
            DVec3::Y
        };
        let right = travel.cross(hint).normalize();
        let up = right.cross(travel).normalize();
        let texel = f64::from(self.texel(cascade));
        let r = f64::from(*self.ranges.get(cascade)?);
        let centre = DVec3::from(forward) * r * f64::from(Self::AHEAD);
        let eye = DVec3::from(eye);
        // `axis · p` less the centre's, plus the world offset that puts texel edges on whole
        // multiples of a texel in the world.
        let shift = |axis: DVec3| (axis.dot(eye + centre).rem_euclid(texel) - axis.dot(centre)) / r;
        let z = 2.0 * f64::from(Self::DEPTH_RANGE);
        let matrix = DMat4::from_cols(
            [right.x / r, up.x / r, -s.x / z, 0.0].into(),
            [right.y / r, up.y / r, -s.y / z, 0.0].into(),
            [right.z / r, up.z / r, -s.z / z, 0.0].into(),
            [shift(right), shift(up), 0.5, 1.0].into(),
        );
        Some(matrix.as_mat4())
    }

    /// `uniform` with these shadows for a view from `eye` toward `forward`: its matrices and
    /// switch, left off when the sun is too low.
    pub(crate) fn apply(self, uniform: &mut ModernUniform, eye: Vec3, forward: Vec3) {
        let [x, y, z, _] = uniform.sun;
        let mut views = [[[0.0; 4]; 4]; SUN_CASCADES];
        for (cascade, view) in views.iter_mut().enumerate() {
            let Some(matrix) = self.view_matrix(cascade, [x, y, z], eye, forward) else {
                return;
            };
            *view = matrix.to_cols_array_2d();
        }
        uniform.sun_view = views;
        uniform.sun_shadow = [1.0, Self::KEEP, 1.0 / (2.0 * Self::DEPTH_RANGE), 0.0];
        uniform.sun_texel = [self.texel(0), self.texel(1), self.texel(2), 0.0];
    }
}

impl Default for ModernUniform {
    fn default() -> Self {
        Self::for_sun(0x002D)
    }
}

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
    /// scaled by the lens's zoom of each axis; zero for a parallel view.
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
    fn sky_camera(&self) -> Option<SkyCamera> {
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
        [step.x, step.y, step.z, 0.0]
    }

    /// `PLAYONE`'s integer words for drawing a shape whose register program is `tape` at
    /// `world` (its model matrix) under the lens word `lens`: the draw matrix `work:0x808A`,
    /// the loaders' shift `work:0x806F` and the object's origin `work:0x8084..0x8088`;
    /// `None` for a parallel view or the free camera, or where a word does not fit.
    ///
    /// The view rows are `PLAYONE`'s right, down and forward, the screen rows scaled by the
    /// lens's Q15 factor and the depth row shifted right by its shift (`0x12DC`), taken back
    /// to the shape's raw frame, half a turn about z from the model's
    /// (`research/playone-exe/sod-vm-generators.md`). `0x31CF` shifts the eye-relative
    /// position right by `s`, one more than the bit length of the whole metres of its largest
    /// coordinate, so a register unit is `2^(s − 15)` m and a raw unit (`2^−scale_index` m)
    /// loads as `2^(16 − scale_index − s)` registers' worth of the matrix's high word, the
    /// shift `scale_index + s − 16`. The origin is the object's view position in register
    /// units, lifted by the shape's ground offset as `OP_TAP`'s origin is, floored
    /// (`research/playone-exe/sod-vm.md#vector-accumulator`).
    #[must_use]
    pub(crate) fn draw_words(
        &self,
        lens: u16,
        world: &[f32; 16],
        tape: &RegisterTape,
    ) -> Option<DrawWords> {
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
        let rotation = glam::Mat3::from_mat4(world);
        let offset = world.w_axis.truncate() - self.eye_position();
        let largest = offset.abs().max_element().clamp(0.0, 65535.0);
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "clamped to 0..=65535 first, PLAYONE's 16-bit high word"
        )]
        let high = largest as u16;
        // A u16 has at most 16 leading zeros, so this is 1..=17.
        let s = 17 - high.leading_zeros();
        let shift = u32::from(tape.scale_index)
            .checked_add(s)?
            .checked_sub(16)?;
        // The model frame is the raw frame turned half a turn about z.
        let turn = glam::Mat3::from_diagonal(Vec3::new(-1.0, -1.0, 1.0));
        let raw = lensed * rotation * turn;
        let word = |v: f32| -> Option<i16> {
            let v = v.round();
            #[expect(
                clippy::cast_possible_truncation,
                reason = "the range check keeps the value inside i16"
            )]
            (f32::from(i16::MIN)..=f32::from(i16::MAX))
                .contains(&v)
                .then_some(v as i16)
        };
        let row = |r: Vec3| {
            Some([
                word(r.x * 32768.0)?,
                word(r.y * 32768.0)?,
                word(r.z * 32768.0)?,
            ])
        };
        let matrix = [row(raw.row(0))?, row(raw.row(1))?, row(raw.row(2))?];
        let unit = (s as f32 - 15.0).exp2();
        let lift = rotation
            * Vec3::new(
                0.0,
                f32::from(tape.ground_y_offset) * (-f32::from(tape.scale_index)).exp2(),
                0.0,
            );
        let origin = lensed * (offset + lift) / unit;
        let floor = |v: f32| word(v.floor());
        Some(DrawWords {
            matrix,
            shift: u8::try_from(shift).ok().filter(|&s| s < 16)?,
            origin: [floor(origin.x)?, floor(origin.y)?, floor(origin.z)?],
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

/// One slot of `FaceMaterials` (`mode13h.wgsl`): the linear light a face adds, times its strength,
/// then `[1 when it always glows, 1 for a window grid and 2 for a pane, the ground kind, the
/// sheen]`, the kind 0 (by colour) to 5 (water) in the order of [`GroundKind`] and the sheen 0
/// (matt) to 3 (paint) in the order of [`Sheen`].
type GpuMaterial = [[f32; 4]; 2];

/// `table` as `mode13h.wgsl`'s `FaceMaterials` holds it, the slots past its end dark.
fn gpu_materials(table: &MaterialTable) -> [GpuMaterial; MATERIAL_SLOTS] {
    let mut slots = [[[0.0; 4]; 2]; MATERIAL_SLOTS];
    for (slot, m) in slots.iter_mut().zip(table.slots()) {
        let [r, g, b] = m.colour.map(|c| c * m.strength);
        let always = match m.activation {
            Activation::NightGated => 0.0,
            Activation::Always => 1.0,
        };
        let window = match m.window {
            WindowMode::None => 0.0,
            WindowMode::Grid => 1.0,
            WindowMode::Glass => 2.0,
        };
        let ground = match m.ground {
            GroundKind::ByColour => 0.0,
            GroundKind::Plain => 1.0,
            GroundKind::Grass => 2.0,
            GroundKind::Sand => 3.0,
            GroundKind::Tarmac => 4.0,
            GroundKind::Water => 5.0,
        };
        let sheen = match m.sheen {
            Sheen::Matt => 0.0,
            Sheen::Metal => 1.0,
            Sheen::Glass => 2.0,
            Sheen::Paint => 3.0,
        };
        *slot = [[r, g, b, 0.0], [always, window, ground, sheen]];
    }
    slots
}

/// The uniform buffer holding `table`, which a renderer's cameras share
/// ([`CameraGpuResources::new`]).
#[expect(
    clippy::expect_used,
    reason = "the buffer is created with `mapped_at_creation: true`, so its range is mapped"
)]
pub(crate) fn material_buffer(device: &wgpu::Device, table: &MaterialTable) -> wgpu::Buffer {
    let slots = gpu_materials(table);
    let buffer = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("stunt_material_uniform_buffer"),
        size: size_of_val(&slots) as u64,
        usage: wgpu::BufferUsages::UNIFORM,
        mapped_at_creation: true,
    });
    buffer
        .slice(..)
        .get_mapped_range_mut()
        .expect("the material uniform buffer is mapped at creation")
        .copy_from_slice(bytemuck::bytes_of(&slots));
    buffer.unmap();
    buffer
}

/// GPU-resident buffer and bind group manager for camera uniforms.
#[derive(Debug)]
pub(crate) struct CameraGpuResources {
    /// Uniform buffer containing `CameraUniform`.
    pub(crate) buffer: wgpu::Buffer,
    /// Uniform buffer containing `ModernUniform`, bound for every look and read by the modern one
    /// and, for its view, by every look's outline brush.
    pub(crate) modern_buffer: wgpu::Buffer,
    /// The scene's materials ([`material_buffer`]), read by the modern look.
    pub(crate) materials: wgpu::Buffer,
    /// The look the renderer draws in; every look but [`Look::Mode13h`] refreshes `modern_buffer`
    /// all but its view, which every look writes ([`Self::upload_view`]).
    look: Look,
    /// The finish the modern look applies; both off for any other look.
    effects: ModernEffects,
    /// Bind group layout for `@group(0) @binding(0)` and `@binding(1)`, the sun shadow map
    /// and its comparison sampler at `@binding(2)` and `@binding(3)`, the materials at
    /// `@binding(5)`, and the occlusion views at `@binding(6)` to `@binding(8)`.
    pub(crate) bind_group_layout: wgpu::BindGroupLayout,
    /// The main pass's bind group, naming [`Self::occlusion`]'s views when there are any.
    pub(crate) bind_group: wgpu::BindGroup,
    /// [`Self::bind_group`] with the occlusion stand-ins, for the pass that draws the depth and
    /// normals the occlusion is found from.
    pub(crate) bare_bind_group: wgpu::BindGroup,
    map_view: wgpu::TextureView,
    sampler: wgpu::Sampler,
    no_occlusion: [wgpu::TextureView; 3],
    /// The view's occlusion targets, made at its first occluded frame.
    pub(crate) occlusion: Option<crate::renderer::OcclusionTargets>,
    /// [`Self::occluding`].
    occluding: std::cell::Cell<bool>,
    /// The sun shadow maps when the modern look has `--sun-shadows` ([`ModernEffects::sun_shadows`]).
    pub(crate) sun: Option<SunMap>,
    /// [`Self::night_share`].
    night_share: std::cell::Cell<f32>,
}

/// The sun shadow maps' depth targets and the bind groups their depth passes draw with, near
/// to far.
#[derive(Debug)]
pub(crate) struct SunMap {
    /// Their size and reach.
    pub(crate) shadows: SunShadows,
    /// Each map, a layer of one texture, as its depth pass's attachment.
    pub(crate) views: [wgpu::TextureView; SUN_CASCADES],
    /// Each map's matrix, `sun_cascade` in `mode13h.wgsl`.
    buffers: [wgpu::Buffer; SUN_CASCADES],
    /// The depth passes' `@group(0)`: a map's matrix alone at `@binding(4)`, so a pass never
    /// binds the maps it draws into.
    pub(crate) layout: wgpu::BindGroupLayout,
    /// Each map's bind group of [`Self::layout`].
    pub(crate) bind_groups: [wgpu::BindGroup; SUN_CASCADES],
    /// Whether the last [`CameraGpuResources::upload_look`] had a sun high enough to cast.
    casting: std::cell::Cell<bool>,
    /// Each map's matrix as the last [`CameraGpuResources::upload_look`] wrote it.
    matrices: std::cell::Cell<[Mat4; SUN_CASCADES]>,
}

impl SunMap {
    /// [`Self::layout`], for a caller that wants the depth passes' pipelines and no maps.
    pub(crate) fn create_layout(device: &wgpu::Device) -> wgpu::BindGroupLayout {
        device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("stunt_sun_depth_layout"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 4,
                visibility: wgpu::ShaderStages::VERTEX,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            }],
        })
    }

    /// Each map's matrix from eye-relative position to its clip space, near to far, as the last
    /// [`CameraGpuResources::upload_look`] wrote it.
    pub(crate) fn clips(&self) -> [Mat4; SUN_CASCADES] {
        self.matrices.get()
    }
}

/// What a camera bind group names besides the occlusion views.
struct CameraBindings<'a> {
    layout: &'a wgpu::BindGroupLayout,
    buffer: &'a wgpu::Buffer,
    modern_buffer: &'a wgpu::Buffer,
    map_view: &'a wgpu::TextureView,
    sampler: &'a wgpu::Sampler,
    materials: &'a wgpu::Buffer,
}

impl CameraBindings<'_> {
    fn bind(
        &self,
        device: &wgpu::Device,
        [open, depth, normal]: [&wgpu::TextureView; 3],
    ) -> wgpu::BindGroup {
        let view = wgpu::BindingResource::TextureView;
        let entry = |binding, resource| wgpu::BindGroupEntry { binding, resource };
        device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("stunt_camera_bind_group"),
            layout: self.layout,
            entries: &[
                entry(0, self.buffer.as_entire_binding()),
                entry(1, self.modern_buffer.as_entire_binding()),
                entry(2, view(self.map_view)),
                entry(3, wgpu::BindingResource::Sampler(self.sampler)),
                entry(5, self.materials.as_entire_binding()),
                entry(6, view(open)),
                entry(7, view(depth)),
                entry(8, view(normal)),
            ],
        })
    }
}

/// The sun shadow map's format.
pub(crate) const SUN_MAP_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Depth32Float;

impl CameraGpuResources {
    /// Creates the bind group layout for `@group(0) @binding(0) var<uniform> camera: CameraUniform;`.
    pub(crate) fn create_bind_group_layout(device: &wgpu::Device) -> wgpu::BindGroupLayout {
        let texture = |binding, sample_type| wgpu::BindGroupLayoutEntry {
            binding,
            visibility: wgpu::ShaderStages::FRAGMENT,
            ty: wgpu::BindingType::Texture {
                sample_type,
                view_dimension: wgpu::TextureViewDimension::D2,
                multisampled: false,
            },
            count: None,
        };
        let [camera, modern] = [0, 1].map(|binding| wgpu::BindGroupLayoutEntry {
            binding,
            visibility: wgpu::ShaderStages::VERTEX | wgpu::ShaderStages::FRAGMENT,
            ty: wgpu::BindingType::Buffer {
                ty: wgpu::BufferBindingType::Uniform,
                has_dynamic_offset: false,
                min_binding_size: None,
            },
            count: None,
        });
        device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("stunt_camera_uniform_layout"),
            entries: &[
                camera,
                modern,
                wgpu::BindGroupLayoutEntry {
                    binding: 2,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture {
                        sample_type: wgpu::TextureSampleType::Depth,
                        view_dimension: wgpu::TextureViewDimension::D2Array,
                        multisampled: false,
                    },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 3,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Comparison),
                    count: None,
                },
                // Binding 4 is the sun depth passes' own ([`SunMap::layout`]).
                wgpu::BindGroupLayoutEntry {
                    binding: 5,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: wgpu::BufferSize::new(size_of::<
                            [GpuMaterial; MATERIAL_SLOTS],
                        >() as u64),
                    },
                    count: None,
                },
                // Ambient occlusion (`--ambient-occlusion`, `renderer::occlusion`): the openness
                // the main pass looks up, and the depth and facet normals it was found from.
                texture(6, wgpu::TextureSampleType::Float { filterable: false }),
                texture(7, wgpu::TextureSampleType::Depth),
                texture(8, wgpu::TextureSampleType::Float { filterable: false }),
            ],
        })
    }

    /// A camera bind group naming `occlusion`'s openness, depth and normal views.
    pub(crate) fn occlusion_bind_group(
        &self,
        device: &wgpu::Device,
        occlusion: [&wgpu::TextureView; 3],
    ) -> wgpu::BindGroup {
        CameraBindings {
            layout: &self.bind_group_layout,
            buffer: &self.buffer,
            modern_buffer: &self.modern_buffer,
            map_view: &self.map_view,
            sampler: &self.sampler,
            materials: &self.materials,
        }
        .bind(device, occlusion)
    }

    /// The openness, depth and normal stand-ins: one texel each.
    pub(crate) fn no_occlusion(&self) -> [&wgpu::TextureView; 3] {
        self.no_occlusion.each_ref()
    }

    /// Whether the last [`Self::upload_look`] left the frame to take ambient occlusion: the
    /// modern look with [`ModernEffects::ambient_occlusion`] through a perspective lens.
    pub(crate) fn occluding(&self) -> bool {
        self.occluding.get()
    }

    /// The look the renderer draws in.
    #[must_use]
    pub(crate) fn look(&self) -> Look {
        self.look
    }

    /// Instantiates buffer and bind group on the device, sizing the sun maps for a page
    /// `page_height` rows tall ([`SunShadows::new`]); `materials` is a [`material_buffer`].
    #[expect(
        clippy::expect_used,
        reason = "the buffer is created with `mapped_at_creation: true`, so its range is mapped"
    )]
    pub(crate) fn new(
        device: &wgpu::Device,
        look: Look,
        effects: ModernEffects,
        page_height: u32,
        materials: wgpu::Buffer,
    ) -> Self {
        let bind_group_layout = Self::create_bind_group_layout(device);
        let buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("stunt_camera_uniform_buffer"),
            size: size_of::<CameraUniform>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: true,
        });
        buffer
            .slice(..)
            .get_mapped_range_mut()
            .expect("the camera uniform buffer is mapped at creation")
            .copy_from_slice(bytemuck::bytes_of(&CameraUniform::default()));
        buffer.unmap();
        let modern_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("stunt_modern_uniform_buffer"),
            size: size_of::<ModernUniform>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: true,
        });
        modern_buffer
            .slice(..)
            .get_mapped_range_mut()
            .expect("the modern uniform buffer is mapped at creation")
            .copy_from_slice(bytemuck::bytes_of(&ModernUniform::default()));
        modern_buffer.unmap();

        let shadows =
            (look == Look::Modern && effects.sun_shadows).then(|| SunShadows::new(page_height));
        // One-texel maps stand in when sun shadows are off, which no shader samples.
        let size = shadows.map_or(1, |shadows| shadows.size);
        let map = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("stunt_sun_map"),
            size: wgpu::Extent3d {
                width: size,
                height: size,
                depth_or_array_layers: u32::try_from(SUN_CASCADES).unwrap_or(1),
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: SUN_MAP_FORMAT,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
            texture_binding_view_dimension: None,
        });
        let map_view = map.create_view(&wgpu::TextureViewDescriptor {
            dimension: Some(wgpu::TextureViewDimension::D2Array),
            ..Default::default()
        });
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("stunt_sun_map_sampler"),
            address_mode_u: wgpu::AddressMode::ClampToEdge,
            address_mode_v: wgpu::AddressMode::ClampToEdge,
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            compare: Some(wgpu::CompareFunction::Less),
            ..Default::default()
        });

        let no_occlusion = crate::renderer::occlusion_views(device, [1, 1]);
        let bind_group = CameraBindings {
            layout: &bind_group_layout,
            buffer: &buffer,
            modern_buffer: &modern_buffer,
            map_view: &map_view,
            sampler: &sampler,
            materials: &materials,
        }
        .bind(device, no_occlusion.each_ref());
        let sun = shadows.map(|shadows| {
            let layout = SunMap::create_layout(device);
            let buffers = [(); SUN_CASCADES].map(|()| {
                device.create_buffer(&wgpu::BufferDescriptor {
                    label: Some("stunt_sun_cascade_buffer"),
                    size: size_of::<[[f32; 4]; 4]>() as u64,
                    usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
                    mapped_at_creation: false,
                })
            });
            let bind_groups = buffers.each_ref().map(|buffer| {
                device.create_bind_group(&wgpu::BindGroupDescriptor {
                    label: Some("stunt_sun_depth_bind_group"),
                    layout: &layout,
                    entries: &[wgpu::BindGroupEntry {
                        binding: 4,
                        resource: buffer.as_entire_binding(),
                    }],
                })
            });
            let views = SUN_LAYERS.map(|layer| {
                map.create_view(&wgpu::TextureViewDescriptor {
                    dimension: Some(wgpu::TextureViewDimension::D2),
                    base_array_layer: layer,
                    array_layer_count: Some(1),
                    ..Default::default()
                })
            });
            SunMap {
                shadows,
                views,
                buffers,
                layout,
                bind_groups,
                casting: std::cell::Cell::new(false),
                matrices: std::cell::Cell::new([Mat4::IDENTITY; SUN_CASCADES]),
            }
        });

        Self {
            buffer,
            modern_buffer,
            materials,
            look,
            effects,
            bind_group_layout,
            bind_group: bind_group.clone(),
            bare_bind_group: bind_group,
            map_view,
            sampler,
            no_occlusion,
            occlusion: None,
            occluding: std::cell::Cell::new(false),
            sun,
            night_share: std::cell::Cell::new(0.0),
        }
    }

    /// The time of day the next [`Self::upload_look`] writes.
    pub(crate) fn set_sun(&mut self, sun: SunPreset) {
        self.effects.sun = sun;
    }

    /// Uploads updated camera uniform data to the GPU buffer.
    pub(crate) fn upload(&self, queue: &wgpu::Queue, uniform: &CameraUniform) {
        queue.write_buffer(&self.buffer, 0, bytemuck::bytes_of(uniform));
    }

    /// Uploads the modern look's sun, sky and effects for a frame at film tick `tick` whose
    /// film variables 13 to 15 are `film`, seen by `controller`, all but the view rectangle
    /// ([`Self::upload_view`]), with `sprite_lights` in the modern look alone; the parity look
    /// writes nothing.
    pub(crate) fn upload_look(
        &self,
        queue: &wgpu::Queue,
        film: PaletteControls,
        tick: f32,
        controller: &CameraController,
        sprite_lights: &SpriteLights,
    ) {
        if self.look != Look::Mode13h {
            let mut uniform = ModernUniform::for_view(film.sky, controller, self.effects, tick);
            let occluding = self.look == Look::Modern
                && self.effects.ambient_occlusion
                && matches!(controller.projection, Projection::Perspective);
            self.occluding.set(occluding);
            if self.look == Look::Modern {
                if occluding {
                    uniform.raster[3] = ModernUniform::OCCLUSION_RADIUS;
                }
                uniform.raster[2] = 1.0;
                uniform.sprite_lights = *sprite_lights;
                let [scene, plain, saturation] = film.film_tone();
                uniform.film = [scene, plain, saturation, linear_light(plain)];
            }
            self.night_share.set(uniform.fill[3]);
            if let Some(sun) = &self.sun {
                let rotation = controller.compute_view_rotation();
                let forward = -Vec3::new(rotation.x_axis.z, rotation.y_axis.z, rotation.z_axis.z);
                sun.shadows.apply(
                    &mut uniform,
                    controller.eye_position(),
                    forward.normalize_or_zero(),
                );
                for (buffer, matrix) in sun.buffers.iter().zip(&uniform.sun_view) {
                    queue.write_buffer(buffer, 0, bytemuck::bytes_of(matrix));
                }
                sun.casting.set(uniform.sun_shadow[0] != 0.0);
                sun.matrices
                    .set(uniform.sun_view.map(|m| Mat4::from_cols_array_2d(&m)));
            }
            #[expect(
                clippy::indexing_slicing,
                reason = "the view rectangle is a field, so its offset is inside the uniform"
            )]
            let bytes = &bytemuck::bytes_of(&uniform)[..offset_of!(ModernUniform, view)];
            queue.write_buffer(&self.modern_buffer, 0, bytes);
        }
    }

    /// The night-lit faces' share the last [`Self::upload_look`] wrote (`modern.fill.w`): 0 by
    /// day and in the parity look, up to 1 at night and under `--sun dusk`.
    pub(crate) fn night_share(&self) -> f32 {
        self.night_share.get()
    }

    /// The sun maps when the last [`Self::upload_look`] had a sun high enough to cast; `None`
    /// without `--sun-shadows` or under a lower sun, when the flat shadows draw as before.
    pub(crate) fn casting_sun(&self) -> Option<&SunMap> {
        self.sun.as_ref().filter(|sun| sun.casting.get())
    }

    /// Uploads the view rectangle `[x, y, width, height]` in target pixels that the frame about
    /// to be drawn fills, for the modern vignette to centre on and the outline brush to scale by
    /// (`edge_brush` in `mode13h.wgsl`, [`edge_brush_instances`]).
    /// Call it wherever the pass's viewport is set, after [`Self::upload_look`].
    pub(crate) fn upload_view(&self, queue: &wgpu::Queue, view: [f32; 4]) {
        queue.write_buffer(
            &self.modern_buffer,
            offset_of!(ModernUniform, view) as u64,
            bytemuck::bytes_of(&view),
        );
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

    /// `world_instances` stops testing a copy against nearer maps once a map rejects it.
    #[test]
    fn each_sun_map_lies_inside_the_next() {
        let shadows = SunShadows::new(720);
        let suns = [[0.0, 1.0, 0.0], [0.7, 0.7, 0.1], [-0.5, 0.2, 0.8]];
        let forwards = [Vec3::X, Vec3::NEG_Z, Vec3::new(0.6, -0.8, 0.0)];
        let eyes = [Vec3::ZERO, Vec3::new(-4_321.3, 512.7, 9_876.1)];
        for sun in suns {
            for forward in forwards {
                for eye in eyes {
                    let maps = [0, 1, 2].map(|cascade| {
                        shadows
                            .view_matrix(cascade, sun, eye, forward)
                            .expect("the sun casts")
                    });
                    for (cascade, pair) in maps.windows(2).enumerate() {
                        let &[near, far] = pair else {
                            unreachable!("windows of 2")
                        };
                        assert!(near.row(2).abs_diff_eq(far.row(2), 1e-6), "one depth row");
                        let (small, big) = (shadows.ranges[cascade], shadows.ranges[cascade + 1]);
                        for axis in 0..2 {
                            // The centres' gap and the two half widths, in metres.
                            let gap = (near.row(axis).w * small - far.row(axis).w * big).abs();
                            assert!(gap + small + 50.0 <= big, "{sun:?} {forward:?} {axis}");
                        }
                    }
                }
            }
        }
    }

    /// The effects with time of day `sun` and the surface detail, which draws the windows.
    fn at(sun: SunPreset) -> ModernEffects {
        ModernEffects {
            detail: true,
            sun,
            ..ModernEffects::default()
        }
    }

    #[test]
    #[expect(
        clippy::float_cmp_const,
        reason = "both are literal constants, so equal means the same written value"
    )]
    fn scenery_detail_reaches_exactly_to_the_fog_end() {
        // Past `FOG_END` the cap swaps finer models for stand-ins; a nearer fog end would
        // show the swap.
        assert_eq!(
            ModernUniform::FOG_END,
            stunt_core::world::MODERN_DETAIL_REACH
        );
    }

    #[test]
    #[expect(
        clippy::float_cmp_const,
        reason = "each field is copied from a constant or the same function, never recomputed"
    )]
    fn the_film_preset_keeps_the_films_sun_glow_grade_and_no_time_of_day() {
        let film = ModernUniform::for_sun(0x002D).with_effects(ModernEffects {
            grade: true,
            ..at(SunPreset::Film)
        });
        let [x, y, z] = ShadeLight::world(0x002D).sun_direction();
        assert_eq!(film.sun, [x, y, z, ModernUniform::SUN]);
        assert_eq!(
            film.glow[1],
            ModernUniform::GLOW_OUTER_DEGREES.to_radians().cos()
        );
        assert_eq!(film.grade[2], ModernUniform::GRADE_WARM);
        assert_eq!(film.tod, [[0.0; 4]; 4]);
    }

    #[test]
    #[expect(
        clippy::float_cmp_const,
        reason = "each field is copied from a constant, never recomputed"
    )]
    fn the_atmosphere_is_on_in_a_film_and_its_fog_flag_is_set_only_when_off() {
        let film = ModernUniform::for_sun(0x002D).with_effects(ModernEffects::default());
        assert_eq!(
            film.fog,
            [ModernUniform::FOG_START, ModernUniform::FOG_END, 0.0, 0.0]
        );
        let sheet = ModernUniform::for_sun(0x002D).with_effects(ModernEffects {
            atmosphere: Atmosphere::Off,
            ..ModernEffects::default()
        });
        assert_eq!(
            sheet.fog,
            [ModernUniform::FOG_START, ModernUniform::FOG_END, 1.0, 0.0]
        );
    }

    #[test]
    fn dawn_and_dusk_suns_are_low_warm_and_on_opposite_sides() {
        let low = (5.0f32.to_radians().sin(), 15.0f32.to_radians().sin());
        for (preset, side) in [(SunPreset::Dawn, 1.0), (SunPreset::Dusk, -1.0)] {
            let uniform = ModernUniform::for_sun(0x002D).with_effects(at(preset));
            let [x, y, z, _] = uniform.sun;
            assert!(y > low.0 && y < low.1, "{preset:?}: the sun's height {y}");
            assert!(x * side > 0.9, "{preset:?}: the sun's side {x}");
            assert!((x * x + y * y + z * z - 1.0).abs() < 1e-5, "unit length");
            assert!(
                uniform.tod[0][0] > uniform.tod[0][2],
                "{preset:?}: a warm sun"
            );
            assert_eq!(uniform.tod[0][3], 1.0, "{preset:?}: on");
        }
    }

    #[test]
    #[expect(
        clippy::float_cmp_const,
        reason = "the share is copied from the constant, never computed"
    )]
    fn dusk_and_a_films_own_night_light_the_windows_and_day_does_not() {
        let camera = CameraController::default();
        let windows = |variable_13, sun| {
            ModernUniform::for_view(variable_13, &camera, at(sun), 0.0).tod[1][3]
        };
        assert_eq!(windows(0x002D, SunPreset::Film), 0.0, "noon");
        assert_eq!(
            windows(0x3FFF, SunPreset::Film),
            0.0,
            "just before the lights"
        );
        assert_eq!(
            windows(0x4000, SunPreset::Film),
            ModernUniform::LIT_WINDOWS,
            "night"
        );
        assert_eq!(
            windows(0xC000, SunPreset::Film),
            ModernUniform::LIT_WINDOWS,
            "night"
        );
        assert_eq!(windows(0x002D, SunPreset::Dawn), 0.0, "dawn");
        assert_eq!(
            windows(0x002D, SunPreset::Dusk),
            ModernUniform::LIT_WINDOWS,
            "dusk"
        );
        let no_detail = ModernUniform::for_view(0x4000, &camera, ModernEffects::default(), 0.0);
        assert_eq!(no_detail.tod[1][3], 0.0, "no windows without the detail");
    }

    #[test]
    #[expect(
        clippy::float_cmp_const,
        reason = "each value is copied from a constant"
    )]
    fn the_afternoon_sun_stands_40_degrees_up_toward_minus_x_in_every_film_with_nothing_lit() {
        let camera = CameraController::default();
        let at_film = |variable_13| {
            ModernUniform::for_view(variable_13, &camera, at(SunPreset::Afternoon), 0.0)
        };
        let [x, y, z, strength] = at_film(0x002D).sun;
        let elevation = y.asin().to_degrees();
        assert!((39.0..41.0).contains(&elevation), "{elevation}");
        assert!(x < -0.7, "toward -x: {x}");
        assert_eq!(strength, ModernUniform::AFTERNOON_SUN);
        for variable_13 in [0x360B, 0x4000] {
            let uniform = at_film(variable_13);
            assert_eq!(uniform.sun, [x, y, z, strength], "{variable_13:#06x}");
            assert_eq!(uniform.tod[1][3], 0.0, "no windows: {variable_13:#06x}");
            assert!(
                uniform.tod[3][3] <= 1.0,
                "no lamp boost: {variable_13:#06x}"
            );
            assert_eq!(uniform.fill[3], 0.0, "no night faces: {variable_13:#06x}");
        }
    }

    #[test]
    fn dawn_and_dusk_keep_their_own_strength_fill_and_unscaled_light() {
        for preset in [SunPreset::Dawn, SunPreset::Dusk] {
            let uniform = ModernUniform::for_sun(0x002D).with_effects(at(preset));
            assert_eq!(uniform.sun[3], 0.55, "{preset:?}");
            assert_eq!(uniform.fill[..2], [0.92, 0.72], "{preset:?}");
            assert_eq!(
                uniform.glow[3], 0.0,
                "{preset:?}: not scaled to level ground"
            );
        }
    }

    #[test]
    #[expect(clippy::float_cmp_const, reason = "the levels are copied or capped")]
    fn level_ground_takes_full_colour_under_a_high_sun_and_less_under_a_low_one() {
        assert_eq!(ModernUniform::for_sun(0x002D).glow[3], 1.0, "noon");
        assert_eq!(
            ModernUniform::for_sun(0x4000).glow[3],
            ModernUniform::LEVEL_LOW_SUN,
            "the sun below the horizon"
        );
        assert_eq!(
            ModernUniform::for_sun(0x002D)
                .with_effects(at(SunPreset::Afternoon))
                .glow[3],
            ModernUniform::AFTERNOON_LEVEL
        );
    }

    #[test]
    fn night_lights_fade_in_with_the_night_term_and_dusk_turns_them_on() {
        let share = |variable_13, sun| {
            ModernUniform::for_sun(variable_13)
                .with_effects(at(sun))
                .fill[3]
        };
        assert_eq!(share(0x002D, SunPreset::Film), 0.0, "noon");
        assert_eq!(
            share(0x2000, SunPreset::Film),
            0.0,
            "where the night term starts"
        );
        let half = share(0x3000, SunPreset::Film);
        assert!((half - 0.5).abs() < 1e-6, "half-way: {half}");
        assert!(share(0x2800, SunPreset::Film) < half, "rising");
        assert_eq!(share(0x4000, SunPreset::Film), 1.0, "PLAYONE's switch");
        assert_eq!(share(0xC000, SunPreset::Film), 1.0, "a negative night");
        assert_eq!(share(0x002D, SunPreset::Dawn), 0.0, "dawn");
        assert_eq!(share(0x002D, SunPreset::Dusk), 1.0, "dusk");
    }

    #[test]
    fn sun_maps_take_four_texels_a_page_row_within_1024_to_2048() {
        let size = |rows| SunShadows::new(rows).size;
        assert_eq!(size(200), 1024);
        assert_eq!(size(240), 1024);
        assert_eq!(size(300), 2048);
        assert_eq!(size(480), 2048);
        assert_eq!(size(960), 2048);
        assert_eq!(size(u32::MAX), 2048, "a window takes the most");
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
    fn for_view_writes_the_tick_and_the_glint_sun_into_detail() {
        let uniform = ModernUniform::for_view(
            0x002D,
            &CameraController::default(),
            ModernEffects::default(),
            6500.5,
        );
        assert_eq!(uniform.detail[2], 6500.5);
        assert_eq!(uniform.detail[3], ModernUniform::glint_sun());
        assert!(ModernUniform::glint_sun().abs() < 1.0);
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

    /// The parity look never writes the modern buffer, so it reads the default's `raster` of 0
    /// and keeps its snapped vertices; only the viewer looks' `for_view` sets the flag. `raster`
    /// sits before `view`, which `upload_look` leaves out of its write, and `view` follows forty-eight
    /// vec4 fields, as `shadow.wgsl` and `labels.wgsl` declare it.
    #[test]
    fn only_the_viewer_looks_draw_unsnapped() {
        assert_eq!(ModernUniform::default().raster, [0.0; 4]);
        let view = ModernUniform::for_view(
            0x002D,
            &CameraController::default(),
            ModernEffects::default(),
            0.0,
        );
        assert_eq!(view.raster, [1.0, 320.0, 0.0, 0.0]);
        assert!(offset_of!(ModernUniform, raster) < offset_of!(ModernUniform, view));
        assert_eq!(offset_of!(ModernUniform, view), 48 * 16);
        assert_eq!(size_of::<ModernUniform>(), 49 * 16);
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

    #[test]
    fn a_material_reaches_the_shader_as_its_light_and_modes() {
        let mut table = MaterialTable::default();
        table.intern(stunt_core::contracts::EmissiveMaterial {
            colour: [0.5, 0.25, 0.0],
            strength: 2.0,
            activation: Activation::Always,
            window: WindowMode::Grid,
            ground: GroundKind::Water,
            sheen: Sheen::Matt,
            crisp: false,
        });
        for sheen in [Sheen::Metal, Sheen::Glass, Sheen::Paint] {
            table.intern(stunt_core::contracts::EmissiveMaterial {
                sheen,
                ..Default::default()
            });
        }
        let slots = gpu_materials(&table);
        assert_eq!(size_of_val(&slots), 4096, "the WGSL array's size");
        let unlit = |window: f32, ground: f32| [[0.0; 4], [0.0, window, ground, 0.0]];
        let built_in: Vec<_> = [(0.0, 0.0), (1.0, 0.0), (2.0, 0.0)]
            .into_iter()
            .chain((1..=5u8).map(|g| (0.0, f32::from(g))))
            .map(|(window, ground)| unlit(window, ground))
            .collect();
        assert_eq!(slots[..8], built_in[..]);
        assert_eq!(slots[8], [[1.0, 0.5, 0.0, 0.0], [1.0, 1.0, 5.0, 0.0]]);
        for (slot, sheen) in slots[9..12].iter().zip([1.0, 2.0, 3.0]) {
            assert_eq!(*slot, [[0.0; 4], [0.0, 0.0, 0.0, sheen]]);
        }
        assert!(slots[12..].iter().all(|s| *s == unlit(0.0, 0.0)));
    }
}
