//! Shared test-support code for the GPU integration tests.

#![allow(dead_code, reason = "each test crate uses a subset of the helpers")]

pub(crate) mod watchdog;

use std::cell::Cell;
use std::io::Write as _;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, OnceLock};

use stunt_core::contracts::{CameraTransform, TrajectoryRecord};
use stunt_core::flm::{FilmTimeline, SliceKeyframe};
use stunt_core::scene::{FilmScene, SceneFrame};
use stunt_render::{
    CameraController, GpuContext, Offscreen, PageSink, PageSize, RenderError, RenderOptions,
    RenderedPage, Renderer, SinkError,
};

/// Environment variable that turns a missing GPU from a skip into a test failure.
///
/// CI sets it on the job that installs a software Vulkan driver (lavapipe), so a GPU test
/// that silently skips there is a broken runner, not a pass. It asks for a GPU, not the
/// software fallback: [`gpu_or_skip_software`] still skips when no fallback offers clip
/// distances (WARP never does, [ADR 0054](../../../../../docs/adr/0054-depth-is-reversed-and-infinite.md)).
pub(crate) const REQUIRE_GPU_ENV: &str = "STUNT_REQUIRE_GPU";

/// Whether a missing adapter must fail the test instead of skipping it.
pub(crate) fn require_gpu() -> bool {
    std::env::var(REQUIRE_GPU_ENV).as_deref() == Ok("1")
}

/// Serializes every GPU test in this process, from its first driver call until the thread that
/// made it has exited: a driver-touching thread that exits while another test is in the driver
/// can deadlock NVIDIA's ICD under the loader lock (`docs/quality-gate.md`, the `gpu` binary).
static GPU_TEST_LOCK: OnceLock<Mutex<()>> = OnceLock::new();

thread_local! {
    /// Whether this thread is running a [`gpu_test`] body.
    static IN_GPU_TEST: Cell<bool> = const { Cell::new(false) };
}

/// Runs a test body that touches the GPU on a thread of its own, holding the process-wide GPU
/// lock until that thread has exited, and re-raises its panic.
pub(crate) fn gpu_test(body: impl FnOnce() + Send) {
    // Spawn the watchdog thread before any GPU call, so a hang in the first one is bounded too.
    let watchdog = watchdog::Watchdog::global();
    let _guard = GPU_TEST_LOCK
        .get_or_init(|| Mutex::new(()))
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let name = std::thread::current()
        .name()
        .unwrap_or("gpu_test")
        .to_owned();
    // Bound before the scope so it drops after the join; the lock is held, so the slot is ours.
    let _armed = watchdog.arm(
        &name,
        watchdog::parse_deadline(std::env::var(watchdog::DEADLINE_ENV).ok().as_deref()),
    );
    // An explicit join waits for the OS thread to exit, DLL detach included; leaving the scope
    // alone returns once the body has finished.
    let outcome = std::thread::scope(|scope| {
        std::thread::Builder::new()
            .name(name)
            .spawn_scoped(scope, || {
                IN_GPU_TEST.set(true);
                body();
            })
            .expect("spawn the GPU test thread")
            .join()
    });
    if let Err(panic) = outcome {
        std::panic::resume_unwind(panic);
    }
}

/// The process's offscreen [`GpuContext`] for `software_only`, opened at first use.
///
/// Every test in the process shares one device and its scene pipelines, which saves the
/// pipeline compiles that dominated each test's time on lavapipe (#1910). An open that fails
/// is retried by the next test, so it fails or skips each test as before.
///
/// Linux only for now: elsewhere each call opens a device, until a run on Windows'
/// NVIDIA driver shows a device outliving its test's thread does not revive the loader-lock
/// deadlock [`GPU_TEST_LOCK`] guards against.
pub(crate) fn shared_context(software_only: bool) -> Result<Arc<GpuContext>, RenderError> {
    let options = RenderOptions {
        software_only,
        ..RenderOptions::default()
    };
    if !cfg!(target_os = "linux") {
        return GpuContext::offscreen(options).map(Arc::new);
    }
    static CONTEXTS: Mutex<[Option<Arc<GpuContext>>; 2]> = Mutex::new([None, None]);
    let mut contexts = CONTEXTS
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let slot = &mut contexts[usize::from(software_only)];
    if let Some(context) = slot {
        return Ok(Arc::clone(context));
    }
    let context = Arc::new(GpuContext::offscreen(options)?);
    *slot = Some(Arc::clone(&context));
    Ok(context)
}

/// Panics unless called from a [`gpu_test`] body.
pub(crate) fn assert_in_gpu_test() {
    assert!(
        IN_GPU_TEST.get(),
        "GPU work must run inside common::gpu_test, or a driver deadlock can hang the binary"
    );
}

/// Collects every page a renderer hands it.
#[derive(Clone, Debug, Default)]
pub(crate) struct RecordingSink {
    pages: Arc<Mutex<Vec<RenderedPage>>>,
    accepted: Arc<AtomicUsize>,
}

impl RecordingSink {
    /// Number of pages accepted so far, including pages already taken.
    pub(crate) fn accepted(&self) -> usize {
        self.accepted.load(Ordering::Relaxed)
    }

    /// Removes and returns the oldest accepted page.
    pub(crate) fn take(&self) -> RenderedPage {
        self.pages
            .lock()
            .expect("recording sink poisoned")
            .remove(0)
    }
}

impl PageSink for RecordingSink {
    #[expect(
        clippy::unwrap_in_result,
        reason = "a poisoned lock is a bug in the test"
    )]
    fn accept(&mut self, page: RenderedPage) -> Result<(), SinkError> {
        self.pages
            .lock()
            .expect("recording sink poisoned")
            .push(page);
        self.accepted.fetch_add(1, Ordering::Relaxed);
        Ok(())
    }
}

/// A renderer opened for one scene, plus the handle to the pages it accepted.
pub(crate) struct TestRenderer {
    pub(crate) renderer: Renderer,
    pub(crate) sink: RecordingSink,
    pub(crate) size: PageSize,
}

impl TestRenderer {
    /// Draws with the frame's authored camera and returns the accepted page.
    pub(crate) fn draw(&mut self, frame: &SceneFrame) -> RenderedPage {
        self.draw_with(frame, None)
    }

    /// Draws with a camera override and returns the accepted page.
    pub(crate) fn draw_with(
        &mut self,
        frame: &SceneFrame,
        camera: Option<&CameraController>,
    ) -> RenderedPage {
        self.renderer
            .draw(frame, camera)
            .expect("offscreen draw succeeds");
        self.sink.take()
    }

    /// Number of pages accepted so far.
    pub(crate) fn pages(&self) -> usize {
        self.sink.accepted()
    }
}

/// Opens an offscreen renderer over the scene, or skips/fails per ADR 0006.
///
/// Panics instead of returning None when `STUNT_REQUIRE_GPU=1`, and outside a [`gpu_test`] body;
/// the software fallback is the exception, which [`open_result_or_skip`] documents.
pub(crate) fn open_or_skip(
    scene: &FilmScene,
    target: Offscreen,
    options: RenderOptions,
    sink: Box<dyn PageSink>,
) -> Option<Renderer> {
    let context = context_or_skip(options.software_only)?;
    Some(Renderer::offscreen_on(
        &context, scene, target, sink, options,
    ))
}

/// Acquires a context inside a GPU test under the same policy as [`open_or_skip`].
pub(crate) fn context_or_skip(software_only: bool) -> Option<Arc<GpuContext>> {
    assert_in_gpu_test();
    match open_result_or_skip(shared_context(software_only), software_only, require_gpu()) {
        Opened::Ready(context) => Some(context),
        Opened::Skip(reason) => {
            report_skip(&reason);
            None
        }
    }
}

/// Prints `[test] Skipping <reason>` past `cargo test`'s output capture, so the quality gate
/// counts the skip even though the test passes (issue #1114).
pub(crate) fn report_skip(reason: &str) {
    drop(writeln!(std::io::stderr(), "[test] Skipping {reason}"));
}

/// A context or the reason the test skips.
enum Opened {
    Ready(Arc<GpuContext>),
    Skip(String),
}

/// [`open_or_skip`]'s decision, with its inputs passed in so both paths are testable: the
/// context, or the reason to skip, which the caller reports.
///
/// A missing adapter fails the test when `require_gpu` is set, except for the software
/// fallback: `STUNT_REQUIRE_GPU` asks for a GPU, and Windows' only CPU adapter, WARP, never
/// offers the clip distances the renderer requires (ADR 0054), so a software-only test skips
/// with that reason. A runner with no adapter at all still fails its other GPU tests.
fn open_result_or_skip(
    opened: Result<Arc<GpuContext>, RenderError>,
    software_only: bool,
    require_gpu: bool,
) -> Opened {
    match opened {
        Ok(context) => Opened::Ready(context),
        Err(RenderError::NoGpuAdapter) if software_only => Opened::Skip(
            "software-only GPU test: no software fallback adapter with clip distances (WARP \
             lacks them; ADR 0054)"
                .to_owned(),
        ),
        Err(error) if require_gpu => {
            panic!("{REQUIRE_GPU_ENV}=1 but no GPU renderer could be created: {error}")
        }
        Err(error) => Opened::Skip(format!("GPU test: {error}")),
    }
}

/// A default-sized (320x240) offscreen renderer over the scene, or None without an adapter.
pub(crate) fn gpu_or_skip(scene: &FilmScene) -> Option<TestRenderer> {
    gpu_or_skip_with(scene, PageSize::default())
}

/// Like `gpu_or_skip`, with a page of width x height.
pub(crate) fn gpu_or_skip_with(scene: &FilmScene, size: PageSize) -> Option<TestRenderer> {
    gpu_or_skip_offscreen(
        scene,
        Offscreen::new(size.width, size.height),
        RenderOptions::default(),
    )
}

/// Like `gpu_or_skip`, with the full offscreen target and options.
pub(crate) fn gpu_or_skip_offscreen(
    scene: &FilmScene,
    target: Offscreen,
    options: RenderOptions,
) -> Option<TestRenderer> {
    let context = context_or_skip(options.software_only)?;
    Some(offscreen_on(&context, scene, target, options))
}

/// Opens a renderer and its own recording sink on `context`'s device.
///
/// The context has already selected the adapter.
pub(crate) fn offscreen_on(
    context: &GpuContext,
    scene: &FilmScene,
    target: Offscreen,
    options: RenderOptions,
) -> TestRenderer {
    assert_in_gpu_test();
    let sink = RecordingSink::default();
    let renderer = Renderer::offscreen_on(context, scene, target, Box::new(sink.clone()), options);
    TestRenderer {
        renderer,
        sink,
        size: target.size,
    }
}

/// Like `gpu_or_skip`, restricted to the software fallback adapter, and skipping even under
/// `STUNT_REQUIRE_GPU=1` when the machine's fallback cannot open one (see [`open_result_or_skip`]).
pub(crate) fn gpu_or_skip_software(scene: &FilmScene) -> Option<TestRenderer> {
    gpu_or_skip_offscreen(
        scene,
        Offscreen::default(),
        RenderOptions {
            software_only: true,
            ..RenderOptions::default()
        },
    )
}

/// A one-slice film with no actors, seen from camera.
pub(crate) fn still_timeline(camera: CameraTransform) -> FilmTimeline {
    let record = TrajectoryRecord {
        tick: 0,
        camera,
        actors: Vec::new(),
        audio_cues: Vec::new(),
        palette: Default::default(),
        bank: Default::default(),
    };
    FilmTimeline::new(
        vec![SliceKeyframe {
            record,
            tick: 0,
            tick_duration: 1,
        }],
        Vec::new(),
    )
}

/// Asserts that a viewer look's `page` has `parity`'s index, layer and shape planes, but for
/// pixels within a Mode 13h pixel (and one page pixel more) of an edge of `parity`'s planes: the
/// viewer looks draw their vertices where they project and the parity look moves them to
/// `PLAYONE`'s pixels, so an edge may lie up to a Mode 13h pixel apart (#1488).
#[expect(
    clippy::indexing_slicing,
    reason = "test helper: both pages are one size, checked first"
)]
pub(crate) fn assert_planes_match_off_edges(parity: &RenderedPage, page: &RenderedPage) {
    assert_eq!(
        (parity.width(), parity.height()),
        (page.width(), page.height()),
        "page sizes differ"
    );
    let width = parity.width() as usize;
    let height = parity.height() as usize;
    // A Mode 13h pixel's width or height in page pixels, whichever is greater, and one more.
    let reach = width.div_ceil(320).max(height.div_ceil(200)) + 1;
    let key = |p: &RenderedPage, at: usize| (p.indices()[at], p.layers()[at], p.shapes()[at]);
    let mut moved = 0usize;
    for at in 0..width * height {
        let own = key(parity, at);
        if key(page, at) == own {
            continue;
        }
        moved += 1;
        let (x, y) = (at % width, at / width);
        let near_edge = (y.saturating_sub(reach)..=(y + reach).min(height - 1)).any(|ny| {
            (x.saturating_sub(reach)..=(x + reach).min(width - 1))
                .any(|nx| key(parity, ny * width + nx) != own)
        });
        assert!(
            near_edge,
            "({x}, {y}) shows {:?} where the parity look shows {own:?}, {reach} page pixels or \
             more from any edge",
            key(page, at)
        );
    }
    assert!(
        moved < width * height / 4,
        "{moved} of {} pixels differ from the parity look's planes",
        width * height
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_missing_software_adapter_skips_even_when_a_gpu_is_required() {
        let opened = open_result_or_skip(Err(RenderError::NoGpuAdapter), true, true);
        assert!(matches!(opened, Opened::Skip(_)));
    }

    #[test]
    fn a_missing_adapter_skips_when_no_gpu_is_required() {
        let opened = open_result_or_skip(Err(RenderError::NoGpuAdapter), false, false);
        assert!(matches!(opened, Opened::Skip(_)));
    }

    #[test]
    #[should_panic(expected = "STUNT_REQUIRE_GPU=1")]
    fn a_missing_gpu_adapter_fails_when_one_is_required() {
        drop(open_result_or_skip(
            Err(RenderError::NoGpuAdapter),
            false,
            true,
        ));
    }

    #[test]
    #[should_panic(expected = "failed to request a GPU device")]
    fn a_software_adapter_that_cannot_open_still_fails_when_a_gpu_is_required() {
        let error = RenderError::DeviceRequest("the device was lost".to_owned());
        drop(open_result_or_skip(Err(error), true, true));
    }
}

/// `ir` as a decode of a game stream would hand it over, so the parity look draws it by
/// `PLAYONE`'s rules, which a shape built by hand (one of ours) does not take as an actor.
pub(crate) fn as_decoded(
    ir: stunt_core::contracts::SodModelIr,
) -> stunt_core::contracts::SodModelIr {
    use stunt_core::sod::{DecodeMode, OP_ID, OP_RETURN, decode_sod};
    let words: [u16; 6] = [OP_ID, 100, 0, 0, 0, OP_RETURN];
    let stream: Vec<u8> = words.iter().flat_map(|w| w.to_le_bytes()).collect();
    let mut out =
        decode_sod(&stream, &ir.name, None, DecodeMode::Lenient).expect("an empty stream decodes");
    out.nodes = ir.nodes;
    out.root_nodes = ir.root_nodes;
    out.vertices = ir.vertices;
    out.indices = ir.indices;
    out.sprites = ir.sprites;
    out.rank_spheres = ir.rank_spheres;
    out.gouraud = ir.gouraud;
    out.register_tape = ir.register_tape;
    out.register_corners = ir.register_corners;
    out.paint = ir.paint;
    out.materials = ir.materials;
    out.hide_inside = ir.hide_inside;
    out
}
