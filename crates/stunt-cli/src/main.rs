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
//! a `.SET`. Every film-to-frame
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
mod config;
mod export;
mod film_shapes;
mod film_slots;
mod headless;
mod island_features;
mod link;
mod map_contacts;
mod memory_report;
mod page_slot;
mod parity;
mod playback;
mod scene;
mod set_cmd;
mod shape_boxes;
mod shape_catalog;
mod shape_views;
mod sod_census;
mod sod_trace;
#[cfg(test)]
mod test_support;
mod timing_report;
mod window;
mod workers;

use std::env;

use config::CliConfig;
use scene::{SceneSources, attach_label_font, build_timed_scene};
use stunt_render::Explosions;
use winit::event_loop::{ControlFlow, EventLoop};

fn main() {
    let mut subcommand_args = env::args().skip(1);
    match subcommand_args.next().as_deref() {
        Some("parity") => {
            if let Err(e) = parity::run(subcommand_args) {
                eprintln!("[stuntreel error] {e}");
                std::process::exit(1);
            }
            return;
        }
        Some("sod-census") => {
            if let Err(e) = sod_census::run(subcommand_args) {
                eprintln!("[stuntreel error] {e}");
                std::process::exit(1);
            }
            return;
        }
        Some("film-shapes") => {
            if let Err(e) = film_shapes::run(subcommand_args) {
                eprintln!("[stuntreel error] {e}");
                std::process::exit(1);
            }
            return;
        }
        Some("film-slots") => {
            if let Err(e) = film_slots::run(subcommand_args) {
                eprintln!("[stuntreel error] {e}");
                std::process::exit(1);
            }
            return;
        }
        Some("set") => {
            if let Err(e) = set_cmd::run(subcommand_args) {
                eprintln!("[stuntreel error] {e}");
                std::process::exit(1);
            }
            return;
        }
        Some("sod-trace") => {
            if let Err(e) = sod_trace::run(subcommand_args) {
                eprintln!("[stuntreel error] {e}");
                std::process::exit(1);
            }
            return;
        }
        Some("link") => {
            if let Err(e) = link::run(subcommand_args) {
                eprintln!("[stuntreel error] {e}");
                std::process::exit(e.exit_code());
            }
            return;
        }
        Some("shape-views") => {
            if let Err(e) = shape_views::run(subcommand_args) {
                eprintln!("[stuntreel error] {e}");
                std::process::exit(1);
            }
            return;
        }
        Some("map-contacts") => {
            if let Err(e) = map_contacts::run(subcommand_args) {
                eprintln!("[stuntreel error] {e}");
                std::process::exit(1);
            }
            return;
        }
        Some("shape-boxes") => {
            if let Err(e) = shape_boxes::run(subcommand_args) {
                eprintln!("[stuntreel error] {e}");
                std::process::exit(1);
            }
            return;
        }
        Some("shape-catalog") => {
            if let Err(e) = shape_catalog::run(subcommand_args) {
                eprintln!("[stuntreel error] {e}");
                std::process::exit(1);
            }
            return;
        }
        Some("export-gltf") => {
            if let Err(e) = export::run(subcommand_args) {
                eprintln!("[stuntreel error] {e}");
                std::process::exit(1);
            }
            return;
        }
        _ => {}
    }

    let config = CliConfig::parse().unwrap_or_else(|e| e.exit());

    if config.workers > 1 && config.shard.is_none() {
        let args: Vec<_> = env::args_os().skip(1).collect();
        if let Err(e) = workers::run(&config, &args) {
            eprintln!("[stuntreel error] {e}");
            std::process::exit(1);
        }
        return;
    }

    // A film with no archive, game tree or model plays on the kit island with open models
    // (issue #1928): `--player`'s, else the kit's found in the data root.
    let kit_player = (config.flm_path.is_some()
        && config.all_path.is_none()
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
        std::process::exit(1);
    }
    let mut config = config;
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
    let open_model = open_models_dir.as_deref().map(|dir| {
        let dir = if dir == std::path::Path::new("data/open") {
            island_features::default_dir()
        } else {
            dir.to_path_buf()
        };
        island_features::read_open_models(&dir).unwrap_or_else(|e| {
            eprintln!("[stuntreel error] open models: {e}");
            std::process::exit(1);
        })
    });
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
        scenery_detail: config.scenery_detail,
        paint_actors: config.paint_actors,
    };
    let (mut scene, film, scene_times) = match build_timed_scene(&sources) {
        Ok(built) => built,
        Err(e) => {
            eprintln!("[stuntreel error] {e}");
            std::process::exit(1);
        }
    };
    if config.labels {
        scene = attach_label_font(scene, &sources);
    }
    if config.effects.explosions != Explosions::Cels {
        scene = scene.with_blasts();
    }
    if config.effects.smoke != stunt_render::Smoke::Cels {
        scene = scene.with_smoke();
    }
    if config.effects.dust != stunt_render::Dust::None {
        scene = scene.with_impacts();
    }
    if let Some(at) = env::var_os("DBG_GROUND") {
        let v: Vec<f32> = at.to_string_lossy().split(',').filter_map(|t| t.parse().ok()).collect();
        if let (Some(w), [x, z]) = (scene.world(), v.as_slice()) {
            println!("{:?} {:?}", w.ground_colours(*x, *z, 0.0), w.cover_colour(*x, *z, 0.0));
        }
        return;
    }
    if env::var_os("DBG_IMPACTS").is_some() {
        // #2255 prototype census: the guessed ground impacts, as CSV.
        println!("tick,slot,shape,radius,clearance,x,y,z,fall_mps,change_mps,speed_after_mps");
        for i in scene.impacts().all() {
            let speed = |v: [f32; 3]| (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
            println!(
                "{},{},0x{:04X},{:.2},{:.2},{:.1},{:.1},{:.1},{:.1},{:.1},{:.1}",
                i.tick,
                i.slot,
                i.shape,
                i.radius,
                i.clearance,
                i.at[0],
                i.at[1],
                i.at[2],
                -i.before[1],
                i.change(),
                speed(i.after)
            );
        }
        return;
    }

    if config.headless {
        if let Err(e) = headless::run_headless(&config, &mut scene, film, scene_times) {
            eprintln!("[stuntreel error] {e}");
            std::process::exit(1);
        }
        return;
    }

    let event_loop = match EventLoop::new() {
        Ok(el) => el,
        Err(e) => {
            eprintln!("[stuntreel] Failed to create event loop: {e}");
            std::process::exit(1);
        }
    };
    event_loop.set_control_flow(ControlFlow::Poll);

    let mut app = window::WindowApp::new(config, scene);
    if let Err(e) = event_loop.run_app(&mut app) {
        eprintln!("[stuntreel] Application error: {e}");
        std::process::exit(1);
    }
}
