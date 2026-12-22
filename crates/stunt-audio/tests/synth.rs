//! The synth on synthetic songs and a synthetic timbre bank; no game bytes.
//!
//! The register values expected here are the ones `DRIVER3.BIN` writes for the same inputs
//! ([`music-driver.md` § 4](../../../research/formats/audio/music-driver.md)).

#![allow(
    clippy::unwrap_used,
    reason = "a test asserts by panicking, its helpers too"
)]

use std::fmt::Write as _;

use sha2::{Digest as _, Sha256};
use stunt_audio::{RegWrite, TAIL_SECONDS, is_playable, register_log, render_song};
use stunt_core::gtl::TimbreBank;
use stunt_core::xmidi::{XmidiSong, read_song};

/// The programs channel indices 1-8 play before a song sends a program change.
const DEFAULT_PROGRAMS: [u8; 8] = [68, 48, 95, 78, 41, 3, 110, 122];

/// A sustaining tone: fast attack, no decay, full level.
const TONE: [u8; 12] = [
    0, 0x21, 0x00, 0xF0, 0x0F, 0, 0x0A, 0x21, 0x00, 0xF0, 0x0F, 0,
];

/// Bank 0 programs 0-127 and the rhythm patches 35-75, all [`TONE`]; rhythm patch 36 sounds
/// note 60 and program 9 is transposed up an octave.
fn bank() -> TimbreBank {
    let mut entries = Vec::new();
    for patch in 0..128u8 {
        let mut body = TONE;
        if patch == 9 {
            body[0] = 12;
        }
        entries.push((patch, 0, body));
    }
    for patch in 35..=75u8 {
        let mut body = TONE;
        body[0] = if patch == 36 { 60 } else { 40 };
        entries.push((patch, 127, body));
    }
    let directory = entries.len() * 6 + 2;
    let mut out = Vec::new();
    for (i, &(patch, bank, _)) in entries.iter().enumerate() {
        out.extend_from_slice(&[patch, bank]);
        out.extend_from_slice(&u32::try_from(directory + i * 14).unwrap().to_le_bytes());
    }
    out.extend_from_slice(&[0xFF, 0xFF]);
    for (_, _, body) in &entries {
        out.extend_from_slice(&14u16.to_le_bytes());
        out.extend_from_slice(body);
    }
    TimbreBank::parse(&out).unwrap()
}

/// A type-3 item whose `EVNT` is `events` followed by the end event.
fn song(events: &[u8]) -> XmidiSong {
    fn chunk(id: [u8; 4], body: &[u8]) -> Vec<u8> {
        let mut out = id.to_vec();
        out.extend_from_slice(&u32::try_from(body.len()).unwrap().to_be_bytes());
        out.extend_from_slice(body);
        out.resize(out.len() + body.len() % 2, 0);
        out
    }
    let mut events = events.to_vec();
    events.extend_from_slice(&[0xFF, 0x2F, 0x00]);
    let form = [b"XMID".as_slice(), &chunk(*b"EVNT", &events)].concat();
    let cat = [b"XMID".as_slice(), &chunk(*b"FORM", &form)].concat();
    let xdir = [b"XDIR".as_slice(), &chunk(*b"INFO", &1u16.to_le_bytes())].concat();
    let item = [vec![3], chunk(*b"FORM", &xdir), chunk(*b"CAT ", &cat)].concat();
    read_song(&item).unwrap()
}

fn log(events: &[u8]) -> Vec<RegWrite> {
    register_log(&song(events), &bank(), 100)
}

/// `(tick, voice)` of each write that keys a voice on.
fn key_ons(log: &[RegWrite]) -> Vec<(u32, u8)> {
    log.iter()
        .filter(|w| (0xB0..=0xB8).contains(&w.register) && w.value & 0x20 != 0)
        .map(|w| (w.tick, w.register - 0xB0))
        .collect()
}

/// `(tick, voice)` of each write that keys a voice off.
fn key_offs(log: &[RegWrite]) -> Vec<(u32, u8)> {
    log.iter()
        .filter(|w| w.tick > 0 && (0xB0..=0xB8).contains(&w.register) && w.value & 0x20 == 0)
        .map(|w| (w.tick, w.register - 0xB0))
        .collect()
}

/// The last `0xA0`/`0xB0` pair written to voice 0 by `tick`, as (F-number, block).
fn pitch_of_voice_0(log: &[RegWrite], tick: u32) -> (u16, u8) {
    let last = |register| {
        log.iter()
            .rfind(|w| w.register == register && w.tick <= tick)
            .map_or(0, |w| w.value)
    };
    let (low, high) = (last(0xA0), last(0xB0));
    (u16::from(low) | (u16::from(high & 3) << 8), (high >> 2) & 7)
}

/// A note-on: channel index, key, velocity, duration below 128.
fn note(channel: u8, key: u8, velocity: u8, duration: u8) -> [u8; 4] {
    [0x90 | channel, key, velocity, duration]
}

#[test]
fn start_up_writes_every_register_from_1_to_f5_first() {
    let log = log(&[0x01]);
    let head: Vec<_> = log
        .iter()
        .take(0xF5)
        .map(|w| (w.tick, w.register))
        .collect();
    assert_eq!(head, (1..=0xF5).map(|r| (0, r)).collect::<Vec<_>>());
    let value = |r| log.iter().find(|w| w.register == r).unwrap().value;
    assert_eq!(
        [
            value(0x01),
            value(0x04),
            value(0x20),
            value(0x40),
            value(0xBD)
        ],
        [0x20, 0x60, 0x01, 0x3F, 0xC0]
    );
}

#[test]
fn a_song_of_no_interval_does_not_play() {
    let empty = song(&[]);
    assert!(!is_playable(&empty));
    assert!(register_log(&empty, &bank(), 100).is_empty());
    assert!(render_song(&empty, &bank(), 100, 48_000).is_empty());
    assert!(render_song(&song(&[0x01]), &bank(), 100, 0).is_empty());
}

#[test]
fn a_note_lasts_its_duration_in_intervals() {
    let log = log(&[0x05, 0x91, 69, 100, 0x03, 0x10]);
    assert_eq!(key_ons(&log), [(5, 0)]);
    assert_eq!(key_offs(&log), [(8, 0)]);
}

#[test]
fn a_song_renders_its_length_plus_a_short_tail() {
    // 60 intervals of note, then 60 of silence: half a second each at 48,000 Hz.
    let events = [note(1, 69, 100, 60).as_slice(), &[120]].concat();
    let pcm = render_song(&song(&events), &bank(), 100, 48_000);
    let second = 48_000;
    assert!(pcm.len() >= second, "{} samples", pcm.len());
    assert!(pcm.len() <= second + (TAIL_SECONDS as usize) * second);
    assert!(pcm.iter().all(|s| (-1.0..=1.0).contains(s)));
    let loud = |s: &[f32]| s.iter().any(|&s| s.abs() > 0.01);
    assert!(loud(&pcm[..24_000]), "the note sounds");
    assert!(!loud(&pcm[47_000..second]), "and ends");
}

#[test]
fn a_note_outlasting_the_song_is_cut_after_the_longest_tail() {
    // A note of 200 intervals (`0x81 0x48`) in a song that ends at interval 120.
    let events = [0x91, 69, 100, 0x81, 0x48, 120];
    let pcm = render_song(&song(&events), &bank(), 100, 48_000);
    assert_eq!(pcm.len(), (1 + TAIL_SECONDS as usize) * 48_000);
}

#[test]
fn channels_play_their_default_programs_without_a_program_change() {
    for (channel, &program) in (1u8..).zip(DEFAULT_PROGRAMS.iter()) {
        let events = [note(channel, 69, 100, 10).as_slice(), &[20]].concat();
        // Only the default program's timbre exists, so a key-on shows which one was asked.
        let mut only = vec![program, 0];
        only.extend_from_slice(&8u32.to_le_bytes());
        only.extend_from_slice(&[0xFF, 0xFF, 14, 0]);
        only.extend_from_slice(&TONE);
        let bank = TimbreBank::parse(&only).unwrap();
        let log = register_log(&song(&events), &bank, 100);
        assert_eq!(key_ons(&log).len(), 1, "channel {channel}");
    }
}

#[test]
fn channels_0_and_10_to_15_make_no_sound() {
    for channel in [0, 10, 15] {
        let events = [note(channel, 69, 100, 10).as_slice(), &[20]].concat();
        assert!(key_ons(&log(&events)).is_empty(), "channel {channel}");
    }
}

#[test]
fn a_missing_timbre_or_drum_makes_no_key_on() {
    let events = [
        &[0xC1, 5][..],
        &note(9, 20, 100, 10),
        &note(9, 76, 100, 10),
        &[20],
    ]
    .concat();
    assert!(key_ons(&log(&events)).is_empty());
    // A program the bank lacks silences the channel until another is chosen.
    let events = [&[0xB1, 114, 3, 0xC1, 5][..], &note(1, 69, 100, 10), &[20]].concat();
    assert!(key_ons(&log(&events)).is_empty());
}

#[test]
fn a_rhythm_note_sounds_its_fixed_note() {
    let drum = log(&[note(9, 36, 100, 5).as_slice(), &[10]].concat());
    let melodic = log(&[note(1, 60, 100, 5).as_slice(), &[10]].concat());
    assert_eq!(pitch_of_voice_0(&drum, 1), pitch_of_voice_0(&melodic, 1));
}

#[test]
fn a_melodic_timbre_transposes_its_note() {
    let up = log(&[&[0xC1, 9][..], &note(1, 57, 100, 5), &[10]].concat());
    let plain = log(&[&[0xC1, 8][..], &note(1, 69, 100, 5), &[10]].concat());
    assert_eq!(pitch_of_voice_0(&up, 1), pitch_of_voice_0(&plain, 1));
}

#[test]
fn a_wheel_of_six_semitones_moves_the_pitch_by_six() {
    let note_on = note(1, 63, 100, 40);
    // 12,288 is +6 semitones of the 12 either way.
    let bent = log(&[&note_on[..], &[10, 0xE1, 0x00, 0x60], &[40]].concat());
    let six_up = log(&[&note(1, 69, 100, 40)[..], &[50]].concat());
    assert_eq!(pitch_of_voice_0(&bent, 20), pitch_of_voice_0(&six_up, 0));
    assert_ne!(pitch_of_voice_0(&bent, 9), pitch_of_voice_0(&six_up, 0));
}

#[test]
fn the_sustain_pedal_holds_a_note_until_it_lifts() {
    let events = [
        &[0xB1, 64, 127][..],
        &note(1, 69, 100, 5),
        &[20, 0xB1, 64, 0, 10],
    ]
    .concat();
    assert_eq!(key_offs(&log(&events)), [(20, 0)]);
}

#[test]
fn the_pedal_still_down_at_the_end_lifts_there() {
    let events = [&[0xB1, 64, 127][..], &note(1, 69, 100, 5), &[30]].concat();
    assert_eq!(key_offs(&log(&events)), [(30, 0)]);
}

#[test]
fn a_tenth_note_takes_the_voice_of_the_channel_holding_most() {
    let mut events = Vec::new();
    for key in 0..9 {
        events.extend_from_slice(&note(1, 60 + key, 100, 100));
    }
    events.extend_from_slice(&[10]);
    events.extend_from_slice(&note(2, 40, 100, 20));
    events.extend_from_slice(&[120]);
    let log = log(&events);
    assert_eq!(key_ons(&log).len(), 10, "the tenth note sounds");
    let ten: Vec<_> = key_ons(&log)
        .into_iter()
        .filter(|&(t, _)| t == 10)
        .collect();
    assert_eq!(ten.len(), 1);
    assert!(
        key_offs(&log).contains(&(10, ten[0].1)),
        "the voice it takes is keyed off first"
    );
}

#[test]
fn song_volume_scales_only_the_channel_volumes_the_song_sets() {
    let carrier_level = |events: &[u8], percent| {
        register_log(&song(events), &bank(), percent)
            .iter()
            .rfind(|w| w.register == 0x43)
            .map(|w| w.value)
    };
    let set = [&[0xB1, 7, 100][..], &note(1, 69, 127, 5), &[10]].concat();
    let unset = [note(1, 69, 127, 5).as_slice(), &[10]].concat();
    assert_eq!(carrier_level(&unset, 6), carrier_level(&unset, 100));
    assert_ne!(carrier_level(&set, 6), carrier_level(&set, 100));
}

#[test]
fn rendering_is_pinned() {
    let events = [
        &[0xB1, 7, 100, 0xC2, 9][..],
        &note(1, 60, 100, 60),
        &note(2, 64, 80, 30),
        &note(9, 36, 127, 10),
        &[30, 0xE1, 0x00, 0x60],
        &note(1, 67, 90, 30),
        &[60],
    ]
    .concat();
    let pcm = render_song(&song(&events), &bank(), 81, 48_000);
    let bytes: Vec<u8> = pcm.iter().flat_map(|s| s.to_le_bytes()).collect();
    let mut hex = String::new();
    for byte in Sha256::digest(&bytes) {
        _ = write!(hex, "{byte:02x}");
    }
    assert_eq!(
        hex,
        "b3dd4729f90d4c176fa8b033945256349c4ac097f37c7953b97df95faf556c08"
    );
}
