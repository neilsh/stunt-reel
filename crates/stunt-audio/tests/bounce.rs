//! A film's sound mixed without a device, on synthetic films and samples; no game bytes.

#![allow(
    clippy::unwrap_used,
    reason = "a test asserts by panicking, its helpers too"
)]

use std::ops::Range;

use stunt_audio::bounce::bounce;
use stunt_audio::music::Songs;
use stunt_audio::session::Session;
use stunt_audio::sound::SoundBank;
use stunt_core::contracts::palette::PaletteControls;
use stunt_core::contracts::trajectory::{
    AudioCue, BankVariables, CameraTransform, TrajectoryRecord,
};
use stunt_core::flm::{FilmTimeline, SliceKeyframe};
use stunt_core::gtl::TimbreBank;

const RATE: u32 = 48_000;
/// Samples a film tick.
const TICK: usize = 960;
const ENGINE: u16 = 0xC302;
const SHOT: u16 = 0xC303;
const SONG: u16 = 0xC010;

fn cue(tick: u32, slot: u8, id: u16, looped: bool) -> AudioCue {
    AudioCue {
        tick,
        sample_name: String::new(),
        sample_id: id,
        channel: slot,
        looped,
        volume: 0.5,
        pan: 0.0,
    }
}

/// A 40-tick film: a looped engine from tick 0, a shot at tick 20.
fn film() -> FilmTimeline {
    let slices = [
        (0, vec![cue(0, 0, ENGINE, true)]),
        (20, vec![cue(20, 1, SHOT, false)]),
    ]
    .into_iter()
    .map(|(tick, audio_cues)| SliceKeyframe {
        tick,
        tick_duration: 20,
        record: TrajectoryRecord {
            tick,
            camera: CameraTransform::default(),
            actors: Vec::new(),
            audio_cues,
            palette: PaletteControls::default(),
            bank: BankVariables::default(),
        },
    })
    .collect();
    FilmTimeline::new(slices, Vec::new())
}

fn mixed(ticks: Range<u32>) -> Vec<f32> {
    // Raw samples: a steady quiet level, and a louder one shorter than the film.
    let engine = [&[0x00], [0x90; 64].as_slice()].concat();
    let shot = [&[0x00], [0xC0; 400].as_slice()].concat();
    let bank = SoundBank::from_chunks([(ENGINE, engine.as_slice()), (SHOT, shot.as_slice())]);
    assert_eq!(bank.ids().count(), 2, "both chunks decode");
    let session = Session::new(bank, Songs::default(), 0);
    let film = film();
    bounce(session, None, &film, ticks, RATE)
        .flatten()
        .collect()
}

#[test]
fn the_sound_is_as_long_as_its_ticks_and_each_cue_starts_the_tick_after_it() {
    let sound = mixed(0..40);
    assert_eq!(sound.len(), 40 * TICK);
    assert!(sound[..TICK].iter().all(|&s| s == 0.0));
    assert!(sound[TICK] > 0.0, "the engine starts with tick 1");
    let engine = sound[TICK];
    let shot = sound.iter().position(|&s| s > engine * 2.0).unwrap();
    assert_eq!(shot, 21 * TICK);
}

#[test]
fn part_of_a_film_sounds_as_it_does_in_the_whole() {
    let whole = mixed(0..40);
    assert_eq!(mixed(10..25), whole[10 * TICK..25 * TICK]);
    assert!(whole[10 * TICK] > 0.0, "the engine is still going");
}

#[test]
fn a_film_mixes_the_same_twice() {
    assert_eq!(mixed(0..40), mixed(0..40));
}

/// A type-3 item: one note, held 120 intervals (1 s).
fn song() -> Vec<u8> {
    fn chunk(id: [u8; 4], body: &[u8]) -> Vec<u8> {
        let mut out = id.to_vec();
        out.extend_from_slice(&u32::try_from(body.len()).unwrap().to_be_bytes());
        out.extend_from_slice(body);
        out.resize(out.len() + body.len() % 2, 0);
        out
    }
    let events = [0x91, 60, 127, 120, 120, 0xFF, 0x2F, 0x00];
    let form = [b"XMID".as_slice(), &chunk(*b"EVNT", &events)].concat();
    let cat = [b"XMID".as_slice(), &chunk(*b"FORM", &form)].concat();
    let xdir = [b"XDIR".as_slice(), &chunk(*b"INFO", &1u16.to_le_bytes())].concat();
    [vec![3], chunk(*b"FORM", &xdir), chunk(*b"CAT ", &cat)].concat()
}

/// Program 68 of bank 0 (the second MIDI channel's at start), a sustaining tone.
fn timbres() -> TimbreBank {
    let tone = [
        0, 0x21, 0x00, 0xF0, 0x0F, 0, 0x0A, 0x21, 0x00, 0xF0, 0x0F, 0,
    ];
    // One directory entry (patch 68, bank 0, offset 8), the end mark, then the timbre.
    let mut out = vec![68, 0, 8, 0, 0, 0, 0xFF, 0xFF, 14, 0];
    out.extend(tone);
    TimbreBank::parse(&out).unwrap()
}

#[test]
fn a_song_starts_the_tick_after_its_cue_and_needs_timbres() {
    let slices = vec![SliceKeyframe {
        tick: 10,
        tick_duration: 30,
        record: TrajectoryRecord {
            tick: 10,
            camera: CameraTransform::default(),
            actors: Vec::new(),
            audio_cues: vec![cue(10, 0, SONG, false)],
            palette: PaletteControls::default(),
            bank: BankVariables::default(),
        },
    }];
    let film = FilmTimeline::new(slices, Vec::new());
    let chunk = song();
    let mixed = |bank: Option<&TimbreBank>| -> Vec<f32> {
        let songs = Songs::from_chunks([(SONG, chunk.as_slice())], true);
        let session = Session::new(SoundBank::default(), songs, 0);
        bounce(session, bank, &film, 0..40, RATE)
            .flatten()
            .collect()
    };
    let sound = mixed(Some(&timbres()));
    let first = sound.iter().position(|&s| s != 0.0).unwrap();
    assert!((11 * TICK..12 * TICK).contains(&first), "at sample {first}");
    assert!(mixed(None).iter().all(|&s| s == 0.0));
}
