//! `stuntreel map-contacts`: which island placements each film touches, passes near or frames,
//! and the ground runs under its actors.
//!
//! The island is built once, with no camera eyes, so the scenery walk keeps every subtree and
//! no `SP_1NODE` stand-in stands in for one ([`WorldInputs::view_eyes`]). Each placement that
//! survives becomes a [`Target`]: its extent box, its collision solids, and the code-8 top boxes
//! an actor can stand on. Every film then samples its own timeline with no renderer; each tick's
//! subjects are the camera eye and every drawable actor's extent box through its world matrix.
//! `contacts.json` and four CSVs go to `--out`, `recall.csv` with `--open-models` and `open-model-score.csv` with
//! `--score-open-models`. The files hold ids, positions, sizes and counts, never a shape name, vertex or polygon, so they stay in the data root (`NOTICE.md`).

mod agreement;
mod geometry;
mod recall;
mod report;
#[cfg(test)]
mod tests;

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::Instant;

use clap::{CommandFactory as _, Parser};
use stunt_core::contracts::SodModelIr;
use stunt_core::scene::{DrawSource, collision_solids, decode_res_shapes};
use stunt_core::sod::ShadeLight;
use stunt_core::vfs::res_regions;
use stunt_core::world::{LodSpan, SceneryTree, TerrainSurface, WorldInputs, build_world};
use stunt_score::sha256;

use crate::island_features::{OpenModels, Role, read_open_models};
use crate::scene::{
    SceneSources, build_scene, read_anchor_table, read_res_files, read_scenery_file,
};
use agreement::{OpenTwins, Score};
use geometry::{
    Aabb, GROUND_M, GroundSample, Target, TickHit, candidates, cell_coordinate, contact, focal_px,
    forward, framed_px_with_focal, ground_runs,
};
use recall::{OpenModelTargets, Recall};
use report::{Document, FilmResult, FilmRow, WorldReport};

/// `map-contacts` options as clap parses them.
#[derive(Debug, Parser)]
#[command(
    bin_name = "stuntreel map-contacts",
    about = "Survey which island placements each film touches, passes near or frames"
)]
struct Args {
    /// Game tree whose RES/*.RES files hold the shapes
    #[arg(long, value_name = "DIR")]
    game: PathBuf,
    /// Directory searched first for ANCHORPT.DAT, MAP.BIN and SCENERY.scn
    #[arg(long, value_name = "DIR", value_parser = crate::scene::parse_existing_dir)]
    sidata: Option<PathBuf>,
    /// Film to survey; repeat for each film
    #[arg(long = "film", value_name = "X.FLM")]
    films: Vec<PathBuf>,
    /// UTF-8 text file of film paths, one per line, added after the --film values
    #[arg(long = "film-list", value_name = "FILE")]
    film_list: Option<PathBuf>,
    /// Directory to write contacts.json and the CSVs to
    #[arg(long, value_name = "DIR")]
    out: PathBuf,
    /// Commit recorded in the output
    #[arg(long, value_name = "SHA")]
    commit: Option<String>,
    /// Open-model island directory whose features.toml each film's contacts are replayed
    /// against, adding recall.csv; repeat to compare islands in one pass
    #[arg(long = "open-models", alias = "stand-in-island", value_name = "DIR")]
    open_models: Vec<PathBuf>,
    /// Open-model directory (`data/open`) whose models every placement and actor is scored as,
    /// adding open-model-score.csv: contact recall, kind agreement and framing
    #[arg(long, value_name = "DIR")]
    score_open_models: Option<PathBuf>,
    /// Skip the per-tick framing test, the slowest pass, leaving every framed figure at zero
    #[arg(long)]
    skip_framed: bool,
}

/// Help text for `stuntreel map-contacts`, also listed under the main `--help`.
pub(crate) fn usage() -> String {
    Args::command().render_help().to_string()
}

/// Runs `stuntreel map-contacts` with `args` (without the subcommand name).
pub(crate) fn run(args: impl IntoIterator<Item = String>) -> Result<(), String> {
    let argv = std::iter::once("stuntreel map-contacts".to_string()).chain(args);
    let args = Args::try_parse_from(argv).unwrap_or_else(|e| e.exit());
    let started = Instant::now();
    let document = build(&args)?;
    fs::create_dir_all(&args.out).map_err(|e| format!("create {}: {e}", args.out.display()))?;
    let json = serde_json::to_string_pretty(&document).map_err(|e| e.to_string())?;
    write(&args.out.join("contacts.json"), &json)?;
    write(
        &args.out.join("placements.csv"),
        &report::placements_csv(&document),
    )?;
    write(
        &args.out.join("contacts.csv"),
        &report::contacts_csv(&document),
    )?;
    write(&args.out.join("ground.csv"), &report::ground_csv(&document))?;
    write(&args.out.join("films.csv"), &report::films_csv(&document))?;
    if !args.open_models.is_empty() {
        let islands: Vec<String> = args
            .open_models
            .iter()
            .map(|dir| dir.display().to_string())
            .collect();
        write(
            &args.out.join("recall.csv"),
            &report::recall_csv(&document, &islands),
        )?;
    }
    if args.score_open_models.is_some() {
        write(
            &args.out.join("open-model-score.csv"),
            &report::score_csv(&document),
        )?;
    }
    println!(
        "[stuntreel] map-contacts: {} targets, {} placements, {} films in {:.1} s -> {}",
        document.world.targets,
        document.placements.len(),
        document.films.len(),
        started.elapsed().as_secs_f64(),
        args.out.display()
    );
    Ok(())
}

/// Writes `text` to `path`, naming it on failure.
fn write(path: &Path, text: &str) -> Result<(), String> {
    fs::write(path, text).map_err(|e| format!("write {}: {e}", path.display()))
}

/// The island once per run, and the targets every film tests.
struct Island {
    targets: Vec<Target>,
    grid: BTreeMap<(i32, i32), Vec<u32>>,
    terrain: TerrainSurface,
    world: WorldReport,
}

/// Builds the island and surveys every named film.
fn build(args: &Args) -> Result<Document, String> {
    let films = film_paths(args)?;
    if films.is_empty() {
        return Err("no film: pass --film or --film-list".to_string());
    }
    let island = load_island(args)?;
    let open_models = args
        .open_models
        .iter()
        .map(|dir| {
            crate::island_features::read_island_features(&dir.join("features.toml"))
                .map(|features| OpenModelTargets::new(&features))
        })
        .collect::<Result<Vec<_>, _>>()?;
    let scored = args
        .score_open_models
        .as_deref()
        .map(|dir| {
            read_open_models(dir, &stunt_scene::PackOrder::default())
                .map(|models| (OpenTwins::new(&island.targets, &models), models))
        })
        .transpose()?;
    let results = films
        .iter()
        .map(|film| film_pass(args, film, &island, &open_models, scored.as_ref()))
        .collect::<Vec<_>>();
    Ok(report::assemble(
        &island.targets,
        results,
        island.world,
        args.commit.clone(),
    ))
}

/// The `--film` values followed by the non-blank lines of `--film-list`.
fn film_paths(args: &Args) -> Result<Vec<PathBuf>, String> {
    let mut films = args.films.clone();
    let Some(list) = &args.film_list else {
        return Ok(films);
    };
    let text = fs::read_to_string(list).map_err(|e| format!("read {}: {e}", list.display()))?;
    for line in text.lines() {
        let line = line.trim();
        if !line.is_empty() {
            films.push(PathBuf::from(line));
        }
    }
    Ok(films)
}

/// Reads the shapes, `SIDATA` and scenery, builds the world, and makes the grid of targets.
fn load_island(args: &Args) -> Result<Island, String> {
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
    let scenery = read_scenery_file(
        args.sidata.as_deref(),
        &args.game.join("RES"),
        "SCENERY.scn",
    )?
    .ok_or_else(|| {
        format!(
            "no SCENERY.scn for {}; pass --sidata",
            args.game.join("RES").display()
        )
    })?;
    let map = read_scenery_file(args.sidata.as_deref(), &args.game.join("RES"), "MAP.BIN")?;
    let world = build_world(
        &WorldInputs {
            anchors: &anchors,
            map: map.as_deref(),
            scenery: Some(SceneryTree::Scn(&scenery)),
            view_eyes: &[],
            max_zoom: 1.0,
            lod_spans: &LodSpan::path(&[], 0, 1.0),
            scenery_detail: 1,
            anchored_shapes: &decoded.anchored,
            stand_ins: None,
            light: ShadeLight::default(),
        },
        &decoded.shapes,
    )
    .ok_or_else(|| format!("{}: the island world is empty", args.game.display()))?;

    let res_sha256 = files
        .iter()
        .map(|(path, bytes)| {
            let name = path
                .file_name()
                .map_or_else(String::new, |n| n.to_string_lossy().into_owned());
            (name, sha256(bytes))
        })
        .collect();
    let mut sidata_sha256 = BTreeMap::new();
    if let Some(bytes) = read_scenery_file(
        args.sidata.as_deref(),
        &args.game.join("RES"),
        "ANCHORPT.DAT",
    )? {
        sidata_sha256.insert("ANCHORPT.DAT".to_string(), sha256(&bytes));
    }
    if let Some(bytes) = &map {
        sidata_sha256.insert("MAP.BIN".to_string(), sha256(bytes));
    }
    sidata_sha256.insert("SCENERY.scn".to_string(), sha256(&scenery));

    let records = world.placements.records.len();
    let placements = world.placements;
    let terrain = world.terrain;
    let mut targets = Vec::new();
    let mut skipped_stand_in = 0usize;
    let mut skipped_tap = 0usize;
    let mut skipped_no_extent = 0usize;
    for (placement, record) in placements.records.iter().enumerate() {
        if record.stand_in {
            skipped_stand_in = skipped_stand_in.saturating_add(1);
            continue;
        }
        if decoded.anchored.contains_key(&record.shape) {
            skipped_tap = skipped_tap.saturating_add(1);
            continue;
        }
        let Some(extent) = decoded
            .shapes
            .get(&record.shape)
            .and_then(SodModelIr::extent)
        else {
            skipped_no_extent = skipped_no_extent.saturating_add(1);
            continue;
        };
        let index = u32::try_from(targets.len())
            .map_err(|_| "too many island placements to index".to_string())?;
        let placement = u32::try_from(placement)
            .map_err(|_| "too many island placements to index".to_string())?;
        let extent_box = Aabb::from_extent(record.position, &extent);
        let collision = placements.collision(record);
        let scale = record
            .collision
            .and_then(|index| usize::try_from(index).ok())
            .and_then(|index| placements.collision_scales.get(index))
            .copied();
        let solids = match (collision, scale) {
            (Some(collision), Some(scale)) => collision_solids(collision, scale)
                .into_iter()
                .map(|(min, max)| Aabb { min, max }.translated(record.position))
                .collect(),
            _ => Vec::new(),
        };
        let tops = collision.map_or(0, |collision| {
            let count = collision
                .records()
                .filter(|record| {
                    matches!(
                        record,
                        stunt_core::contracts::CollisionRecord::Box(box_record)
                            if box_record.code == stunt_core::contracts::BoxCode::Top
                    )
                })
                .count();
            u32::try_from(count).unwrap_or(u32::MAX)
        });
        targets.push(Target {
            index,
            placement,
            shape: record.shape,
            node: record.node.0,
            position: record.position,
            extent: extent_box,
            solids,
            tops,
            centre: extent_box.centre(),
            radius: extent_box.half_diagonal(),
        });
    }

    let mut grid: BTreeMap<(i32, i32), Vec<u32>> = BTreeMap::new();
    for target in &targets {
        let [min_x, _, min_z] = target.extent.min;
        let [max_x, _, max_z] = target.extent.max;
        let min_cell_x = cell_coordinate(min_x - geometry::NEAR_M);
        let max_cell_x = cell_coordinate(max_x + geometry::NEAR_M);
        let min_cell_z = cell_coordinate(min_z - geometry::NEAR_M);
        let max_cell_z = cell_coordinate(max_z + geometry::NEAR_M);
        for cell_x in min_cell_x..=max_cell_x {
            for cell_z in min_cell_z..=max_cell_z {
                grid.entry((cell_x, cell_z)).or_default().push(target.index);
            }
        }
    }

    Ok(Island {
        world: WorldReport {
            records,
            targets: targets.len(),
            skipped_stand_in,
            skipped_tap,
            skipped_no_extent,
            sidata_sha256,
            res_sha256,
        },
        targets,
        grid,
        terrain,
    })
}

/// One subject of one tick: the camera, or a drawable actor.
struct Subject {
    /// The actor slot, or `None` for the camera.
    slot: Option<u32>,
    /// The origin in `[I1]` metres.
    origin: [f32; 3],
    /// Its axis-aligned box.
    bounds: Aabb,
    /// Its box drawn as its open model under `--score-open-models`, else `bounds`.
    ours: Aabb,
}

/// Surveys one film, recording a failure instead of stopping the run.
fn film_pass(
    args: &Args,
    film: &Path,
    island: &Island,
    open_models: &[OpenModelTargets],
    scored: Option<&(OpenTwins, OpenModels)>,
) -> FilmResult {
    let name = film.file_name().map_or_else(
        || film.display().to_string(),
        |name| name.to_string_lossy().into_owned(),
    );
    let path = film.display().to_string();
    let bytes = match fs::read(film) {
        Ok(bytes) => bytes,
        Err(error) => {
            return FilmResult::failed(
                name,
                path,
                String::new(),
                format!("read {}: {error}", film.display()),
            );
        }
    };
    let sha = sha256(&bytes);
    let mut scene = match build_scene(&SceneSources {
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
    }) {
        Ok(scene) => scene,
        Err(error) => return FilmResult::failed(name, path, sha, error),
    };
    scene.release_world_mesh();
    let ticks = scene.timeline().total_ticks();
    let mut rows: BTreeMap<u32, FilmRow> = BTreeMap::new();
    let mut frames = vec![geometry::FrameState::default(); island.targets.len()];
    let mut ground_samples: BTreeMap<Option<u32>, Vec<GroundSample>> = BTreeMap::new();
    let mut point_ticks = 0u64;
    let mut recall = vec![Recall::default(); open_models.len()];
    let mut score = scored.map(|_| Score::default());

    for tick in 0..ticks {
        #[expect(
            clippy::cast_precision_loss,
            reason = "film ticks stay far below 2^24, exact in an f32"
        )]
        let tick_f = tick as f32;
        let Some(record) = scene.timeline().sample(tick_f) else {
            continue;
        };
        let frame = scene.frame(tick_f);
        let view = frame.view;
        let mut subjects: Vec<Subject> = Vec::with_capacity(record.actors.len().saturating_add(1));
        subjects.push(Subject {
            slot: None,
            origin: view.eye,
            bounds: Aabb::point(view.eye),
            ours: Aabb::point(view.eye),
        });
        for actor in &record.actors {
            if actor.shape_id == 0 {
                continue;
            }
            let drawn = frame
                .actors
                .iter()
                .find(|draw| draw.source == DrawSource::Actor(actor.actor_id));
            let bounds = drawn.and_then(|draw| {
                scene.shape_extent(draw.shape_id).map(|extent| {
                    Aabb::from_extent([0.0; 3], &extent).transformed(&draw.world_matrix)
                })
            });
            let bounds = if let Some(bounds) = bounds {
                bounds
            } else {
                point_ticks = point_ticks.saturating_add(1);
                Aabb::point(actor.position_meters)
            };
            let ours = scored
                .zip(drawn)
                .and_then(|((_, models), draw)| {
                    open_actor_box(models, draw.shape_id, &draw.world_matrix)
                })
                .unwrap_or(bounds);
            subjects.push(Subject {
                slot: Some(actor.actor_id),
                origin: actor.position_meters,
                bounds,
                ours,
            });
        }

        let mut tick_hits: BTreeMap<u32, TickHit> = BTreeMap::new();
        for subject in &subjects {
            // `None` until the subject touches a placement, then whether any it touches is solid.
            let mut retail: Option<bool> = None;
            let mut game_kinds: BTreeMap<u32, geometry::Kind> = BTreeMap::new();
            for index in candidates(&island.grid, subject.bounds) {
                let Some(target) = usize::try_from(index)
                    .ok()
                    .and_then(|index| island.targets.get(index))
                else {
                    continue;
                };
                if let Some(hit) = contact(subject.bounds, target) {
                    if hit.kind != geometry::Kind::Near {
                        let [_, height, _] = target.extent.size();
                        let solid = height >= geometry::FLAT_M;
                        retail = Some(retail.unwrap_or(false) || solid);
                    }
                    game_kinds.insert(index, hit.kind);
                    tick_hits.entry(index).or_default().add(subject.slot, hit);
                }
            }
            if let (Some(score), Some((twins, _))) = (score.as_mut(), scored) {
                let mut ours: BTreeMap<u32, geometry::Kind> = BTreeMap::new();
                for position in candidates(&twins.grid, subject.ours) {
                    let Some(twin) = usize::try_from(position)
                        .ok()
                        .and_then(|position| twins.targets.get(position))
                    else {
                        continue;
                    };
                    if let Some(hit) = contact(subject.ours, twin) {
                        let kind = ours.entry(twin.index).or_insert(hit.kind);
                        *kind = (*kind).max(hit.kind);
                    }
                }
                score.add_subject(&game_kinds, &ours);
            }
            for (recall, open_model) in recall.iter_mut().zip(open_models) {
                recall.add(retail, open_model, subject.bounds);
            }
        }
        for (index, hit) in tick_hits {
            if hit.kind.is_some() {
                rows.entry(index)
                    .or_insert_with(|| FilmRow::new(index))
                    .record_hit(tick, &hit);
            }
        }

        for subject in &subjects {
            let [x, y, z] = subject.origin;
            let plane = island.terrain.plane_near(x, z, y);
            let ground_y = plane.map_or(0.0, |plane| plane.height_at(x, z));
            let [_, min_y, _] = subject.bounds.min;
            let clearance = min_y - ground_y;
            if clearance <= GROUND_M {
                ground_samples
                    .entry(subject.slot)
                    .or_default()
                    .push(GroundSample {
                        tick,
                        origin: subject.origin,
                        ground_y,
                        on_map: plane.is_some(),
                        clearance,
                    });
            }
        }

        if args.skip_framed {
            continue;
        }
        if let Some(direction) = forward(view.eye, view.target) {
            let focal = focal_px(view.fov_degrees);
            let mut game_framed = std::collections::BTreeSet::new();
            for (index, target) in island.targets.iter().enumerate() {
                let Some(px) =
                    framed_px_with_focal(view.eye, direction, focal, target.centre, target.radius)
                else {
                    continue;
                };
                game_framed.insert(target.index);
                if let Some(state) = frames.get_mut(index) {
                    state.observe(tick, px);
                }
            }
            if let (Some(score), Some((twins, _))) = (score.as_mut(), scored) {
                let ours = agreement::framed(view.eye, direction, focal, &twins.targets);
                score.add_framing(&game_framed, &ours);
            }
        }
    }

    for (index, state) in frames.iter().enumerate() {
        if state.framed_ticks == 0 {
            continue;
        }
        let Ok(index) = u32::try_from(index) else {
            continue;
        };
        rows.entry(index)
            .or_insert_with(|| FilmRow::new(index))
            .merge_frame(state);
    }
    rows.retain(|_, row| row.is_written());
    FilmResult {
        name,
        path,
        sha256: sha,
        ticks,
        error: None,
        point_ticks,
        rows,
        ground: ground_runs(&ground_samples),
        recall,
        score: score.map(|mut score| {
            score.finish();
            score
        }),
    }
}

/// The open-model box of an actor of `shape_id` drawn by the game scene's `world_matrix`.
/// That matrix already takes the shape's lift out (`lifted`), so the box that holds the lift,
/// the scenery one, lands where the game's box does.
pub(crate) fn open_actor_box(
    models: &OpenModels,
    shape_id: u16,
    world_matrix: &[f32; 16],
) -> Option<Aabb> {
    models.lookup(shape_id, Role::Scenery).map(|m| {
        Aabb {
            min: m.min,
            max: m.max,
        }
        .transformed(world_matrix)
    })
}
