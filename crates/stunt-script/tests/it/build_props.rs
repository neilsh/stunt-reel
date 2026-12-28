//! Any small script of valid paths and cuts builds into a film of its length.

#![allow(
    clippy::cast_possible_wrap,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_precision_loss,
    reason = "the generator's numbers are small and not negative"
)]

use std::fmt::Write as _;

use proptest::prelude::*;
use stunt_core::flm::FilmTimeline;
use stunt_script::{build, load};

#[derive(Debug, Clone)]
pub(super) struct Scene {
    /// Hundredths of a second.
    length: u32,
    actors: Vec<Vec<[i32; 3]>>,
    cuts: Vec<bool>,
}

pub(super) fn scene() -> impl Strategy<Value = Scene> {
    let row = prop::array::uniform3(-20_000i32..20_000);
    (
        10u32..600,
        prop::collection::vec(prop::collection::vec(row, 1..5), 1..6),
        prop::collection::vec(any::<bool>(), 1..5),
    )
        .prop_map(|(length, actors, cuts)| Scene {
            length,
            actors,
            cuts,
        })
}

fn hundredths(v: i64) -> f64 {
    v as f64 / 100.0
}

pub(super) fn script(scenes: &[Scene]) -> String {
    let order: Vec<String> = (0..scenes.len()).map(|i| format!("\"s{i}\"")).collect();
    let mut text = format!(
        "format_version = 1\ntitle = \"t\"\norder = [{}]\n[cast]\n",
        order.join(", ")
    );
    for a in 0..5 {
        let _ = writeln!(text, "a{a} = \"0x0101\"");
    }
    for (i, scene) in scenes.iter().enumerate() {
        let length = i64::from(scene.length);
        // Cuts a whole number of ticks apart, within the scene.
        let step = length / scene.cuts.len() as i64;
        let cuts: Vec<String> = scene
            .cuts
            .iter()
            .enumerate()
            .filter(|&(k, _)| k == 0 || step >= 4)
            .map(|(k, &watch)| {
                format!(
                    "[{}, \"{}\"]",
                    hundredths(step * k as i64),
                    if watch { "w" } else { "c" }
                )
            })
            .collect();
        let _ = writeln!(
            text,
            "[scenes.s{i}]\nlength = {}\ncuts = [{}]\n\
             [scenes.s{i}.cameras.c]\nat = [0, 0, 5]\n\
             [scenes.s{i}.cameras.w]\nat = [9, 9, 9]\nwatch = \"a0\"",
            hundredths(length),
            cuts.join(", ")
        );
        for (a, rows) in scene.actors.iter().enumerate() {
            let step = length / rows.len() as i64;
            let path: Vec<String> = rows
                .iter()
                .enumerate()
                .map(|(k, p)| {
                    let [e, n, u] = p.map(|v| hundredths(i64::from(v)));
                    format!("[{}, {e}, {n}, {u}]", hundredths(step * k as i64))
                })
                .collect();
            let _ = writeln!(
                text,
                "[scenes.s{i}.actors.a{a}]\npath = [{}]",
                path.join(", ")
            );
        }
    }
    text
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(48))]

    #[test]
    fn a_valid_script_builds_and_reads_back(scenes in prop::collection::vec(scene(), 1..4)) {
        let text = script(&scenes);
        let script = load(&text).expect("loads");
        let bytes = build(&script).expect("builds").to_bytes().expect("encodes");
        let film = FilmTimeline::from_bytes(&bytes).expect("a film");
        prop_assert!(film.warnings().is_empty(), "{:?}", film.warnings());
        prop_assert!(film.stop_reason().is_none());
        // Each scene's length, to the nearest of the film's ticks.
        let total: u32 = scenes
            .iter()
            .map(|s| (hundredths(i64::from(s.length)) * 50.0).round() as u32)
            .sum();
        prop_assert_eq!(film.total_ticks(), total);
    }
}
