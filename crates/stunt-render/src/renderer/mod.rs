//! One renderer entry point for offscreen readback and a presented surface.
//!
//! Opens an instance, an adapter and a device through a single acquisition policy, uploads the
//! film's shapes once, and then draws one `SceneFrame` per `Renderer::draw` call. The destination is
//! fixed at open: an Offscreen renderer keeps up to two frames in flight and hands each page to its
//! `PageSink` in submission order; a surface renderer presents it. The caller never branches on the
//! destination and never sees a readback.
//!
//! Invariants:
//! - `[I3]` the frame palette is uploaded into the 256x32 LUT before anything is drawn, and the
//!   clear colour is a palette index.
//! - `[I5]` base meshes of every draw precede the decal meshes of every draw.
//! - `[I6]` offscreen pages are 320x240 unless the caller asks otherwise; the parity look keeps a
//!   4:3 letterbox inside a page or window, while the viewer looks fill one wider than 4:3 with a
//!   view widened to match (Hor+, `widescreen`).
//! - `[I7]` stays untouched: nothing here decodes or reads files.
//!
//! Public signatures name GPU handle types only in these recorded exceptions, the windowing
//! seam:
//! - [`Renderer::surface`] bounds its window with the raw-window-handle windowing traits.
//! - [`Renderer::on_surface`] takes a surface, adapter, device and queue the caller acquired.
//! - [`Renderer::open_inset`] takes a surface and its adapter.
//! - [`acquire_async`] takes an instance and a surface and returns an adapter, device and queue.
//! - [`required_limits`] takes an adapter and returns limits.

use std::fmt;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use stunt_core::font::PFont;
use stunt_core::scene::{FilmScene, SceneFrame};
use stunt_core::world::{World, WorldMesh};

use crate::camera::{
    CameraController, CameraGpuResources, edge_brush_instances, material_buffer, raster_columns,
};
use crate::ground_cache::GroundCacheStats;
use crate::palette::PaletteLut;
use crate::pick::{self, Pick, PickedObject, ViewMapping};
use crate::pipeline::{
    OcclusionPipelines, PLANE_FORMAT, PipelineKey, RenderPipelines, SunDepthPipelines,
    occlusion_pipelines, sun_depth_pipelines,
};
use crate::prewarm::Prewarm;
use crate::scene_renderer::{PlannedWorld, SceneRenderer};
use crate::stream_buffers::StreamBytes;

mod adapter;
#[cfg(test)]
mod backdrop_tests;
mod credits;
mod credits_overlay;
mod labels;
mod lamps;
mod letterbox;
mod occlusion;
mod offscreen;
mod post;
mod readback;
mod shadow;
pub(crate) use shadow::ShadowTarget;
mod surface;

pub use adapter::AdapterIdentity;
pub(crate) use post::BLOOM_FORMAT;
pub use post::{
    BLOOM_FIRST_DIVISOR, BLOOM_INTENSITY, BLOOM_LEVEL_ROWS, BLOOM_THRESHOLD_HIGH,
    BLOOM_THRESHOLD_LOW,
};

use crate::labels::{view_columns, view_rows};
pub use adapter::{REQUIRED_FEATURES, acquire_async, required_limits};
use adapter::{acquire_window, offscreen_adapter, open_device};
use credits::paint_credits;
use labels::LabelPass;
pub(crate) use occlusion::{OcclusionTargets, occlusion_views};
use offscreen::OffscreenTarget;
pub(crate) use post::PostChain;
use shadow::ShadowMask;
use surface::SurfaceTarget;

pub use stunt_core::frame::{ASPECT_CORRECTED_HEIGHT, MODE13H_HEIGHT, MODE13H_WIDTH};

/// Default offscreen page width in pixels (Mode 13h).
pub const DEFAULT_PAGE_WIDTH: u32 = 320;

/// Default offscreen page height in pixels (4:3 aspect correction of 320x200).
pub const DEFAULT_PAGE_HEIGHT: u32 = 240;

/// Default palette index the target is cleared with: 180, an olive green in the Mode 13h palette (the sky
/// gradient is entries 224-238).
pub const DEFAULT_CLEAR_PALETTE_INDEX: u8 = 180;

/// Colour format of the offscreen readback target.
const COLOR_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;

/// The depth format of `look`'s offscreen and surface passes. Depth is reversed (nearer is
/// larger). The modern look takes 32-bit float, which tells close surfaces apart far away; the
/// other looks keep 24 bits, where the GPU and lavapipe agree on more pixels
/// (`docs/adr/0082-the-modern-look-takes-32-bit-depth.md`).
pub(crate) const fn depth_format(look: Look) -> wgpu::TextureFormat {
    match look {
        Look::Modern => wgpu::TextureFormat::Depth32Float,
        Look::Mode13h | Look::Diagnostic => wgpu::TextureFormat::Depth24Plus,
    }
}

/// The depth a pass clears to: 0, the far plane under reversed depth.
const DEPTH_CLEAR: f32 = 0.0;

/// Pixel geometry of a page: the offscreen target or the configured window surface.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PageSize {
    /// Width in pixels, at least 1.
    pub width: u32,
    /// Height in pixels, at least 1.
    pub height: u32,
}

impl PageSize {
    /// A page of width x height pixels; zero dimensions clamp to 1.
    #[must_use]
    pub fn new(width: u32, height: u32) -> Self {
        Self {
            width: width.max(1),
            height: height.max(1),
        }
    }

    /// Number of pixels in the page.
    #[must_use]
    pub fn pixel_count(self) -> usize {
        // A u32 times a u32 fits u64; only a 32-bit usize has to saturate.
        usize::try_from(u64::from(self.width).saturating_mul(u64::from(self.height)))
            .unwrap_or(usize::MAX)
    }
}

impl Default for PageSize {
    fn default() -> Self {
        Self::new(DEFAULT_PAGE_WIDTH, DEFAULT_PAGE_HEIGHT)
    }
}

/// An offscreen destination: the page size, the frame the 3D scene is drawn into and how many
/// of the frame's rows it fills.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[expect(
    clippy::partial_pub_fields,
    reason = "`widescreen` is set only by the renderer from the look, never by a caller"
)]
pub struct Offscreen {
    /// Fixed page size; `Renderer::resize` is a no-op offscreen.
    pub size: PageSize,
    /// When set, the scene is drawn into the frame's top this-many rows only, with the vertical
    /// focal scale kept, as PLAYONE.EXE does above its button bar. None fills the frame.
    pub viewport_rows: Option<u32>,
    /// Draws into the whole page whatever its aspect, for a caller whose camera sets its own
    /// aspect; otherwise the scene keeps the frame [`Offscreen::frame`] names.
    pub edge_to_edge: bool,
    /// Draws a page wider than 4:3 edge to edge with a view widened to match (Hor+); a 16:10 page
    /// stays the Mode 13h raster that a 4:3 display stretches ([`Offscreen::frame`]).
    /// The renderer sets it from the look (on for the viewer looks, off for Mode 13h); a caller
    /// cannot.
    pub(crate) widescreen: bool,
}

impl Offscreen {
    /// An offscreen target of width x height pixels, drawn into its frame ([`Offscreen::frame`]).
    #[must_use]
    pub fn new(width: u32, height: u32) -> Self {
        Self {
            size: PageSize::new(width, height),
            viewport_rows: None,
            edge_to_edge: false,
            widescreen: false,
        }
    }

    /// Draws the scene over the whole page, not its 4:3 frame.
    #[must_use]
    pub fn edge_to_edge(self) -> Self {
        Self {
            edge_to_edge: true,
            ..self
        }
    }

    /// The rectangle the scene is drawn into, `[x, y, width, height]` in page pixels: the whole
    /// page when [`Offscreen::edge_to_edge`], 4:3, or 16:10 like the 320x200 Mode 13h raster
    /// (which a 4:3 display stretches by 1.2 per `[I6]`), or wider than 4:3 when
    /// `widescreen`; else the largest centred 4:3 rectangle, the rest left at the
    /// clear colour.
    #[must_use]
    pub fn frame(&self) -> [u32; 4] {
        let PageSize { width, height } = self.size;
        if self.edge_to_edge {
            [0, 0, width, height]
        } else if self.widescreen && !letterbox::is_mode13h_raster(width, height) {
            letterbox::wide_frame(width, height)
        } else {
            letterbox::page_frame(width, height)
        }
    }

    /// How many times wider than the 4:3 view the [`frame`](Self::frame) shows the world (Hor+):
    /// above 1 only for a `widescreen` frame wider than 4:3 that is not a
    /// 16:10 page, and exactly 1 otherwise.
    #[must_use]
    pub fn widening(&self) -> f32 {
        let PageSize { width, height } = self.size;
        if self.edge_to_edge || !self.widescreen || letterbox::is_mode13h_raster(width, height) {
            return 1.0;
        }
        letterbox::widening(width, height)
    }

    /// Draws the 3D scene into the top rows target rows and leaves the rest at the clear
    /// palette index.
    #[must_use]
    pub fn with_viewport_rows(self, rows: u32) -> Self {
        Self {
            viewport_rows: Some(rows),
            ..self
        }
    }
}

impl Default for Offscreen {
    fn default() -> Self {
        Self::new(DEFAULT_PAGE_WIDTH, DEFAULT_PAGE_HEIGHT)
    }
}

/// How a film is shaded.
///
/// `Mode13h` is the parity look: flat palette indices, scored against `PLAYONE` (`[I3]`).
/// `Modern` is a viewer-only look beside it that adds directional lighting and distance fog
/// through its own pipelines.
/// `Diagnostic` is a second viewer-only look that colours each object and draws its outlines and
/// a ground grid.
/// Neither is ever scored or stored (`docs/SPEC.md` `[I3]`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Look {
    /// Flat Mode 13h palette indices, as `PLAYONE` draws them.
    #[default]
    Mode13h,
    /// Lambert lighting against the film's sun and fog toward the horizon sky, with the
    /// [`ModernEffects`] that are on.
    Modern,
    /// Each object in its own colour, outlined, over a world-space ground grid; no lighting or fog.
    Diagnostic,
}

/// Whether the modern look fades distant fragments toward the horizon sky.
///
/// The fade is distance fog from 1 km to 8 km and aerial haze from 300 m, both measured from the eye;
/// from above 2 km these distances grow with the eye's height, the fog's no farther than 30 km.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Atmosphere {
    /// Distance fog and aerial haze, as the film's view has them.
    #[default]
    Fade,
    /// No fog and no haze: a fragment keeps its own colour however far it is from the eye. A
    /// shape sheet's eye sits 100 bounding radii from its shape, so its distances fade it whole.
    Off,
}

/// The optional finishes `--look modern` puts on its colours, each off in `Default`.
///
/// `stuntreel --look modern` turns on `grade`, `detail`, `antialias`, `bloom`, `cel`, `dust` and
/// `lamp_lights` (`vignette` too with `--no-cel`); `--no-<name>` turns off each but `dust`.
///
/// `atmosphere` is the one switch on in `Default`: see [`Atmosphere`].
///
/// None changes any other look, and with all off the page is byte-identical to one rendered
/// without them. `atmosphere` `Off` is the exception: it is a look change for a shape sheet, not a
/// finish. `grade` and `vignette` finish each fragment; `bloom`, `antialias` and `cel`'s ink lines
/// then run as post passes over the finished colour and leave the planes untouched.
#[expect(
    clippy::struct_excessive_bools,
    reason = "each is an independent switch, one per CLI flag"
)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ModernEffects {
    /// A colour grade: slightly more saturation and contrast and a warm shift.
    pub grade: bool,
    /// A vignette: the view's corners darkened.
    pub vignette: bool,
    /// Procedural surface detail: materials on the ground, ripples and a sun glint on the ocean.
    pub detail: bool,
    /// FXAA over the finished colour: polygon edges smoothed. `stuntreel --look modern` turns it
    /// on unless `--no-antialias`.
    pub antialias: bool,
    /// Bloom: bright light sources (the sun's glow, lamps, lit windows, fire, sparks) bleed light
    /// past their edges; white paint does not.
    pub bloom: bool,
    /// Cel shading, `stuntreel --look modern`'s default (`--no-cel` leaves it out), kept faint: light leaned toward flat bands,
    /// weaker ground patterns, a hard-edged sun highlight, and light ink lines along the silhouettes and creases the depth shows between two colours.
    pub cel: bool,
    /// Sun-cast shadows: depth maps from the film's sun shadow every lit facet, and the actors'
    /// flat ground shadows are not darkened (`camera::SunShadows`).
    pub sun_shadows: bool,
    /// Ambient occlusion: facets take less of the sky's fill where nearby geometry hides the
    /// sky from them (`renderer::occlusion`). `stuntreel --ambient-occlusion` turns it on.
    pub ambient_occlusion: bool,
    /// Clouds: a drifting cumulus layer in the sky, and their shadows on lit facets.
    pub clouds: bool,
    /// How `SMOKE.BIN`'s smoke columns are drawn. Their cels in `Default`; `stuntreel --look modern`
    /// draws [`Smoke::Billboards`] unless told otherwise.
    pub smoke: Smoke,
    /// How explosions are drawn. Their cels in `Default`; `stuntreel --look modern` draws
    /// [`Explosions::TexturedFacets`] unless told otherwise.
    pub explosions: Explosions,
    /// How the particle explosions' sparks are blended and when they are drawn.
    pub sparks: Sparks,
    /// Dust and debris where an actor hits the ground or an explosion goes off on it
    /// (`crate::particles`); the scene must be built [`FilmScene::with_impacts`] for the
    /// ground impacts. `stuntreel --look modern` turns it on.
    pub dust: bool,
    /// The time of day: [`SunPreset::Film`] keeps the film's own sun.
    pub sun: SunPreset,
    /// The summed light pool, on in `stuntreel --look modern` and the web player unless turned
    /// off (`--no-lamp-lights`): at night the world's lamps light the
    /// surfaces facing them in place of their ground pools.
    pub lamp_lights: bool,
    /// Distance fog and aerial haze ([`Atmosphere`]); `Fade` in `Default`, as the look draws them.
    pub atmosphere: Atmosphere,
}

/// The modern look's time of day (`stuntreel --sun`).
///
/// It is the film's own sun, or a dawn, afternoon or dusk sun that re-lights the modern look alone,
/// pre-shaded polygons with a paint ramp included; the palette and other baked colours keep the
/// film's.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SunPreset {
    /// The film's own sun (variable 13), as `PLAYONE` lights it.
    #[default]
    Film,
    /// A pink-gold sun 10 degrees up toward `+x`, keeping the film sun's `z`.
    Dawn,
    /// A slightly warm sun 40 degrees up toward `-x`, the same for every film, with nothing lit.
    Afternoon,
    /// An orange sun 10 degrees up toward `-x`, keeping the film sun's `z`, with lit windows and
    /// brighter lamps.
    Dusk,
}

impl SunPreset {
    /// Every preset, in the order menus list them.
    pub const ALL: [Self; 4] = [Self::Film, Self::Dawn, Self::Afternoon, Self::Dusk];

    /// The name [`FromStr`](std::str::FromStr) reads.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Film => "film",
            Self::Dawn => "dawn",
            Self::Afternoon => "afternoon",
            Self::Dusk => "dusk",
        }
    }
}

impl fmt::Display for SunPreset {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

impl std::str::FromStr for SunPreset {
    type Err = String;

    fn from_str(name: &str) -> Result<Self, Self::Err> {
        Self::ALL
            .into_iter()
            .find(|sun| sun.name() == name)
            .ok_or_else(|| format!("unknown sun {name:?}"))
    }
}

#[cfg(test)]
mod sun_preset_tests {
    use super::SunPreset;

    #[test]
    fn every_preset_reads_back_from_its_name() {
        for sun in SunPreset::ALL {
            assert_eq!(sun.name().parse(), Ok(sun));
            assert_eq!(sun.to_string(), sun.name());
        }
        assert_eq!(
            "noon".parse::<SunPreset>(),
            Err("unknown sun \"noon\"".to_owned())
        );
        let mut names: Vec<_> = SunPreset::ALL.map(SunPreset::name).to_vec();
        names.sort_unstable();
        names.dedup();
        assert_eq!(names.len(), SunPreset::ALL.len());
    }
}

/// How the modern look draws the particle explosions' sparks; ignored for [`Explosions::Cels`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sparks {
    /// How each spark is blended with what is behind it.
    pub blend: SparkBlend,
    /// Draw the sparks before the sprites the scenery walk places, which then cover them as
    /// they cover the fire, rather than last.
    pub under_sprites: bool,
    /// Each streak's width as a percentage of its default, 0.035 of the explosion's reach.
    pub width_percent: u16,
}

impl Sparks {
    /// The sparks as #1741 drew them: added, drawn last, at the base width.
    pub const ADDED: Self = Self {
        blend: SparkBlend::Added,
        under_sprites: false,
        width_percent: 100,
    };

    /// The default: hot, under the walk's sprites, 2.5 times the base width.
    pub const DEFAULT: Self = Self {
        blend: SparkBlend::Hot,
        under_sprites: true,
        width_percent: 250,
    };
}

impl Default for Sparks {
    fn default() -> Self {
        Self::DEFAULT
    }
}

/// How a spark is blended with what is behind it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SparkBlend {
    /// Yellow-white light added to the colour.
    #[default]
    Added,
    /// Premultiplied over: a white-hot core and an orange rim that hide part of what is behind.
    Over,
    /// A wider dark halo blended over first, then the added light.
    Halo,
    /// White-hot light at twice the brightness, added, so `bloom` spreads it.
    Hot,
}

/// How the modern look draws an explosion (`stunt_core::scene::BlastDraw`).
///
/// Every mode but [`Self::Cels`] replaces the explosion's cels with lit 3D spheres of fire and
/// smoke and additive sparks in true depth, kept out of the ground and the solids round it, and
/// lights the scene from the fire (`crate::particles`); the scene must be built
/// [`FilmScene::with_blasts`], or no explosion is found.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Explosions {
    /// The explosion's cels, as the modern look drew them before particles.
    #[default]
    Cels,
    /// Spheres of 80 faces, each lit by its face's normal, their noise texture taken at the
    /// smooth sphere's normal so it varies across each facet.
    TexturedFacets,
    /// Smooth spheres of 320 faces.
    Spheres,
    /// Spheres of 80 faces, each lit and textured by its face's normal.
    Faceted,
}

/// How the modern look draws a smoke column (`stunt_core::scene::SmokeDraw`).
///
/// Every mode but [`Self::Cels`] replaces the column's cels with a steady stream of smoke rising
/// from its foot through its puffs, swelling and fading, kept out of the ground and the solids
/// round it (`crate::particles`); the scene must be built [`FilmScene::with_smoke`], or no column
/// is found.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Smoke {
    /// The column's cels, as the modern look drew them before particles.
    #[default]
    Cels,
    /// Opaque lit grey spheres in true depth, as an explosion's smoke.
    ///
    /// With this and [`Self::Billboards`], under the film's camera smoke over an actor painted
    /// before its column steps in front of it.
    Particles,
    /// Soft lit grey discs facing the eye, blended over the scene from the farthest, after
    /// everything opaque, depth-tested and writing no depth.
    Billboards,
}

/// What every open renderer does identically for both destinations.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RenderOptions {
    /// Mode 13h palette index the target is cleared with, from the frame's loaded palette.
    pub clear_palette_index: u8,
    /// Restrict adapter acquisition to the software fallback adapter.
    ///
    /// The normal policy already falls back to a software adapter when no other is available;
    /// setting this only forces that attempt, which `stuntreel --software-only` and the GPU
    /// tests' software path both ask for.
    pub software_only: bool,
    /// How the film is shaded; only [`Look::Mode13h`] output is scored or stored.
    pub look: Look,
    /// The finish the modern look adds; ignored by every other look.
    pub effects: ModernEffects,
    /// Whether the diagnostic look labels each object with its name and archive item.
    ///
    /// Needs the scene's font ([`FilmScene::with_font`]) and is ignored by every other look,
    /// whose pages are byte-identical with it on or off. Off by default.
    pub labels: bool,
    /// The most bytes one world stream buffer may hold, below the device's `max_buffer_size`;
    /// `None` (the default) is the device's. A smaller cap cuts the stream into more buffers,
    /// which draws the same page.
    pub stream_buffer_cap: Option<u64>,
    /// The most bytes the modern look keeps the world's ground in on the device; `None` (the
    /// default) is 64 MiB. A frame whose ground does not fit streams it, which draws the same
    /// page.
    pub ground_cache_budget: Option<u64>,
}

impl Default for RenderOptions {
    fn default() -> Self {
        Self {
            clear_palette_index: DEFAULT_CLEAR_PALETTE_INDEX,
            software_only: false,
            look: Look::Mode13h,
            effects: ModernEffects::default(),
            labels: false,
            stream_buffer_cap: None,
            ground_cache_budget: None,
        }
    }
}

/// A `PageSink` could not consume a page; a sink failure is terminal.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("{message}")]
pub struct SinkError {
    message: String,
}

impl SinkError {
    /// A sink failure described by its message.
    #[must_use]
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
        }
    }

    /// The failure message.
    #[must_use]
    pub fn message(&self) -> &str {
        &self.message
    }
}

/// One rendered page: tightly packed RGBA8 pixels and its two plane views.
///
/// The GPU writes one `layer << 8 | palette index` word per pixel and a shape word beside it.
/// The page splits the first word once, so a sink reads [`RenderedPage::indices`] and
/// [`RenderedPage::layers`] instead of repacking it, and keeps the second as
/// [`RenderedPage::shapes`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RenderedPage {
    size: PageSize,
    rgba: Vec<u8>,
    indices: Vec<u8>,
    layers: Vec<u32>,
    shapes: Vec<u32>,
}

impl RenderedPage {
    /// Builds a page, refusing buffers that do not match the size.
    ///
    /// `rgba` is `size.pixel_count() * 4` bytes; `plane` is one `layer << 8 | unlit palette index`
    /// word per pixel (uncovered pixels: the clear index on `LAYER_NONE`), split here into
    /// [`RenderedPage::indices`] and [`RenderedPage::layers`]. Layers stay u32; the render
    /// store's writer checks the narrowing to u16. `shapes` is one shape word per pixel
    /// ([`RenderedPage::shapes`]).
    ///
    /// # Errors
    /// Returns [`RenderError::Readback`] if `rgba` is not `size.pixel_count() * 4` bytes or
    /// `plane` or `shapes` is not `size.pixel_count()` words.
    pub fn new(
        size: PageSize,
        rgba: Vec<u8>,
        plane: &[u32],
        shapes: &[u32],
    ) -> Result<Self, RenderError> {
        let pixels = size.pixel_count();
        if Some(rgba.len()) != pixels.checked_mul(4) {
            return Err(RenderError::Readback(format!(
                "page is {pixels} pixels but {} RGBA bytes were read back",
                rgba.len()
            )));
        }
        if plane.len() != pixels {
            return Err(RenderError::Readback(format!(
                "page is {pixels} pixels but {} plane words were read back",
                plane.len()
            )));
        }
        if shapes.len() != pixels {
            return Err(RenderError::Readback(format!(
                "page is {pixels} pixels but {} shape words were read back",
                shapes.len()
            )));
        }
        let indices = plane.iter().map(|word| (*word & 0xFF) as u8).collect();
        let layers = plane.iter().map(|word| *word >> 8).collect();
        Ok(Self {
            size,
            rgba,
            indices,
            layers,
            shapes: shapes.to_vec(),
        })
    }

    /// The page geometry.
    #[must_use]
    pub fn size(&self) -> PageSize {
        self.size
    }

    /// Page width in pixels.
    #[must_use]
    pub fn width(&self) -> u32 {
        self.size.width
    }

    /// Page height in pixels.
    #[must_use]
    pub fn height(&self) -> u32 {
        self.size.height
    }

    /// Tightly packed RGBA8 pixels, one row after another with no pitch padding.
    #[must_use]
    pub fn rgba(&self) -> &[u8] {
        &self.rgba
    }

    /// One palette index per pixel, top row first: the low byte of each plane word.
    #[must_use]
    pub fn indices(&self) -> &[u8] {
        &self.indices
    }

    /// One layer id per pixel, top row first: the plane word's layer.
    ///
    /// The render store keeps a u16 per pixel; its writer checks that narrowing rather than
    /// truncating silently.
    #[must_use]
    pub fn layers(&self) -> &[u32] {
        &self.layers
    }

    /// One shape word per pixel, top row first: `shape id + 1` of the prop that drew the
    /// pixel, a view-facing one's or a world prop's (`World::prop_runs`), and zero where no
    /// prop drew (sky, terrain, ocean, actors, sprites).
    ///
    /// Only the prop that wins the depth test writes its word, as the layer does; the credits
    /// overlay leaves the word of the pixel it covers.
    #[must_use]
    pub fn shapes(&self) -> &[u32] {
        &self.shapes
    }
}

/// Consumes the pages an offscreen Renderer reads back.
///
/// What an offscreen frame paints over its page once the page is read back: owned, because the
/// frame that asked for it is gone by then.
type Overlay = Box<dyn FnOnce(&mut RenderedPage)>;

/// The renderer calls `PageSink::accept` exactly once per submitted frame, in submission order,
/// and does not know what a page becomes; the sink owns every file. An error is terminal for the
/// run.
pub trait PageSink {
    /// Consumes one rendered page.
    ///
    /// # Errors
    /// Returns a [`SinkError`] if the sink cannot store or forward the page; the run stops there.
    fn accept(&mut self, page: RenderedPage) -> Result<(), SinkError>;
}

/// Opening or drawing a Renderer failed.
#[derive(Debug, thiserror::Error)]
pub enum RenderError {
    /// No adapter with the features the renderer requires (clip distances) could be acquired
    /// by either acquisition attempt.
    #[error("no compatible GPU adapter (one with clip distances) found on this system")]
    NoGpuAdapter,
    /// The adapter refused to create a logical device.
    #[error("failed to request a GPU device: {0}")]
    DeviceRequest(String),
    /// The window surface could not be created.
    #[error("failed to create the window surface: {0}")]
    SurfaceCreate(String),
    /// The window surface could not be configured.
    #[error("failed to configure the window surface: {0}")]
    SurfaceConfig(String),
    /// The rendered pixels or plane could not be read back.
    #[error("failed to read the rendered page back: {0}")]
    Readback(String),
    /// The offscreen page is wider or taller than the adapter's largest texture.
    #[error("a {width}x{height} page is larger than this GPU's limit of {limit} pixels a side")]
    PageTooLarge {
        /// The page's width in pixels.
        width: u32,
        /// The page's height in pixels.
        height: u32,
        /// The adapter's largest texture side in pixels.
        limit: u32,
    },
    /// The page sink rejected a page; a sink failure is terminal.
    #[error(transparent)]
    Sink(#[from] SinkError),
}

/// How long a renderer's open spent uploading the scene, for `stuntreel --report-timing`.
///
/// Both are CPU time in the upload calls; the GPU may finish copying later.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct UploadTimes {
    /// Every shape and sprite image of the scene.
    pub shapes: Duration,
    /// Planning the world (its nodes, slices and outline) and copying its mesh for the per-frame
    /// stream; nothing of it is uploaded. Zero without a world.
    pub world: Duration,
}

/// A renderer bound to one destination and one `FilmScene`.
pub struct Renderer {
    adapter: AdapterIdentity,
    device: wgpu::Device,
    queue: wgpu::Queue,
    pipelines: Arc<RenderPipelines>,
    palette_lut: PaletteLut,
    camera_resources: CameraGpuResources,
    scene_pass: SceneRenderer,
    clear_palette_index: u8,
    destination: Destination,
    /// The scene's credits font; without one, credits are not drawn.
    font: Option<PFont>,
    /// The diagnostic look's labels, when asked for and the scene has a font.
    labels: Option<LabelPass>,
    /// The modern look's shadow masks, made at the first frame with a shadow.
    shadow_mask: Option<ShadowMask>,
    /// The summed light pool's light image and scene copy, made at the first
    /// night frame.
    lamp_image: Option<lamps::LampImage>,
    /// The sun shadow maps' depth pipelines, when the camera has sun maps (`--sun-shadows`).
    sun_depth: Option<SunDepthPipelines>,
    /// The ambient occlusion passes (`--ambient-occlusion`), which the insets share.
    occlusion: Option<OcclusionPipelines>,
    /// The colour format the scene pipelines were built for.
    color_format: wgpu::TextureFormat,
    /// The options the renderer was opened with, its time of day as [`Self::set_sun`] last set
    /// it; each inset follows them.
    options: RenderOptions,
    /// The open film-camera insets, addressed by [`InsetId`].
    insets: Vec<Inset>,
    /// The id the next opened inset takes; [`Self::close_insets`] does not reset it, so a closed
    /// id never aliases a later inset.
    next_inset_id: InsetId,
}

/// A handle to an open inset, from [`Renderer::open_inset`] or [`Renderer::open_inset_offscreen`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct InsetId(usize);

/// One open inset's destination, own depth and post targets, camera resources and sun maps,
/// sharing the renderer's device, queue, palette, world, scene buffers and pipeline set.
struct Inset {
    id: InsetId,
    target: InsetTarget,
    /// Camera uniforms and sun maps sized for the inset's page height.
    camera_resources: CameraGpuResources,
    /// The sun shadow maps' depth pipelines, when the camera has sun maps (`--sun-shadows`).
    sun_depth: Option<SunDepthPipelines>,
}

/// Where one inset presents: its own surface, or a native offscreen target (for tests and native
/// callers) that reads its page back to a sink.
enum InsetTarget {
    Surface(Box<SurfaceTarget>),
    Offscreen(Box<OffscreenTarget>),
}

impl fmt::Debug for Renderer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let destination = match self.destination {
            Destination::Offscreen(_) => "offscreen",
            Destination::Surface(_) => "surface",
        };
        f.debug_struct("Renderer")
            .field("destination", &destination)
            .finish_non_exhaustive()
    }
}

/// An offscreen device and the scene pipelines made on it, which several [`Renderer`]s can share.
///
/// Making the scene pipelines is most of opening an offscreen renderer on lavapipe (#1910);
/// renderers opened with
/// [`Renderer::offscreen_on`] on one context make each set once, and looks and effects that
/// build the same pipelines share one.
pub struct GpuContext {
    adapter: wgpu::Adapter,
    device: wgpu::Device,
    queue: wgpu::Queue,
    pipelines: Mutex<Vec<(PipelineKey, Arc<RenderPipelines>)>>,
}

impl fmt::Debug for GpuContext {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("GpuContext")
            .field("adapter", &self.adapter.get_info().name)
            .finish_non_exhaustive()
    }
}

impl GpuContext {
    /// Opens a device on the adapter [`Renderer::offscreen`] would choose for *options*.
    ///
    /// # Errors
    /// - [`RenderError::NoGpuAdapter`] if no adapter can be acquired.
    /// - [`RenderError::DeviceRequest`] if the adapter refuses to create a device.
    pub fn offscreen(options: RenderOptions) -> Result<Self, RenderError> {
        let adapter = offscreen_adapter(options)?;
        let (device, queue) = open_device(&adapter)?;
        Ok(Self {
            adapter,
            device,
            queue,
            pipelines: Mutex::new(Vec::new()),
        })
    }

    /// Number of scene pipeline sets made on this context so far.
    pub fn pipeline_sets(&self) -> usize {
        self.pipelines
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .len()
    }

    /// The offscreen scene pipelines for *look* and *effects*, made on first use.
    ///
    /// The layouts only shape a new set: wgpu deduplicates equal bind group layouts on a
    /// device, so a cached set binds the groups of a later renderer's equal layouts.
    fn scene_pipelines(
        &self,
        camera_layout: &wgpu::BindGroupLayout,
        palette_layout: &wgpu::BindGroupLayout,
        look: Look,
        effects: ModernEffects,
    ) -> Arc<RenderPipelines> {
        let key = PipelineKey::new(look, effects);
        let mut cache = self
            .pipelines
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if let Some((_, pipelines)) = cache.iter().find(|(cached, _)| *cached == key) {
            return Arc::clone(pipelines);
        }
        let pipelines = Arc::new(RenderPipelines::new_with_plane(
            &self.device,
            COLOR_FORMAT,
            depth_format(look),
            camera_layout,
            palette_layout,
            key,
        ));
        cache.push((key, Arc::clone(&pipelines)));
        pipelines
    }
}

impl Renderer {
    /// Opens an offscreen renderer that reads every page back into the sink.
    ///
    /// The page size is fixed here; `Renderer::resize` is a no-op. `Renderer::draw` hands the
    /// sink exactly one page, and each frame queued by `Renderer::submit` hands one back from
    /// `submit` or `Renderer::finish`.
    ///
    /// Takes *scene*'s world mesh ([`FilmScene::take_world_mesh`]) once the device opens, so the
    /// world is not held twice; *scene* goes on sampling frames.
    ///
    /// # Errors
    /// - [`RenderError::NoGpuAdapter`] if no adapter can be acquired.
    /// - [`RenderError::DeviceRequest`] if the adapter refuses to create a device.
    /// - [`RenderError::PageTooLarge`] if *target* is larger than the adapter's textures.
    pub fn offscreen(
        scene: &mut FilmScene,
        target: Offscreen,
        sink: Box<dyn PageSink>,
        options: RenderOptions,
    ) -> Result<Self, RenderError> {
        let context = GpuContext::offscreen(options)?;
        let limit = context.device.limits().max_texture_dimension_2d;
        if target.size.width > limit || target.size.height > limit {
            return Err(RenderError::PageTooLarge {
                width: target.size.width,
                height: target.size.height,
                limit,
            });
        }
        let taken = scene.take_world_mesh();
        Ok(Self::open_offscreen(
            &context, scene, taken, target, sink, options,
        ))
    }

    /// [`Self::offscreen`] on *context*'s device, reusing its scene pipelines, with a copy of
    /// *scene*'s world mesh: *scene* keeps it for the next renderer.
    ///
    /// *options*' adapter choice (`software_only`) is the context's, not this call's.
    pub fn offscreen_on(
        context: &GpuContext,
        scene: &FilmScene,
        target: Offscreen,
        sink: Box<dyn PageSink>,
        options: RenderOptions,
    ) -> Self {
        Self::open_offscreen(context, scene, None, target, sink, options)
    }

    /// [`Self::offscreen_on`] streaming the world from `taken`, the mesh taken from *scene*,
    /// or from a copy of *scene*'s when `None`.
    fn open_offscreen(
        context: &GpuContext,
        scene: &FilmScene,
        taken: Option<WorldMesh>,
        target: Offscreen,
        sink: Box<dyn PageSink>,
        options: RenderOptions,
    ) -> Self {
        // The viewer looks fill a page wider than 4:3 (Hor+); the parity look keeps `[I6]`'s frame.
        let target = Offscreen {
            widescreen: options.look != Look::Mode13h,
            ..target
        };
        let device = context.device.clone();
        let queue = context.queue.clone();
        let camera_resources = CameraGpuResources::new(
            &device,
            options.look,
            options.effects,
            target.size.height,
            material_buffer(&device, scene.materials()),
        );
        let palette_lut = PaletteLut::new(&device, &queue, scene.island_palette().cloned());
        let pipelines = context.scene_pipelines(
            &camera_resources.bind_group_layout,
            &palette_lut.bind_group_layout,
            options.look,
            options.effects,
        );
        let mut scene_pass = SceneRenderer::new(
            &device,
            &queue,
            &pipelines,
            scene,
            taken,
            options.look,
            &options.effects,
        );
        scene_pass.cap_stream_buffers(options.stream_buffer_cap);
        scene_pass.set_ground_cache_budget(options.ground_cache_budget);
        let sun_depth = camera_resources
            .sun
            .as_ref()
            .map(|sun| sun_depth_pipelines(&device, &sun.layout, &pipelines));
        let rows = view_rows(target.frame()[3], target.viewport_rows);
        let labels = LabelPass::open(
            &device,
            COLOR_FORMAT,
            Some(PLANE_FORMAT),
            &camera_resources,
            scene,
            options,
            [view_columns(target.widening()), rows],
        );
        if let Some(labels) = &labels {
            scene_pass.enable_labels(scene, labels.columns, labels.rows);
        }
        let post = PostChain::open(&device, COLOR_FORMAT, options);
        let destination = Destination::Offscreen(Box::new(OffscreenTarget::new(
            &device,
            target,
            sink,
            post,
            options.look,
        )));
        let occlusion =
            (options.look == Look::Modern && options.effects.ambient_occlusion).then(|| {
                occlusion_pipelines(
                    &device,
                    &camera_resources.bind_group_layout,
                    &palette_lut.bind_group_layout,
                    &pipelines,
                )
            });
        Self {
            adapter: AdapterIdentity::of(&context.adapter),
            device,
            queue,
            pipelines,
            palette_lut,
            camera_resources,
            scene_pass,
            clear_palette_index: options.clear_palette_index,
            destination,
            font: scene.font().cloned(),
            labels,
            shadow_mask: None,
            lamp_image: None,
            sun_depth,
            occlusion,
            color_format: COLOR_FORMAT,
            options,
            insets: Vec::new(),
            next_inset_id: InsetId(0),
        }
    }

    /// Opens a renderer that presents every drawn frame to the window.
    ///
    /// The surface starts at 1x1; call `Renderer::resize` with the window's inner size before
    /// drawing. `W` is bounded by the raw-window-handle traits, one of the recorded exceptions to
    /// the no-GPU-types-in-signatures rule in the module doc.
    ///
    /// # Errors
    /// - [`RenderError::SurfaceCreate`] if `window` cannot back a surface.
    /// - [`RenderError::NoGpuAdapter`] if no adapter compatible with the surface can be acquired.
    /// - [`RenderError::DeviceRequest`] if the adapter refuses to create a device.
    /// - [`RenderError::SurfaceConfig`] if the surface cannot be configured; *scene* has given
    ///   up its world mesh by then.
    ///
    /// Takes *scene*'s world mesh ([`FilmScene::take_world_mesh`]) once the device opens, so the
    /// world is not held twice; *scene* goes on sampling frames.
    pub fn surface<W>(
        scene: &mut FilmScene,
        window: &Arc<W>,
        options: RenderOptions,
    ) -> Result<Self, RenderError>
    where
        W: wgpu::rwh::HasWindowHandle + wgpu::rwh::HasDisplayHandle + Send + Sync + 'static,
    {
        let (surface, adapter, device, queue) = acquire_window(window, options)?;
        let taken = scene.take_world_mesh();
        Self::open_surface(scene, taken, surface, &adapter, device, queue, options)
    }

    /// Opens a renderer on a surface whose adapter and device the caller acquired: the browser
    /// path, which acquires them asynchronously ([`acquire_async`]) and keeps the device across
    /// look switches. It streams a copy of *scene*'s world mesh, which *scene* keeps for the next
    /// look.
    ///
    /// # Errors
    /// [`RenderError::SurfaceConfig`] if the surface offers no format or alpha mode.
    pub fn on_surface(
        scene: &FilmScene,
        surface: wgpu::Surface<'static>,
        adapter: &wgpu::Adapter,
        device: wgpu::Device,
        queue: wgpu::Queue,
        options: RenderOptions,
    ) -> Result<Self, RenderError> {
        Self::open_surface(scene, None, surface, adapter, device, queue, options)
    }

    /// [`Self::on_surface`] streaming the world from `taken`, the mesh taken from *scene*, or
    /// from a copy of *scene*'s when `None`.
    fn open_surface(
        scene: &FilmScene,
        taken: Option<WorldMesh>,
        surface: wgpu::Surface<'static>,
        adapter: &wgpu::Adapter,
        device: wgpu::Device,
        queue: wgpu::Queue,
        options: RenderOptions,
    ) -> Result<Self, RenderError> {
        // A window is resized at will, so its maps take the most texels.
        let camera_resources = CameraGpuResources::new(
            &device,
            options.look,
            options.effects,
            u32::MAX,
            material_buffer(&device, scene.materials()),
        );
        let palette_lut = PaletteLut::new(&device, &queue, scene.island_palette().cloned());
        let post = PostChain::open(&device, SurfaceTarget::format(&surface, adapter)?, options);
        let surface_target = SurfaceTarget::new(surface, adapter, &device, post, options.look)?;
        let pipelines = Arc::new(RenderPipelines::new(
            &device,
            surface_target.config.format,
            depth_format(options.look),
            &camera_resources.bind_group_layout,
            &palette_lut.bind_group_layout,
            PipelineKey::new(options.look, options.effects),
        ));
        let mut scene_pass = SceneRenderer::new(
            &device,
            &queue,
            &pipelines,
            scene,
            taken,
            options.look,
            &options.effects,
        );
        scene_pass.cap_stream_buffers(options.stream_buffer_cap);
        scene_pass.set_ground_cache_budget(options.ground_cache_budget);
        let sun_depth = camera_resources
            .sun
            .as_ref()
            .map(|sun| sun_depth_pipelines(&device, &sun.layout, &pipelines));
        let occlusion =
            (options.look == Look::Modern && options.effects.ambient_occlusion).then(|| {
                occlusion_pipelines(
                    &device,
                    &camera_resources.bind_group_layout,
                    &palette_lut.bind_group_layout,
                    &pipelines,
                )
            });
        let labels = LabelPass::open(
            &device,
            surface_target.config.format,
            None,
            &camera_resources,
            scene,
            options,
            [view_columns(1.0), view_rows(1, None)],
        );
        if let Some(labels) = &labels {
            scene_pass.enable_labels(scene, labels.columns, labels.rows);
        }
        Ok(Self {
            color_format: surface_target.config.format,
            adapter: AdapterIdentity::of(adapter),
            device,
            queue,
            pipelines,
            palette_lut,
            camera_resources,
            scene_pass,
            clear_palette_index: options.clear_palette_index,
            destination: Destination::Surface(Box::new(surface_target)),
            font: scene.font().cloned(),
            labels,
            shadow_mask: None,
            lamp_image: None,
            sun_depth,
            occlusion,
            options,
            insets: Vec::new(),
            next_inset_id: InsetId(0),
        })
    }

    /// Opens a film-camera inset on `surface`, configured at `width` x `height` pixels.
    ///
    /// The surface must advertise the colour format the scene pipelines were built for; an
    /// unsupported surface is reported as [`RenderError::SurfaceConfig`]. The inset shares the
    /// renderer's device, queue, palette, world, scene buffers and pipeline set, and owns its
    /// depth and post targets, camera uniforms and sun shadow maps sized for its page height. It
    /// draws no credits, labels or picking.
    ///
    /// # Errors
    /// [`RenderError::SurfaceConfig`] if the surface does not advertise the renderer's format or
    /// an alpha mode.
    pub fn open_inset(
        &mut self,
        surface: wgpu::Surface<'static>,
        adapter: &wgpu::Adapter,
        width: u32,
        height: u32,
    ) -> Result<InsetId, RenderError> {
        let format = self.color_format;
        let post = PostChain::open(&self.device, format, self.options);
        let target = SurfaceTarget::new_inset(
            surface,
            adapter,
            &self.device,
            format,
            post,
            self.options.look,
            width,
            height,
        )?;
        let page_height = target.config.height;
        Ok(self.push_inset(InsetTarget::Surface(Box::new(target)), page_height))
    }

    /// [`Self::open_inset`] on a native offscreen target, which reads each drawn inset page back
    /// to `sink`; tests use it to exercise the production inset path without a window surface.
    /// Like ordinary offscreen rendering, an inset target with [`Offscreen::viewport_rows`] draws
    /// the scene squeezed into its top rows.
    pub fn open_inset_offscreen(&mut self, target: Offscreen, sink: Box<dyn PageSink>) -> InsetId {
        let target = Offscreen {
            widescreen: self.options.look != Look::Mode13h,
            ..target
        };
        let page_height = target.size.height;
        let post = PostChain::open(&self.device, self.color_format, self.options);
        let target = OffscreenTarget::new(&self.device, target, sink, post, self.options.look);
        self.push_inset(InsetTarget::Offscreen(Box::new(target)), page_height)
    }

    /// Gives the inset a fresh id and its own camera uniforms and sun maps sized for
    /// `page_height` rows of its page.
    #[expect(
        clippy::expect_used,
        reason = "exhausting a usize inset id space would take 2^64 opens on 64-bit"
    )]
    fn push_inset(&mut self, target: InsetTarget, page_height: u32) -> InsetId {
        let camera_resources = CameraGpuResources::new(
            &self.device,
            self.options.look,
            self.options.effects,
            page_height,
            self.camera_resources.materials.clone(),
        );
        let sun_depth = camera_resources
            .sun
            .as_ref()
            .map(|sun| sun_depth_pipelines(&self.device, &sun.layout, &self.pipelines));
        let id = self.next_inset_id;
        self.next_inset_id = InsetId(
            id.0.checked_add(1)
                .expect("the inset id space is exhausted"),
        );
        self.insets.push(Inset {
            id,
            target,
            camera_resources,
            sun_depth,
        });
        id
    }

    /// Releases every open inset and its depth and post targets. Ids of closed insets stay
    /// ignored; they are not reused by later [`Self::open_inset`] calls.
    pub fn close_insets(&mut self) {
        self.insets.clear();
    }

    /// How long the open spent uploading the scene's shapes and planning its world.
    #[must_use]
    pub fn upload_times(&self) -> UploadTimes {
        self.scene_pass.upload_times()
    }

    /// The bytes the world stream has carried and copied over the frames drawn so far; `None`
    /// without a world.
    #[must_use]
    pub fn stream_bytes(&self) -> Option<StreamBytes> {
        self.scene_pass.stream_bytes()
    }

    /// What the modern look's ground cache has held; `None` outside that look or without a
    /// world.
    #[must_use]
    pub fn ground_cache_stats(&self) -> Option<GroundCacheStats> {
        self.scene_pass.ground_cache_stats()
    }

    /// The look this renderer draws, which a [`PlannedWorld`] swapped in is planned for.
    #[must_use]
    pub const fn look(&self) -> Look {
        self.options.look
    }

    /// The adapter this renderer draws on, chosen at open.
    #[must_use]
    pub fn adapter(&self) -> &AdapterIdentity {
        &self.adapter
    }

    /// The pipelines a renderer of `options` on this one's device and surface format will
    /// need, to compile ahead in parts ([`Prewarm::step`]).
    #[must_use]
    pub fn prewarm(&self, options: RenderOptions) -> Prewarm {
        Prewarm::new(&self.device, self.color_format, options)
    }

    /// Draws `next` in place of the world from the next frame on, returning the plan it
    /// replaces; `None` if there was none.
    ///
    /// Call it between frames, after [`FilmScene::swap_world`] installed on `scene`, the scene
    /// this was opened on, the world `next` was planned from: the next [`Self::draw`] and
    /// [`Self::draw_inset`] take frames sampled after it. Shapes `scene` gained are uploaded,
    /// an override the swap dropped from `scene` goes, open insets need nothing of their own,
    /// and a pick finds nothing until a frame is drawn.
    pub fn swap_world(&mut self, scene: &FilmScene, next: PlannedWorld) -> Option<PlannedWorld> {
        self.scene_pass
            .swap_world(&self.device, &self.queue, scene, next)
    }

    /// Copies into `world` the mesh arrays of the world this draws, undoing
    /// [`PlannedWorld::free_mesh_copy`]; nothing without a world.
    pub fn restore_mesh_copy(&self, world: &mut World) {
        self.scene_pass.restore_mesh_copy(world);
    }

    /// Changes the modern look's time of day from the next frame, on the main view and every
    /// inset, open or later; the other looks ignore it.
    pub fn set_sun(&mut self, sun: SunPreset) {
        if self.options.look != Look::Modern {
            return;
        }
        self.options.effects.sun = sun;
        self.camera_resources.set_sun(sun);
        for inset in &mut self.insets {
            inset.camera_resources.set_sun(sun);
        }
    }

    /// Draws the frame, exactly once, to the destination fixed at open.
    ///
    /// A `camera` override replaces the frame's view but not its per-actor LOD distances.
    /// Offscreen submits the frame and reads its page back before returning, handing it to the
    /// sink; a surface presents it, and a lost, outdated, timed-out or occluded surface skips the
    /// frame without error.
    ///
    /// # Errors
    /// - [`RenderError::Readback`] if an offscreen page cannot be read back from the GPU.
    /// - [`RenderError::Sink`] if the sink rejects the page.
    pub fn draw(
        &mut self,
        frame: &SceneFrame,
        camera: Option<&CameraController>,
    ) -> Result<(), RenderError> {
        if matches!(&self.destination, Destination::Offscreen(_)) {
            self.submit_offscreen(frame, camera)?;
            self.finish()
        } else {
            self.draw_surface(frame, camera);
            Ok(())
        }
    }

    /// Submits the frame for offscreen readback without waiting for its page.
    ///
    /// A submission queues one frame; once two are queued it reads the oldest page back to the
    /// sink before returning, so at most one frame stays queued between calls and pages arrive
    /// in submission order. A surface destination presents the frame now, as `draw` does.
    ///
    /// # Errors
    /// - [`RenderError::Readback`] if a page this submission retires cannot be read back.
    /// - [`RenderError::Sink`] if the sink rejects a retired page.
    pub fn submit(
        &mut self,
        frame: &SceneFrame,
        camera: Option<&CameraController>,
    ) -> Result<(), RenderError> {
        if matches!(&self.destination, Destination::Offscreen(_)) {
            self.submit_offscreen(frame, camera)
        } else {
            self.draw_surface(frame, camera);
            Ok(())
        }
    }

    /// Reads back every submitted offscreen frame, handing each page to the sink in submission
    /// order; a surface destination has nothing queued.
    ///
    /// # Errors
    /// - [`RenderError::Readback`] if a page cannot be read back from the GPU.
    /// - [`RenderError::Sink`] if the sink rejects a page.
    pub fn finish(&mut self) -> Result<(), RenderError> {
        let device = &self.device;
        if let Destination::Offscreen(target) = &mut self.destination {
            target.finish(device)?;
        }
        for inset in &mut self.insets {
            if let InsetTarget::Offscreen(target) = &mut inset.target {
                target.finish(device)?;
            }
        }
        Ok(())
    }

    /// Draws `frame` into the inset `id`, using the frame's own camera for its terrain order and
    /// level of detail; an unknown or closed id is ignored, including after [`Self::close_insets`]
    /// and later opens (ids are never reused).
    ///
    /// The inset shares the renderer's palette, world, scene buffers and pipelines, and leaves
    /// the main view's label candidates and picking untouched; it draws no credits or labels.
    /// Its camera uniforms and sun maps are sized for its own page height. An offscreen inset
    /// queues its page for [`Self::finish`]; a surface inset presents it now.
    #[expect(
        clippy::print_stderr,
        reason = "an offscreen inset's queued-frame readback error has no return value here"
    )]
    pub fn draw_inset(&mut self, id: InsetId, frame: &SceneFrame) {
        let Self {
            adapter: _,
            device,
            queue,
            pipelines,
            palette_lut,
            camera_resources: _,
            scene_pass,
            clear_palette_index,
            destination: _,
            font: _,
            labels: _,
            shadow_mask,
            lamp_image,
            sun_depth: _,
            occlusion,
            color_format: _,
            options: _,
            insets,
            next_inset_id: _,
        } = self;
        let Some(inset) = insets.iter_mut().find(|inset| inset.id == id) else {
            return;
        };
        let Inset {
            id: _,
            target,
            camera_resources,
            sun_depth,
        } = inset;
        palette_lut.set_controls(queue, frame.palette);
        let clear_color = palette_lut.clear_color(*clear_palette_index);
        match target {
            InsetTarget::Surface(target) => {
                let widen = target.widening();
                scene_pass.prepare_inset(device, queue, camera_resources, frame, None, widen);
                let mut encoder = frame_encoder(device);
                encode_sun_map(
                    &mut encoder,
                    camera_resources,
                    sun_depth.as_ref(),
                    scene_pass,
                );
                let [x, y, width, height] = target.frame();
                let view = [x as f32, y as f32, width as f32, height as f32];
                camera_resources.upload_view(queue, view);
                occlusion::encode(
                    &mut encoder,
                    device,
                    camera_resources,
                    occlusion.as_ref(),
                    pipelines,
                    scene_pass,
                    palette_lut,
                    view,
                );
                let surface_texture = match target.surface.get_current_texture() {
                    wgpu::CurrentSurfaceTexture::Success(texture)
                    | wgpu::CurrentSurfaceTexture::Suboptimal(texture) => texture,
                    wgpu::CurrentSurfaceTexture::Lost | wgpu::CurrentSurfaceTexture::Outdated => {
                        target.surface.configure(device, &target.config);
                        flush_writes(queue);
                        return;
                    }
                    wgpu::CurrentSurfaceTexture::Timeout
                    | wgpu::CurrentSurfaceTexture::Occluded
                    | wgpu::CurrentSurfaceTexture::Validation => {
                        flush_writes(queue);
                        return;
                    }
                };
                let output = surface_texture
                    .texture
                    .create_view(&wgpu::TextureViewDescriptor::default());
                let scene_frame = target.frame();
                let [sc_x, sc_y, sc_w, sc_h] = scene_frame;
                let bars = letterbox::bars(target.config.width, target.config.height, scene_frame);
                let (win_w, win_h) = (target.config.width as f32, target.config.height as f32);
                let (vp_x, vp_y, vp_w, vp_h) = (sc_x as f32, sc_y as f32, sc_w as f32, sc_h as f32);
                let chain = target.post.as_ref();
                let scene_view = chain.map_or(&output, |(_, targets)| &targets.scene_view);
                {
                    let mut rpass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                        label: Some("stunt_renderer_inset_render_pass"),
                        color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                            view: scene_view,
                            resolve_target: None,
                            depth_slice: None,
                            ops: wgpu::Operations {
                                load: wgpu::LoadOp::Clear(clear_color),
                                store: wgpu::StoreOp::Store,
                            },
                        })],
                        depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                            view: &target.depth_view,
                            depth_ops: Some(wgpu::Operations {
                                load: wgpu::LoadOp::Clear(DEPTH_CLEAR),
                                store: wgpu::StoreOp::Store,
                            }),
                            stencil_ops: None,
                        }),
                        timestamp_writes: None,
                        occlusion_query_set: None,
                        multiview_mask: None,
                    });
                    rpass.set_viewport(vp_x, vp_y, vp_w, vp_h, 0.0, 1.0);
                    rpass.set_scissor_rect(sc_x, sc_y, sc_w, sc_h);
                    scene_pass.draw(
                        &mut rpass,
                        pipelines,
                        camera_resources,
                        palette_lut,
                        edge_brush_instances(vp_w, raster_columns(widen)),
                    );
                    if chain.is_none() {
                        rpass.set_viewport(0.0, 0.0, win_w, win_h, 0.0, 1.0);
                        rpass.set_pipeline(&pipelines.bar_pipeline);
                        for [bar_x, bar_y, bar_w, bar_h] in bars {
                            if bar_w == 0 || bar_h == 0 {
                                continue;
                            }
                            rpass.set_scissor_rect(bar_x, bar_y, bar_w, bar_h);
                            rpass.draw(0..3, 0..1);
                        }
                    }
                }
                let shadow_target = ShadowTarget {
                    color: scene_view,
                    depth: &target.depth_view,
                    size: (target.config.width, target.config.height),
                    viewport: [vp_x, vp_y, vp_w, vp_h],
                    scissor: scene_frame,
                    ink_mask: chain.and_then(|(_, targets)| targets.ink_mask.as_ref()),
                };
                let blackout = shadow::encode(
                    &mut encoder,
                    device,
                    pipelines.shadows.as_ref(),
                    pipelines.sprites.as_ref(),
                    pipelines.instanced.as_ref(),
                    shadow_mask,
                    &shadow_target,
                    scene_pass,
                    camera_resources,
                    palette_lut,
                );
                lamps::encode(
                    &mut encoder,
                    device,
                    pipelines,
                    lamp_image,
                    &shadow_target,
                    scene_pass,
                    camera_resources,
                    palette_lut,
                    blackout,
                );
                scene_pass.encode_ink_depth(
                    &mut encoder,
                    pipelines,
                    &shadow_target,
                    camera_resources,
                    palette_lut,
                );
                if let Some((chain, targets)) = chain {
                    chain.encode(
                        &mut encoder,
                        targets,
                        &output,
                        scene_frame,
                        wgpu::Color::BLACK,
                    );
                }
                queue.submit(Some(encoder.finish()));
                queue.present(surface_texture);
            }
            InsetTarget::Offscreen(target) => {
                let squeezed = target.viewport_rows.map(|_| {
                    let mut controller = CameraController::default();
                    controller.set_authored_transform(frame.view);
                    controller.projection_y_scale =
                        target.frame[3] as f32 / target.view_rect()[3].max(1.0);
                    controller
                });
                scene_pass.prepare_inset(
                    device,
                    queue,
                    camera_resources,
                    frame,
                    squeezed.as_ref(),
                    target.widen,
                );
                let mut encoder = frame_encoder(device);
                encode_sun_map(
                    &mut encoder,
                    camera_resources,
                    sun_depth.as_ref(),
                    scene_pass,
                );
                let view = target.view_rect();
                camera_resources.upload_view(queue, view);
                occlusion::encode(
                    &mut encoder,
                    device,
                    camera_resources,
                    occlusion.as_ref(),
                    pipelines,
                    scene_pass,
                    palette_lut,
                    view,
                );
                let edge_instances = edge_brush_instances(view[2], raster_columns(target.widen));
                let queued = target.submit(
                    device,
                    queue,
                    encoder,
                    clear_color,
                    *clear_palette_index,
                    |rpass| {
                        scene_pass.draw(
                            rpass,
                            pipelines,
                            camera_resources,
                            palette_lut,
                            edge_instances,
                        );
                    },
                    |encoder, shadow_target| {
                        let blackout = shadow::encode(
                            encoder,
                            device,
                            pipelines.shadows.as_ref(),
                            pipelines.sprites.as_ref(),
                            pipelines.instanced.as_ref(),
                            shadow_mask,
                            shadow_target,
                            scene_pass,
                            camera_resources,
                            palette_lut,
                        );
                        lamps::encode(
                            encoder,
                            device,
                            pipelines,
                            lamp_image,
                            shadow_target,
                            scene_pass,
                            camera_resources,
                            palette_lut,
                            blackout,
                        );
                        scene_pass.encode_ink_depth(
                            encoder,
                            pipelines,
                            shadow_target,
                            camera_resources,
                            palette_lut,
                        );
                    },
                    None,
                );
                if let Err(error) = queued {
                    eprintln!("[stuntreel] inset draw failed: {error}");
                }
            }
        }
    }

    /// Starts or stops collecting each frame's pickable objects from `scene`, the scene this was
    /// opened on, so that [`Self::pick`] finds them, whatever the look and with labels off;
    /// the diagnostic look's labels collect them anyway, and stopping leaves those on.
    pub fn set_picking(&mut self, scene: &FilmScene, on: bool) {
        if on {
            if !self.scene_pass.collects_candidates() {
                let [columns, rows] = self.view_grid();
                self.scene_pass.enable_labels(scene, columns, rows);
            }
        } else if self.labels.is_none() {
            self.scene_pass.disable_labels();
        }
    }

    /// Draws the override `scene`, the scene this was opened on, holds now
    /// ([`FilmScene::set_override`]), from the next frame.
    pub fn set_override(&mut self, scene: &FilmScene) {
        self.scene_pass
            .set_override(&self.device, &self.queue, scene);
    }

    /// The index into the world's placement records of the placement
    /// [`PickedObject::Placement`] `index` names; `None` while neither picking nor labels are
    /// on.
    #[must_use]
    pub fn placement_record(&self, index: usize) -> Option<usize> {
        self.scene_pass.placement_record(index)
    }

    /// The object drawn under the point (`x`, `y`) of the last frame, in the pixels of a canvas
    /// `width` x `height` showing the destination (CSS pixels for a page's canvas); `None`
    /// over nothing, or while neither picking ([`Self::set_picking`]) nor labels are on.
    ///
    /// A coarse pick over bounding spheres ([`crate::pick`]).
    #[must_use]
    pub fn pick(&self, x: f32, y: f32, width: f32, height: f32) -> Option<Pick> {
        let mapping = self.view_mapping();
        let at = pick::to_view([x, y], [width, height], &mapping);
        let found = pick::pick(self.scene_pass.label_candidates(), at)?;
        Some(Pick {
            shape: found.shape,
            object: found.object,
            rect: pick::to_canvas(found, [width, height], &mapping),
        })
    }

    /// Where `object` is in the last frame, as [`Pick::rect`] in a `width` x `height` canvas's
    /// pixels; `None` when the frame does not draw it (or its sphere's centre is out of view).
    #[must_use]
    pub fn pick_rect(&self, object: PickedObject, width: f32, height: f32) -> Option<[f32; 4]> {
        let mapping = self.view_mapping();
        pick::find(self.scene_pass.label_candidates(), object)
            .map(|found| pick::to_canvas(found, [width, height], &mapping))
    }

    /// The view's size in Mode 13h pixels, `[columns, rows]`, as the labels lay out in it.
    fn view_grid(&self) -> [u32; 2] {
        match &self.destination {
            Destination::Offscreen(target) => [
                view_columns(target.widen),
                view_rows(target.frame[3], target.viewport_rows),
            ],
            Destination::Surface(target) => [view_columns(target.widening()), view_rows(1, None)],
        }
    }

    /// The destination's size in pixels, the rectangle the view fills in it, and the view's
    /// [`Self::view_grid`], for mapping points between them.
    fn view_mapping(&self) -> ViewMapping {
        let [columns, rows] = self.view_grid();
        #[expect(clippy::cast_precision_loss, reason = "pixel counts a texture bounds")]
        let grid = [columns as f32, rows as f32];
        match &self.destination {
            Destination::Offscreen(target) => {
                #[expect(clippy::cast_precision_loss, reason = "pixel counts a texture bounds")]
                let surface = [target.size.width as f32, target.size.height as f32];
                ViewMapping {
                    surface,
                    frame: target.view_rect(),
                    grid,
                }
            }
            Destination::Surface(target) => {
                #[expect(clippy::cast_precision_loss, reason = "pixel counts a texture bounds")]
                let mapping = ViewMapping {
                    surface: [target.config.width as f32, target.config.height as f32],
                    frame: target.frame().map(|v| v as f32),
                    grid,
                };
                mapping
            }
        }
    }

    /// Reconfigures a surface destination to the given size, clamped to the adapter's maximum
    /// texture dimension; a no-op offscreen, whose page size is fixed at open.
    pub fn resize(&mut self, width: u32, height: u32) {
        let device = &self.device;
        let Destination::Surface(target) = &mut self.destination else {
            return;
        };
        target.resize(device, width, height);
    }

    fn submit_offscreen(
        &mut self,
        frame: &SceneFrame,
        camera: Option<&CameraController>,
    ) -> Result<(), RenderError> {
        let Self {
            adapter: _,
            device,
            queue,
            pipelines,
            palette_lut,
            camera_resources,
            scene_pass,
            clear_palette_index,
            destination,
            font,
            labels,
            shadow_mask,
            lamp_image,
            sun_depth,
            occlusion,
            color_format: _,
            options: _,
            insets: _,
            next_inset_id: _,
        } = self;
        let Destination::Offscreen(target) = destination else {
            return Ok(());
        };

        palette_lut.set_controls(queue, frame.palette);
        let squeezed = target.viewport_rows.map(|_| {
            let mut controller = CameraController::default();
            controller.set_authored_transform(frame.view);
            controller.projection_y_scale = target.frame[3] as f32 / target.view_rect()[3].max(1.0);
            controller
        });
        scene_pass.prepare(
            device,
            queue,
            camera_resources,
            frame,
            camera.or(squeezed.as_ref()),
            target.widen,
        );
        let mut encoder = frame_encoder(device);
        encode_sun_map(
            &mut encoder,
            camera_resources,
            sun_depth.as_ref(),
            scene_pass,
        );
        let view = target.view_rect();
        camera_resources.upload_view(queue, view);
        occlusion::encode(
            &mut encoder,
            device,
            camera_resources,
            occlusion.as_ref(),
            pipelines,
            scene_pass,
            palette_lut,
            view,
        );
        let edge_instances = edge_brush_instances(view[2], raster_columns(target.widen));
        if let Some(labels) = labels {
            labels.upload(queue, scene_pass.label_candidates());
        }

        let clear_color = palette_lut.clear_color(*clear_palette_index);
        let frame_rect = credits_rect(target.frame, target.widen);
        let viewport_rows = target.viewport_rows;
        // The credits are painted when the page is read back, after this frame is gone, so the
        // overlay owns what it draws.
        let credits: Option<Overlay> =
            font.as_ref()
                .zip(frame.credits.as_ref())
                .map(|(font, lines)| -> Overlay {
                    let font = font.clone();
                    let lines = lines.clone();
                    let palette = palette_lut.palette();
                    Box::new(move |page| {
                        paint_credits(page, &font, &lines, frame_rect, viewport_rows, &palette);
                    })
                });
        target.submit(
            device,
            queue,
            encoder,
            clear_color,
            *clear_palette_index,
            |rpass| {
                scene_pass.draw(
                    rpass,
                    pipelines,
                    camera_resources,
                    palette_lut,
                    edge_instances,
                );
                if let Some(labels) = labels {
                    labels.draw(rpass, camera_resources);
                }
            },
            |encoder, shadow_target| {
                let blackout = shadow::encode(
                    encoder,
                    device,
                    pipelines.shadows.as_ref(),
                    pipelines.sprites.as_ref(),
                    pipelines.instanced.as_ref(),
                    shadow_mask,
                    shadow_target,
                    scene_pass,
                    camera_resources,
                    palette_lut,
                );
                lamps::encode(
                    encoder,
                    device,
                    pipelines,
                    lamp_image,
                    shadow_target,
                    scene_pass,
                    camera_resources,
                    palette_lut,
                    blackout,
                );
                scene_pass.encode_ink_depth(
                    encoder,
                    pipelines,
                    shadow_target,
                    camera_resources,
                    palette_lut,
                );
            },
            credits,
        )
    }

    fn draw_surface(&mut self, frame: &SceneFrame, camera: Option<&CameraController>) {
        let Self {
            adapter: _,
            device,
            queue,
            pipelines,
            palette_lut,
            camera_resources,
            scene_pass,
            clear_palette_index,
            destination,
            font,
            labels,
            shadow_mask,
            lamp_image,
            sun_depth,
            occlusion,
            color_format: _,
            options: _,
            insets: _,
            next_inset_id: _,
        } = self;
        let Destination::Surface(target) = destination else {
            return;
        };

        palette_lut.set_controls(queue, frame.palette);
        // The viewer looks fill a window wider than 4:3 (Hor+); the parity look keeps `[I6]`'s
        // frame.
        let scene_frame = target.frame();
        let widen = target.widening();
        let credits_rect = credits_rect(scene_frame, widen);
        let credits = font.as_ref().zip(frame.credits.as_ref());
        let show_credits = credits.is_some();
        if let (Some((font, lines)), Some(credits)) = (credits, target.credits.as_mut()) {
            credits.update(queue, font, lines, &palette_lut.palette());
        }
        if let Some(labels) = labels.as_mut() {
            labels.set_columns(device, view_columns(widen));
        }
        // Picking projects into the same view as the labels, with or without them.
        scene_pass.set_label_columns(view_columns(widen));
        scene_pass.prepare(device, queue, camera_resources, frame, camera, widen);
        let mut encoder = frame_encoder(device);
        encode_sun_map(
            &mut encoder,
            camera_resources,
            sun_depth.as_ref(),
            scene_pass,
        );
        let [x, y, width, height] = scene_frame;
        let view_rect = [x as f32, y as f32, width as f32, height as f32];
        camera_resources.upload_view(queue, view_rect);
        occlusion::encode(
            &mut encoder,
            device,
            camera_resources,
            occlusion.as_ref(),
            pipelines,
            scene_pass,
            palette_lut,
            view_rect,
        );

        let surface_texture = match target.surface.get_current_texture() {
            wgpu::CurrentSurfaceTexture::Success(texture)
            | wgpu::CurrentSurfaceTexture::Suboptimal(texture) => texture,
            wgpu::CurrentSurfaceTexture::Lost | wgpu::CurrentSurfaceTexture::Outdated => {
                target.surface.configure(device, &target.config);
                flush_writes(queue);
                return;
            }
            wgpu::CurrentSurfaceTexture::Timeout
            | wgpu::CurrentSurfaceTexture::Occluded
            | wgpu::CurrentSurfaceTexture::Validation => {
                flush_writes(queue);
                return;
            }
        };
        let view = surface_texture
            .texture
            .create_view(&wgpu::TextureViewDescriptor::default());

        // The scene fills `scene_frame`; the rest is barred.
        let width = target.config.width;
        let height = target.config.height;
        let frame = scene_frame;
        let [sc_x, sc_y, sc_w, sc_h] = frame;
        let bars = letterbox::bars(width, height, frame);
        let (win_w, win_h) = (width as f32, height as f32);
        let (vp_x, vp_y, vp_w, vp_h) = (sc_x as f32, sc_y as f32, sc_w as f32, sc_h as f32);

        let clear_color = palette_lut.clear_color(*clear_palette_index);

        // With a post chain the scene is drawn into its texture, and the chain then writes the
        // surface: the frame through its effects, the bars cleared black.
        let chain = target.post.as_ref();
        let scene_view = chain.map_or(&view, |(_, targets)| &targets.scene_view);
        {
            let mut rpass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("stunt_renderer_render_pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: scene_view,
                    resolve_target: None,
                    depth_slice: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(clear_color),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &target.depth_view,
                    depth_ops: Some(wgpu::Operations {
                        load: wgpu::LoadOp::Clear(DEPTH_CLEAR),
                        store: wgpu::StoreOp::Store,
                    }),
                    stencil_ops: None,
                }),
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });

            rpass.set_viewport(vp_x, vp_y, vp_w, vp_h, 0.0, 1.0);
            rpass.set_scissor_rect(sc_x, sc_y, sc_w, sc_h);
            scene_pass.draw(
                &mut rpass,
                pipelines,
                camera_resources,
                palette_lut,
                edge_brush_instances(vp_w, raster_columns(widen)),
            );
            if let Some(labels) = labels {
                labels.upload(queue, scene_pass.label_candidates());
                labels.draw(&mut rpass, camera_resources);
            }

            // Letterbox bars, painted black last; the post chain clears them instead.
            if chain.is_none() {
                rpass.set_viewport(0.0, 0.0, win_w, win_h, 0.0, 1.0);
                rpass.set_pipeline(&pipelines.bar_pipeline);
                for [bar_x, bar_y, bar_w, bar_h] in bars {
                    if bar_w == 0 || bar_h == 0 {
                        continue;
                    }
                    rpass.set_scissor_rect(bar_x, bar_y, bar_w, bar_h);
                    rpass.draw(0..3, 0..1);
                }
            }
        }
        let shadow_target = ShadowTarget {
            color: scene_view,
            depth: &target.depth_view,
            size: (width, height),
            viewport: [vp_x, vp_y, vp_w, vp_h],
            scissor: frame,
            ink_mask: chain.and_then(|(_, targets)| targets.ink_mask.as_ref()),
        };
        let blackout = shadow::encode(
            &mut encoder,
            device,
            pipelines.shadows.as_ref(),
            pipelines.sprites.as_ref(),
            pipelines.instanced.as_ref(),
            shadow_mask,
            &shadow_target,
            scene_pass,
            camera_resources,
            palette_lut,
        );
        lamps::encode(
            &mut encoder,
            device,
            pipelines,
            lamp_image,
            &shadow_target,
            scene_pass,
            camera_resources,
            palette_lut,
            blackout,
        );
        scene_pass.encode_ink_depth(
            &mut encoder,
            pipelines,
            &shadow_target,
            camera_resources,
            palette_lut,
        );

        if let Some((chain, targets)) = chain {
            chain.encode(&mut encoder, targets, &view, frame, wgpu::Color::BLACK);
        }
        if show_credits && let Some(credits) = target.credits.as_ref() {
            credits.encode(queue, &mut encoder, &view, credits_rect);
        }

        queue.submit(Some(encoder.finish()));
        queue.present(surface_texture);
    }
}

/// The one encoder a frame's passes are recorded on, submitted once.
fn frame_encoder(device: &wgpu::Device) -> wgpu::CommandEncoder {
    device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
        label: Some("stunt_renderer_encoder"),
    })
}

/// Submits the writes a frame queued before it was dropped (the surface had no texture), so a
/// covered window does not hold every frame's staging buffers until it next draws.
fn flush_writes(queue: &wgpu::Queue) {
    queue.submit(std::iter::empty());
}

/// Draws the frame's sun shadow maps (`--sun-shadows`) on `encoder`, ahead of the frame's own
/// passes, when the camera has sun maps and a sun high enough to cast; otherwise does nothing.
fn encode_sun_map(
    encoder: &mut wgpu::CommandEncoder,
    camera_resources: &CameraGpuResources,
    pipelines: Option<&SunDepthPipelines>,
    scene: &SceneRenderer,
) {
    let (Some(sun), Some(pipelines)) = (camera_resources.casting_sun(), pipelines) else {
        return;
    };
    let maps = sun.views.iter().zip(&sun.bind_groups).zip(sun.clips());
    for (map, ((view, bind_group), clip)) in maps.enumerate() {
        let mut rpass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("stunt_sun_map_pass"),
            color_attachments: &[],
            depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                view,
                depth_ops: Some(wgpu::Operations {
                    load: wgpu::LoadOp::Clear(1.0),
                    store: wgpu::StoreOp::Store,
                }),
                stencil_ops: None,
            }),
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
        scene.draw_sun_depth(&mut rpass, pipelines, bind_group, map, clip);
    }
}

/// The rectangle the credits' 320x200 raster is painted into: `frame`, or, widened `widen` times
/// past 4:3 (Hor+), its centred 4:3 rectangle, so the credits keep their size and centring.
fn credits_rect(frame: [u32; 4], widen: f32) -> [u32; 4] {
    if widen > 1.0 {
        let [x, y, width, height] = frame;
        let [dx, dy, w, h] = letterbox::four_by_three(width, height);
        [x.saturating_add(dx), y.saturating_add(dy), w, h]
    } else {
        frame
    }
}

/// Where an open renderer sends the frames it draws.
enum Destination {
    Offscreen(Box<OffscreenTarget>),
    Surface(Box<SurfaceTarget>),
}

/// The depth attachment of one page or surface configuration.
fn create_depth_view(
    device: &wgpu::Device,
    look: Look,
    width: u32,
    height: u32,
) -> wgpu::TextureView {
    device
        .create_texture(&wgpu::TextureDescriptor {
            label: Some("stunt_renderer_depth_texture"),
            size: wgpu::Extent3d {
                width: width.max(1),
                height: height.max(1),
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: depth_format(look),
            // The modern look's lamp glow reads it (`lamps`).
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
            texture_binding_view_dimension: None,
        })
        .create_view(&wgpu::TextureViewDescriptor::default())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_credits_keep_the_4_by_3_raster_in_a_wide_frame() {
        assert_eq!(
            credits_rect([0, 0, 1280, 720], 4.0 / 3.0),
            [160, 0, 960, 720]
        );
        assert_eq!(credits_rect([0, 0, 960, 720], 1.0), [0, 0, 960, 720]);
        assert_eq!(credits_rect([0, 0, 320, 200], 1.0), [0, 0, 320, 200]);
        assert_eq!(credits_rect([0, 0, 1280, 800], 1.0), [0, 0, 1280, 800]);
    }

    #[test]
    fn page_size_clamps_to_at_least_one_pixel() {
        assert_eq!(
            PageSize::new(0, 0),
            PageSize {
                width: 1,
                height: 1
            }
        );
        assert_eq!(PageSize::new(320, 240).pixel_count(), 320 * 240);
        assert_eq!(PageSize::default(), PageSize::new(320, 240));
        assert_eq!(
            Offscreen::new(320, 200)
                .with_viewport_rows(185)
                .viewport_rows,
            Some(185)
        );
    }

    #[test]
    fn rendered_page_rejects_mismatched_buffer_lengths() {
        let size = PageSize::new(2, 2);
        let page = RenderedPage::new(size, vec![7; 16], &[0x1000; 4], &[0, 1, 2, 3]).expect("page");
        assert_eq!(page.width(), 2);
        assert_eq!(page.height(), 2);
        assert_eq!(page.size(), size);
        assert_eq!(page.rgba().len(), 16);
        assert_eq!(page.indices(), [0; 4].as_slice());
        assert_eq!(page.layers(), [0x10; 4].as_slice());
        assert_eq!(page.shapes(), [0, 1, 2, 3].as_slice());
        let word = (0x10 << 8) | 0x28;
        let split = RenderedPage::new(size, vec![7; 16], &[word; 4], &[0; 4]).expect("page");
        assert_eq!(split.indices(), [40; 4].as_slice());
        assert_eq!(split.layers(), [0x10; 4].as_slice());
        RenderedPage::new(size, vec![0; 15], &[0; 4], &[0; 4]).unwrap_err();
        RenderedPage::new(size, vec![0; 16], &[0; 3], &[0; 4]).unwrap_err();
        RenderedPage::new(size, vec![0; 16], &[0; 4], &[0; 3]).unwrap_err();
    }
}
