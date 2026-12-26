//! Detail windows (#2494, #3158): loads that keep what builds the film's windows, and windows
//! installed, built on the page's thread or in a worker ([`DetailBuilder`]). Under
//! `?detail=dev` the page installs one by hand and times it for the bench; under
//! `?detail=stream` a [`DetailStream`] installs them as the film plays (ADR 0077). None of it
//! runs unless the page calls [`Player::enable_detail_dev`] or
//! [`Player::enable_detail_stream`], or makes a builder.

use std::fmt::Write as _;

use stunt_core::scene::{DetailSource, DetailWindow, DetailWorld, FilmScene, detail_windows};
use stunt_core::world::World;
use stunt_player::detail::{DetailStream, Fit, Swap, fit_window};
use stunt_render::{Look, PlannedWorld, WindowBytes, WindowDecode};
use stunt_scene::handoff::decode_open_models;
use wasm_bindgen::prelude::*;

use super::{Player, js_error};
use crate::film::{Drawn, FilmBytes, GameFiles, Kit, MODERN_SCENERY_DETAIL};

/// The fewest ticks a window spans, the film's last aside.
const WINDOW_MIN_TICKS: u32 = 500;

/// The hooks' state: the loaded film's windows and what builds them, and the classic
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
    /// `?detail=stream`: the windows install themselves as the film plays.
    streaming: bool,
    stream: DetailStream,
    /// The built window being read, under the stream's generation and its index.
    decoding: Option<(u32, usize, WindowDecode)>,
    /// The built window [`DetailStream::ready`] names.
    held: Option<(usize, DetailWorld, PlannedWorld)>,
    /// How many loads the stream has taken up, and how many windows it has installed.
    generation: u32,
    installs: u32,
    /// Whether [`reserve_heap`] has run: once a page, so going back and forth between looks
    /// cannot keep growing the heap.
    heap_reserved: bool,
}

impl DetailDev {
    /// Takes up a film just loaded, `scene` and its `source`.
    pub(super) fn loaded(&mut self, scene: &FilmScene, source: Option<DetailSource>) {
        let windows = source.as_ref().map_or_else(Vec::new, |_| {
            detail_windows(scene.timeline(), WINDOW_MIN_TICKS)
        });
        let generation = self.generation.wrapping_add(1);
        let streamed = if self.streaming {
            windows.clone()
        } else {
            Vec::new()
        };
        *self = Self {
            stream: DetailStream::new(streamed, generation),
            windows,
            source,
            reusable: true,
            streaming: self.streaming,
            generation,
            installs: self.installs,
            heap_reserved: self.heap_reserved,
            ..Self::default()
        };
    }

    /// Whether this load of a film is to keep what builds its windows: a stream needs a worker
    /// to build them, which takes a script on the open models alone.
    pub(super) fn windows_a_load(&self, film: &FilmBytes) -> bool {
        !self.streaming || (film.drawn == Drawn::Open && film.all.is_none())
    }
}

/// Grows the wasm heap by about half its size at once and frees the block, for the next load
/// to fill. The allocator otherwise grows it 64 KiB at a time, and in Chrome thousands of such
/// steps were most of a switch to Modern (#3158). Nothing happens where memory is short.
fn reserve_heap() {
    const PAGE_BYTES: usize = 64 * 1024;
    let bytes = core::arch::wasm32::memory_size::<0>() / 2 * PAGE_BYTES;
    let mut block: Vec<u8> = Vec::new();
    if block.try_reserve_exact(bytes).is_ok() {
        // Or the compiler may drop the unused allocation.
        std::hint::black_box(&block);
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

    /// Makes later modern-look loads of a script on the open models play at classic detail at
    /// once, and draws each detail window's world from a cut, seek, step or wrap once
    /// [`Self::detail_built`] has given it and [`Self::detail_decode`] read it.
    pub fn enable_detail_stream(&mut self) {
        self.detail = Some(DetailDev {
            streaming: true,
            ..DetailDev::default()
        });
    }

    /// Whether the loaded film installs detail windows as it plays, so a worker is wanted.
    #[must_use]
    pub fn detail_streams(&self) -> bool {
        self.detail
            .as_ref()
            .is_some_and(|dev| dev.streaming && dev.stream.has_windows())
    }

    /// The window the stream wants built now, as `[generation, index]`; `None` while one
    /// builds or none is wanted.
    pub fn detail_request(&mut self) -> Option<Vec<u32>> {
        let dev = self.detail.as_mut()?;
        let index = dev.stream.take_build()?;
        Some(vec![dev.stream.generation(), u32::try_from(index).ok()?])
    }

    /// Takes the window a [`DetailBuilder`] built for [`Self::detail_request`], for
    /// [`Self::detail_decode`] to read; one no longer wanted is dropped unread.
    pub fn detail_built(
        &mut self,
        generation: u32,
        index: usize,
        meta: Vec<u8>,
        vertices: Vec<u32>,
        indices: Vec<u32>,
        edges: Vec<u32>,
    ) {
        let Some(dev) = self.detail.as_mut() else {
            return;
        };
        if !dev.stream.wants(generation, index) {
            dev.stream.built(generation, index);
            return;
        }
        let bytes = WindowBytes {
            meta,
            vertices,
            indices,
            edges,
        };
        dev.decoding = Some((generation, index, WindowDecode::new(bytes)));
    }

    /// Reads the next part of the window [`Self::detail_built`] took, to install at the next
    /// boundary once all of it is read; `true` while parts are left, each for its own task.
    pub fn detail_decode(&mut self, generation: u32, index: usize) -> Result<bool, JsValue> {
        let Some(dev) = self.detail.as_mut() else {
            return Ok(false);
        };
        let Some(mut decoding) = dev
            .decoding
            .take_if(|held| (held.0, held.1) == (generation, index))
        else {
            return Ok(false);
        };
        if !dev.stream.wants(generation, index) {
            dev.stream.built(generation, index);
            return Ok(false);
        }
        // An error leaves the build running, for [`Self::detail_failed`] to end.
        let Some((world, planned)) = decoding.2.step().map_err(js_error)? else {
            dev.decoding = Some(decoding);
            return Ok(true);
        };
        let Some(source) = dev.source.as_ref() else {
            return Err(js_error("the loaded film has no detail windows"));
        };
        dev.held = Some((index, source.complete(world), planned));
        dev.stream.built(generation, index);
        Ok(false)
    }

    /// The build [`Self::detail_request`] asked for failed; whether it was still wanted by
    /// this load, so worth reporting.
    pub fn detail_failed(&mut self, generation: u32, index: usize) -> bool {
        self.detail
            .as_mut()
            .is_some_and(|dev| dev.stream.failed(generation, index))
    }

    /// The loaded film's windows and resident detail bytes, as JSON: `windows` (tick ranges),
    /// `installed`, `installs` (the stream's since it was enabled), `baseBytes`,
    /// `windowBytes` and `sourceBytes`; `None` without the hooks.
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
            r#"{{"windows":[{}],"installed":{installed},"installs":{},"baseBytes":{},"windowBytes":{},"sourceBytes":{}}}"#,
            windows.join(","),
            dev.installs,
            dev.base_bytes,
            dev.window_bytes,
            dev.source.as_ref().map_or(0, DetailSource::retained_bytes),
        ))
    }

    /// Builds, plans and installs window `index`'s world on this thread, then computes the
    /// ground impacts a swap drops, which the next modern frame would. The times, as JSON:
    /// `buildMs`, `planMs`, `installMs`, `impactsMs`, `bytes` and `props`.
    pub fn dev_install_window(&mut self, index: usize) -> Result<String, JsValue> {
        self.release_stick();
        let (source, window) = self.window(index)?;
        let started = now();
        let mut built = self
            .kit
            .window_world(source, window, MODERN_SCENERY_DETAIL)
            .ok_or_else(|| js_error(format!("window {index} builds no world")))?;
        let build = now() - started;
        let started = now();
        let planned = PlannedWorld::take_from(&mut built.world, self.look.render_look());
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
        self.release_stick();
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

    /// Makes the stream's swap for the frame about to be sampled, if it has one.
    pub(super) fn stream_detail(&mut self, jumped: bool) {
        let paused = self.paused;
        let tick = self.clock.tick();
        let Some(dev) = self.detail.as_mut().filter(|dev| dev.streaming) else {
            return;
        };
        let swap = dev.stream.on_frame(tick, jumped, paused);
        let ready = dev.stream.ready();
        let held = match swap {
            Some(Swap::Install(index)) => dev.held.take().filter(|held| held.0 == index),
            _ => {
                if dev.held.as_ref().is_some_and(|held| Some(held.0) != ready) {
                    dev.held = None;
                }
                None
            }
        };
        match (swap, held) {
            (Some(Swap::Install(_)), Some((index, built, planned))) => {
                if let Err(error) = self.install_window(index, built, planned, &[]) {
                    web_sys::console::error_1(&error);
                } else if let Some(dev) = self.detail.as_mut() {
                    dev.installs = dev.installs.saturating_add(1);
                }
            }
            (Some(_), _) => self.restore_base(),
            (None, _) => {}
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
        if self.detail.is_none() || self.scene.is_none() || self.renderer.is_none() {
            return Err(js_error("no film is loaded with the detail hooks"));
        }
        let props = built.world.props_placed;
        let bytes = planned.source_bytes();
        let started = now();
        let previous = self.swap_in(built, planned);
        let install = now() - started;
        let started = now();
        if let Some(scene) = self.scene.as_ref() {
            std::hint::black_box(scene.impacts());
        }
        let impacts = now() - started;
        let Some(dev) = self.detail.as_mut() else {
            return Err(js_error("no film is loaded with the detail hooks"));
        };
        // The classic world is kept the first time, its mesh in the plan alone until
        // `restore_base`; a window's world is dropped.
        if dev.base.is_none()
            && let Some((mut world, plan)) = previous
        {
            if let Some(plan) = plan.as_ref() {
                dev.base_bytes = plan.source_bytes();
                plan.free_mesh_copy(&mut world);
            }
            dev.base = Some((world, plan));
        }
        dev.installed = Some(index);
        dev.window_bytes = bytes;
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

    /// Swaps `built`'s world and its plan into the scene and renderer, dropping the
    /// inspector's swap and pick; what they replaced, `None` with no world to replace.
    pub(super) fn swap_in(
        &mut self,
        built: DetailWorld,
        planned: PlannedWorld,
    ) -> Option<(World, Option<PlannedWorld>)> {
        // The inspector's swap goes: it may name an occurrence of the world replaced.
        self.revert_swap();
        let (scene, renderer) = (self.scene.as_mut()?, self.renderer.as_mut()?);
        scene.adopt_detail_shapes(built.facing_shapes, built.placed_extents);
        let world = scene.swap_world(built.world);
        let plan = renderer.swap_world(scene, planned);
        self.clear_pick();
        world.map(|world| (world, plan))
    }

    /// Puts back the world and plan [`Self::swap_in`] replaced.
    pub(super) fn swap_back(&mut self, world: World, plan: Option<PlannedWorld>) {
        // The inspector's swap goes: it may name an occurrence of the world replaced.
        self.revert_swap();
        if let Some(scene) = self.scene.as_mut() {
            drop(scene.swap_world(world));
            if let (Some(renderer), Some(plan)) = (self.renderer.as_mut(), plan) {
                drop(renderer.swap_world(scene, plan));
            }
        }
        self.clear_pick();
    }

    /// A copy of the classic world for reloading the same film under another look or quality,
    /// so the load skips the world build; `None` without the detail hooks or once it is stale.
    pub(super) fn reusable_world(&mut self) -> Option<World> {
        self.release_stick();
        let dev = self.detail.as_mut()?;
        if !dev.reusable {
            return None;
        }
        if !std::mem::replace(&mut dev.heap_reserved, true) {
            reserve_heap();
        }
        self.restore_base();
        self.scene.as_ref()?.world().cloned()
    }

    /// Puts the classic world back and installs no further window until the next load: the
    /// windows and their builder no longer match what the page holds.
    pub(super) fn stop_stream(&mut self) {
        self.leave_flight_world();
        self.restore_base();
        if let Some(dev) = self.detail.as_mut().filter(|dev| dev.streaming) {
            dev.stream = DetailStream::default();
            dev.decoding = None;
            dev.held = None;
        }
    }

    /// The loaded scene's world no longer matches what a load would build.
    pub(super) fn retire_world(&mut self) {
        self.leave_flight_world();
        self.world_stale = true;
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
        dev.stream.restored();
        // Without a saved plan nothing was freed, and the renderer still holds the window's.
        let freed = plan.is_some();
        // The window's plan goes first, so the heap never holds it and the copy.
        self.swap_back(world, plan);
        if freed
            && let (Some(scene), Some(renderer)) = (self.scene.as_mut(), self.renderer.as_ref())
        {
            scene.edit_world_mesh(|world| renderer.restore_mesh_copy(world));
        }
    }
}

/// A film's detail windows, built away from the page: a worker holds one until the page
/// ends it.
#[wasm_bindgen]
#[derive(Debug)]
pub struct DetailBuilder {
    kit: Kit,
    source: DetailSource,
    windows: Vec<DetailWindow>,
}

/// What [`DetailBuilder::build`] gave, for [`Player::dev_adopt_window`] or [`Player::detail_built`], and its times.
#[wasm_bindgen]
#[derive(Debug)]
pub struct BuiltWindow {
    /// The scenery detail the window was built at.
    #[wasm_bindgen(readonly)]
    pub detail: u8,
    /// Building the window's world, over every try.
    #[wasm_bindgen(readonly, js_name = buildMs)]
    pub build_ms: f64,
    /// Planning it for the stream, over every try.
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
        let (scene, source) = kit.window_source(&film.flm, shapes).map_err(js_error)?;
        let windows = detail_windows(scene.timeline(), WINDOW_MIN_TICKS);
        Ok(Self {
            kit,
            source,
            windows,
        })
    }

    /// Builds and plans window `index`'s world at scenery `detail`, with no device. A plan
    /// over `max_bytes` is built again at the lower detail [`fit_window`] picks; 0 is no cap.
    pub fn build(&self, index: usize, detail: u8, max_bytes: f64) -> Result<BuiltWindow, JsValue> {
        let window = self
            .windows
            .get(index)
            .ok_or_else(|| js_error(format!("no detail window {index}")))?;
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "a byte count"
        )]
        let max = max_bytes as usize;
        let mut detail = detail;
        let (mut build_ms, mut plan_ms) = (0.0, 0.0);
        let (built, planned) = loop {
            let started = now();
            let mut built = self
                .kit
                .window_world(&self.source, window, detail)
                .ok_or_else(|| js_error(format!("window {index} builds no world")))?;
            build_ms += now() - started;
            let started = now();
            let planned = PlannedWorld::take_from(&mut built.world, Look::Modern);
            plan_ms += now() - started;
            let bytes = planned.source_bytes();
            let fit = if max == 0 {
                Fit::Keep
            } else {
                fit_window(detail, bytes, max)
            };
            // An over-size try is dropped here, before the next is built.
            match fit {
                Fit::Keep => break (built, planned),
                Fit::Retry(lower) => detail = lower,
                Fit::TooLarge => {
                    return Err(js_error(format!(
                        "window {index} is {bytes} bytes at detail {detail}, over {max}"
                    )));
                }
            }
        };
        #[expect(clippy::cast_precision_loss, reason = "a byte count")]
        let source_bytes = planned.source_bytes() as f64;
        let started = now();
        let bytes = planned.into_window(&built.world).map_err(js_error)?;
        let encode_ms = now() - started;
        Ok(BuiltWindow {
            detail,
            build_ms,
            plan_ms,
            encode_ms,
            source_bytes,
            bytes,
        })
    }
}
