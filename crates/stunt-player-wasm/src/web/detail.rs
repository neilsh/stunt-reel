//! `?detail=dev` (#2494, #3158): loads that keep what builds the film's detail windows, and one
//! window installed, built on the page's thread or in a worker ([`DetailBuilder`]), each timed
//! for the bench. None of it runs unless the page calls [`Player::enable_detail_dev`] or makes
//! a builder.

use std::fmt::Write as _;

use stunt_core::scene::{DetailSource, DetailWindow, DetailWorld, FilmScene, detail_windows};
use stunt_core::world::World;
use stunt_render::{PlannedWorld, WindowBytes};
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
        let (source, window) = self.window(index)?;
        let started = now();
        let mut built = self
            .kit
            .window_world(source, window)
            .ok_or_else(|| js_error(format!("window {index} builds no world")))?;
        let build = now() - started;
        let started = now();
        let planned = PlannedWorld::take_from(&mut built.world);
        let plan = now() - started;
        self.install_window(
            index,
            built,
            planned,
            &[("buildMs", build), ("planMs", plan)],
        )
    }

    /// Installs window `index` as a [`DetailBuilder`] built it from this film: its
    /// [`BuiltWindow`]'s `meta`, `vertices`, `indices` and `edges`. The times, as JSON:
    /// `decodeMs`, `installMs`, `impactsMs`, `bytes` and `props`.
    pub fn dev_adopt_window(
        &mut self,
        index: usize,
        meta: Vec<u8>,
        vertices: Vec<u32>,
        indices: Vec<u32>,
        edges: Vec<u32>,
    ) -> Result<String, JsValue> {
        let started = now();
        let (world, planned) = PlannedWorld::from_window(WindowBytes {
            meta,
            vertices,
            indices,
            edges,
        })
        .map_err(js_error)?;
        let (source, _) = self.window(index)?;
        let built = source.complete(world);
        let decode = now() - started;
        self.install_window(index, built, planned, &[("decodeMs", decode)])
    }
}

impl Player {
    /// The loaded film's detail source and its window `index`.
    fn window(&self, index: usize) -> Result<(&DetailSource, &DetailWindow), JsValue> {
        let Some(dev) = self.detail.as_ref() else {
            return Err(js_error("no film is loaded with the detail hooks"));
        };
        match (dev.source.as_ref(), dev.windows.get(index)) {
            (Some(source), Some(window)) => Ok((source, window)),
            _ => Err(js_error(format!("no detail window {index} in this look"))),
        }
    }

    /// Swaps window `index`'s world into the scene and renderer, keeping the classic one the
    /// first time; `times` lead the JSON [`Self::dev_install_window`] describes.
    fn install_window(
        &mut self,
        index: usize,
        built: DetailWorld,
        planned: PlannedWorld,
        times: &[(&str, f64)],
    ) -> Result<String, JsValue> {
        let (Some(dev), Some(scene), Some(renderer)) = (
            self.detail.as_mut(),
            self.scene.as_mut(),
            self.renderer.as_mut(),
        ) else {
            return Err(js_error("no film is loaded with the detail hooks"));
        };
        let props = built.world.props_placed;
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
        let mut out = String::from("{");
        for (name, ms) in times {
            let _ = write!(out, r#""{name}":{ms},"#);
        }
        let _ = write!(
            out,
            r#""installMs":{install},"impactsMs":{impacts},"bytes":{bytes},"props":{props}}}"#
        );
        Ok(out)
    }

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

/// A film's detail windows, built away from the page: a worker holds one for as long as its
/// film plays.
#[wasm_bindgen]
#[derive(Debug)]
pub struct DetailBuilder {
    kit: Kit,
    source: DetailSource,
    windows: Vec<DetailWindow>,
}

/// What [`DetailBuilder::build`] gave, for [`Player::dev_adopt_window`], and its times.
#[wasm_bindgen]
#[derive(Debug)]
pub struct BuiltWindow {
    /// Building the window's world.
    #[wasm_bindgen(readonly, js_name = buildMs)]
    pub build_ms: f64,
    /// Planning it for the stream.
    #[wasm_bindgen(readonly, js_name = planMs)]
    pub plan_ms: f64,
    /// Encoding it to cross to the page.
    #[wasm_bindgen(readonly, js_name = encodeMs)]
    pub encode_ms: f64,
    /// The planned world's bytes.
    #[wasm_bindgen(readonly, js_name = sourceBytes)]
    pub source_bytes: f64,
    bytes: WindowBytes,
}

#[wasm_bindgen]
impl BuiltWindow {
    /// Moves the encoded tables out.
    #[wasm_bindgen(js_name = takeMeta)]
    pub fn take_meta(&mut self) -> Vec<u8> {
        std::mem::take(&mut self.bytes.meta)
    }

    /// Moves the vertex words out.
    #[wasm_bindgen(js_name = takeVertices)]
    pub fn take_vertices(&mut self) -> Vec<u32> {
        std::mem::take(&mut self.bytes.vertices)
    }

    /// Moves the indices out.
    #[wasm_bindgen(js_name = takeIndices)]
    pub fn take_indices(&mut self) -> Vec<u32> {
        std::mem::take(&mut self.bytes.indices)
    }

    /// Moves the outline indices out.
    #[wasm_bindgen(js_name = takeEdges)]
    pub fn take_edges(&mut self) -> Vec<u32> {
        std::mem::take(&mut self.bytes.edges)
    }
}

#[wasm_bindgen]
impl DetailBuilder {
    /// Reads what the page loaded the film script `flm` from, on the open models `models`,
    /// and keeps what builds each of its windows.
    #[wasm_bindgen(constructor)]
    pub fn new(kit_zip: &[u8], flm: Vec<u8>, models: &[u8]) -> Result<DetailBuilder, JsValue> {
        let kit = Kit::from_zip(kit_zip).map_err(js_error)?;
        let models = decode_open_models(models).map_err(js_error)?;
        let film = FilmBytes::script(flm, Drawn::Open).map_err(js_error)?;
        let game = GameFiles::default();
        let shapes = film.shapes(Some(&models), &game).map_err(js_error)?;
        let (scene, source) = kit
            .detail_scene(&film.flm, shapes, PlayerLook::Modern, None)
            .map_err(js_error)?;
        let windows = detail_windows(scene.timeline(), WINDOW_MIN_TICKS);
        let source = source.ok_or_else(|| js_error("the film has no detail windows"))?;
        Ok(Self {
            kit,
            source,
            windows,
        })
    }

    /// Builds and plans window `index`'s world, with no device.
    pub fn build(&self, index: usize) -> Result<BuiltWindow, JsValue> {
        let window = self
            .windows
            .get(index)
            .ok_or_else(|| js_error(format!("no detail window {index}")))?;
        let started = now();
        let mut built = self
            .kit
            .window_world(&self.source, window)
            .ok_or_else(|| js_error(format!("window {index} builds no world")))?;
        let build_ms = now() - started;
        let started = now();
        let planned = PlannedWorld::take_from(&mut built.world);
        let plan_ms = now() - started;
        #[expect(clippy::cast_precision_loss, reason = "a byte count")]
        let source_bytes = planned.source_bytes() as f64;
        let started = now();
        let bytes = planned.into_window(&built.world).map_err(js_error)?;
        let encode_ms = now() - started;
        Ok(BuiltWindow {
            build_ms,
            plan_ms,
            encode_ms,
            source_bytes,
            bytes,
        })
    }
}
