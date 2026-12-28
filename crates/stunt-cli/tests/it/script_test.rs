//! `stuntreel script check` and `script list` against the committed open models.

use std::fs;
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

/// Checks `edited`, the example with `from` replaced, written to a scratch file.
fn check_edited(name: &str, from: &str, to: &str) -> Output {
    let example = fs::read_to_string(workspace_root().join(EXAMPLE)).expect("example");
    assert!(example.contains(from), "{from:?} is in the example");
    let path = std::env::temp_dir().join(format!(
        "stunt-reel-script-{}-{name}.toml",
        std::process::id()
    ));
    fs::write(&path, example.replace(from, to)).expect("write script");
    let output = script(&["check", path.to_str().expect("UTF-8 path")]);
    drop(fs::remove_file(path));
    output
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
