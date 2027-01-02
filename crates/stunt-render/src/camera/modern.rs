//! The modern look's uniform: its lighting, sun and time of day, and sun shadows.

use glam::{DMat4, DVec3, Mat4, Vec3};
use stunt_core::sod::ShadeLight;

use super::{CameraController, raster_columns};
use crate::renderer::{Atmosphere, ModernEffects, SunPreset};
use crate::sprite_light::SPRITE_LIGHTS;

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
    /// distances, which a high eye stretches (`modern_fog_amount`); off, neither the fog nor the
    /// haze takes a fragment.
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
    /// The eye's world position `x, y, z` (`[I1]` axes), then 1 when bloom is on, which makes
    /// the shaders write its mask to the scene's alpha; the diagnostic grid adds the position to an
    /// eye-relative one.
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
    /// The film's fades
    /// ([`PaletteControls::film_tone`](stunt_core::contracts::PaletteControls::film_tone)):
    /// scene brightness, plain brightness, saturation, then the plain brightness as linear light;
    /// all 1 changes nothing.
    pub film: [f32; 4],
    /// 1 when the frame draws an ocean, whose far water then keeps its own colour and fills the
    /// sky under the horizon past the mesh's edge; then padding.
    pub sea: [f32; 4],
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
pub(super) fn linear_light(v: f32) -> f32 {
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
    /// Where the fog starts for an eye near the ground, in metres.
    pub const FOG_START: f32 = 1_000.0;
    /// Where the fog is the whole colour for an eye near the ground, in metres.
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
            sea: [0.0; 4],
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
        uniform.eye = [eye.x, eye.y, eye.z, f32::from(u8::from(effects.bloom))];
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

#[cfg(test)]
mod tests {
    use std::mem::offset_of;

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
        // Past `FOG_END` the cap swaps finer models for stand-ins, which the fog hides from a
        // low eye.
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

    /// The parity look never writes the modern buffer, so it reads the default's `raster` of 0
    /// and keeps its snapped vertices; only the viewer looks' `for_view` sets the flag. `raster`
    /// sits before `view`, which `upload_look` leaves out of its write, and `view` follows forty-nine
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
        assert_eq!(offset_of!(ModernUniform, view), 49 * 16);
        assert_eq!(size_of::<ModernUniform>(), 50 * 16);
    }
}
