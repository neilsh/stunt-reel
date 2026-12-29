//! `stuntreel script check`, `build`, `export` and `list` against the committed open models.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use super::workers_test::{stuntreel, workspace_root};

fn script(args: &[&str]) -> Output {
    Command::new(stuntreel())
        .current_dir(workspace_root())
        .arg("script")
        .args(args)
        .output()
        .expect("run stuntreel script")
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8(bytes.to_vec()).expect("UTF-8 output")
}

const EXAMPLE: &str = "tests/fixtures/film_script_barn_run.toml";

/// A scratch path of this test run.
fn scratch(name: &str) -> PathBuf {
    std::env::temp_dir().join(format!("stunt-reel-script-{}-{name}", std::process::id()))
}

/// The example with `from` replaced, written to a scratch file.
fn edited(name: &str, from: &str, to: &str) -> PathBuf {
    let example = fs::read_to_string(workspace_root().join(EXAMPLE)).expect("example");
    assert!(example.contains(from), "{from:?} is in the example");
    let path = scratch(&format!("{name}.toml"));
    fs::write(&path, example.replace(from, to)).expect("write script");
    path
}

fn check_edited(name: &str, from: &str, to: &str) -> Output {
    let path = edited(name, from, to);
    let output = script(&["check", path.to_str().expect("UTF-8 path")]);
    drop(fs::remove_file(path));
    output
}

fn build_into(input: &str, output: &Path) -> Output {
    script(&["build", input, "-o", output.to_str().expect("UTF-8 path")])
}

#[test]
fn the_example_checks_with_its_one_warning() {
    let output = script(&["check", EXAMPLE]);
    assert!(output.status.success(), "{}", text(&output.stderr));
    assert_eq!(text(&output.stdout), "");
    assert_eq!(
        text(&output.stderr),
        "warning: scene attack, camera wide: truck is not there from hit (5.5 s) to 8 s of its shot\n"
    );
}

#[test]
fn an_error_fails() {
    let output = check_edited("error", "watch = \"truck\"", "watch = \"cammel\"");
    assert_eq!(output.status.code(), Some(1));
    assert!(
        text(&output.stderr)
            .contains("error: scene attack, camera wide, watch: no actor called \"cammel\"\n"),
        "{}",
        text(&output.stderr)
    );
}

#[test]
fn a_load_error_is_reported_alone() {
    let output = check_edited("load", "zoom = 1.2", "zom = 1.2");
    assert_eq!(output.status.code(), Some(1));
    let stderr = text(&output.stderr);
    assert!(
        stderr.starts_with("error: line ") && stderr.lines().count() == 1,
        "{stderr}"
    );
}

#[test]
fn models_are_listed_with_sizes() {
    let output = script(&["list", "models"]);
    assert!(output.status.success(), "{}", text(&output.stderr));
    let out = text(&output.stdout);
    assert!(
        out.contains("\n0x7F19  Sopwith Camel  2.8 x 0.9 x 2 m\n"),
        "no camel line"
    );
}

#[test]
fn sounds_are_listed_with_names() {
    let output = script(&["list", "sounds"]);
    assert!(output.status.success(), "{}", text(&output.stderr));
    let out = text(&output.stdout);
    assert!(out.contains("0xC319  Explosion#7\n"), "{out}");
    assert!(out.contains("0xC318  Great flying, kid!\n"), "{out}");
    assert_eq!(out.lines().count(), 322);
}

#[test]
fn the_example_builds_a_film_the_player_reads() {
    let film = scratch("example.flm");
    let output = build_into(EXAMPLE, &film);
    assert!(output.status.success(), "{}", text(&output.stderr));
    assert!(text(&output.stderr).starts_with("warning: scene attack"));
    let bytes = fs::read(&film).expect("the film");
    let played = stunt_core::flm::FilmTimeline::from_bytes(&bytes).expect("a film");
    assert_eq!(played.total_ticks(), 400);
    drop(fs::remove_file(film));
}

#[test]
fn a_failed_build_leaves_the_old_film() {
    let film = scratch("kept.flm");
    fs::write(&film, b"old").expect("write");
    let input = edited("kept", "watch = \"truck\"", "watch = \"cammel\"");
    let output = build_into(input.to_str().expect("UTF-8 path"), &film);
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(fs::read(&film).expect("still there"), b"old");
    drop(fs::remove_file(input));
    drop(fs::remove_file(film));
}

#[test]
fn check_reports_what_only_a_build_can_tell() {
    // The offset is in range; where it puts the camera is not.
    let output = check_edited("far", "up = 1.5\n", "up = 1.5\nright = 32000\n");
    assert_eq!(output.status.code(), Some(1));
    assert!(
        text(&output.stderr).contains("error: scene attack, camera chase: "),
        "{}",
        text(&output.stderr)
    );
}

#[test]
fn a_built_film_exports_as_a_script_that_builds() {
    let (film, script_path, again) = (
        scratch("export.flm"),
        scratch("export.toml"),
        scratch("export-again.flm"),
    );
    assert!(build_into(EXAMPLE, &film).status.success());
    let output = script(&[
        "export",
        film.to_str().expect("UTF-8 path"),
        "-o",
        script_path.to_str().expect("UTF-8 path"),
    ]);
    assert!(output.status.success(), "{}", text(&output.stderr));
    let written = fs::read_to_string(&script_path).expect("a script");
    assert!(written.contains("sopwith_camel"), "{written}");
    let built = build_into(script_path.to_str().expect("UTF-8 path"), &again);
    assert!(built.status.success(), "{}", text(&built.stderr));
    for path in [film, script_path, again] {
        drop(fs::remove_file(path));
    }
}

#[test]
fn a_damaged_film_is_not_exported() {
    let (film, out) = (scratch("damaged.flm"), scratch("damaged.toml"));
    fs::write(&film, b"FILM\0\0\x01\x9A").expect("write film");
    let output = script(&[
        "export",
        film.to_str().expect("UTF-8 path"),
        "-o",
        out.to_str().expect("UTF-8 path"),
    ]);
    assert_eq!(output.status.code(), Some(1));
    let stderr = text(&output.stderr);
    assert!(stderr.contains("invalid FLM opcode 0x9A"), "{stderr}");
    assert!(!out.exists());
    drop(fs::remove_file(film));
}
