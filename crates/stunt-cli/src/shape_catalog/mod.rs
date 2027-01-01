//! `stuntreel shape-catalog`: one row per stock shape of a game tree, with what each film
//! shows of it.
//!
//! The static half reads each `RES` item once: its name, the polygon instructions of one
//! lenient walk by kind, and the colour families of its decoded triangles ([`census`]). The
//! screen half renders each film in-process at the reference page geometry and folds every
//! page's layer and shape planes into per-shape totals ([`screen`]), writing no render store.
//! `shapes.json` and `shapes.md` go to `--out`, which `mise run shape-catalog` points at the
//! data root: the names are the game's own strings (`NOTICE.md`), so the catalog is never
//! committed. The renderer reads none of it.

pub(crate) mod census;
mod report;
mod screen;
#[cfg(test)]
mod tests;

use std::collections::{BTreeSet, VecDeque};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::Instant;

use clap::{CommandFactory as _, Parser};
use stunt_core::scene::{FilmScene, decode_res_shapes};
use stunt_core::sod::ShadeLight;
use stunt_core::vfs::res_regions;
use stunt_render::{Offscreen, Renderer};
use stunt_score::sha256;

use crate::page_slot::PageSlot;
use crate::scene::{SceneSources, build_scene, read_anchor_table, read_res_files};
use report::{Catalog, FilmEntry, FilmResult, Page};
use screen::{FilmTally, Role};

/// The page the parity references are rendered at (`stunt_reel.parity_pipeline.RENDER_FLAGS`).
const PAGE: Page = Page {
    width: 320,
    height: 200,
    viewport_rows: 185,
};

/// `shape-catalog` options as clap parses them.
#[derive(Debug, Parser)]
#[command(
    bin_name = "stuntreel shape-catalog",
    about = "Catalog every stock shape of a game tree and what each film shows of it"
)]
struct Args {
    /// Game tree whose RES/*.RES files hold the shapes
    #[arg(long, value_name = "DIR")]
    game: PathBuf,
    /// Film to render; repeat for each film
    #[arg(long = "film", value_name = "X.FLM")]
    films: Vec<PathBuf>,
    /// Directory searched first for ANCHORPT.DAT, MAP.BIN and SCENERY.scn
    #[arg(long, value_name = "DIR", value_parser = crate::scene::parse_existing_dir)]
    sidata: Option<PathBuf>,
    /// Directory to write shapes.json and shapes.md to
    #[arg(long, value_name = "DIR")]
    out: PathBuf,
    /// Render every N-th tick
    #[arg(long, value_name = "N", default_value_t = 1, value_parser = clap::value_parser!(u32).range(1..))]
    frame_step: u32,
    /// Rows of the ranking shapes.md lists
    #[arg(long, value_name = "N", default_value_t = 40)]
    top: usize,
    /// Commit recorded in the catalog
    #[arg(long, value_name = "SHA")]
    commit: Option<String>,
}

/// Help text for `stuntreel shape-catalog`, also listed under the main `--help`.
pub(crate) fn usage() -> String {
    Args::command().render_help().to_string()
}

/// Runs `stuntreel shape-catalog` with `args` (without the subcommand name).
pub(crate) fn run(args: impl IntoIterator<Item = String>) -> Result<(), String> {
    let argv = std::iter::once("stuntreel shape-catalog".to_string()).chain(args);
    let args = Args::try_parse_from(argv).unwrap_or_else(|e| e.exit());
    let catalog = build(&args)?;
    fs::create_dir_all(&args.out).map_err(|e| format!("create {}: {e}", args.out.display()))?;
    let json = serde_json::to_string_pretty(&catalog).map_err(|e| e.to_string())?;
    write(&args.out.join("shapes.json"), &json)?;
    write(
        &args.out.join("shapes.md"),
        &report::markdown(&catalog, args.top),
    )?;
    println!(
        "[stuntreel] shape-catalog: {} shapes, {} films -> {}",
        catalog.shapes.len(),
        catalog.films.len(),
        args.out.display()
    );
    Ok(())
}

fn write(path: &Path, text: &str) -> Result<(), String> {
    fs::write(path, text).map_err(|e| format!("write {}: {e}", path.display()))
}

/// The static census of `args.game`, then every film's screen pass.
fn build(args: &Args) -> Result<Catalog, String> {
    let files = read_res_files(&args.game)?;
    let regions = files
        .iter()
        .map(|(path, bytes)| {
            res_regions(bytes).map_err(|e| format!("parse {}: {e}", path.display()))
        })
        .collect::<Result<Vec<_>, _>>()?;
    let anchors = read_anchor_table(args.sidata.as_deref(), &args.game.join("RES"))?;
    let decoded = decode_res_shapes(&regions, &anchors, ShadeLight::default())
        .map_err(|e| format!("{}: {e}", args.game.display()))?;
    let statics = census::census(&regions, &anchors, |id| decoded.shapes.get(&id))
        .map_err(|e| format!("{}: {e}", args.game.display()))?;
    println!("[stuntreel] shape-catalog: {} stock shapes", statics.len());
    let res_sha256 = files
        .iter()
        .map(|(path, bytes)| {
            let name = path
                .file_name()
                .map_or_else(String::new, |n| n.to_string_lossy().into_owned());
            (name, sha256(bytes))
        })
        .collect();
    let films = args
        .films
        .iter()
        .map(|film| film_pass(args, film))
        .collect::<Result<Vec<_>, _>>()?;
    Ok(report::assemble(
        statics,
        films,
        args.frame_step,
        PAGE,
        res_sha256,
        args.commit.clone(),
    ))
}

/// The shapes `scene` places, by role: every slice's actor shapes, and the world's drawn
/// props and view-facing props.
fn placed(scene: &FilmScene) -> Vec<(u16, Role)> {
    let actors = scene
        .timeline()
        .slices()
        .iter()
        .flat_map(|slice| &slice.record.actors)
        .map(|actor| (actor.shape_id, Role::Actor));
    let world = scene.world();
    let props = world
        .iter()
        .flat_map(|w| &w.placements.records)
        .filter(|record| record.drawn)
        .map(|record| (record.shape, Role::Scenery));
    let facing = world
        .iter()
        .flat_map(|w| &w.view_facing)
        .map(|prop| (prop.shape, Role::Scenery));
    let set: BTreeSet<(u16, Role)> = actors.chain(props).chain(facing).collect();
    set.into_iter().collect()
}

/// Renders every `args.frame_step`-th tick of `film` and folds each page into its tally.
fn film_pass(args: &Args, film: &Path) -> Result<FilmResult, String> {
    let started = Instant::now();
    let bytes = fs::read(film).map_err(|e| format!("read {}: {e}", film.display()))?;
    let mut scene = build_scene(&SceneSources {
        flm: Some(film),
        all: None,
        game: Some(&args.game),
        sod: None,
        sidata: args.sidata.as_deref(),
        font: None,
        player: None,
        max_ticks: None,
        scenery_detail: 1,
        paint_actors: false,
        close_seams: false,
        open_models: None,
        kit_layout: false,
    })?;
    let placed = placed(&scene);
    let ticks = scene.timeline().total_ticks();
    let offscreen = Offscreen::new(PAGE.width, PAGE.height).with_viewport_rows(PAGE.viewport_rows);
    let slot = PageSlot::default();
    let mut renderer = Renderer::offscreen(
        &mut scene,
        offscreen,
        Box::new(slot.clone()),
        stunt_render::RenderOptions::default(),
    )
    .map_err(|e| format!("{}: open the renderer: {e}", film.display()))?;

    // Two frames are in flight: each page lands one submission after its frame, so the
    // frame's tick and actor shapes wait in `pending` until it does.
    let mut tally = FilmTally {
        viewport_rows: PAGE.viewport_rows,
        ..FilmTally::default()
    };
    let mut pending: VecDeque<(u32, Vec<u16>)> = VecDeque::new();
    let mut fold = |pending: &mut VecDeque<(u32, Vec<u16>)>| -> Result<(), String> {
        while let Some(page) = slot.take() {
            let (tick, actors) = pending
                .pop_front()
                .ok_or("the renderer handed back a page for no submitted frame")?;
            tally.add_page(
                tick,
                page.width(),
                page.layers(),
                page.shapes(),
                page.indices(),
                &actors,
            );
        }
        Ok(())
    };
    for tick in (0..ticks).step_by(args.frame_step as usize) {
        #[expect(
            clippy::cast_precision_loss,
            reason = "film ticks stay far below 2^24, exact in an f32"
        )]
        let frame = scene.frame(tick as f32);
        renderer
            .submit(&frame, None)
            .map_err(|e| format!("{} tick {tick}: {e}", film.display()))?;
        pending.push_back((tick, frame.actors.iter().map(|a| a.shape_id).collect()));
        fold(&mut pending)?;
    }
    renderer
        .finish()
        .map_err(|e| format!("{}: finish the last frame: {e}", film.display()))?;
    fold(&mut pending)?;
    if !pending.is_empty() {
        return Err(format!(
            "{}: the renderer did not hand back every submitted frame",
            film.display()
        ));
    }
    drop(renderer);
    let name = film
        .file_name()
        .map_or_else(String::new, |n| n.to_string_lossy().into_owned());
    println!(
        "[stuntreel] shape-catalog: {name}: {} pages in {:.1} s",
        tally.pages,
        started.elapsed().as_secs_f64()
    );
    Ok(FilmResult {
        entry: FilmEntry {
            name,
            path: film.display().to_string(),
            sha256: sha256(&bytes),
            ticks,
            pages: tally.pages,
            unnamed_prop_pixel_ticks: 0,
        },
        tally,
        placed,
    })
}
