//! Every corpus film exports, checks and builds again, and looks much as it did.

#![allow(
    clippy::cast_precision_loss,
    clippy::panic,
    clippy::print_stderr,
    clippy::disallowed_methods,
    clippy::disallowed_types,
    reason = "a test of the corpus reads its files, times them and reports; ticks are small"
)]

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::Instant;

use glam::DVec3;
use stunt_core::contracts::trajectory::{ActorTransform, CameraTransform};
use stunt_core::flm::{FilmTimeline, FlmDocument, SIF_ANIMATES};
use stunt_script::{Severity, build, check, export, load, to_toml};

use super::names;

/// Films that are expected not to export, each with its reason.
const REFUSED: &[(&str, &str)] = &[("SR71FLM.FLM", "cut short (flm.md § 2.3)")];
/// The most a vault film's median on-screen position error may be, in pixels of 320.
const VAULT_PIXELS: f64 = 2.5;

fn collect(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect(&path, out);
        } else if path
            .extension()
            .is_some_and(|e| e.eq_ignore_ascii_case("flm"))
        {
            out.push(path);
        }
    }
}

/// Whether a film is one the game or its demo came with.
fn is_games_vault(name: &str) -> bool {
    let name = name.replace('\\', "/").to_ascii_lowercase();
    name.starts_with("stuntisl/vault/") || name.starts_with("stisldem/vault/")
}

fn vector(v: [f32; 3]) -> DVec3 {
    DVec3::from_array(v.map(f64::from))
}

/// Where `point` falls on a 320 by 200 screen of 4:3, `None` off it.
fn pixel(camera: &CameraTransform, point: DVec3) -> Option<[f64; 2]> {
    let eye = vector(camera.eye);
    let ahead = (vector(camera.target) - eye).normalize_or_zero();
    let level = ahead.cross(DVec3::Y).normalize_or_zero();
    let up = level.cross(ahead);
    let (s, c) = f64::from(camera.roll_radians).sin_cos();
    let (right, up) = (level * c + up * s, up * c - level * s);
    let to = point - eye;
    let depth = to.dot(ahead);
    if depth <= 1.0 {
        return None;
    }
    let fov = f64::from(camera.lens_fov_degrees(camera.fov_degrees)).to_radians();
    let focal = 100.0 / (fov / 2.0).tan();
    let at = [
        focal * 1.2 * to.dot(right) / depth,
        focal * to.dot(up) / depth,
    ];
    (at[0].abs() <= 160.0 && at[1].abs() <= 100.0).then_some(at)
}

/// Whether an actor is one a script holds.
fn held(a: &ActorTransform) -> bool {
    a.shape_id != 0
        && a.shape_id != 0x101
        && !(0x105..=0x10C).contains(&a.shape_id)
        && a.state_mask & u16::from(SIF_ANIMATES) == 0
        && !a.view
}

fn median(mut values: Vec<f64>) -> f64 {
    values.sort_by(f64::total_cmp);
    values.get(values.len() / 2).copied().unwrap_or(0.0)
}

struct Row {
    name: String,
    ticks: u32,
    scenes: usize,
    bytes: usize,
    pixels: f64,
    seen: usize,
    missing: usize,
    camera: f64,
    seconds: f64,
}

fn round_trip(path: &Path) -> Result<Row, String> {
    let started = Instant::now();
    let bytes = fs::read(path).map_err(|e| e.to_string())?;
    let film = FlmDocument::from_bytes(&bytes).map_err(|e| format!("read: {e}"))?;
    let exported = export(&film, &names(), "t").map_err(|e| format!("export: {e}"))?;
    let text = to_toml(&exported.script, &exported.notes);
    let script = load(&text).map_err(|e| format!("load: {e}"))?;
    if script != exported.script {
        return Err("the text reads back as another script".to_owned());
    }
    let errors: Vec<String> = check(&script, &names())
        .into_iter()
        .filter(|p| p.severity == Severity::Error)
        .map(|p| p.to_string())
        .collect();
    if let Some(first) = errors.first() {
        return Err(format!("check: {} errors, first {first}", errors.len()));
    }
    let rebuilt = build(&script).map_err(|e| match e {
        stunt_script::BuildError::Problems(p) => format!(
            "build: {}",
            p.first().map_or_else(String::new, ToString::to_string)
        ),
        e @ stunt_script::BuildError::Film(_) => format!("build: {e}"),
    })?;
    let seconds = started.elapsed().as_secs_f64();
    let rebuilt = rebuilt.to_bytes().map_err(|e| format!("encode: {e}"))?;
    let before = FilmTimeline::from_bytes(&bytes).map_err(|e| format!("play: {e}"))?;
    let after = FilmTimeline::from_bytes(&rebuilt).map_err(|e| format!("play again: {e}"))?;
    if let Some(reason) = after.stop_reason() {
        return Err(format!("play again: {reason}"));
    }
    if after.total_ticks() != before.total_ticks().max(1) {
        return Err(format!(
            "{} ticks, not {}",
            after.total_ticks(),
            before.total_ticks()
        ));
    }
    let (mut pixels, mut camera) = (Vec::new(), Vec::new());
    let (mut seen, mut missing) = (0, 0);
    let slices = before.slices();
    for (i, slice) in slices.iter().enumerate() {
        // The last slice of a tick is what shows at it.
        if slices.get(i + 1).is_some_and(|n| n.tick == slice.tick) {
            continue;
        }
        let original = &slice.record;
        if original.camera.view_bam.is_none() {
            continue;
        }
        let Some(again) = after.sample(slice.tick as f32) else {
            continue;
        };
        camera.push(vector(original.camera.eye).distance(vector(again.camera.eye)));
        let mut taken = BTreeSet::new();
        for actor in original.actors.iter().filter(|a| held(a)) {
            let at = vector(actor.position_meters);
            let Some(from) = pixel(&original.camera, at) else {
                continue;
            };
            seen += 1;
            let nearest = again
                .actors
                .iter()
                .enumerate()
                .filter(|(k, o)| o.shape_id == actor.shape_id && !taken.contains(k))
                .map(|(k, o)| (vector(o.position_meters).distance(at), k, o))
                .min_by(|a, b| a.0.total_cmp(&b.0));
            let Some((_, k, other)) = nearest else {
                missing += 1;
                continue;
            };
            taken.insert(k);
            // Seen by the rebuilt film's own camera, as it is on the screen.
            let p = vector(other.position_meters);
            let off = pixel(&again.camera, p)
                .map_or(320.0, |to| (to[0] - from[0]).hypot(to[1] - from[1]));
            pixels.push(off);
        }
    }
    Ok(Row {
        name: String::new(),
        ticks: before.total_ticks(),
        scenes: script.order.len(),
        bytes: text.len(),
        pixels: median(pixels),
        seen,
        missing,
        camera: median(camera),
        seconds,
    })
}

#[test]
#[ignore = "requires the game files in corpus/"]
fn corpus_films_export_and_build_again() {
    let root = std::env::var_os("STUNT_CORPUS").map_or_else(
        || {
            std::env::var_os("CARGO_MANIFEST_DIR")
                .map_or_else(PathBuf::new, PathBuf::from)
                .join("../../corpus")
        },
        PathBuf::from,
    );
    let mut paths = Vec::new();
    collect(&root, &mut paths);
    paths.sort();
    assert!(!paths.is_empty(), "no .FLM under {}", root.display());
    let (mut rows, mut failed) = (Vec::new(), Vec::new());
    // A few hundred films take minutes one at a time in a debug build.
    let workers = std::thread::available_parallelism().map_or(1, std::num::NonZero::get);
    let results: Vec<(&PathBuf, Result<Row, String>)> = std::thread::scope(|scope| {
        let mut handles = Vec::with_capacity(workers);
        for k in 0..workers {
            let paths = &paths;
            handles.push(scope.spawn(move || {
                paths
                    .iter()
                    .skip(k)
                    .step_by(workers)
                    .map(|path| (path, round_trip(path)))
                    .collect::<Vec<_>>()
            }));
        }
        handles
            .into_iter()
            .flat_map(|h| h.join().expect("a worker"))
            .collect()
    });
    for (path, result) in results {
        let name = path.file_name().unwrap_or_default().to_string_lossy();
        match result {
            Ok(row) => {
                let shown = path.strip_prefix(&root).unwrap_or(path);
                rows.push(Row {
                    name: shown.display().to_string(),
                    ..row
                });
            }
            Err(e) => {
                if !REFUSED
                    .iter()
                    .any(|(film, _)| name.eq_ignore_ascii_case(film))
                {
                    failed.push(format!("{}: {e}", path.display()));
                }
            }
        }
    }
    rows.sort_by(|a, b| a.name.cmp(&b.name));
    failed.sort();
    eprintln!(
        "| film | ticks | scenes | script KB | median px | actors seen | missing | \
         median camera m | seconds |"
    );
    eprintln!("| --- | --: | --: | --: | --: | --: | --: | --: | --: |");
    for r in &rows {
        eprintln!(
            "| {} | {} | {} | {:.1} | {:.2} | {} | {} | {:.2} | {:.2} |",
            r.name,
            r.ticks,
            r.scenes,
            r.bytes as f64 / 1024.0,
            r.pixels,
            r.seen,
            r.missing,
            r.camera,
            r.seconds
        );
    }
    let slowest = rows.iter().max_by(|a, b| a.seconds.total_cmp(&b.seconds));
    if let Some(r) = slowest {
        eprintln!("slowest: {} at {:.2} s", r.name, r.seconds);
    }
    assert!(failed.is_empty(), "{failed:#?}");
    let far: Vec<String> = rows
        .iter()
        .filter(|r| is_games_vault(&r.name) && r.pixels > VAULT_PIXELS)
        .map(|r| format!("{}: {:.2} px", r.name, r.pixels))
        .collect();
    assert!(
        far.is_empty(),
        "vault films past {VAULT_PIXELS} px: {far:#?}"
    );
}
