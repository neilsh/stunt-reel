//! The browser binding: a [`Player`] that owns the WebGPU device and draws on a canvas.
#![expect(
    clippy::missing_errors_doc,
    reason = "every error goes to JavaScript as a message string"
)]

use stunt_core::flm::TIMELINE_HZ;
use stunt_core::scene::FilmScene;
use stunt_render::{CameraController, Renderer};
use stunt_scene::clock::{FilmClock, TickRange};
use wasm_bindgen::prelude::*;

use crate::film::{Kit, PlayerLook};

fn js_error(error: impl std::fmt::Display) -> JsValue {
    JsValue::from_str(&error.to_string())
}

fn look_named(name: &str) -> Result<PlayerLook, JsValue> {
    PlayerLook::parse(name).ok_or_else(|| js_error(format!("unknown look {name}")))
}

/// A film playing on a canvas: the kit, the loaded film's bytes and scene, and the renderer.
///
/// Loading a film or switching looks rebuilds the scene and the renderer over the same device.
#[wasm_bindgen]
#[derive(Debug)]
pub struct Player {
    kit: Kit,
    canvas: web_sys::HtmlCanvasElement,
    instance: wgpu::Instance,
    adapter: wgpu::Adapter,
    device: wgpu::Device,
    queue: wgpu::Queue,
    renderer: Option<Renderer>,
    scene: Option<FilmScene>,
    film: Option<(Vec<u8>, Vec<u8>)>,
    look: PlayerLook,
    camera: CameraController,
    clock: FilmClock,
    paused: bool,
    speed: f32,
    size: (u32, u32),
}

#[wasm_bindgen]
impl Player {
    /// Opens WebGPU on `canvas` and reads the kit zip; no film is loaded yet.
    pub async fn open(
        canvas: web_sys::HtmlCanvasElement,
        kit_zip: Vec<u8>,
    ) -> Result<Self, JsValue> {
        let kit = Kit::from_zip(&kit_zip).map_err(js_error)?;
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
            backends: wgpu::Backends::BROWSER_WEBGPU,
            ..wgpu::InstanceDescriptor::new_without_display_handle()
        });
        let surface = instance
            .create_surface(wgpu::SurfaceTarget::Canvas(canvas.clone()))
            .map_err(js_error)?;
        let (adapter, device, queue) = stunt_render::renderer::acquire_async(&instance, &surface)
            .await
            .map_err(js_error)?;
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
            scene: None,
            film: None,
            look: PlayerLook::Classic,
            camera: CameraController::default(),
            clock: FilmClock::new(TickRange::new(None, 0)),
            paused: false,
            speed: 1.0,
            size,
        })
    }

    /// Loads the kit film `name` (`CTRY` or `INTRO`) in `look` and plays it from the start.
    pub fn load_kit_film(&mut self, name: &str, look: &str) -> Result<(), JsValue> {
        let film = self.kit.film(name).map_err(js_error)?;
        self.load(film, look_named(look)?)
    }

    /// Loads a dropped film, its `.FLM` and `.ALL` bytes, in `look` and plays it from the start.
    pub fn load_film(&mut self, flm: Vec<u8>, all: Vec<u8>, look: &str) -> Result<(), JsValue> {
        self.load((flm, all), look_named(look)?)
    }

    /// Redraws the loaded film in `look` (`classic`, `modern` or `diagnostic`) at the same tick.
    pub fn set_look(&mut self, look: &str) -> Result<(), JsValue> {
        let look = look_named(look)?;
        let tick = self.clock.tick();
        let Some(film) = self.film.take() else {
            return Ok(());
        };
        let result = self.load(film, look);
        self.clock.seek(tick);
        result
    }

    /// The canvas's drawing size in pixels changed.
    pub fn resize(&mut self, width: u32, height: u32) {
        self.size = (width.max(1), height.max(1));
        if let Some(renderer) = self.renderer.as_mut() {
            renderer.resize(self.size.0, self.size.1);
        }
    }

    /// Advances `seconds` of wall-clock time (unless paused) at the playback speed, and draws.
    pub fn frame(&mut self, seconds: f32) {
        if !self.paused {
            self.clock.advance(seconds * self.speed);
        }
        let (Some(scene), Some(renderer)) = (self.scene.as_ref(), self.renderer.as_mut()) else {
            return;
        };
        let frame = scene.frame(self.clock.tick());
        self.camera.set_authored_transform(frame.view);
        if let Err(error) = renderer.draw(&frame, Some(&self.camera)) {
            web_sys::console::error_1(&js_error(format!("draw: {error}")));
        }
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
    /// Plays `film` in `look` from its start. On failure the previous film keeps playing and
    /// stays in `self.film`; with no previous film, `self.film` keeps the one that failed.
    fn load(&mut self, film: (Vec<u8>, Vec<u8>), look: PlayerLook) -> Result<(), JsValue> {
        let scene = match self.kit.scene(&film.0, &film.1, look) {
            Ok(scene) => scene,
            Err(error) => {
                self.film = self.film.take().or(Some(film));
                return Err(js_error(error));
            }
        };
        // The canvas takes one surface at a time: drop the old renderer before opening the new.
        self.renderer = None;
        match self.open_renderer(&scene, look) {
            Ok(renderer) => {
                let total = scene.timeline().total_ticks() as usize;
                self.clock = FilmClock::new(TickRange::new(None, total));
                self.scene = Some(scene);
                self.renderer = Some(renderer);
                self.film = Some(film);
                self.look = look;
                Ok(())
            }
            Err(error) => {
                // Reopen the previous film's renderer so the canvas keeps playing it.
                if let Some(old) = self.scene.as_ref() {
                    self.renderer = self.open_renderer(old, self.look).ok();
                }
                if self.film.is_none() {
                    self.film = Some(film);
                }
                Err(error)
            }
        }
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
            look.options(),
        )
        .map_err(js_error)?;
        // Configuring a surface sizes its canvas (1x1 at open), so pass the page's size on.
        renderer.resize(self.size.0, self.size.1);
        Ok(renderer)
    }
}

/// Sends a panic's message to the console instead of an opaque `unreachable`.
#[wasm_bindgen(start)]
pub fn start() {
    std::panic::set_hook(Box::new(|info| {
        web_sys::console::error_1(&JsValue::from_str(&info.to_string()));
    }));
}
