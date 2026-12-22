//! Offscreen playback: a single PNG, an --out-dir render store or sample sequence, or an ffmpeg
//! video.

use std::collections::VecDeque;
use std::fs;
use std::path::PathBuf;
use std::time::Instant;
use stunt_core::credits::CreditLines;

use stunt_core::contracts::PaletteControls;
use stunt_core::flm::CAMERA_FORWARD;
use stunt_core::scene::{FilmScene, RotorArm, SceneFrame, ViewCamera};
use stunt_parity::{AdapterClass, FilmId, Geometry, RenderAdapter};
use stunt_render::{
    FfmpegVideoWriter, Look, Offscreen, PageSink, RenderedPage, Renderer, SinkError,
};

use crate::config::CliConfig;
use crate::memory_report::MemoryReport;
use crate::page_slot::PageSlot;
use stunt_scene::clock::capture_tick;

use crate::playback::{Playback, SampleKey, shard_samples};
use crate::scene::SceneTimes;
use crate::timing_report::TimingReport;
use stunt_score::parity_artifacts::{PageView, RenderJournal, TickBank};

/// File name written under --out-dir for an evenly spaced sample; whole ticks go to the
/// render store instead.
fn sample_png_name(index: usize) -> String {
    format!("sample_{index:04}.png")
}

/// File name written under --out-dir for a whole tick of a viewer-only look, which has no
/// render store.
fn tick_png_name(tick: usize) -> String {
    format!("tick_{tick:05}.png")
}

/// Whether a run in `look` fills the render store; a viewer-only look writes tick PNGs instead.
const fn fills_store(look: Look) -> bool {
    matches!(look, Look::Mode13h)
}

/// Saves tightly packed RGBA8 bytes as a PNG.
fn save_rgba_png(
    path: &std::path::Path,
    width: u32,
    height: u32,
    rgba: &[u8],
) -> Result<(), String> {
    image::save_buffer(path, rgba, width, height, image::ColorType::Rgba8)
        .map_err(|e| format!("save {}: {e}", path.display()))
}

/// The sink of a single --output PNG.
struct SinglePngSink {
    path: PathBuf,
}

impl PageSink for SinglePngSink {
    fn accept(&mut self, page: RenderedPage) -> Result<(), SinkError> {
        save_rgba_png(&self.path, page.width(), page.height(), page.rgba()).map_err(SinkError::new)
    }
}

/// What the render record keeps about the frame a sample shows, beside its page.
#[derive(Debug, Clone, Copy)]
struct FrameFacts {
    controls: PaletteControls,
    camera: ViewCamera,
    credits: bool,
    bank: TickBank,
}

impl FrameFacts {
    fn of(frame: &SceneFrame, bank: TickBank) -> Self {
        Self {
            controls: frame.palette,
            camera: frame.view,
            credits: frame.credits.as_ref().is_some_and(CreditLines::is_drawn),
            bank,
        }
    }
}

/// The record's name for `arm`.
const fn recorded_arm(arm: RotorArm) -> stunt_parity::RotorArm {
    match arm {
        RotorArm::Solid => stunt_parity::RotorArm::Solid,
        RotorArm::Line => stunt_parity::RotorArm::Line,
    }
}

/// Where a multi-sample run writes its pages: the render store and its record for whole
/// ticks, a PNG per evenly spaced sample, and/or video frames, whichever the run asked for.
struct SampleSink {
    out_dir: Option<PathBuf>,
    video: Option<FfmpegVideoWriter>,
    journal: Option<RenderJournal>,
    written_frames: usize,
    written_video_frames: usize,
}

impl SampleSink {
    /// Writes sample `key`'s `page`, showing a frame with `facts`, to every destination the
    /// run selected; an error names the sample.
    fn write(
        &mut self,
        key: SampleKey,
        facts: FrameFacts,
        page: &RenderedPage,
    ) -> Result<(), String> {
        if let Some(out_dir) = &self.out_dir {
            match key {
                SampleKey::Tick(tick) if self.journal.is_none() => {
                    let frame_path = out_dir.join(tick_png_name(tick));
                    save_rgba_png(&frame_path, page.width(), page.height(), page.rgba())
                        .map_err(|e| format!("{key}: {e}"))?;
                }
                SampleKey::Tick(tick) => {
                    let tick = u32::try_from(tick)
                        .map_err(|_| format!("{key}: tick does not fit a u32"))?;
                    if let Some(journal) = self.journal.as_mut() {
                        journal
                            .write(
                                tick,
                                facts.controls,
                                facts.camera,
                                facts.credits,
                                facts.bank,
                                PageView {
                                    width: page.width(),
                                    rgba: page.rgba(),
                                    indices: page.indices(),
                                    layers: page.layers(),
                                    shapes: page.shapes(),
                                },
                            )
                            .map_err(|e| format!("{key}: {e}"))?;
                    }
                }
                SampleKey::Index(index) => {
                    let frame_path = out_dir.join(sample_png_name(index));
                    save_rgba_png(&frame_path, page.width(), page.height(), page.rgba())
                        .map_err(|e| format!("{key}: {e}"))?;
                }
            }
            self.written_frames += 1;
        }
        if let Some(writer) = &mut self.video {
            writer
                .write_frame(page.rgba())
                .map_err(|e| format!("write video frame for {key}: {e}"))?;
            self.written_video_frames += 1;
        }
        Ok(())
    }

    /// Closes the render store and writes its document, naming *adapter*, if the run has one.
    fn finish_journal(&mut self, adapter: RenderAdapter) -> Result<(), String> {
        if let Some(journal) = self.journal.take() {
            journal.finish(adapter).map_err(|e| e.to_string())?;
        }
        Ok(())
    }
    /// Closes the ffmpeg video stream, if the run has one.
    fn finish_video(&mut self) -> Result<(), String> {
        if let Some(writer) = self.video.take() {
            writer
                .finish()
                .map_err(|e| format!("finish video export: {e}"))?;
        }
        Ok(())
    }
}

/// Writes every page the renderer has handed back, pairing each with the facts of the frame it
/// was submitted for. Pages arrive in submission order, so the oldest fact goes first, one
/// submission after its frame.
fn write_landed_pages(
    slot: &PageSlot,
    pending: &mut VecDeque<(SampleKey, FrameFacts)>,
    sink: &mut SampleSink,
) -> Result<(), String> {
    while let Some(page) = slot.take() {
        let Some((key, facts)) = pending.pop_front() else {
            return Err("the renderer handed back a page for no submitted frame".to_string());
        };
        sink.write(key, facts, &page)?;
    }
    Ok(())
}

/// Executes headless rendering without window creation; a render store records `film`, the
/// identity of the bytes `scene` was built from. The renderer takes `scene`'s world mesh
/// ([`FilmScene::take_world_mesh`]). `scene_times` is how long `scene` took to
/// build, for `--report-timing`.
pub(crate) fn run_headless(
    config: &CliConfig,
    scene: &mut FilmScene,
    film: FilmId,
    scene_times: SceneTimes,
) -> Result<(), String> {
    println!("[stuntreel] Starting headless offscreen presentation...");
    let memory = MemoryReport::new(config.report_memory);
    memory.stage("scene built");
    let mut timing = TimingReport::new(config.report_timing, scene_times);

    if let Some(out_dir) = &config.out_dir {
        fs::create_dir_all(out_dir)
            .map_err(|e| format!("create output directory {}: {e}", out_dir.display()))?;
    }

    let playback = Playback::new(config, scene);
    let range = playback.range();
    let start_tick = range.start();
    let span_seconds = range.span_seconds();

    let mut video_writer = if let Some(video_path) = &config.video_path {
        if !FfmpegVideoWriter::is_available() {
            return Err("ffmpeg executable not found on PATH. Video export requires ffmpeg (https://ffmpeg.org). Please install ffmpeg or add it to PATH.".to_string());
        }
        let writer = FfmpegVideoWriter::open_with_duration(
            video_path,
            config.width,
            config.height,
            config.fps,
            Some(span_seconds),
        )
        .map_err(|e| format!("Failed to open video writer: {e}"))?;
        Some(writer)
    } else {
        None
    };

    let mut offscreen = Offscreen::new(config.width, config.height);
    if let Some(rows) = config.viewport_rows {
        offscreen = offscreen.with_viewport_rows(rows);
    }
    let options = config.render_options();

    if config.out_dir.is_none() && video_writer.is_none() {
        let output_path = config
            .output_png
            .clone()
            .unwrap_or_else(|| PathBuf::from("stuntreel_capture.png"));

        let frame = scene.frame(start_tick as f32);
        let cam = frame.view;
        println!(
            "[stuntreel] camera forward: {}",
            if CAMERA_FORWARD[2] < 0.0 { "-Z" } else { "+Z" }
        );
        let open_started = Instant::now();
        let mut renderer = Renderer::offscreen(
            scene,
            offscreen,
            Box::new(SinglePngSink {
                path: output_path.clone(),
            }),
            options,
        )
        .map_err(|e| format!("Headless renderer failed: {e}"))?;
        timing.renderer_opened(open_started.elapsed(), renderer.upload_times());
        memory.stage("renderer opened");
        println!(
            "[stuntreel] tick {start_tick} camera: eye={:?}, target={:?}, fov={}; {} actor draws",
            cam.eye,
            cam.target,
            cam.fov_degrees,
            frame.actors.len()
        );
        let loop_started = Instant::now();
        renderer
            .draw(&frame, None)
            .map_err(|e| format!("Offscreen render to PNG failed: {e}"))?;
        timing.looped(loop_started.elapsed());

        memory.stage("frame drawn");
        println!(
            "[stuntreel] Headless frame successfully saved to {}",
            output_path.display()
        );
        timing.streamed(renderer.stream_bytes());
        memory.finish();
        timing.print();
        return Ok(());
    }

    let samples = match config.shard {
        Some(shard) => shard_samples(playback.samples(), shard, config.workers),
        None => playback.samples(),
    };

    let geometry = Geometry {
        width: config.width,
        height: config.height,
        viewport_rows: config.viewport_rows,
    };
    let journal = config
        .out_dir
        .as_ref()
        .filter(|_| fills_store(config.look))
        .map(|dir| {
            RenderJournal::begin(dir, film, geometry)
                .map(|j| j.with_island_palette(scene.island_palette().cloned()))
        })
        .transpose()
        .map_err(|error| error.to_string())?;
    let mut sink = SampleSink {
        out_dir: config.out_dir.clone(),
        video: video_writer.take(),
        journal,
        written_frames: 0,
        written_video_frames: 0,
    };
    let slot = PageSlot::default();
    let open_started = Instant::now();
    let mut renderer = Renderer::offscreen(scene, offscreen, Box::new(slot.clone()), options)
        .map_err(|e| format!("Headless renderer failed: {e}"))?;
    timing.renderer_opened(open_started.elapsed(), renderer.upload_times());
    memory.stage("renderer opened");
    println!(
        "[stuntreel] camera forward: {}",
        if CAMERA_FORWARD[2] < 0.0 { "-Z" } else { "+Z" }
    );

    // The renderer keeps two frames in flight: submitting a frame retires the page of the one
    // before it, so each page lands here one submission after its frame.
    let mut pending: VecDeque<(SampleKey, FrameFacts)> = VecDeque::new();
    let gpu = renderer.adapter();
    eprintln!("[pilot] adapter {} (cpu {})", gpu.name, gpu.is_cpu);
    let loop_started = Instant::now();
    let mut pilot_rows = String::from(
        "tick,frame_ns,build_ns,submit_ns,sink_ns,walk_ns,restage_ns,unbaked_ns,write_ns,baked_slices,baked_v,baked_i,baked_e,nodes,meshes,unbaked_v,unbaked_i,unbaked_e,ranked_nodes,ranked_v,ranked_i,ranked_e,mesh_bytes_seen,stream_capacity,encode_ns,finish_ns,partition_ns,instanced_nodes,instanced_meshes,arena_bytes,instance_bytes\n",
    );
    let _ = stunt_render::pilot::take();
    for (key, tick) in samples {
        let pilot_started = Instant::now();
        let (bank_span, arm) = match key {
            SampleKey::Tick(tick) => (
                u32::from(config.bank_span_ticks.binary_search(&tick).is_ok()),
                config
                    .rotor_arm_ticks
                    .binary_search_by_key(&tick, |&(at, _)| at)
                    .ok()
                    .and_then(|at| config.rotor_arm_ticks.get(at))
                    .map(|&(_, arm)| arm),
            ),
            SampleKey::Index(_) => (0, None),
        };
        let frame = scene.frame_spanned(capture_tick(tick), bank_span, arm);
        let build_ns = pilot_started.elapsed().as_nanos();
        renderer
            .submit(&frame, None)
            .map_err(|e| format!("render {key}: {e}"))?;
        let submit_ns = pilot_started.elapsed().as_nanos() - build_ns;
        let bank = TickBank {
            span: bank_span,
            arm: arm.map(recorded_arm),
        };
        pending.push_back((key, FrameFacts::of(&frame, bank)));
        let sink_started = Instant::now();
        write_landed_pages(&slot, &mut pending, &mut sink)?;
        let sink_ns = sink_started.elapsed().as_nanos();
        let p = stunt_render::pilot::take();
        let frame_ns = pilot_started.elapsed().as_nanos();
        pilot_rows.push_str(&format!(
            "{key},{frame_ns},{build_ns},{submit_ns},{sink_ns},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{}\n",
            p.walk_ns, p.restage_ns, p.unbaked_ns, p.write_ns, p.baked_slices, p.baked_vertices,
            p.baked_indices, p.baked_edges, p.unbaked_nodes, p.unbaked_meshes, p.unbaked_vertices,
            p.unbaked_indices, p.unbaked_edges, p.ranked_nodes, p.ranked_vertices,
            p.ranked_indices, p.ranked_edges, p.mesh_bytes_seen, p.stream_capacity,
        ).trim_end());
        pilot_rows.push_str(&format!(
            ",{},{},{},{},{},{},{}\n",
            p.encode_ns,
            p.finish_ns,
            p.partition_ns,
            p.instanced_nodes,
            p.instanced_meshes,
            p.arena_bytes,
            p.instance_bytes
        ));
    }
    renderer
        .finish()
        .map_err(|e| format!("finish the last frame: {e}"))?;
    write_landed_pages(&slot, &mut pending, &mut sink)?;
    timing.looped(loop_started.elapsed());
    timing.streamed(renderer.stream_bytes());
    if let Ok(path) = std::env::var("STUNT_PILOT_CSV") {
        fs::write(&path, &pilot_rows).map_err(|e| format!("write {path}: {e}"))?;
    }
    if !pending.is_empty() {
        return Err("the renderer did not hand back every submitted frame".to_string());
    }
    memory.stage("frames rendered");
    let adapter = render_adapter(renderer.adapter());
    drop(renderer);

    sink.finish_journal(adapter)?;
    if let Some(out_dir) = &config.out_dir {
        let written_frames = sink.written_frames;
        println!(
            "[stuntreel] Wrote {written_frames} frames to {}",
            out_dir.display()
        );
    }

    sink.finish_video()?;
    if let Some(video_path) = &config.video_path {
        let written_video_frames = sink.written_video_frames;
        println!(
            "[stuntreel] Wrote {written_video_frames} frames to video {}",
            video_path.display()
        );
    }

    memory.finish();
    timing.print();
    Ok(())
}

/// The `render.json` entry for the adapter *identity* names: class `Cpu` for a CPU
/// implementation, `Hardware` otherwise.
fn render_adapter(identity: &stunt_render::AdapterIdentity) -> RenderAdapter {
    RenderAdapter {
        name: identity.name.clone(),
        class: if identity.is_cpu {
            AdapterClass::Cpu
        } else {
            AdapterClass::Hardware
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use stunt_parity::{FilmId, Geometry};
    use stunt_render::PageSize;

    use stunt_score::parity_artifacts::read_render_record;

    #[test]
    fn evenly_spaced_samples_are_named_by_their_index() {
        assert_eq!(sample_png_name(1), "sample_0001.png");
        assert_eq!(sample_png_name(140), "sample_0140.png");
        assert_eq!(tick_png_name(300), "tick_00300.png");
    }

    /// Scratch directory removed on drop.
    struct TempDir(PathBuf);

    impl TempDir {
        fn new(name: &str) -> Self {
            let path = std::env::temp_dir()
                .join(format!("stunt-reel-headless-{name}-{}", std::process::id()));
            drop(fs::remove_dir_all(&path));
            fs::create_dir_all(&path).expect("create temp dir");
            Self(path)
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            drop(fs::remove_dir_all(&self.0));
        }
    }

    fn facts() -> FrameFacts {
        FrameFacts {
            controls: PaletteControls {
                sky: 0x2000,
                brightness: 0x8000,
                saturation: 0x8000,
            },
            camera: ViewCamera::default(),
            credits: false,
            bank: TickBank::default(),
        }
    }

    /// A 320x200 page whose picture is its index plane through `facts()`'s film palette, as
    /// the renderer draws one.
    fn page() -> RenderedPage {
        let palette = facts().controls.film_palette();
        let plane: Vec<u32> = (0..320 * 200)
            .map(|pixel: u32| (16 << 8) | (pixel % 251))
            .collect();
        let rgba: Vec<u8> = plane
            .iter()
            .flat_map(|&word| {
                let (r, g, b) = palette[(word & 0xFF) as usize];
                [r, g, b, 255]
            })
            .collect();
        let shapes = vec![0; plane.len()];
        RenderedPage::new(PageSize::new(320, 200), rgba, &plane, &shapes).expect("page")
    }

    /// A sink writing into `dir` with a render store, as a whole-tick `--out-dir` run has.
    fn store_sink(dir: &std::path::Path) -> SampleSink {
        let geometry = Geometry {
            width: 320,
            height: 200,
            viewport_rows: None,
        };
        SampleSink {
            out_dir: Some(dir.to_path_buf()),
            video: None,
            journal: Some(RenderJournal::begin(dir, FilmId::default(), geometry).expect("begin")),
            written_frames: 0,
            written_video_frames: 0,
        }
    }

    fn adapter() -> RenderAdapter {
        RenderAdapter {
            name: "Test GPU".to_string(),
            class: AdapterClass::Hardware,
        }
    }

    #[test]
    fn whole_ticks_land_in_the_render_store_and_its_record() {
        let dir = TempDir::new("ticks");
        let mut sink = store_sink(&dir.0);
        for tick in [7, 9] {
            sink.write(SampleKey::Tick(tick), facts(), &page())
                .expect("write");
        }
        assert_eq!(sink.written_frames, 2);
        sink.finish_journal(adapter()).expect("finish");
        let record = read_render_record(&dir.0).expect("record");
        let ticks: Vec<u32> = record.ticks.iter().map(|tick| tick.tick).collect();
        assert_eq!(ticks, [7, 9]);
    }

    #[test]
    fn an_evenly_spaced_sample_lands_in_a_png_named_by_its_index() {
        let dir = TempDir::new("index");
        let mut sink = SampleSink {
            journal: None,
            ..store_sink(&dir.0)
        };
        sink.write(SampleKey::Index(3), facts(), &page())
            .expect("write");
        assert!(dir.0.join("sample_0003.png").is_file());
        assert_eq!(sink.written_frames, 1);
        assert_eq!(sink.written_video_frames, 0);
    }

    #[test]
    fn only_the_mode13h_look_fills_the_store() {
        assert!(fills_store(Look::Mode13h));
        assert!(!fills_store(Look::Modern));
        assert!(!fills_store(Look::Diagnostic));
    }

    #[test]
    fn a_tick_with_no_store_lands_in_a_png_named_by_its_tick() {
        let dir = TempDir::new("tick-png");
        let mut sink = SampleSink {
            journal: None,
            ..store_sink(&dir.0)
        };
        sink.write(SampleKey::Tick(300), facts(), &page())
            .expect("write");
        assert!(dir.0.join("tick_00300.png").is_file());
        assert!(!dir.0.join("render.json").exists());
        assert_eq!(sink.written_frames, 1);
    }

    #[test]
    fn landed_pages_are_written_in_submission_order() {
        let dir = TempDir::new("order");
        let mut sink = store_sink(&dir.0);
        let mut slot = PageSlot::default();
        let mut pending =
            VecDeque::from([(SampleKey::Tick(7), facts()), (SampleKey::Tick(9), facts())]);
        // Two queued pages drain in the order they landed, paired with their frames.
        slot.accept(page()).expect("accept");
        slot.accept(page()).expect("accept");
        write_landed_pages(&slot, &mut pending, &mut sink).expect("write");
        assert!(pending.is_empty());
        sink.finish_journal(adapter()).expect("finish");
        let record = read_render_record(&dir.0).expect("record");
        let ticks: Vec<u32> = record.ticks.iter().map(|tick| tick.tick).collect();
        assert_eq!(ticks, [7, 9]);
    }

    #[test]
    fn a_tick_that_does_not_fit_a_u32_is_an_error_naming_the_sample() {
        let dir = TempDir::new("wide");
        let mut sink = store_sink(&dir.0);
        let tick = usize::try_from(u64::from(u32::MAX) + 1).expect("64-bit usize");
        let error = sink
            .write(SampleKey::Tick(tick), facts(), &page())
            .unwrap_err();
        assert_eq!(error, format!("tick {tick}: tick does not fit a u32"));
        assert_eq!(sink.written_frames, 0);
    }

    #[test]
    fn a_cpu_adapter_is_recorded_as_cpu_and_any_other_as_hardware() {
        let identity = |is_cpu| stunt_render::AdapterIdentity {
            name: "llvmpipe (LLVM 19.1.7, 256 bits)".to_string(),
            is_cpu,
        };
        let cpu = render_adapter(&identity(true));
        assert_eq!(cpu.name, "llvmpipe (LLVM 19.1.7, 256 bits)");
        assert_eq!(cpu.class, AdapterClass::Cpu);
        assert_eq!(
            render_adapter(&identity(false)).class,
            AdapterClass::Hardware
        );
    }
}
