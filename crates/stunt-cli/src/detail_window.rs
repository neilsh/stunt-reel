//! `--detail-window`: a headless render that draws each tick from the world of its detail
//! window, swapped in as the web player would swap it, and under `--report-timing` prints what
//! each window costs.
//!
//! The report's format is a contract (`docs/howto/time-a-headless-render.md`).

use std::time::Instant;

use stunt_core::scene::{DetailSource, DetailWindow, FilmScene, detail_windows, window_at};
use stunt_core::world::SceneryTree;
use stunt_render::{PlannedWorld, Renderer};

use crate::timing_report::ms;

/// What a load kept to build window worlds: the source and the island's tables it reads.
#[derive(Debug)]
pub(crate) struct DetailFiles {
    pub(crate) source: DetailSource,
    /// The scenery tree the load walked, and whether it is a `PLAYONE.EXE`'s image.
    pub(crate) scenery: Option<(Vec<u8>, bool)>,
    /// `MAP.BIN`.
    pub(crate) map: Option<Vec<u8>>,
}

/// The window worlds one render draws from.
#[derive(Debug)]
pub(crate) struct DetailRender {
    windows: Vec<DetailWindow>,
    files: DetailFiles,
    /// The scenery detail of each window's world.
    detail: u8,
    installed: Option<usize>,
    report: bool,
}

impl DetailRender {
    /// The windows of `scene`'s film, each at least `min_ticks` long; with `report`, prints
    /// their count, longest shot and the bytes `files` retains.
    pub(crate) fn new(
        scene: &FilmScene,
        files: DetailFiles,
        min_ticks: u32,
        detail: u8,
        report: bool,
    ) -> Self {
        let windows = detail_windows(scene.timeline(), min_ticks);
        if report {
            eprintln!(
                "[stuntreel] detail windows {} of at least {min_ticks} ticks, longest shot {} \
                 ticks, source {} B",
                windows.len(),
                longest_shot(scene),
                files.source.retained_bytes()
            );
        }
        Self {
            windows,
            files,
            detail,
            installed: None,
            report,
        }
    }

    /// Builds and installs on `scene` and `renderer` the world of the window holding `tick`,
    /// unless it is installed.
    ///
    /// # Errors
    ///
    /// The window builds no world: the film's world is not built from the island's scenery.
    pub(crate) fn install(
        &mut self,
        scene: &mut FilmScene,
        renderer: &mut Renderer,
        tick: f32,
    ) -> Result<(), String> {
        let Some(index) = window_at(&self.windows, tick) else {
            return Ok(());
        };
        if self.installed == Some(index) {
            return Ok(());
        }
        let Some(window) = self.windows.get(index) else {
            return Ok(());
        };
        let scenery = self.files.scenery.as_ref().map(|(bytes, image)| {
            if *image {
                SceneryTree::Image(bytes)
            } else {
                SceneryTree::Scn(bytes)
            }
        });
        let started = Instant::now();
        let mut built = scenery
            .and_then(|scenery| {
                self.files
                    .source
                    .build(scenery, self.files.map.as_deref(), window, self.detail)
            })
            .ok_or("--detail-window needs a world built from the island's scenery")?;
        let build = started.elapsed();
        let (props, unbaked) = (built.world.props_placed, built.world.unbaked.nodes.len());
        let started = Instant::now();
        let planned = PlannedWorld::take_from(&mut built.world, renderer.look());
        let plan = started.elapsed();
        let bytes = planned.source_bytes();
        let started = Instant::now();
        scene.adopt_detail_shapes(built.facing_shapes, built.placed_extents);
        drop(scene.swap_world(built.world));
        drop(renderer.swap_world(scene, planned));
        let install = started.elapsed();
        self.installed = Some(index);
        if self.report {
            // A swap drops the scene's ground impacts, which every Modern frame reads; the new
            // ground is asked for them here, as the next frame would.
            let started = Instant::now();
            std::hint::black_box(scene.impacts());
            let impacts = started.elapsed();
            let end = window.ticks.end.min(scene.timeline().total_ticks());
            eprintln!(
                "[stuntreel] detail window {index} ticks {}..{end} props {props} unbaked \
                 {unbaked} build {} plan {} install {} impacts {} {bytes} B",
                window.ticks.start,
                ms(build),
                ms(plan),
                ms(install),
                ms(impacts),
            );
        }
        Ok(())
    }
}

/// The ticks of `scene`'s longest shot.
fn longest_shot(scene: &FilmScene) -> u32 {
    let total = scene.timeline().total_ticks();
    detail_windows(scene.timeline(), 1)
        .iter()
        .map(|shot| shot.ticks.end.min(total).saturating_sub(shot.ticks.start))
        .max()
        .unwrap_or(0)
}
