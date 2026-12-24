//! Panic-freedom fuzz tests for the byte parsers `vfs_fuzz.rs`, `sod_fuzz.rs` and `flm_fuzz.rs`
//! leave out: `.SET`, the proportional font, sprites, anchor tables, `.SOD` collision blocks,
//! scenery walks, the `.RES` / `.ALL` region readers and the XMIDI songs.
//!
//! Each test passes when every call on every generated buffer returns rather than panics; the
//! result itself is not inspected. Inputs come from fixed-seed PRNGs so a failure reproduces
//! exactly. The coverage-guided `cargo-fuzz` targets in `fuzz/` run the same calls on nightly.

use crate::common;

use std::panic::{AssertUnwindSafe, catch_unwind};

use common::rng::{XorShift64, mutate};
use stunt_core::anchor::parse_anchor_table;
use stunt_core::font::PFont;
use stunt_core::gtl::TimbreBank;
use stunt_core::set::SetFile;
use stunt_core::sod::decode_collision;
use stunt_core::sprite::SpriteImage;
use stunt_core::vfs::{all_chunks, res_names, res_regions};
use stunt_core::world::scenery_shape_ids;
use stunt_core::xmidi::read_song;

const ITERATIONS: usize = 2_000;

const SET_MINIMAL: &[u8] = include_bytes!("../../../../tests/fixtures/synthetic_minimal.set");
const SET_PROP_GAP: &[u8] = include_bytes!("../../../../tests/fixtures/synthetic_prop_gap.set");
const PFONT: &[u8] = include_bytes!("../../../../tests/fixtures/synthetic_pfont.bin");
const SPRITE: &[u8] = include_bytes!("../../../../tests/fixtures/synthetic_sprite.bin");
const ANCHORS: &[u8] = include_bytes!("../../../../tests/fixtures/synthetic_anchors.bin");
const COLLISION: &[u8] = include_bytes!("../../../../tests/fixtures/synthetic_collision.sod");
const CYCLIC_SCN: &[u8] = include_bytes!("../../../../tests/fixtures/synthetic_cyclic.scn");
const WALK_TREE: &[u8] = include_bytes!("../../../../tests/fixtures/synthetic_walk_tree.bin");
const RES_MINIMAL: &[u8] = include_bytes!("../../../../tests/fixtures/synthetic_minimal.res");
const RES_SCEN: &[u8] = include_bytes!("../../../../tests/fixtures/link_scen.res");
const ALL_MINIMAL: &[u8] = include_bytes!("../../../../tests/fixtures/synthetic_minimal.all");
const ALL_FILM: &[u8] = include_bytes!("../../../../tests/fixtures/link_film.all");

fn exercise_set(buf: &[u8], _: &mut XorShift64) {
    if let Ok(set) = SetFile::from_bytes(buf) {
        drop(set.to_bytes());
    }
}

fn exercise_font(buf: &[u8], _: &mut XorShift64) {
    if let Ok(font) = PFont::parse(buf) {
        let _: i32 = font.text_width(buf);
    }
}

fn exercise_sprite(buf: &[u8], _: &mut XorShift64) {
    if let Some(img) = SpriteImage::parse(buf) {
        let _: usize = img.runs().count();
    }
}

fn exercise_anchor(buf: &[u8], _: &mut XorShift64) {
    drop(parse_anchor_table(buf));
}

fn exercise_collision(buf: &[u8], rng: &mut XorShift64) {
    drop(decode_collision(
        buf,
        u16::try_from(rng.next_u64() & 0xFFFF).unwrap(),
    ));
    if let Some(&[lo, hi]) = buf.get(8..10) {
        drop(decode_collision(buf, u16::from_le_bytes([lo, hi])));
    }
}

fn exercise_scenery(buf: &[u8], _: &mut XorShift64) {
    drop(scenery_shape_ids(buf));
}

fn exercise_res(buf: &[u8], _: &mut XorShift64) {
    if let Ok(regions) = res_regions(buf) {
        drop(res_names(&regions));
    }
}

fn exercise_all(buf: &[u8], _: &mut XorShift64) {
    drop(all_chunks(buf));
}

fn exercise_xmidi(buf: &[u8], _: &mut XorShift64) {
    drop(read_song(buf));
    let mut item = vec![3];
    item.extend_from_slice(buf);
    drop(read_song(&item));
}

fn exercise_gtl(buf: &[u8], _: &mut XorShift64) {
    drop(TimbreBank::parse(buf));
}

/// Runs `call` on `ITERATIONS` random buffers whose length `len` picks from the iteration.
fn random_never_panics(
    name: &str,
    seed: u64,
    len: fn(usize, &mut XorShift64) -> usize,
    call: fn(&[u8], &mut XorShift64),
) {
    let mut rng = XorShift64::new(seed);
    for i in 0..ITERATIONS {
        let mut buf = vec![0u8; len(i, &mut rng)];
        rng.fill_bytes(&mut buf);
        let res = catch_unwind(AssertUnwindSafe(|| call(&buf, &mut rng)));
        assert!(
            res.is_ok(),
            "{name} panicked on random iteration {i} (seed {seed:#x})"
        );
    }
}

/// Runs `call` on `ITERATIONS` mutations of each fixture.
fn mutated_never_panics(
    name: &str,
    seed: u64,
    fixtures: &[&[u8]],
    call: fn(&[u8], &mut XorShift64),
) {
    let mut rng = XorShift64::new(seed);
    for (f, fixture) in fixtures.iter().enumerate() {
        for i in 0..ITERATIONS {
            let mut buf = fixture.to_vec();
            mutate(&mut rng, &mut buf, 10);
            let res = catch_unwind(AssertUnwindSafe(|| call(&buf, &mut rng)));
            assert!(
                res.is_ok(),
                "{name} panicked on fixture {f} mutation {i} (seed {seed:#x})"
            );
        }
    }
}

fn any_len(_: usize, rng: &mut XorShift64) -> usize {
    rng.next_range(0, 4096)
}

/// `PFont::parse` refuses any length but 1152, so every other buffer has that length.
fn font_len(i: usize, rng: &mut XorShift64) -> usize {
    if i.is_multiple_of(2) {
        1152
    } else {
        rng.next_range(0, 4096)
    }
}

#[test]
fn seed_fixtures_parse() {
    SetFile::from_bytes(SET_MINIMAL).unwrap();
    SetFile::from_bytes(SET_PROP_GAP).unwrap();
    PFont::parse(PFONT).unwrap();
    SpriteImage::parse(SPRITE).unwrap();
    assert!(!parse_anchor_table(ANCHORS).is_empty());
    res_regions(RES_MINIMAL).unwrap();
    res_regions(RES_SCEN).unwrap();
    all_chunks(ALL_MINIMAL).unwrap();
    all_chunks(ALL_FILM).unwrap();
}

#[test]
fn set_random_bytes_never_panic() {
    random_never_panics("SetFile::from_bytes", 0x5E7_F022, any_len, exercise_set);
}

#[test]
fn set_mutated_fixtures_never_panic() {
    mutated_never_panics(
        "SetFile::from_bytes",
        0x5E7_0A7E,
        &[SET_MINIMAL, SET_PROP_GAP],
        exercise_set,
    );
}

#[test]
fn font_random_bytes_never_panic() {
    random_never_panics("PFont::parse", 0xF0_7F022, font_len, exercise_font);
}

#[test]
fn font_mutated_fixture_never_panic() {
    mutated_never_panics("PFont::parse", 0xF0_70A7E, &[PFONT], exercise_font);
}

#[test]
fn sprite_random_bytes_never_panic() {
    random_never_panics("SpriteImage::parse", 0x5_B17E, any_len, exercise_sprite);
}

#[test]
fn sprite_mutated_fixture_never_panic() {
    mutated_never_panics(
        "SpriteImage::parse",
        0x5B17_0A7E,
        &[SPRITE],
        exercise_sprite,
    );
}

#[test]
fn anchor_random_bytes_never_panic() {
    random_never_panics("parse_anchor_table", 0xA_4C40, any_len, exercise_anchor);
}

#[test]
fn anchor_mutated_fixture_never_panic() {
    mutated_never_panics(
        "parse_anchor_table",
        0xA4C4_0A7E,
        &[ANCHORS],
        exercise_anchor,
    );
}

#[test]
fn collision_random_bytes_never_panic() {
    random_never_panics("decode_collision", 0xC0_111DE, any_len, exercise_collision);
}

#[test]
fn collision_mutated_fixture_never_panic() {
    mutated_never_panics(
        "decode_collision",
        0xC011_10A7,
        &[COLLISION],
        exercise_collision,
    );
}

#[test]
fn scenery_random_bytes_never_panic() {
    random_never_panics("scenery_shape_ids", 0x5CE_4E27, any_len, exercise_scenery);
}

#[test]
fn scenery_mutated_fixtures_never_panic() {
    mutated_never_panics(
        "scenery_shape_ids",
        0x5CE_0A7E,
        &[CYCLIC_SCN, WALK_TREE],
        exercise_scenery,
    );
}

#[test]
fn res_regions_random_bytes_never_panic() {
    random_never_panics("res_regions", 0x4E5_4E6, any_len, exercise_res);
}

#[test]
fn res_regions_mutated_fixtures_never_panic() {
    mutated_never_panics(
        "res_regions",
        0x4E5_0A7E,
        &[RES_MINIMAL, RES_SCEN],
        exercise_res,
    );
}

#[test]
fn all_chunks_random_bytes_never_panic() {
    random_never_panics("all_chunks", 0xA11_C4C, any_len, exercise_all);
}

#[test]
fn all_chunks_mutated_fixtures_never_panic() {
    mutated_never_panics(
        "all_chunks",
        0xA11_0A7E,
        &[ALL_MINIMAL, ALL_FILM],
        exercise_all,
    );
}

#[test]
fn xmidi_random_bytes_never_panic() {
    random_never_panics("read_song", 0x3_1D1, any_len, exercise_xmidi);
}

#[test]
fn xmidi_mutated_songs_never_panic() {
    let a = common::xmidi::item(&common::xmidi::EVENTS, Some(&[(68, 0), (36, 127)]));
    let b = common::xmidi::item(&common::xmidi::DROPPED_EVENTS, None);
    read_song(&a).unwrap();
    read_song(&b).unwrap();
    mutated_never_panics("read_song", 0x31D1_0A7E, &[&a, &b], exercise_xmidi);
}

#[test]
fn timbre_library_random_bytes_never_panic() {
    random_never_panics("TimbreBank::parse", 0x6_71, any_len, exercise_gtl);
}

#[test]
fn timbre_library_mutations_never_panic() {
    let mut a = vec![1, 0, 8, 0, 0, 0, 0xFF, 0xFF, 14, 0];
    a.extend_from_slice(&[0; 12]);
    TimbreBank::parse(&a).unwrap();
    mutated_never_panics("TimbreBank::parse", 0x671_0A7E, &[&a], exercise_gtl);
}
