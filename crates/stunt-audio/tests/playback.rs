//! The playback and resuming rules on synthetic films, archives and songs; no game bytes.

#![allow(
    clippy::unwrap_used,
    reason = "a test asserts by panicking, its helpers too"
)]

use stunt_audio::mixer::Command;
use stunt_audio::music::{
    Action, Deck, Playback, SongNow, Songs, music_volume_percent, render_order, resume,
};
use stunt_audio::session::Session;
use stunt_audio::sound::SoundBank;
use stunt_core::contracts::palette::PaletteControls;
use stunt_core::contracts::trajectory::{
    AudioCue, BankVariables, CameraTransform, TrajectoryRecord,
};
use stunt_core::flm::{FilmTimeline, SliceKeyframe};
use stunt_core::sound::cue_gain;
use stunt_core::vfs::write_all;

/// Songs of 1 s, 2 s and 4 s (120, 240 and 480 intervals).
const SHORT: u16 = 0xC010;
const LONG: u16 = 0xC011;
const LONGEST: u16 = 0xC012;
/// A music chunk that does not parse, and one that ends at once.
const CORRUPT: u16 = 0xC013;
const EMPTY: u16 = 0xC014;
/// A raw sample.
const SAMPLE: u16 = 0xC302;
/// No chunk of the archive.
const MISSING: u16 = 0xC400;

/// A type-3 item of `end_tick` intervals with no notes.
fn song(end_tick: u32) -> Vec<u8> {
    fn chunk(id: [u8; 4], body: &[u8]) -> Vec<u8> {
        let mut out = id.to_vec();
        out.extend_from_slice(&u32::try_from(body.len()).unwrap().to_be_bytes());
        out.extend_from_slice(body);
        out.resize(out.len() + body.len() % 2, 0);
        out
    }
    let mut events = Vec::new();
    let mut left = end_tick;
    while left > 0 {
        let step = left.min(127);
        events.push(u8::try_from(step).unwrap());
        left -= step;
    }
    events.extend_from_slice(&[0xFF, 0x2F, 0x00]);
    let form = [b"XMID".as_slice(), &chunk(*b"EVNT", &events)].concat();
    let cat = [b"XMID".as_slice(), &chunk(*b"FORM", &form)].concat();
    let xdir = [b"XDIR".as_slice(), &chunk(*b"INFO", &1u16.to_le_bytes())].concat();
    [vec![3], chunk(*b"FORM", &xdir), chunk(*b"CAT ", &cat)].concat()
}

fn archive() -> Vec<u8> {
    write_all(&[
        (SHORT, &song(120)),
        (LONG, &song(240)),
        (LONGEST, &song(480)),
        (CORRUPT, b"\x03FORM"),
        (EMPTY, &song(0)),
        (SAMPLE, &[0x00, 0x80, 0x90]),
    ])
    .unwrap()
}

fn songs() -> Songs {
    Songs::from_all(&archive(), true)
}

/// A cue at film tick `tick` on `slot`, at full volume and not looped.
fn cue(tick: u32, slot: u8, id: u16) -> AudioCue {
    AudioCue {
        tick,
        sample_name: String::new(),
        sample_id: id,
        channel: slot,
        looped: false,
        volume: 1.0,
        pan: 0.0,
    }
}

fn looped(tick: u32, slot: u8, id: u16) -> AudioCue {
    AudioCue {
        looped: true,
        ..cue(tick, slot, id)
    }
}

/// A film of 1,000 ticks with `cues`, which must be in tick order.
fn film(cues: &[AudioCue]) -> FilmTimeline {
    let mut ticks: Vec<u32> = cues.iter().map(|cue| cue.tick).chain([0, 1000]).collect();
    ticks.sort_unstable();
    ticks.dedup();
    let slices = ticks
        .iter()
        .map(|&tick| SliceKeyframe {
            tick,
            tick_duration: 1,
            record: TrajectoryRecord {
                tick,
                camera: CameraTransform::default(),
                actors: Vec::new(),
                audio_cues: cues.iter().filter(|c| c.tick == tick).cloned().collect(),
                palette: PaletteControls::default(),
                bank: BankVariables::default(),
            },
        })
        .collect();
    FilmTimeline::new(slices, Vec::new())
}

/// What the deck asks for, cue by cue, in a short form.
fn heard(cues: &[AudioCue]) -> Vec<String> {
    let songs = songs();
    let mut deck = Deck::default();
    let mut actions = Vec::new();
    for cue in cues {
        deck.cue(&songs, cue, &mut actions);
    }
    actions.iter().map(short).collect()
}

fn short(action: &Action) -> String {
    match action {
        Action::StopSample { slot } => format!("-{slot}"),
        Action::StartSample { id, slot, .. } => format!("+{slot} {id:04X}"),
        Action::StopSong => "-song".to_owned(),
        Action::StartSong(song) => format!("+song {:04X}", song.id),
    }
}

/// The song at tick `now` of the film with `cues`: its id and offset in seconds.
fn at(cues: &[AudioCue], now: u32) -> Option<(u16, f32)> {
    resume(&film(cues), &songs(), now)
        .1
        .map(|song| (song.id, song.offset))
}

#[test]
fn a_music_cue_is_routed_by_its_chunk_type() {
    assert_eq!(
        heard(&[cue(0, 0, SAMPLE), cue(10, 1, SHORT), cue(20, 0, MISSING)]),
        ["+0 C302", "-1", "+song C010", "+0 C400"]
    );
}

#[test]
fn a_later_song_replaces_the_one_playing() {
    assert_eq!(
        heard(&[cue(0, 0, LONG), cue(10, 1, SHORT)]),
        ["-0", "+song C011", "-song", "-1", "+song C010"]
    );
}

#[test]
fn a_cue_on_the_songs_slot_stops_it_playable_or_not() {
    for id in [SAMPLE, MISSING] {
        assert_eq!(
            heard(&[cue(0, 0, LONG), cue(10, 0, id)]),
            ["-0", "+song C011", "-song", &format!("+0 {id:04X}")]
        );
    }
    for id in [CORRUPT, EMPTY] {
        assert_eq!(
            heard(&[cue(0, 0, LONG), cue(10, 0, id)]),
            ["-0", "+song C011", "-song", "-0"]
        );
    }
    // And a song that cannot play stops the one on the other slot, as any song does.
    assert_eq!(
        heard(&[cue(0, 0, LONG), cue(10, 1, CORRUPT)]),
        ["-0", "+song C011", "-song", "-1"]
    );
}

#[test]
fn a_sample_on_the_other_slot_leaves_the_song_alone() {
    assert_eq!(
        heard(&[cue(0, 0, LONG), cue(10, 1, SAMPLE)]),
        ["-0", "+song C011", "+1 C302"]
    );
}

#[test]
fn a_replaced_songs_slot_still_stops_the_newer_song() {
    assert_eq!(
        heard(&[cue(0, 0, LONG), cue(10, 1, LONGEST), cue(20, 0, SAMPLE)]),
        [
            "-0",
            "+song C011",
            "-song",
            "-1",
            "+song C012",
            "-song",
            "+0 C302"
        ]
    );
    // Its mark is gone with that cue, so the next cue there stops nothing.
    assert_eq!(
        heard(&[
            cue(0, 0, LONG),
            cue(10, 1, LONGEST),
            cue(20, 0, SAMPLE),
            cue(30, 1, SAMPLE)
        ])
        .last()
        .unwrap(),
        "+1 C302"
    );
    // The same when a sample, not a song, stopped it from the other slot.
    assert_eq!(
        heard(&[
            cue(0, 0, LONG),
            cue(10, 1, LONGEST),
            cue(20, 0, SAMPLE),
            cue(30, 0, SHORT),
            cue(40, 1, SAMPLE),
        ])[7..],
        ["-0", "+song C010", "-song", "+1 C302"]
    );
}

#[test]
fn a_finished_songs_slot_is_free() {
    // The 1 s song from tick 0 ends at tick 50: the song started after is on the other slot.
    let cues = [cue(0, 0, SHORT), cue(50, 1, LONG), cue(60, 0, SAMPLE)];
    assert_eq!(heard(&cues).last().unwrap(), "+0 C302");
    assert!(!heard(&cues).contains(&"-song".to_owned()));
}

#[test]
fn music_cues_on_both_slots_at_one_tick_leave_the_second() {
    let cues = [cue(5, 0, LONG), cue(5, 1, LONGEST)];
    assert_eq!(at(&cues, 6).unwrap().0, LONGEST);
    // Either slot's next cue stops it.
    for slot in [0, 1] {
        let cues = [cues[0].clone(), cues[1].clone(), cue(20, slot, SAMPLE)];
        assert_eq!(at(&cues, 21), None, "slot {slot}");
    }
}

#[test]
fn resuming_gives_the_offset_into_the_song() {
    let cues = [cue(100, 0, LONG)];
    assert_eq!(at(&cues, 100), None, "a cue at T is the next frame's");
    assert_eq!(at(&cues, 101), Some((LONG, 0.02)));
    assert_eq!(at(&cues, 175), Some((LONG, 1.5)));
    // Two seconds are 100 film ticks: over at tick 200.
    assert_eq!(at(&cues, 199), Some((LONG, 1.98)));
    assert_eq!(at(&cues, 200), None);
}

#[test]
fn a_looped_song_resumes_modulo_its_length() {
    let cues = [looped(100, 0, SHORT)];
    // A 1 s song loops every 50 film ticks.
    assert_eq!(at(&cues, 125), Some((SHORT, 0.5)));
    assert_eq!(at(&cues, 150), Some((SHORT, 0.0)));
    assert_eq!(at(&cues, 975), Some((SHORT, 0.5)));
    let song = resume(&film(&cues), &songs(), 975).1.unwrap();
    assert!(song.looped);
    assert!((song.length - 1.0).abs() < f32::EPSILON);
}

#[test]
fn resuming_past_a_replaced_song_keeps_its_slots_mark() {
    let timeline = film(&[cue(0, 0, LONG), cue(10, 1, LONGEST), cue(40, 0, SAMPLE)]);
    let songs = songs();
    let (mut deck, song) = resume(&timeline, &songs, 30);
    assert_eq!(song.unwrap().id, LONGEST);
    let mut actions = Vec::new();
    deck.cue(&songs, &cue(40, 0, SAMPLE), &mut actions);
    assert_eq!(
        actions.iter().map(short).collect::<Vec<_>>(),
        ["-song", "+0 C302"]
    );
}

#[test]
fn a_corrupt_song_between_stops_the_one_before_it() {
    let cues = [cue(0, 0, LONGEST), cue(10, 1, CORRUPT)];
    assert_eq!(at(&cues, 10), Some((LONGEST, 0.2)));
    assert_eq!(at(&cues, 20), None);
}

#[test]
fn resuming_at_any_tick_gives_what_playing_there_gives() {
    let cues = [
        cue(0, 0, LONG),
        cue(20, 1, SHORT),
        looped(90, 0, SHORT),
        cue(160, 1, SAMPLE),
        cue(170, 0, CORRUPT),
        cue(180, 1, LONGEST),
        cue(200, 0, SAMPLE),
        cue(210, 1, SHORT),
        cue(400, 0, LONG),
        cue(400, 1, LONGEST),
        cue(600, 1, MISSING),
    ];
    let timeline = film(&cues);
    let songs = songs();
    let mut deck = Deck::default();
    let mut actions = Vec::new();
    let mut next = cues.iter().peekable();
    for now in 0..1000 {
        while let Some(cue) = next.next_if(|cue| cue.tick < now) {
            deck.cue(&songs, cue, &mut actions);
        }
        let mut playing = deck;
        playing.expire(now);
        let (resumed, song) = resume(&timeline, &songs, now);
        assert_eq!(resumed, playing, "tick {now}");
        assert_eq!(song, deck.song_at(now), "tick {now}");
    }
}

#[test]
fn a_cue_s_volume_step_picks_the_song_s_percent() {
    let percents: Vec<u32> = [0x00, 0x04, 0x08, 0x0C]
        .map(|flags| music_volume_percent(cue_gain(flags)))
        .into();
    assert_eq!(percents, [6, 31, 56, 81]);
}

#[test]
fn a_missing_bank_or_a_song_that_cannot_play_is_silent_and_unplayable() {
    let timeline = film(&[
        cue(0, 0, SHORT),
        cue(10, 0, CORRUPT),
        cue(20, 0, EMPTY),
        cue(30, 0, SAMPLE),
    ]);
    let cues = timeline.cues_between(0, 1001);
    assert_eq!(songs().playable(&cues), 1);
    let silent = Songs::from_all(&archive(), false);
    assert_eq!(silent.playable(&cues), 0);
    assert!(silent.is_empty() && !songs().is_empty());
    assert_eq!(silent.chunk(SHORT), None);
    assert_eq!(resume(&timeline, &silent, 5).1, None);
    assert!(songs().chunk(SHORT).is_some());
    assert_eq!(songs().chunk(CORRUPT), None);
    assert_eq!(Songs::from_all(b"junk", true), Songs::default());
}

#[test]
fn songs_render_from_the_one_playing_then_in_film_order() {
    let quiet = AudioCue {
        volume: cue_gain(0x04),
        ..cue(300, 0, SHORT)
    };
    let timeline = film(&[
        cue(0, 0, SHORT),
        cue(10, 0, CORRUPT),
        cue(100, 0, LONG),
        quiet,
        cue(500, 0, LONGEST),
        cue(600, 0, LONG),
    ]);
    let songs = songs();
    assert_eq!(
        render_order(&timeline, &songs, 0),
        [(SHORT, 81), (LONG, 81), (SHORT, 31), (LONGEST, 81)]
    );
    // At tick 150 the long song plays: first, then what is ahead, then round to the start.
    assert_eq!(
        render_order(&timeline, &songs, 150),
        [(LONG, 81), (SHORT, 31), (LONGEST, 81), (SHORT, 81)]
    );
}

/// The actions and stop flag of one frame at `now`.
fn frame(playback: &mut Playback, timeline: &FilmTimeline, now: u32) -> (bool, Vec<String>) {
    playback.frame(timeline, &songs(), now);
    let stop = playback.take_stop();
    (stop, playback.take_actions().iter().map(short).collect())
}

#[test]
fn playing_forward_starts_each_cue_once_and_wrapping_stops_the_song() {
    let timeline = film(&[cue(10, 0, LONGEST)]);
    let mut playback = Playback::default();
    assert_eq!(
        frame(&mut playback, &timeline, 0),
        (false, vec!["-song".to_owned()])
    );
    assert_eq!(frame(&mut playback, &timeline, 12).1, ["-0", "+song C012"]);
    assert_eq!(playback.song_now().unwrap().id, LONGEST);
    assert!(frame(&mut playback, &timeline, 20).1.is_empty());
    // Back before the cue: the film wrapped, so the song stops.
    assert_eq!(frame(&mut playback, &timeline, 5), (true, Vec::new()));
    assert_eq!(playback.song_now(), None);
}

#[test]
fn a_reset_resumes_at_the_next_frame() {
    let timeline = film(&[cue(10, 0, LONGEST)]);
    let mut playback = Playback::default();
    frame(&mut playback, &timeline, 12);
    playback.reset();
    assert_eq!(playback.song_now(), None);
    // Nothing to restate before the next frame says where the clock is.
    playback.resume(&timeline, &songs());
    assert!(playback.take_actions().is_empty());
    let (stop, actions) = frame(&mut playback, &timeline, 110);
    assert!(stop);
    assert_eq!(actions, ["+song C012"]);
    assert!((playback.song_now().unwrap().offset - 2.0).abs() < f32::EPSILON);
    // And the next frame starts nothing again.
    assert!(frame(&mut playback, &timeline, 120).1.is_empty());
}

#[test]
fn a_film_load_past_a_cue_at_tick_zero_starts_it() {
    let timeline = film(&[cue(0, 0, LONGEST)]);
    let mut playback = Playback::default();
    playback.reset();
    assert_eq!(frame(&mut playback, &timeline, 8).1, ["+song C012"]);
    // A first frame still on tick 0 leaves the cue to the next.
    playback.reset();
    assert_eq!(frame(&mut playback, &timeline, 0).1, ["-song"]);
    assert_eq!(frame(&mut playback, &timeline, 1).1, ["-0", "+song C012"]);
}

#[test]
fn sound_turned_on_mid_film_starts_the_song_at_its_offset() {
    let timeline = film(&[cue(10, 0, LONGEST)]);
    let mut playback = Playback::default();
    frame(&mut playback, &timeline, 0);
    frame(&mut playback, &timeline, 110);
    playback.resume(&timeline, &songs());
    let actions = playback.take_actions();
    let [Action::StartSong(SongNow { id, offset, .. })] = actions[..] else {
        panic!("{actions:?}");
    };
    assert_eq!(id, LONGEST);
    assert!((offset - 2.0).abs() < f32::EPSILON);
}

/// A session of the test archive whose clock loops back to `first_tick`.
fn session(first_tick: u32) -> Session {
    let mut session = Session::new(SoundBank::from_all(&archive()), songs(), first_tick);
    session.set_song_rate(100);
    session
}

/// The commands in a short form.
fn told(commands: &[Command]) -> Vec<String> {
    commands
        .iter()
        .map(|command| match command {
            Command::StartSample { slot, .. } => format!("+{slot}"),
            Command::StopSample { slot } => format!("-{slot}"),
            Command::StartSong { offset, looped, .. } => format!("+song at {offset} {looped}"),
            Command::StopSong => "-song".to_owned(),
            Command::StopAll => "-all".to_owned(),
            Command::Pause(paused) => format!("pause {paused}"),
            Command::Limit(limit) => format!("limit {limit}"),
        })
        .collect()
}

/// Renders the song the session asks for next as one of `samples` samples; its id and what
/// follows.
fn render_next(session: &mut Session, film: &FilmTimeline, samples: usize) -> (u16, Vec<String>) {
    let request = session.next_song(film).unwrap();
    let commands = session.rendered(request.id, request.volume_percent, vec![0.1; samples]);
    (request.id, told(&commands))
}

#[test]
fn sound_on_mid_film_starts_the_song_once_it_is_rendered() {
    let film = film(&[cue(0, 0, SHORT), looped(100, 1, LONGEST), cue(400, 0, LONG)]);
    let mut session = session(0);
    assert!(
        session.next_song(&film).is_none(),
        "nothing before sound on"
    );
    // Tick 200 is 2 s into the looped song of 4 s; it is not rendered yet.
    assert_eq!(
        told(&session.start(&film, 200)),
        ["limit true", "-all", "-song"]
    );
    let first = session.next_song(&film).unwrap();
    assert_eq!(first.id, LONGEST);
    assert!(session.next_song(&film).is_none(), "one at a time");
    assert_eq!(
        told(&session.rendered(first.id, first.volume_percent, vec![0.1; 500])),
        ["+song at 2 true"]
    );
    // The rest arrive while one plays, and are only kept: film order, round to the start.
    assert_eq!(render_next(&mut session, &film, 10), (LONG, vec![]));
    assert_eq!(render_next(&mut session, &film, 10), (SHORT, vec![]));
    assert!(session.next_song(&film).is_none());
    // The next cue's song is rendered, so it starts with it.
    session.frame(&film, 201, false);
    assert_eq!(
        told(&session.frame(&film, 401, false)),
        ["-song", "-0", "+song at 0 false"]
    );
}

#[test]
fn a_song_arriving_after_its_time_does_not_start() {
    let film = film(&[cue(10, 0, SHORT), cue(500, 0, SAMPLE)]);
    let mut session = session(0);
    session.start(&film, 0);
    let request = session.next_song(&film).unwrap();
    // The song is 1 s: it is over by tick 100.
    session.frame(&film, 100, false);
    assert!(
        session
            .rendered(request.id, request.volume_percent, vec![0.1; 100])
            .is_empty()
    );
    assert_eq!(told(&session.frame(&film, 501, false)), ["+0"]);
}

#[test]
fn a_song_that_renders_to_nothing_stays_silent_and_is_not_asked_again() {
    let film = film(&[cue(0, 0, LONG)]);
    let mut session = session(0);
    session.start(&film, 1);
    assert_eq!(render_next(&mut session, &film, 0), (LONG, vec![]));
    assert!(session.next_song(&film).is_none());
}

#[test]
fn another_output_rate_renders_the_songs_again() {
    let film = film(&[cue(0, 0, LONG)]);
    let mut session = session(0);
    session.start(&film, 1);
    render_next(&mut session, &film, 10);
    assert!(!session.set_song_rate(100));
    assert!(session.set_song_rate(200));
    assert_eq!(session.next_song(&film).unwrap().id, LONG);
}

#[test]
fn samples_start_at_their_cues_and_a_missing_one_leaves_its_slot() {
    let film = film(&[cue(10, 1, SAMPLE), cue(20, 1, MISSING)]);
    let mut session = session(0);
    assert_eq!(
        told(&session.start(&film, 0)),
        ["limit true", "-all", "-song"]
    );
    assert_eq!(told(&session.frame(&film, 11, false)), ["+1"]);
    assert!(session.frame(&film, 21, false).is_empty());
}

#[test]
fn wrapping_stops_every_voice_before_the_cues_from_the_start() {
    let film = film(&[cue(10, 0, SAMPLE), cue(600, 1, SAMPLE)]);
    let mut session = session(0);
    session.start(&film, 500);
    assert_eq!(told(&session.frame(&film, 20, false)), ["-all", "+0"]);
}

#[test]
fn a_wrap_to_a_tick_range_past_a_cue_resumes_instead_of_replaying() {
    // The range starts at tick 300: the sample cued at 10 is not started again, and the
    // looped song cued at 0 is resumed.
    let film = film(&[looped(0, 0, LONG), cue(10, 1, SAMPLE), cue(600, 1, SAMPLE)]);
    let mut session = session(300);
    session.start(&film, 300);
    render_next(&mut session, &film, 300);
    session.frame(&film, 700, false);
    // Tick 310 is 6.2 s after the cue, 0.2 s into the fourth pass of the 2 s song.
    assert_eq!(
        told(&session.frame(&film, 310, false)),
        ["-all", "+song at 0.2 true"]
    );
    assert_eq!(told(&session.frame(&film, 601, false)), ["+1"]);
}

#[test]
fn a_long_frame_starts_the_song_again_where_the_film_is() {
    let film = film(&[cue(0, 0, LONGEST)]);
    let mut session = session(0);
    session.start(&film, 1);
    render_next(&mut session, &film, 400);
    assert!(session.frame(&film, 5, false).is_empty());
    assert_eq!(told(&session.frame(&film, 100, true)), ["+song at 2 false"]);
}

#[test]
fn sound_off_stops_every_voice_and_on_again_resumes() {
    let film = film(&[cue(0, 0, LONGEST)]);
    let mut session = session(0);
    session.start(&film, 1);
    render_next(&mut session, &film, 400);
    assert_eq!(told(&session.stop()), ["-all"]);
    assert_eq!(
        told(&session.start(&film, 150)),
        ["limit true", "-all", "+song at 3 false"]
    );
}

#[test]
fn a_film_with_no_playable_song_is_not_limited() {
    let film = film(&[cue(10, 0, SAMPLE), cue(20, 0, LONG)]);
    // No timbre bank: the song cue counts as unplayable and is silent.
    let mut session = Session::new(
        SoundBank::from_all(&archive()),
        Songs::from_all(&archive(), false),
        0,
    );
    session.set_song_rate(100);
    assert_eq!(session.cue_counts(&film), (1, 2));
    assert_eq!(
        told(&session.start(&film, 0)),
        ["limit false", "-all", "-song"]
    );
    assert_eq!(told(&session.frame(&film, 30, false)), ["+0", "-0"]);
    assert!(session.next_song(&film).is_none());
}
