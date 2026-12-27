//! The browser binding: a [`Player`] that owns the WebGPU device and draws on a canvas.
#![expect(
    clippy::missing_errors_doc,
    reason = "every error goes to JavaScript as a message string"
)]

use std::sync::atomic::{AtomicBool, Ordering};

use stunt_audio::music::{Action, MUSIC_GAIN, Playback, SongNow, Songs, render_order};
use stunt_audio::sound::{SoundBank, pcm};
use stunt_core::contracts::CameraTransform;
use stunt_core::flm::TIMELINE_HZ;
use stunt_core::gtl::TimbreBank;
use stunt_core::scene::{DrawSource, FilmScene, OverrideTarget, ShapeOverride};
use stunt_core::world::World;
use stunt_core::xmidi::read_song;
use stunt_player::camera::{CameraChoice, PlayerCamera, hero_position};
use stunt_player::events::{FilmEvent, next_cut, previous_cut, scene_events, stepped};
use stunt_player::inspect::{Inspection, Swap};
use stunt_player::preview::PreviewPacer;
use stunt_render::pick::{Pick, PickedObject};
use stunt_render::{InsetId, Prewarm, RenderOptions, Renderer, SunPreset};
use stunt_scene::clock::{FilmClock, TickRange};
use wasm_bindgen::prelude::*;

use stunt_core::credits::CreditLines;

use stunt_scene::handoff::decode_open_models;
use stunt_scene::island_features::OpenModels;

use crate::alternate::{alternate, replace_open_models, shown};
use crate::film::{Drawn, FilmBytes, GameFiles, Kit, PlayerLook, Quality, credits_rgba};

pub mod detail;
use detail::DetailDev;
mod flight;
use flight::Flying;

fn js_error(error: impl std::fmt::Display) -> JsValue {
    JsValue::from_str(&error.to_string())
}

/// The shapes `name` names: `own` (a film's `.ALL`), `game` (the game folder's) or `open`.
fn shapes_named(name: &str) -> Result<Drawn, JsValue> {
    name.parse()
        .map_err(|_| js_error(format!("unknown shapes {name}")))
}

fn look_named(name: &str) -> Result<PlayerLook, JsValue> {
    name.parse()
        .map_err(|_| js_error(format!("unknown look {name}")))
}

/// The page's clock in seconds, for timing what a frame does; 0 without one.
fn now_seconds() -> f64 {
    web_sys::window()
        .and_then(|window| window.performance())
        .map_or(0.0, |performance| performance.now() / 1000.0)
}

/// Set once an opened player's device is lost.
static DEVICE_LOST: AtomicBool = AtomicBool::new(false);

/// Whether an opened player's graphics device was lost. A free function: after a panic in
/// [`Player`]'s `frame`, its methods throw.
#[wasm_bindgen]
pub fn device_lost() -> bool {
    DEVICE_LOST.load(Ordering::Relaxed)
}

/// A film playing on a canvas: the kit, the loaded film's bytes and scene, and the renderer.
///
/// Loading a film or switching looks rebuilds the scene and the renderer over the same device.
#[wasm_bindgen]
#[derive(Debug)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "the player's playback, camera and sound flags are independent page state; \
              grouping them into a state machine would not remove any of them"
)]
pub struct Player {
    kit: Kit,
    canvas: web_sys::HtmlCanvasElement,
    instance: wgpu::Instance,
    adapter: wgpu::Adapter,
    device: wgpu::Device,
    queue: wgpu::Queue,
    renderer: Option<Renderer>,
    /// Modern's pipelines, compiled while Classic plays and held for the switch to reuse.
    modern_pipelines: Option<((Quality, bool), Prewarm)>,
    scene: Option<FilmScene>,
    /// The loaded film's seek-bar events, sorted by tick.
    events: Vec<FilmEvent>,
    film: Option<FilmBytes>,
    /// The open models the page's worker fitted (ADR 0068), once handed over.
    open_models: Option<OpenModels>,
    /// The visitor's game `RES` files (issue #2416).
    game: GameFiles,
    /// The loaded film's actor shapes drawn as plain boxes, sorted.
    boxed: Vec<u16>,
    custom: Vec<u16>,
    /// The credits the last frame showed, and whether the page has yet to redraw them.
    credits: Option<CreditLines>,
    credits_changed: bool,
    look: PlayerLook,
    quality: Quality,
    /// The modern look's time of day, kept across films, looks and qualities.
    sun: SunPreset,
    /// Whether the modern looks draw lamp light, kept like `sun`.
    lamp_lights: bool,
    camera: PlayerCamera,
    /// The camera restarts from the film's view at the next frame (a film or look just loaded).
    reseed_camera: bool,
    camera_choice: CameraChoice,
    clock: FilmClock,
    paused: bool,
    speed: f32,
    size: (u32, u32),
    /// The debug inspector: while on, each frame collects its pickable objects.
    inspector: Inspector,
    /// The loaded film's samples, its archive's or the game folder's.
    sounds: SoundBank,
    /// The loaded film's songs, from where its samples are.
    songs: Songs,
    /// Goes up each time a load brings other songs, so the page drops those it rendered.
    song_set: u32,
    /// Which cues and song the clock has reached, and what the page has yet to do for them.
    playback: Playback,
    /// The preview strip's canvases and their insets, while the strip is open.
    previews: Previews,
    /// The detail hooks' state (`?detail=dev` or `stream`); `None` without them.
    detail: Option<DetailDev>,
    /// The clock was moved by hand since the last frame.
    jumped: bool,
    /// The viewer's flight of the film's plane (#2499).
    flight: Option<Flying>,
    /// The scene was built from open models or game files since replaced.
    world_stale: bool,
}

/// How many of Modern's pipelines a frame of Classic compiles: each holds that frame up, so
/// one.
const PIPELINES_A_FRAME: usize = 1;

/// The preview canvases the page handed over, the film-camera slots they pair with, each
/// canvas's open inset on the current renderer, and when the next preview is drawn.
#[derive(Debug, Default)]
struct Previews {
    canvases: Vec<web_sys::HtmlCanvasElement>,
    slots: Vec<u8>,
    insets: Vec<InsetId>,
    pacer: PreviewPacer,
}

/// The debug inspector's state.
#[derive(Debug)]
enum Inspector {
    Off,
    /// On, with what it last picked.
    On(Option<Picked>),
}

/// The object last picked, which the highlight follows.
#[derive(Debug)]
struct Picked {
    object: PickedObject,
    /// The other version of its shape, which a swap draws; `None` when it cannot be swapped.
    other: Option<ShapeOverride>,
}

/// The one occurrence `object`, picked on `renderer`, is; `None` for the loose model.
fn override_target(renderer: &Renderer, object: PickedObject) -> Option<OverrideTarget> {
    match object {
        PickedObject::Actor(DrawSource::Actor(slot)) => Some(OverrideTarget::Actor(slot)),
        PickedObject::ViewFacing(DrawSource::ViewFacing(prop)) => {
            Some(OverrideTarget::ViewFacing(prop))
        }
        PickedObject::Placement(index) => renderer
            .placement_record(index)
            .map(OverrideTarget::Placement),
        PickedObject::Actor(_) | PickedObject::ViewFacing(_) => None,
    }
}

#[wasm_bindgen]
impl Player {
    /// Opens WebGPU on `canvas` and reads the kit zip; no film is loaded yet. With
    /// `clip_distances` false the device goes without them even where the adapter offers them,
    /// as on an adapter that lacks them (Firefox on Windows).
    pub async fn open(
        canvas: web_sys::HtmlCanvasElement,
        kit_zip: Vec<u8>,
        clip_distances: bool,
    ) -> Result<Self, JsValue> {
        let kit = Kit::from_zip(&kit_zip).map_err(js_error)?;
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
            backends: wgpu::Backends::BROWSER_WEBGPU,
            ..wgpu::InstanceDescriptor::new_without_display_handle()
        });
        let surface = instance
            .create_surface(wgpu::SurfaceTarget::Canvas(canvas.clone()))
            .map_err(js_error)?;
        let (adapter, device, queue) =
            stunt_render::renderer::acquire_async(&instance, &surface, clip_distances)
                .await
                .map_err(js_error)?;
        device.set_device_lost_callback(|reason, message| {
            // A device the player destroys itself is not lost.
            if reason != wgpu::DeviceLostReason::Destroyed {
                DEVICE_LOST.store(true, Ordering::Relaxed);
                web_sys::console::error_1(&JsValue::from_str(&format!(
                    "wgpu device lost: {message}"
                )));
            }
        });
        device.on_uncaptured_error(std::sync::Arc::new(|error: wgpu::Error| {
            web_sys::console::error_1(&JsValue::from_str(&format!("wgpu: {error}")));
        }));
        let size = (canvas.width().max(1), canvas.height().max(1));
        Ok(Self {
            kit,
            canvas,
            instance,
            adapter,
            device,
            queue,
            renderer: None,
            modern_pipelines: None,
            scene: None,
            events: Vec::new(),
            film: None,
            open_models: None,
            game: GameFiles::default(),
            boxed: Vec::new(),
            custom: Vec::new(),
            credits: None,
            credits_changed: false,
            look: PlayerLook::Classic,
            quality: Quality::default(),
            sun: SunPreset::default(),
            lamp_lights: true,
            camera: PlayerCamera::default(),
            reseed_camera: false,
            camera_choice: CameraChoice::Film,
            clock: FilmClock::new(TickRange::new(None, 0)),
            paused: false,
            speed: 1.0,
            size,
            inspector: Inspector::Off,
            sounds: SoundBank::default(),
            songs: Songs::default(),
            song_set: 0,
            playback: Playback::default(),
            previews: Previews::default(),
            detail: None,
            jumped: false,
            flight: None,
            world_stale: false,
        })
    }

    /// Loads the kit film `name` (`CTRY` or `INTRO`) in `look` on `shapes` (`own`, its `.ALL`;
    /// `game`, the game folder's; or `open`, the open models: the D12 toggle) and plays it
    /// from the start.
    pub fn load_kit_film(&mut self, name: &str, look: &str, shapes: &str) -> Result<(), JsValue> {
        let drawn = shapes_named(shapes)?;
        let (flm, all) = self.kit.film(name).map_err(js_error)?;
        self.load(
            FilmBytes::with_archive(flm, all, drawn),
            look_named(look)?,
            None,
        )
    }

    /// The actor shapes the kit film `name` draws, as [`film_actor_shapes`] lists them.
    pub fn kit_film_actor_shapes(&self, name: &str) -> Result<Vec<u16>, JsValue> {
        let (flm, _) = self.kit.film(name).map_err(js_error)?;
        crate::film::actor_shapes(&flm).map_err(js_error)
    }

    /// Loads a visitor's film, its `.FLM` and `.ALL` bytes, in `look` on `shapes` (as
    /// [`Self::load_kit_film`]) and plays it from the start.
    pub fn load_film(
        &mut self,
        flm: Vec<u8>,
        all: Vec<u8>,
        look: &str,
        shapes: &str,
    ) -> Result<(), JsValue> {
        let drawn = shapes_named(shapes)?;
        self.load(
            FilmBytes::with_archive(flm, all, drawn),
            look_named(look)?,
            None,
        )
    }

    /// Loads a film script, its `.FLM` bytes alone, in `look` on `shapes` (`game` or `open`)
    /// and plays it from the start; an error until [`Self::set_open_models`] has handed the
    /// open models over, which both draw with.
    pub fn load_script(&mut self, flm: Vec<u8>, look: &str, shapes: &str) -> Result<(), JsValue> {
        let film = FilmBytes::script(flm, shapes_named(shapes)?).map_err(js_error)?;
        self.load(film, look_named(look)?, None)
    }

    /// Keeps the game folder's `RES` file `bytes`, named `name` in messages; whether it holds
    /// shapes. A file that is not a `RES` file, or holds shapes under the index of a shape
    /// file kept, is refused.
    pub fn add_game_file(&mut self, name: &str, bytes: Vec<u8>) -> Result<bool, JsValue> {
        self.retire_world();
        self.game.add(name, bytes).map_err(js_error)
    }

    /// Keeps the game folder's sound file `bytes` (`MUSIC1.XMA`, `SNDFX1.SMP` and the like),
    /// named `name` in messages; a film without its `.ALL` plays from it once it (re)loads.
    pub fn add_game_sound_file(&mut self, name: &str, bytes: Vec<u8>) -> Result<(), JsValue> {
        self.game.add_sound(name, bytes).map_err(js_error)
    }

    /// Forgets the game folder's files, sound files included; the film playing keeps its
    /// shapes and sounds until it reloads.
    pub fn clear_game_files(&mut self) {
        self.retire_world();
        self.game.clear();
    }

    /// Forgets the game folder's sound files alone.
    pub fn clear_game_sounds(&mut self) {
        self.game.clear_sounds();
    }

    /// Whether any of the game folder's sound files is held.
    #[must_use]
    pub fn has_game_sounds(&self) -> bool {
        self.game.has_sounds()
    }

    /// Whether a game folder's files hold shapes, so `game` shapes can draw.
    #[must_use]
    pub fn has_game_shapes(&self) -> bool {
        self.game.has_shapes()
    }

    /// Takes the open models the worker fitted, as `FittedModels::encode` encoded them. A swap
    /// and a pick made before go.
    pub fn set_open_models(&mut self, bytes: &[u8]) -> Result<(), JsValue> {
        let models = decode_open_models(bytes).map_err(js_error)?;
        self.stop_stream();
        self.retire_world();
        if replace_open_models(&mut self.open_models, models, self.scene.as_mut())
            && let (Some(renderer), Some(scene)) = (self.renderer.as_mut(), self.scene.as_ref())
        {
            renderer.set_override(scene);
        }
        // What the pick keeps to swap to was built from the models before.
        self.clear_pick();
        Ok(())
    }

    /// Whether the open models have been handed over.
    #[must_use]
    pub fn has_open_models(&self) -> bool {
        self.open_models.is_some()
    }

    /// Redraws the loaded film on `shapes` (`own`, `game` or `open`) at the same tick: the D12
    /// toggle. A film without its `.ALL` cannot take `own`.
    pub fn set_shapes(&mut self, shapes: &str) -> Result<(), JsValue> {
        let drawn = shapes_named(shapes)?;
        let Some(film) = self.film.as_ref().filter(|f| f.drawn != drawn) else {
            return Ok(());
        };
        if drawn == Drawn::Own && film.all.is_none() {
            return Err(js_error("this film came without its .ALL"));
        }
        let film = FilmBytes {
            drawn,
            ..film.clone()
        };
        let tick = self.clock.tick();
        let look = self.look;
        self.load(film, look, None)?;
        self.clock.seek(tick);
        Ok(())
    }

    /// Redraws the loaded film with the open models now on the page, at the same tick: a new
    /// shape-pack order's models take effect without restarting the film (#2403).
    pub fn reload_keeping_time(&mut self) -> Result<(), JsValue> {
        let Some(film) = self.film.clone() else {
            return Ok(());
        };
        let tick = self.clock.tick();
        let look = self.look;
        self.load(film, look, None)?;
        self.clock.seek(tick);
        Ok(())
    }

    /// Which shapes the loaded film draws: `own`, `game` or `open`; empty with no film.
    #[must_use]
    pub fn shapes(&self) -> String {
        self.film
            .as_ref()
            .map_or_else(String::new, |f| f.drawn.to_string())
    }

    /// The loaded film's actor shapes that no shape source supplies, which draw as plain boxes,
    /// such as a custom shape whose `.ALL` is missing.
    #[must_use]
    pub fn boxed_shapes(&self) -> Vec<u16> {
        self.boxed.clone()
    }

    /// The loaded film's custom actor shapes drawn on the open models from its `.ALL`.
    #[must_use]
    pub fn custom_shapes(&self) -> Vec<u16> {
        self.custom.clone()
    }

    /// Whether the loaded film draws on the open models.
    #[must_use]
    pub fn on_open_models(&self) -> bool {
        self.film.as_ref().is_some_and(|f| f.drawn == Drawn::Open)
    }

    /// Whether the loaded film came with its own `.ALL`, so it can draw its own shapes.
    #[must_use]
    pub fn has_own_shapes(&self) -> bool {
        self.film.as_ref().is_some_and(|f| f.all.is_some())
    }

    /// Redraws the loaded film in `look` (`classic`, `modern`, `smooth` or `diagnostic`) at the same tick.
    pub fn set_look(&mut self, look: &str) -> Result<(), JsValue> {
        let look = look_named(look)?;
        self.redraw(look)
    }

    /// Sets the modern look's quality preset (`low`, `standard` or `high`) and redraws the loaded
    /// film at the same tick, as `set_look` does.
    pub fn set_quality(&mut self, name: &str) -> Result<(), JsValue> {
        let quality: Quality = name
            .parse()
            .map_err(|_| js_error(format!("unknown quality {name}")))?;
        let previous = std::mem::replace(&mut self.quality, quality);
        let result = self.redraw(self.look);
        if result.is_err() {
            self.quality = previous;
        }
        result
    }

    /// Turns the modern looks' lamp light on (the default) or off, which draws the lamps'
    /// ground pools instead, and redraws the loaded film at the same tick, as `set_look` does.
    pub fn set_lamp_lights(&mut self, on: bool) -> Result<(), JsValue> {
        let previous = std::mem::replace(&mut self.lamp_lights, on);
        let result = self.redraw(self.look);
        if result.is_err() {
            self.lamp_lights = previous;
        }
        result
    }

    /// Sets the modern look's time of day, one of [`sun_presets`], from the next frame; the
    /// film, clock and renderer stay.
    pub fn set_sun(&mut self, name: &str) -> Result<(), JsValue> {
        self.sun = name.parse().map_err(js_error)?;
        if let Some(renderer) = self.renderer.as_mut() {
            renderer.set_sun(self.sun);
        }
        Ok(())
    }

    /// The canvas's drawing size in pixels changed.
    pub fn resize(&mut self, width: u32, height: u32) {
        self.size = (width.max(1), height.max(1));
        if let Some(renderer) = self.renderer.as_mut() {
            renderer.resize(self.size.0, self.size.1);
        }
    }

    /// Advances `seconds` of wall-clock time (unless paused) at the playback speed, and draws:
    /// the film, or during a flight the film with the flown plane, from behind it.
    pub fn frame(&mut self, seconds: f32) {
        let mut jumped = std::mem::take(&mut self.jumped);
        if !self.paused {
            let before = self.clock.tick();
            self.clock.advance(seconds * self.speed);
            jumped |= self.clock.tick() < before;
        }
        if self.flight.is_none() {
            self.stream_detail(jumped);
        }
        self.prewarm_modern();
        let (Some(scene), Some(renderer)) = (self.scene.as_ref(), self.renderer.as_mut()) else {
            return;
        };
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "the clock's tick is a film tick, never negative"
        )]
        let whole_tick = self.clock.tick().floor() as u32;
        self.playback
            .frame(scene.timeline(), &self.songs, whole_tick);
        let tick = self.clock.tick();
        if let Some(flying) = self.flight.as_mut() {
            let film_seconds = if self.paused {
                0.0
            } else {
                seconds * self.speed
            };
            flying.advance(scene, film_seconds, seconds);
        }
        let flying = self.flight.as_ref();
        let sample = |camera: &CameraTransform| {
            flying.map_or_else(
                || scene.frame_from(tick, camera),
                |flying| flying.frame(scene, tick, camera),
            )
        };
        // A chosen film camera builds its frame from its own eye, so its terrain order and
        // actor distances follow it; an empty slot falls back to the film's frame. The
        // credits and the reseed view below come from this same frame: credits are the
        // timeline's at the tick, and a slot choice reseeds from its own view either way.
        let frame = match (flying, self.camera_choice) {
            (Some(flying), _) => sample(&flying.camera()),
            (None, CameraChoice::Slot(slot)) => scene
                .timeline()
                .slot_camera(slot, tick)
                .map_or_else(|| scene.frame(tick), |camera| sample(&camera)),
            (None, _) => scene.frame(tick),
        };
        if frame.credits != self.credits {
            self.credits.clone_from(&frame.credits);
            self.credits_changed = true;
        }
        // A flight's frame is drawn from its own eye, and the chosen camera waits.
        let controller = if flying.is_some() {
            None
        } else {
            let hero = scene
                .timeline()
                .sample(self.clock.tick())
                .map_or(frame.view.eye, |record| hero_position(&record));
            if std::mem::take(&mut self.reseed_camera) {
                self.camera.choose(self.camera_choice, &frame.view, hero);
            }
            let view = self
                .camera
                .authored_view(scene.timeline(), self.clock.tick(), frame.view);
            self.camera.update(seconds, view, hero);
            Some(self.camera.controller())
        };
        if let Err(error) = renderer.draw(&frame, controller) {
            web_sys::console::error_1(&js_error(format!("draw: {error}")));
        }
        // At most one preview a frame, the strip's cameras in turn and paced so they leave the
        // main view its frame rate (#2276); a slot with no live object at this tick is skipped
        // and the turn passes on.
        if self.previews.insets.len() != self.previews.slots.len() {
            return;
        }
        let Some(index) = self
            .previews
            .pacer
            .turn(self.previews.insets.len(), seconds)
        else {
            return;
        };
        let pair = self
            .previews
            .slots
            .get(index)
            .zip(self.previews.insets.get(index));
        if let Some((&slot, &id)) = pair
            && let Some(camera) = scene.timeline().slot_camera(slot, tick)
        {
            let started = now_seconds();
            let preview = sample(&camera);
            renderer.draw_inset(id, &preview);
            #[expect(
                clippy::cast_possible_truncation,
                reason = "a preview's time is a fraction of a second"
            )]
            self.previews.pacer.spent((now_seconds() - started) as f32);
        }
    }

    /// The on-screen text (the film's credits) as 320x200 RGBA rows to lay over the canvas's
    /// 4:3 frame, transparent where there is none; `None` while it is unchanged since the
    /// last call.
    pub fn take_credits_image(&mut self) -> Option<Vec<u8>> {
        if !std::mem::take(&mut self.credits_changed) {
            return None;
        }
        let scene = self.scene.as_ref()?;
        let font = scene.font()?;
        let lines = self
            .credits
            .clone()
            .unwrap_or_else(|| CreditLines::new(Vec::new(), Vec::new()));
        Some(credits_rgba(font, scene.island_palette(), &lines))
    }

    /// The loaded film's own cameras as camera names (`camera-1` to `camera-8`), one per slot
    /// the film views through, for [`Self::set_camera`].
    #[must_use]
    pub fn film_cameras(&self) -> Vec<String> {
        self.scene.as_ref().map_or_else(Vec::new, |scene| {
            CameraChoice::film_cameras(scene.timeline())
                .into_iter()
                .map(|choice| choice.to_string())
                .collect()
        })
    }

    /// Hands over the preview strip's canvases, one per film camera in [`Self::film_cameras`]
    /// order, and opens an inset on each; an error while the counts disagree or no film is
    /// loaded. Frames then draw at most one preview each, paced by [`PreviewPacer`], while the
    /// strip stays open, and a
    /// renderer rebuild (a film, look or quality change) reopens them on the new renderer.
    pub fn set_previews(
        &mut self,
        canvases: Vec<web_sys::HtmlCanvasElement>,
    ) -> Result<(), JsValue> {
        if canvases.is_empty() {
            self.clear_previews();
            return Ok(());
        }
        let Some(scene) = self.scene.as_ref() else {
            return Err(js_error("no film is loaded for the previews"));
        };
        let slots = scene.timeline().camera_slots();
        if slots.len() != canvases.len() {
            return Err(js_error(format!(
                "{} preview canvases for {} film cameras",
                canvases.len(),
                slots.len()
            )));
        }
        self.previews.canvases = canvases;
        self.previews.slots.clone_from(&slots);
        self.reopen_previews()
    }

    /// Takes the preview canvases back: closes their insets, so frames draw no previews.
    pub fn clear_previews(&mut self) {
        if let Some(renderer) = self.renderer.as_mut() {
            renderer.close_insets();
        }
        self.previews = Previews::default();
    }

    /// Whether the device has clip distances; without them the shaders take the variant
    /// that draws outlines without the band around the view.
    #[must_use]
    pub fn clip_distances(&self) -> bool {
        self.device
            .features()
            .contains(wgpu::Features::CLIP_DISTANCES)
    }

    /// False while the chosen film camera's slot holds no object, so the film's own camera
    /// draws in its place; true for every other choice.
    #[must_use]
    pub fn camera_in_film(&self) -> bool {
        let CameraChoice::Slot(slot) = self.camera.choice() else {
            return true;
        };
        if self.flight.is_some() {
            return true;
        }
        self.scene.as_ref().is_none_or(|scene| {
            scene
                .timeline()
                .slot_camera(slot, self.clock.tick())
                .is_some()
        })
    }

    /// Chooses the camera: `film` (the film's own, with its cuts), `camera-N` (film camera N
    /// throughout), `orbit` (round the stunt plane) or `free`.
    pub fn set_camera(&mut self, name: &str) -> Result<(), JsValue> {
        let choice: CameraChoice = name
            .parse()
            .map_err(|_| js_error(format!("unknown camera {name}")))?;
        // The next frame starts the choice from the film's view.
        self.camera_choice = choice;
        self.reseed_camera = true;
        Ok(())
    }

    /// A pointer drag of (`dx`, `dy`) CSS pixels: turns the orbit or the free view, or during
    /// a flight the camera round the plane.
    pub fn drag(&mut self, dx: f32, dy: f32) {
        match self.flight.as_mut() {
            Some(flying) => flying.drag(dx, dy),
            None => self.camera.drag(dx, dy),
        }
    }

    /// A wheel or pinch step; `factor` above 1 moves the camera away, below 1 closer.
    pub fn zoom(&mut self, factor: f32) {
        match self.flight.as_mut() {
            Some(flying) => flying.zoom(factor),
            None => self.camera.zoom(factor),
        }
    }

    /// The held move keys as axes (each -1 to 1) and whether Shift is down; Free only.
    pub fn set_move(&mut self, forward: f32, right: f32, up: f32, fast: bool) {
        self.camera.set_move([forward, right, up], fast);
    }

    /// Turns the debug inspector on or off: while on, [`Self::pick`] finds objects.
    pub fn set_inspecting(&mut self, on: bool) {
        self.inspector = if on {
            Inspector::On(None)
        } else {
            Inspector::Off
        };
        if let (Some(scene), Some(renderer)) = (self.scene.as_ref(), self.renderer.as_mut()) {
            renderer.set_picking(scene, on);
        }
    }

    /// The object under (`x`, `y`) of the canvas, `width` x `height` CSS pixels, in the frame
    /// last drawn, as one JSON object (`shape`, `archive`, `role`, `placements`, `models`,
    /// `films`, `openModel`, `shows`, `swapped`, `swapReason`, `rect`;
    /// [`Inspection::to_json`]); `None` over nothing or while not inspecting. The highlight
    /// then follows it ([`Self::picked_rect`]).
    #[must_use]
    pub fn pick(&mut self, x: f32, y: f32, width: f32, height: f32) -> Option<String> {
        if matches!(self.inspector, Inspector::Off) {
            return None;
        }
        let pick = self.renderer.as_ref()?.pick(x, y, width, height);
        let Some(pick) = pick else {
            self.inspector = Inspector::On(None);
            return None;
        };
        let (json, picked) = self.inspect(&pick)?;
        self.inspector = Inspector::On(Some(picked));
        Some(json)
    }

    /// Where the picked object is in the frame last drawn, `[x, y, width, height]` in a
    /// `width` x `height` canvas's CSS pixels; `None` when nothing is picked or the frame does
    /// not show it.
    #[must_use]
    pub fn picked_rect(&self, width: f32, height: f32) -> Option<Vec<f32>> {
        let Inspector::On(Some(picked)) = &self.inspector else {
            return None;
        };
        self.renderer
            .as_ref()?
            .pick_rect(picked.object, width, height)
            .map(Vec::from)
    }

    /// Forgets the picked object. A swap stays.
    pub fn clear_pick(&mut self) {
        if !matches!(self.inspector, Inspector::Off) {
            self.inspector = Inspector::On(None);
        }
    }

    /// Draws the picked object in the other version of its shape, in place of any swap before
    /// it; whether it did. The clock, camera, pause and sound stay.
    pub fn swap_picked(&mut self) -> bool {
        let Inspector::On(Some(Picked {
            other: Some(other), ..
        })) = &self.inspector
        else {
            return false;
        };
        let other = other.clone();
        self.draw_override(Some(other))
    }

    /// Draws every object as the film loaded it; whether a swap was in force.
    pub fn revert_swap(&mut self) -> bool {
        let swapped = self
            .scene
            .as_ref()
            .is_some_and(|scene| scene.active_override().is_some());
        swapped && self.draw_override(None)
    }

    /// Pauses or resumes playback.
    pub fn set_paused(&mut self, paused: bool) {
        self.paused = paused;
    }

    /// Sets the playback speed, 1 being the film's own 50 ticks a second.
    pub fn set_speed(&mut self, speed: f32) {
        self.speed = speed.max(0.0);
    }

    /// Jumps to film-clock `tick`.
    pub fn seek(&mut self, tick: f32) {
        self.clock.seek(tick);
        self.jumped = true;
        self.stop_sound();
    }

    /// What the sound voices must do since the last call, six numbers each, in order:
    /// `[0, slot]` stops slot 0's or 1's sample; `[1, id, slot, gain, looped]` plays sample
    /// `id` on a slot (see [`Self::sound_samples`]); `[2]` stops the song; and
    /// `[3, id, percent, looped, offset, length]` plays a song (see [`Self::song_now`]).
    pub fn take_sound_actions(&mut self) -> Vec<f32> {
        let mut out = Vec::new();
        for action in self.playback.take_actions() {
            let mut six = [0.0; 6];
            match action {
                Action::StopSample { slot } => six[1] = f32::from(slot),
                Action::StartSample {
                    id,
                    slot,
                    gain,
                    looped,
                } => {
                    six = [
                        1.0,
                        f32::from(id),
                        f32::from(slot),
                        gain,
                        f32::from(u8::from(looped)),
                        0.0,
                    ];
                }
                Action::StopSong => six[0] = 2.0,
                Action::StartSong(song) => {
                    six[0] = 3.0;
                    six[1..].copy_from_slice(&song_numbers(song));
                }
            }
            out.extend(six);
        }
        out
    }

    /// True once after the clock jumps, wraps to the film's start or a film loads: every
    /// sound playing should stop, before [`Self::take_sound_actions`] is carried out.
    pub fn take_sound_stop(&mut self) -> bool {
        self.playback.take_stop()
    }

    /// Queues the song that should be sounding, from its offset: for sound turned on mid-film,
    /// and a frame longer than the film clock was advanced by.
    pub fn resume_sound(&mut self) {
        if let Some(scene) = self.scene.as_ref() {
            self.playback.resume(scene.timeline(), &self.songs);
        }
    }

    /// The song that should be sounding at the last frame, as `[id, percent, looped, offset,
    /// length]`: its offset and length in seconds of song, a looped one starting again at the
    /// length. Empty when none should.
    #[must_use]
    pub fn song_now(&self) -> Vec<f32> {
        self.playback
            .song_now()
            .map_or_else(Vec::new, |song| song_numbers(song).to_vec())
    }

    /// The loaded film's songs to render, `[id, percent]` each: the one sounding at the clock
    /// first, then the rest in film order from there.
    #[must_use]
    pub fn song_order(&self) -> Vec<u32> {
        let Some(scene) = self.scene.as_ref() else {
            return Vec::new();
        };
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "the clock's tick is a film tick, never negative"
        )]
        let now = self.clock.tick().floor() as u32;
        render_order(scene.timeline(), &self.songs, now)
            .into_iter()
            .flat_map(|(id, percent)| [u32::from(id), percent])
            .collect()
    }

    /// Changes when a load brings other songs, whose renders replace the ones held.
    #[must_use]
    pub fn song_set(&self) -> u32 {
        self.song_set
    }

    /// The chunk of the playable song `id`, for [`render_film_song`]; empty for an unknown one.
    #[must_use]
    pub fn song_bytes(&self, id: u16) -> Vec<u8> {
        self.songs.chunk(id).map_or_else(Vec::new, <[u8]>::to_vec)
    }

    /// The kit's timbre bank, for [`render_film_song`]; empty when it holds none.
    #[must_use]
    pub fn timbre_bytes(&self) -> Vec<u8> {
        self.kit.timbres().map_or_else(Vec::new, <[u8]>::to_vec)
    }

    /// Whether the loaded film has a song that can play.
    #[must_use]
    pub fn has_songs(&self) -> bool {
        !self.songs.is_empty()
    }

    /// The gain a rendered song plays at, beside the samples at their cue gains.
    #[must_use]
    pub fn music_gain() -> f32 {
        MUSIC_GAIN
    }

    /// The chunk ids of the loaded film's playable samples, ascending.
    #[must_use]
    pub fn sound_ids(&self) -> Vec<u16> {
        self.sounds.ids().collect()
    }

    /// The samples of chunk `id` in -1 to 1, at [`Self::sound_rate`]; empty for an unknown id.
    #[must_use]
    pub fn sound_samples(&self, id: u16) -> Vec<f32> {
        self.sounds.get(id).map_or_else(Vec::new, pcm)
    }

    /// The rate every sample plays at, in samples a second.
    #[must_use]
    pub fn sound_rate() -> u32 {
        stunt_core::sound::SAMPLE_RATE_HZ
    }

    /// `[playable, total]`: how many of the loaded film's sound cues have a sample or a song
    /// that can play, and how many cues it has.
    #[must_use]
    pub fn sound_cue_counts(&self) -> Vec<u32> {
        let (playable, total) = self.scene.as_ref().map_or((0, 0), |scene| {
            let timeline = scene.timeline();
            let cues = timeline.cues_between(0, timeline.total_ticks().saturating_add(1));
            let (samples, total) = self.sounds.playable(timeline);
            (samples + self.songs.playable(&cues), total)
        });
        [playable, total]
            .into_iter()
            .map(|count| u32::try_from(count).unwrap_or(u32::MAX))
            .collect()
    }

    /// The loaded film's event ticks, sorted, parallel to [`Self::event_kinds`].
    #[must_use]
    pub fn event_ticks(&self) -> Vec<u32> {
        self.events.iter().map(|event| event.tick).collect()
    }

    /// The loaded film's event kinds, parallel to [`Self::event_ticks`]: 0 a camera cut,
    /// 1 an explosion, 2 a title.
    #[must_use]
    pub fn event_kinds(&self) -> Vec<u8> {
        self.events.iter().map(|event| event.kind.code()).collect()
    }

    /// Moves the clock `ticks` whole ticks, stopping at the film's start and end.
    pub fn step(&mut self, ticks: i32) {
        self.clock
            .seek(stepped(self.clock.tick(), ticks, self.total_ticks()));
        self.jumped = true;
        self.stop_sound();
    }

    /// Jumps to the previous camera cut; false when there is none before the clock.
    pub fn previous_cut(&mut self) -> bool {
        self.jump(previous_cut(&self.events, self.clock.tick()))
    }

    /// Jumps to the next camera cut; false when there is none after the clock.
    pub fn next_cut(&mut self) -> bool {
        self.jump(next_cut(&self.events, self.clock.tick()))
    }

    /// The current film-clock tick.
    #[must_use]
    pub fn tick(&self) -> f32 {
        self.clock.tick()
    }

    /// The loaded film's last tick (0 before a film loads); the clock runs 50 ticks a second.
    #[must_use]
    pub fn total_ticks(&self) -> u32 {
        self.scene
            .as_ref()
            .map_or(0, |scene| scene.timeline().total_ticks())
    }

    /// Ticks per second of film time.
    #[must_use]
    pub fn ticks_per_second() -> f32 {
        TIMELINE_HZ
    }
}

impl Player {
    /// Seeks to `tick` when there is one, and says whether there was.
    fn jump(&mut self, tick: Option<u32>) -> bool {
        let Some(tick) = tick else {
            return false;
        };
        #[expect(clippy::cast_precision_loss, reason = "a film tick")]
        self.clock.seek(tick as f32);
        self.jumped = true;
        self.stop_sound();
        true
    }

    /// Drops the actions not yet taken and asks the page to silence what plays; the next
    /// frame resumes from where the clock is then.
    fn stop_sound(&mut self) {
        self.playback.reset();
    }

    /// Plays `film` in `look` from its start. On failure the previous film keeps playing and
    /// stays in `self.film`; with no previous film, `self.film` keeps the one that failed.
    fn load(
        &mut self,
        film: FilmBytes,
        look: PlayerLook,
        reuse: Option<World>,
    ) -> Result<(), JsValue> {
        self.release_stick();
        self.restore_base();
        let windowed = self
            .detail
            .as_ref()
            .is_some_and(|detail| detail.windows_a_load(&film));
        let built = film
            .shapes(self.open_models.as_ref(), &self.game)
            .and_then(|shapes| {
                let (scene, source) = if windowed {
                    self.kit.detail_scene(&film.flm, shapes, look, reuse)?
                } else {
                    (self.kit.scene(&film.flm, shapes, look)?, None)
                };
                let boxed = shapes.boxed(scene.timeline())?;
                Ok((boxed, shapes.custom(scene.timeline()), scene, source))
            });
        let (boxed, custom, scene, source) = match built {
            Ok(built) => built,
            Err(error) => {
                self.film = self.film.take().or(Some(film));
                return Err(js_error(error));
            }
        };
        // The canvas takes one surface at a time: drop the old renderer before opening the new.
        // Its insets go with it; the stored canvases reopen on the new renderer below.
        if let Some(renderer) = self.renderer.as_mut() {
            renderer.close_insets();
        }
        self.previews.insets.clear();
        self.renderer = None;
        match self.open_renderer(&scene, look) {
            Ok(renderer) => {
                let total = scene.timeline().total_ticks() as usize;
                self.clock = FilmClock::new(TickRange::new(None, total));
                self.events = scene_events(&scene);
                let (sounds, songs) =
                    film.sounds(scene.timeline(), &self.game, self.kit.timbres().is_some());
                self.sounds = sounds;
                if songs != self.songs {
                    self.song_set = self.song_set.wrapping_add(1);
                    self.songs = songs;
                }
                self.stop_sound();
                if let Some(detail) = self.detail.as_mut() {
                    detail.loaded(&scene, source);
                }
                self.scene = Some(scene);
                self.renderer = Some(renderer);
                self.film = Some(film);
                self.boxed = boxed;
                self.custom = custom;
                self.world_stale = false;
                self.look = look;
                self.credits = None;
                self.credits_changed = true;
                self.reseed_camera = true;
                self.clear_pick();
                if let Err(error) = self.reopen_previews() {
                    web_sys::console::error_1(&error);
                }
                Ok(())
            }
            Err(error) => {
                // Reopen the previous film's renderer so the canvas keeps playing it.
                if let Some(old) = self.scene.as_ref() {
                    self.renderer = self.open_renderer(old, self.look).ok();
                }
                if let Err(error) = self.reopen_previews() {
                    web_sys::console::error_1(&error);
                }
                if self.film.is_none() {
                    self.film = Some(film);
                }
                Err(error)
            }
        }
    }

    /// Reloads the film in `look` at the same tick; with no film loaded, does nothing.
    fn redraw(&mut self, look: PlayerLook) -> Result<(), JsValue> {
        let tick = self.clock.tick();
        let Some(film) = self.film.take() else {
            return Ok(());
        };
        let reuse = self.reusable_world();
        let result = self.load(film, look, reuse);
        self.clock.seek(tick);
        result
    }

    /// `look`'s render options at the player's quality, sun and lamp light.
    fn render_options(&self, look: PlayerLook) -> RenderOptions {
        let mut options = look.options(self.quality, self.sun);
        options.effects.lamp_lights &= self.lamp_lights;
        options
    }

    /// Compiles a few more of Modern's pipelines while Classic plays, to shorten a later switch
    /// (#3158); a change of quality starts again.
    fn prewarm_modern(&mut self) {
        if self.look != PlayerLook::Classic {
            return;
        }
        let Some(renderer) = self.renderer.as_ref() else {
            return;
        };
        let settings = (self.quality, self.lamp_lights);
        if !matches!(&self.modern_pipelines, Some((made, _)) if *made == settings) {
            let options = self.render_options(PlayerLook::Modern);
            self.modern_pipelines = Some((settings, renderer.prewarm(options)));
        }
        if let Some((_, pipelines)) = self.modern_pipelines.as_mut() {
            pipelines.step(PIPELINES_A_FRAME);
        }
    }

    /// (Re)opens an inset on each stored preview canvas against the current renderer, paired
    /// with the loaded film's camera slots. A film whose camera count differs from the stored
    /// canvases (the strip refreshes them next) leaves no insets open; with no renderer or
    /// film, nothing opens.
    fn reopen_previews(&mut self) -> Result<(), JsValue> {
        let Some(renderer) = self.renderer.as_mut() else {
            self.previews.insets.clear();
            return Ok(());
        };
        renderer.close_insets();
        self.previews.insets.clear();
        if self.previews.canvases.is_empty() {
            return Ok(());
        }
        let Some(scene) = self.scene.as_ref() else {
            return Ok(());
        };
        let slots = scene.timeline().camera_slots();
        if slots.len() != self.previews.canvases.len() {
            self.previews.slots.clone_from(&slots);
            return Ok(());
        }
        self.previews.slots.clone_from(&slots);
        let mut insets = Vec::with_capacity(self.previews.canvases.len());
        for canvas in &self.previews.canvases {
            let surface = self
                .instance
                .create_surface(wgpu::SurfaceTarget::Canvas(canvas.clone()))
                .map_err(js_error)?;
            match renderer.open_inset(
                surface,
                &self.adapter,
                canvas.width().max(1),
                canvas.height().max(1),
            ) {
                Ok(id) => insets.push(id),
                Err(error) => {
                    renderer.close_insets();
                    return Err(js_error(error));
                }
            }
        }
        self.previews.pacer.restart(insets.len());
        self.previews.insets = insets;
        Ok(())
    }

    fn open_renderer(&self, scene: &FilmScene, look: PlayerLook) -> Result<Renderer, JsValue> {
        let surface = self
            .instance
            .create_surface(wgpu::SurfaceTarget::Canvas(self.canvas.clone()))
            .map_err(js_error)?;
        let mut renderer = Renderer::on_surface(
            scene,
            surface,
            &self.adapter,
            self.device.clone(),
            self.queue.clone(),
            self.render_options(look),
        )
        .map_err(js_error)?;
        // Configuring a surface sizes its canvas (1x1 at open), so pass the page's size on.
        renderer.resize(self.size.0, self.size.1);
        renderer.set_picking(scene, !matches!(self.inspector, Inspector::Off));
        Ok(renderer)
    }

    /// What the inspector shows of `pick`, a pick of the frame last drawn, as JSON, and what
    /// it keeps; `None` with no film playing.
    fn inspect(&self, pick: &Pick) -> Option<(String, Picked)> {
        let scene = self.scene.as_ref()?;
        let film = self.film.as_ref()?;
        let target = override_target(self.renderer.as_ref()?, pick.object);
        let other = target.map_or(Err("This object cannot be swapped."), |target| {
            alternate(
                film,
                &self.game,
                self.open_models.as_ref(),
                scene,
                self.look,
                target,
                pick.shape,
            )
        });
        let swapped = scene
            .active_override()
            .is_some_and(|o| Some(o.target) == target && o.shape == pick.shape);
        let swap = Swap {
            shows: shown(film, &self.game, self.open_models.as_ref(), pick.shape).name(),
            swapped,
            refusal: other.as_ref().err().map_or("", |reason| *reason),
        };
        let json = Inspection::of(scene, pick, self.open_models.as_ref(), swap).to_json();
        let picked = Picked {
            object: pick.object,
            other: other.ok(),
        };
        Some((json, picked))
    }

    /// Draws `to` over the loaded scene; whether the scene now holds it, or, for `None`,
    /// whether there is a scene to restore.
    fn draw_override(&mut self, to: Option<ShapeOverride>) -> bool {
        let (Some(scene), Some(renderer)) = (self.scene.as_mut(), self.renderer.as_mut()) else {
            return false;
        };
        let wanted = to.is_some();
        scene.set_override(to);
        renderer.set_override(scene);
        scene.active_override().is_some() == wanted
    }
}

/// A song as the page takes it: `[id, percent, looped, offset, length]`.
fn song_numbers(song: SongNow) -> [f32; 5] {
    #[expect(clippy::cast_precision_loss, reason = "a percent")]
    let percent = song.volume_percent as f32;
    [
        f32::from(song.id),
        percent,
        f32::from(u8::from(song.looped)),
        song.offset,
        song.length,
    ]
}

/// Renders the song chunk `song` on the timbre bank `bank` as mono PCM at `rate_hz`, at
/// `volume_percent` of its own volume, for the page's song worker; empty when either does not
/// read.
#[wasm_bindgen]
#[must_use]
pub fn render_film_song(song: &[u8], bank: &[u8], volume_percent: u32, rate_hz: u32) -> Vec<f32> {
    let (Ok(song), Ok(bank)) = (read_song(song), TimbreBank::parse(bank)) else {
        return Vec::new();
    };
    stunt_audio::render_song(&song, &bank, volume_percent, rate_hz)
}

/// Open models the worker fitted, held until [`FittedModels::encode`] encodes them for the page.
#[wasm_bindgen]
#[derive(Debug)]
pub struct FittedModels(OpenModels);

#[wasm_bindgen]
impl FittedModels {
    /// The models encoded for the worker to post to the page (ADR 0068), which decodes them with
    /// `stunt_scene::handoff`; a separate call so the worker can time the fit and the encode apart.
    pub fn encode(&self) -> Result<Vec<u8>, JsValue> {
        stunt_scene::handoff::encode_open_models(&self.0).map_err(js_error)
    }
}

/// Fits the open models in the open-assets zips `zips`.
///
/// The base zip comes first, then any lazy pack's; props draw from the packs `order` names
/// (comma-separated, first wins), or the default order when it is absent.
#[wasm_bindgen]
#[expect(
    clippy::needless_pass_by_value,
    reason = "wasm-bindgen passes the page's JS arrays by value"
)]
pub fn fit_open_models(
    zips: Vec<js_sys::Uint8Array>,
    order: Option<String>,
) -> Result<FittedModels, JsValue> {
    let order = match order {
        Some(text) => text.parse().map_err(js_error)?,
        None => stunt_scene::PackOrder::default(),
    };
    crate::open_models::fit_open_models(zips.iter().map(js_sys::Uint8Array::to_vec), &order)
        .map(FittedModels)
        .map_err(js_error)
}

/// The packs the open-assets zips `zips` offer: `generated`, then each table in name order.
#[wasm_bindgen]
#[expect(
    clippy::needless_pass_by_value,
    reason = "wasm-bindgen passes the page's JS arrays by value"
)]
pub fn pack_names(zips: Vec<js_sys::Uint8Array>) -> Result<Vec<String>, JsValue> {
    crate::open_models::pack_names(zips.iter().map(js_sys::Uint8Array::to_vec)).map_err(js_error)
}

/// The default pack order's names, first wins.
#[wasm_bindgen]
#[must_use]
pub fn default_packs() -> Vec<String> {
    stunt_scene::PackOrder::default().names().to_vec()
}

/// The modern look's time-of-day presets by name, the film's own first.
#[wasm_bindgen]
#[must_use]
pub fn sun_presets() -> Vec<String> {
    SunPreset::ALL.map(|sun| sun.name().to_owned()).to_vec()
}

/// The actor shapes the film script `flm` draws, sorted, without the empty `0`: the page
/// fetches a lazy pack's zip only for a film naming one of its ids (#2491).
#[wasm_bindgen]
pub fn film_actor_shapes(flm: &[u8]) -> Result<Vec<u16>, JsValue> {
    crate::film::actor_shapes(flm).map_err(js_error)
}

/// Sends a panic's message to the console instead of an opaque `unreachable`.
#[wasm_bindgen(start)]
pub fn start() {
    std::panic::set_hook(Box::new(|info| {
        web_sys::console::error_1(&JsValue::from_str(&info.to_string()));
    }));
}
