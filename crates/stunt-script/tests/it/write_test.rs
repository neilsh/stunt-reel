//! Scripts written as TOML read back as themselves.

#![allow(clippy::panic, reason = "helpers assert by panicking")]

use std::collections::BTreeMap;

use proptest::prelude::*;
use stunt_script::{load, to_toml};

use super::BARN_RUN;
use super::build_props::{scene, script};

fn round_trip(text: &str) -> String {
    let script = load(text).expect("the script loads");
    let written = to_toml(&script, &BTreeMap::new());
    assert_eq!(
        load(&written).unwrap_or_else(|e| panic!("{e}\n{written}")),
        script,
        "{written}"
    );
    written
}

#[test]
fn the_example_reads_back() {
    round_trip(BARN_RUN);
}

#[test]
fn every_field_reads_back_with_its_rows_broken_and_numbers_short() {
    let written = round_trip(
        r#"
format_version = 1
title = "a \"b\""
order = ["b", "a", "b"]
[places]
"far field" = [1000.5, -20]
[cast]
p = "thing 0x4150"
q = "thing 0x4150"
[sounds]
bang = { sample = "0xC319", gain = 0.6, channel = 1, loop = true }
[scenes.a]
length = 8
cuts = [[0, "c"]]
[scenes.a.cameras.c]
at = [0, 0, 1]
watch = "p"
zoom = [[0, 1], [8, 2.5]]
[scenes.a.actors.p]
path = [[0, -1000.25, 2000.5, 30], [1, -1000.25, 2000.5, 30], [2, -1000.25, 2000.5, 30], [3, -1000.25, 2000.5, 30], [4, -1000.25, 2000.5, 30]]
heading = "path"
pitch = [[0, -0.5], [1, 10]]
enter = 1
[scenes.a.actors.q]
on = "p"
right = -2
ahead = 1
up = 0.25
bank = 90
leave = "m"
[scenes.b]
length = 2
origin = "far field"
marks = { m = 1 }
cuts = [["m", "c"]]
guns = [{ from = "p", start = 0, stop = "m", per_second = 8 }]
explosions = [{ t = "m", size = 3, on = "p" }, { t = 1.5, size = 1, at = [1, 2, 3], origin = "far field" }]
sounds = [["m", "bang"]]
captions = [[0, "one", "two"], ["m"]]
brightness = 0.5
colour = [[0, 0], [1, 1]]
sun = -10
gear = 90
spin = [[0, 0], [1, 720]]
[scenes.b.cameras.c]
follow = "p"
heading = 90
inside = false
origin = "far field"
[scenes.b.actors.p]
at = [0, 0, 0]
"#,
    );
    assert!(
        written.contains("path = [\n  [0, -1000.25, 2000.5, 30],\n"),
        "{written}"
    );
    assert!(written.contains("[scenes.a.actors.p]\n"), "{written}");
    assert!(
        written.contains("[scenes.a.actors]\nq = { on = "),
        "{written}"
    );
    let b = written.find("[scenes.b]").expect("b");
    let a = written.find("[scenes.a]").expect("a");
    assert!(b < a, "scenes are written as they play");
}

#[test]
fn notes_are_comments_over_their_scene() {
    let script = load(BARN_RUN).expect("loads");
    let notes = BTreeMap::from([("attack".to_owned(), vec!["one\nx = 1".to_owned()])]);
    let written = to_toml(&script, &notes);
    assert!(
        written.contains("# onex = 1\n[scenes.attack]\n"),
        "{written}"
    );
    assert_eq!(load(&written).expect("loads"), script);
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(48))]

    #[test]
    fn a_generated_script_reads_back(scenes in prop::collection::vec(scene(), 1..4)) {
        round_trip(&script(&scenes));
    }
}
