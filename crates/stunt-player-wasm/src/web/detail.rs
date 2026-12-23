//! `?detail=dev` (#2494 P0): loads that keep what builds the film's detail windows, one window
//! installed on the page's thread, and one built in a worker, each timed for the bench. None of
//! it runs unless the page calls [`Player::enable_detail_dev`] or [`measure_window_build`].

use std::fmt::Write as _;

use stunt_core::scene::{DetailSource, DetailWindow, FilmScene, detail_windows};
use stunt_core::world::World;
use stunt_render::PlannedWorld;
use stunt_scene::handoff::decode_open_models;
use wasm_bindgen::prelude::*;

use super::{Player, js_error};
use crate::film::{Drawn, FilmBytes, GameFiles, Kit, PlayerLook};

/// The fewest ticks a window spans, the film's last aside.
const WINDOW_MIN_TICKS: u32 = 500;

/// The dev hooks' state: the loaded film's windows and what builds them, and the classic
/// world set aside while a window's world draws.
#[derive(Debug, Default)]
pub(super) struct DetailDev {
    /// `None` for a look with no finer detail.
    source: Option<DetailSource>,
    windows: Vec<DetailWindow>,
    installed: Option<usize>,
    base: Option<(World, Option<PlannedWorld>)>,
    /// The planned bytes of the classic world and of the installed window's, both zero until
    /// a window is installed.
    base_bytes: usize,
    window_bytes: usize,
    /// Whether the loaded scene's world is what a load of the same film and shapes would
    /// build: false once the open models or game files changed under it.
    reusable: bool,
}

impl DetailDev {
    /// Takes up a film just loaded, `scene` and its `source`.
    pub(super) fn loaded(&mut self, scene: &FilmScene, source: Option<DetailSource>) {
        *self = Self {
            windows: source.as_ref().map_or_else(Vec::new, |_| {
                detail_windows(scene.timeline(), WINDOW_MIN_TICKS)
            }),
            source,
            reusable: true,
            ..Self::default()
        };
    }
}

/// The time in ms, as `clock::Instant` reads zero on wasm.
fn now() -> f64 {
    js_sys::Date::now()
}

#[wasm_bindgen]
impl Player {
    /// Makes later modern-look loads keep the classic-detail world and what builds each
    /// window's ([`Kit::detail_scene`]), for [`Self::dev_install_window`].
    pub fn enable_detail_dev(&mut self) {
        self.detail = Some(DetailDev::default());
    }

    /// The loaded film's windows and resident detail bytes, as JSON: `windows` (tick ranges),
    /// `installed`, `baseBytes`, `windowBytes` and `sourceBytes`; `None` without the dev
    /// hooks.
    #[must_use]
    pub fn detail_stats(&self) -> Option<String> {
        let dev = self.detail.as_ref()?;
        let total = self.total_ticks();
        let windows: Vec<String> = dev
            .windows
            .iter()
            .map(|w| format!("[{},{}]", w.ticks.start, w.ticks.end.min(total)))
            .collect();
        let installed = dev
            .installed
            .map_or_else(|| "null".to_owned(), |index| index.to_string());
        Some(format!(
            r#"{{"windows":[{}],"installed":{installed},"baseBytes":{},"windowBytes":{},"sourceBytes":{}}}"#,
            windows.join(","),
            dev.base_bytes,
            dev.window_bytes,
            dev.source.as_ref().map_or(0, DetailSource::retained_bytes),
        ))
    }

    /// Builds, plans and installs window `index`'s world on this thread, then computes the
    /// ground impacts a swap drops, which the next modern frame would. The times, as JSON:
    /// `buildMs`, `planMs`, `installMs`, `impactsMs`, `bytes` and `props`.
    pub fn dev_install_window(&mut self, index: usize) -> Result<String, JsValue> {
        let (Some(dev), Some(scene), Some(renderer)) = (
            self.detail.as_mut(),
            self.scene.as_mut(),
            self.renderer.as_mut(),
        ) else {
            return Err(js_error("no film is loaded with the detail hooks"));
        };
        let (Some(source), Some(window)) = (dev.source.as_ref(), dev.windows.get(index)) else {
            return Err(js_error(format!("no detail window {index} in this look")));
        };
        let started = now();
        let mut built = self
            .kit
            .window_world(source, window)
            .ok_or_else(|| js_error(format!("window {index} builds no world")))?;
        let build = now() - started;
        let props = built.world.props_placed;
        let started = now();
        let planned = PlannedWorld::take_from(&mut built.world);
        let plan = now() - started;
        let bytes = planned.source_bytes();
        // The inspector's swap goes: it may name an occurrence of the world replaced.
        if scene.active_override().is_some() {
            scene.set_override(None);
            renderer.set_override(scene);
        }
        let started = now();
        scene.adopt_detail_shapes(built.facing_shapes, built.placed_extents);
        let previous = scene.swap_world(built.world);
        let previous_plan = renderer.swap_world(scene, planned);
        let install = now() - started;
        let started = now();
        std::hint::black_box(scene.impacts());
        let impacts = now() - started;
        // The classic world is kept the first time; a window's world is dropped.
        if dev.base.is_none()
            && let Some(world) = previous
        {
            dev.base_bytes = previous_plan.as_ref().map_or(0, PlannedWorld::source_bytes);
            dev.base = Some((world, previous_plan));
        }
        dev.installed = Some(index);
        dev.window_bytes = bytes;
        self.clear_pick();
        let mut out = String::new();
        let _ = write!(
            out,
            r#"{{"buildMs":{build},"planMs":{plan},"installMs":{install},"impactsMs":{impacts},"bytes":{bytes},"props":{props}}}"#
        );
        Ok(out)
    }
}

impl Player {
    /// A copy of the classic world for reloading the same film under another look or quality,
    /// so the load skips the world build; `None` without the dev hooks or once it is stale.
    pub(super) fn reusable_world(&mut self) -> Option<World> {
        if !self.detail.as_ref()?.reusable {
            return None;
        }
        self.restore_base();
        self.scene.as_ref()?.world().cloned()
    }

    /// The loaded scene's world no longer matches what a load would build.
    pub(super) fn retire_world(&mut self) {
        if let Some(detail) = self.detail.as_mut() {
            detail.reusable = false;
        }
    }

    /// Puts the classic world back under the scene and renderer: a picked placement and a
    /// renderer reopened on the scene both need it.
    pub(super) fn restore_base(&mut self) {
        let Some(dev) = self.detail.as_mut() else {
            return;
        };
        let Some((world, plan)) = dev.base.take() else {
            return;
        };
        dev.installed = None;
        dev.window_bytes = 0;
        if let Some(scene) = self.scene.as_mut() {
            drop(scene.swap_world(world));
            if let (Some(renderer), Some(plan)) = (self.renderer.as_mut(), plan) {
                drop(renderer.swap_world(scene, plan));
            }
        }
        self.clear_pick();
    }
}

/// What [`measure_window_build`] measured in a worker.
#[wasm_bindgen]
#[derive(Debug)]
pub struct WindowMeasure {
    /// Reading the inputs and loading the scene that keeps the detail source.
    #[wasm_bindgen(readonly, js_name = loadMs)]
    pub load_ms: f64,
    /// Building the window's world.
    #[wasm_bindgen(readonly, js_name = buildMs)]
    pub build_ms: f64,
    /// Planning it for the stream.
    #[wasm_bindgen(readonly, js_name = planMs)]
    pub plan_ms: f64,
    /// The wasm heap once the window's world is built, the scene dropped before the build.
    #[wasm_bindgen(readonly, js_name = heapBuildBytes)]
    pub heap_build_bytes: f64,
    /// The planned world's bytes, of which the arrays below are a part.
    #[wasm_bindgen(readonly, js_name = sourceBytes)]
    pub source_bytes: f64,
    vertices: Vec<u8>,
    indices: Vec<u8>,
}

#[wasm_bindgen]
impl WindowMeasure {
    /// Moves the vertex bytes out.
    #[wasm_bindgen(js_name = takeVertices)]
    pub fn take_vertices(&mut self) -> Vec<u8> {
        std::mem::take(&mut self.vertices)
    }

    /// Moves the index bytes out.
    #[wasm_bindgen(js_name = takeIndices)]
    pub fn take_indices(&mut self) -> Vec<u8> {
        std::mem::take(&mut self.indices)
    }
}

/// Builds and plans window `index` of the film script `flm` on the open models `models`, with
/// no device, as a worker would, and keeps the plan's vertex and index bytes for it to post.
#[wasm_bindgen]
pub fn measure_window_build(
    kit_zip: &[u8],
    flm: Vec<u8>,
    models: &[u8],
    index: usize,
) -> Result<WindowMeasure, JsValue> {
    let started = now();
    let kit = Kit::from_zip(kit_zip).map_err(js_error)?;
    let models = decode_open_models(models).map_err(js_error)?;
    let film = FilmBytes::script(flm, Drawn::Open).map_err(js_error)?;
    let game = GameFiles::default();
    let shapes = film.shapes(Some(&models), &game).map_err(js_error)?;
    let (scene, source) = kit
        .detail_scene(&film.flm, shapes, PlayerLook::Modern, None)
        .map_err(js_error)?;
    let windows = detail_windows(scene.timeline(), WINDOW_MIN_TICKS);
    drop(scene);
    let load_ms = now() - started;
    let (Some(source), Some(window)) = (source, windows.get(index)) else {
        return Err(js_error(format!("no detail window {index}")));
    };
    let started = now();
    let mut built = kit
        .window_world(&source, window)
        .ok_or_else(|| js_error(format!("window {index} builds no world")))?;
    let build_ms = now() - started;
    let heap_build_bytes = (core::arch::wasm32::memory_size(0) as f64) * 65536.0;
    let started = now();
    let planned = PlannedWorld::take_from(&mut built.world);
    let plan_ms = now() - started;
    let [vertices, indices] = planned.geometry_bytes();
    #[expect(clippy::cast_precision_loss, reason = "a byte count")]
    let source_bytes = planned.source_bytes() as f64;
    Ok(WindowMeasure {
        load_ms,
        build_ms,
        plan_ms,
        heap_build_bytes,
        source_bytes,
        vertices,
        indices,
    })
}

/// Copies a window's vertex and index bytes into this module's memory, for the page to time
/// the copy a worker's hand-over would make; returns how many it copied.
#[wasm_bindgen]
#[must_use]
pub fn dev_copy_detail_bytes(vertices: Vec<u8>, indices: Vec<u8>) -> usize {
    std::hint::black_box(&vertices).len() + std::hint::black_box(&indices).len()
}
