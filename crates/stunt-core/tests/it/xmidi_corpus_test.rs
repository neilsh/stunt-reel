//! Corpus-gated: every `.XMA` song in the corpus reads as an XMIDI song.

use std::fs;
use std::path::PathBuf;

use stunt_core::vfs::res_regions;
use stunt_core::xmidi::{SONG_BYTES_LIMIT, read_song};

/// The corpus `STUNT_CORPUS` names, else this checkout's `corpus/`.
fn corpus_root() -> PathBuf {
    std::env::var_os("STUNT_CORPUS").map_or_else(
        || crate::test_support::workspace_root().join("corpus"),
        PathBuf::from,
    )
}

#[test]
#[ignore = "requires the game files in corpus/"]
fn corpus_xma_songs_read() {
    let root = corpus_root();
    let expected: [(&str, usize, &[u32]); 2] = [
        (
            "MUSIC1.XMA",
            15,
            &[
                2579, 2671, 3082, 616, 631, 886, 638, 644, 959, 830, 859, 2543, 2209, 2150, 3156,
            ],
        ),
        (
            "MUSIC2.XMA",
            14,
            &[
                2463, 2445, 2268, 3359, 2279, 2159, 2451, 2266, 1752, 1901, 2817, 2618, 3690, 2674,
            ],
        ),
    ];
    for (name, count, end_ticks) in expected {
        let path = root.join("stuntisl").join("RES").join(name);
        let data = fs::read(&path).unwrap_or_else(|err| panic!("{}: {err}", path.display()));
        let split = res_regions(&data).unwrap();
        let regions: Vec<&[u8]> = split
            .regions
            .into_iter()
            .filter(|region| region.first().copied() == Some(3))
            .collect();
        assert_eq!(regions.len(), count, "{name}");
        let mut got: Vec<u32> = Vec::new();
        for region in &regions {
            assert!(
                region.len() < SONG_BYTES_LIMIT / 8,
                "{name}: region of {} bytes",
                region.len()
            );
            let song = read_song(region).unwrap();
            for kind in [0x51u8, 0x58, 0x59] {
                let matching: Vec<_> = song
                    .meta
                    .iter()
                    .filter(|event| event.kind == kind)
                    .collect();
                assert_eq!(matching.len(), 1, "{name}: meta {kind:#x}");
                if kind == 0x58 {
                    assert_eq!(matching[0].data.first().copied(), Some(4), "{name}");
                }
            }
            got.push(song.end_tick);
        }
        got.sort_unstable();
        let mut want = end_ticks.to_vec();
        want.sort_unstable();
        assert_eq!(got, want, "{name}");
    }
}
