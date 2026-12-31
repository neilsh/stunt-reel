#![allow(
    clippy::print_stdout,
    clippy::print_stderr,
    reason = "a command-line tool reports to its terminal"
)]

//! `StuntReel` Modern CLI & Presentation Engine (`stuntreel`).
//!
//! The CLI parses arguments, locates input files ([`scene`]), owns the winit window, and
//! writes outputs (PNG, ffmpeg video, the `parity` subcommand). `sod-census` reports the corpus
//! models that stop on an unimplemented `.SOD` opcode; `shape-views` draws orthographic
//! views of an archive's shapes with a geometry-hash manifest; `shape-catalog` catalogs every
//! stock shape of a game tree with what each film shows of it; `map-contacts` surveys which
//! island placements each film touches, passes near or frames and the ground runs under its
//! actors; `link` records a film's `.ALL` as a manifest and rebuilds it; `set` prints and edits
//! a `.SET`; `palette-nearest` looks up a colour's
//! nearest classic palette entry in the model snap range. Every film-to-frame
//! decision goes through [`stunt_core::scene::FilmScene`] and
//! [`stunt_render::Renderer`], the same path for headless and windowed playback.
//!
//! Complies with Architectural Invariants:
//! - `[I1]` Right-handed metric coordinate basis (+X Right, +Y Up, -Z Forward).
//! - `[I3]` VGA Mode 13h flat-shaded presentation via 256x32 palette LUT.
//! - `[I5]` Dual-pipeline hardware depth bias pass for coplanar decals.
//! - `[I6]` 4:3 physical aspect ratio: the Mode 13h look letterboxes to 4:3; the viewer looks
//!   widen a wider page's view (Hor+).

mod assets;
mod audio;
mod cad_export;
mod config;
mod detail_window;
mod export;
mod film_catalogue;
mod film_shapes;
mod film_slots;
mod headless;
mod island_features;
mod link;
mod map_contacts;
mod memory_report;
mod model_sizes;
mod music_wav;
mod page_slot;
mod palette_nearest;
mod parity;
mod playback;
mod scene;
mod script;
mod set_cmd;
mod shape_boxes;
mod shape_catalog;
mod shape_views;
mod sod_census;
mod sod_trace;
mod sound_catalogue;
mod sound_pages;
mod stdout_panic;
#[cfg(test)]
mod test_support;
mod timing_report;
mod video_sound;
mod wav;
mod window;
mod workers;
mod xmidi_catalogue;

use std::env;
use std::process::ExitCode;

use config::CliConfig;
use scene::{SceneSources, attach_label_font, build_timed_scene, build_windowed_scene};
use stunt_render::Explosions;
use winit::event_loop::{ControlFlow, EventLoop};

/// The exit code of a subcommand that reported its error as `[stuntreel error] {e}`:
/// [`ExitCode::SUCCESS`] when it ran, [`ExitCode::FAILURE`] when it did not.
fn report<E: std::fmt::Display>(result: Result<(), E>) -> ExitCode {
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("[stuntreel error] {e}");
            ExitCode::FAILURE
        }
    }
}

/// [`report`] for `link`, whose failures carry their own process exit codes (see
/// `link::LinkFailure::exit_code`).
fn report_link(result: Result<(), link::LinkFailure>) -> ExitCode {
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("[stuntreel error] {e}");
            ExitCode::from(u8::try_from(e.exit_code()).unwrap_or(1))
        }
    }
}

/// Runs the subcommand `subcommand` on `args` (the arguments after it), or `None`
/// when `subcommand` names none of them and the playback path below takes over.
fn dispatch(subcommand: Option<&str>, args: impl Iterator<Item = String>) -> Option<ExitCode> {
    let code = match subcommand {
        Some("parity") => report(parity::run(args)),
        Some("sod-census") => report(sod_census::run(args)),
        Some("film-catalogue") => report(film_catalogue::run(args)),
        Some("xmidi-catalogue") => report(xmidi_catalogue::run(args)),
        Some("sound-catalogue") => report(sound_catalogue::run(args)),
        Some("music-wav") => report(music_wav::run(args)),
        Some("film-shapes") => report(film_shapes::run(args)),
        Some("film-slots") => report(film_slots::run(args)),
        Some("set") => report(set_cmd::run(args)),
        Some("script") => script::run(args),
        Some("sod-trace") => report(sod_trace::run(args)),
        Some("link") => report_link(link::run(args)),
        Some("shape-views") => report(shape_views::run(args)),
        Some("map-contacts") => report(map_contacts::run(args)),
        Some("shape-boxes") => report(shape_boxes::run(args)),
        Some("palette-nearest") => {
            palette_nearest::run(args);
            ExitCode::SUCCESS
        }
        Some("shape-catalog") => report(shape_catalog::run(args)),
        Some("export-gltf") => report(export::run(args)),
        Some("cad-export") => report(cad_export::run(args)),
        Some("model-sizes") => report(model_sizes::run(args)),
        _ => return None,
    };
    Some(code)
}

fn main() -> ExitCode {
    stdout_panic::run(run)
}

fn run() -> ExitCode {
    let mut subcommand_args = env::args().skip(1);
    if let Some(code) = dispatch(subcommand_args.next().as_deref(), subcommand_args) {
        return code;
    }

    let config = CliConfig::parse().unwrap_or_else(|e| e.exit());

    if config.workers > 1 && config.shard.is_none() {
        let args: Vec<_> = env::args_os().skip(1).collect();
        return report(workers::run(&config, &args));
    }

    // A film with no archive, game tree or model, or one under `--force-open-models`, plays on
    // the kit island with open models (issues #1928, #3730): `--player`'s, else the kit's found in the data root.
    let kit_player = (config.flm_path.is_some()
        && (config.all_path.is_none() || config.force_open_models)
        && config.game_dir.is_none()
        && config.sod_path.is_none())
    .then(|| {
        config
            .player_path
            .clone()
            .or_else(island_features::find_kit_player)
    })
    .flatten();
    if config.force_open_models && kit_player.is_none() {
        eprintln!(
            "[stuntreel error] --force-open-models needs the playone-dist kit; fetch it with \
             `mise run public-assets -- fetch` or name its PLAYONE.EXE with --player"
        );
        return ExitCode::FAILURE;
    }
    let mut config = config;
    if config.packs.is_some() && config.open_models.is_none() && kit_player.is_none() {
        eprintln!("[stuntreel warning] --packs is not used: the film draws no open models");
    }
    if kit_player.is_none() && config.open_models.is_some() && config.player_path.is_some() {
        eprintln!(
            "[stuntreel warning] --player is not used: --open-models with an archive or game tree \
             plays on the features.toml island"
        );
    }
    if kit_player.is_some() && !config.clear_index_named {
        config.clear_index = 233;
    }
    let open_models_dir = config
        .open_models
        .clone()
        .or_else(|| kit_player.is_some().then(|| "data/open".into()));
    let open_model = match open_models_dir.as_deref() {
        None => None,
        Some(dir) => {
            let dir = if dir == std::path::Path::new("data/open") {
                island_features::default_dir()
            } else {
                dir.to_path_buf()
            };
            match island_features::read_open_models(&dir, &config.packs.clone().unwrap_or_default())
            {
                Ok(models) => Some(models),
                Err(e) => {
                    eprintln!("[stuntreel error] open models: {e}");
                    return ExitCode::FAILURE;
                }
            }
        }
    };
    if let Some(dir) = &config.sidata_dir
        && let Err(e) = scene::existing_dir(dir)
    {
        eprintln!("[stuntreel error] --sidata {e}");
        return ExitCode::FAILURE;
    }
    let sources = SceneSources {
        open_models: open_model.as_ref(),
        flm: config.flm_path.as_deref(),
        all: config.all_path.as_deref(),
        game: config.game_dir.as_deref(),
        sod: config.sod_path.as_deref(),
        sidata: config.sidata_dir.as_deref(),
        font: config.font_path.as_deref(),
        player: kit_player.as_deref().or(config.player_path.as_deref()),
        kit_layout: kit_player.is_some(),
        max_ticks: config.max_ticks,
        // With window worlds the scene's own world is never drawn, so it is built at
        // `PLAYONE`'s detail, as the web player would open it.
        scenery_detail: if config.detail_window.is_some() {
            1
        } else {
            config.scenery_detail
        },
        paint_actors: config.paint_actors,
        close_seams: config.close_seams,
    };
    let built = match config.detail_window {
        None => build_timed_scene(&sources).map(|(scene, film, times)| (scene, film, times, None)),
        Some(_) => build_windowed_scene(&sources, config.scenery_detail),
    };
    let (mut scene, film, scene_times, detail_files) = match built {
        Ok(built) => built,
        Err(e) => {
            eprintln!("[stuntreel error] {e}");
            return ExitCode::FAILURE;
        }
    };
    if config.labels {
        scene = attach_label_font(scene, &sources);
    }
    // The dust reads the explosions too, so `--explosions cels` still raises it.
    if config.effects.explosions != Explosions::Cels || config.effects.dust {
        scene = scene.with_blasts();
    }
    if config.effects.smoke != stunt_render::Smoke::Cels {
        scene = scene.with_smoke();
    }
    if config.effects.dust {
        scene = scene.with_impacts();
    }

    if config.headless {
        let detail = config.detail_window.and_then(|min_ticks| {
            detail_files.map(|files| {
                detail_window::DetailRender::new(
                    &scene,
                    files,
                    min_ticks,
                    config.scenery_detail,
                    config.report_timing,
                )
            })
        });
        return report(headless::run_headless(
            &config,
            &mut scene,
            film,
            scene_times,
            detail,
        ));
    }

    let event_loop = match EventLoop::new() {
        Ok(el) => el,
        Err(e) => {
            eprintln!("[stuntreel] Failed to create event loop: {e}");
            return ExitCode::FAILURE;
        }
    };
    event_loop.set_control_flow(ControlFlow::Poll);

    let mut app = window::WindowApp::new(config, scene);
    match event_loop.run_app(&mut app) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("[stuntreel] Application error: {e}");
            ExitCode::FAILURE
        }
    }
}
