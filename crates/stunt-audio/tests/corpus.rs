//! Corpus-gated: every song of the game's XMIDI copies renders with its timbre bank: the
//! `.XMA` files, and the `.XMM` and `.XMP` ones where the folder holds them.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::disallowed_methods,
    clippy::disallowed_types,
    reason = "a test reads the game files and asserts by panicking"
)]

use std::fs;
use std::path::PathBuf;

use stunt_audio::{is_playable, register_log, render_song};
use stunt_core::gtl::TimbreBank;
use stunt_core::vfs::res_regions;
use stunt_core::xmidi::read_song;

/// The corpus `STUNT_CORPUS` names, else this checkout's `corpus/`.
fn corpus_root() -> PathBuf {
    std::env::var_os("STUNT_CORPUS").map_or_else(
        || {
            // Read at run time, so a seeded target/ stays reusable.
            let manifest = std::env::var_os("CARGO_MANIFEST_DIR").expect("run through cargo");
            PathBuf::from(manifest).join("../../corpus")
        },
        PathBuf::from,
    )
}

#[test]
#[ignore = "requires the game files in corpus/"]
fn corpus_songs_render() {
    let game = corpus_root().join("stuntisl");
    let read =
        |path: PathBuf| fs::read(&path).unwrap_or_else(|err| panic!("{}: {err}", path.display()));
    let bank = TimbreBank::parse(&read(game.join("VDATA.BIN"))).unwrap();
    for extension in ["XMA", "XMM", "XMP"] {
        for number in [1, 2] {
            let path = game.join("RES").join(format!("MUSIC{number}.{extension}"));
            if extension != "XMA" && !path.exists() {
                continue;
            }
            let data = read(path);
            let regions = res_regions(&data).unwrap().regions;
            // Region 0 is the name list.
            for (index, region) in regions.iter().enumerate().skip(1) {
                let song = read_song(region).unwrap();
                assert!(is_playable(&song), "MUSIC{number}.{extension} {index}");
                assert!(!register_log(&song, &bank, 81).is_empty());
                // A low rate keeps the whole corpus to seconds.
                assert!(!render_song(&song, &bank, 81, 8_000).is_empty());
            }
        }
    }
}
