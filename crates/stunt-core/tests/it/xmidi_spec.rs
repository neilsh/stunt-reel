//! Behaviour tests for `stunt_core::xmidi::read_song` on synthetic items.

use stunt_core::xmidi::{
    ControllerChange, Event, MetaEvent, Note, PitchBend, ProgramChange, SONG_BYTES_LIMIT,
    TICKS_PER_SECOND, Timbre, XmidiError, read_song,
};

use crate::common::xmidi::{DROPPED_EVENTS, EVENTS, iff, item, item_from_chunks};

fn note(tick: u32, duration: u32, channel: u8, key: u8, velocity: u8) -> Note {
    Note {
        tick,
        duration,
        channel,
        key,
        velocity,
    }
}

#[test]
fn reads_the_schema_song() {
    let song = read_song(&item(&EVENTS, Some(&[(68, 0), (36, 127)]))).unwrap();
    assert_eq!(
        song.timbres,
        Some(vec![
            Timbre { patch: 68, bank: 0 },
            Timbre {
                patch: 36,
                bank: 127
            },
        ])
    );
    assert_eq!(
        song.notes,
        [note(0, 120, 0, 60, 100), note(60, 1, 9, 36, 127),]
    );
    assert_eq!(
        song.meta,
        [MetaEvent {
            tick: 0,
            kind: 0x51,
            data: vec![0x07, 0xA1, 0x20],
        }]
    );
    assert!(song.programs.is_empty());
    assert!(song.controllers.is_empty());
    assert_eq!(song.end_tick, 60);
    assert_eq!(song.tempo_us_per_quarter(), Some(500_000));
}

#[test]
fn ticks_do_not_depend_on_the_tempo() {
    let mut events = EVENTS;
    events[3] = 0x0F;
    events[4] = 0x42;
    events[5] = 0x40;
    let song = read_song(&item(&events, Some(&[(68, 0), (36, 127)]))).unwrap();
    assert_eq!(
        song.notes,
        [note(0, 120, 0, 60, 100), note(60, 1, 9, 36, 127),]
    );
    assert_eq!(song.end_tick, 60);
    assert_eq!(song.tempo_us_per_quarter(), Some(1_000_000));
    assert_eq!(TICKS_PER_SECOND, 120);
}

#[test]
fn simultaneous_notes_keep_stream_order() {
    let events = [
        0x90, 0x40, 0x50, 0x10, 0x91, 0x3C, 0x60, 0x20, 0xFF, 0x2F, 0x00,
    ];
    let song = read_song(&item(&events, None)).unwrap();
    assert_eq!(
        song.notes,
        [note(0, 16, 0, 0x40, 0x50), note(0, 32, 1, 0x3C, 0x60),]
    );
    assert_eq!(song.end_tick, 0);
}

#[test]
fn intervals_add_up_and_the_silent_tail_counts() {
    let events = [
        0x7F, 0x7F, 0x90, 0x3C, 0x64, 0x01, 0x7F, 0x01, 0xFF, 0x2F, 0x00,
    ];
    let song = read_song(&item(&events, None)).unwrap();
    assert_eq!(song.notes, [note(254, 1, 0, 0x3C, 0x64)]);
    assert_eq!(song.end_tick, 382);
}

#[test]
fn a_duration_is_a_variable_length_number() {
    let events = [
        0x90, 0x3C, 0x64, 0x81, 0x80, 0x00, 0x90, 0x3E, 0x64, 0xFF, 0xFF, 0xFF, 0x7F, 0xFF, 0x2F,
        0x00,
    ];
    let song = read_song(&item(&events, None)).unwrap();
    assert_eq!(song.notes[0].duration, 16_384);
    assert_eq!(song.notes[1].duration, 268_435_455);
}

#[test]
fn a_five_byte_number_is_refused() {
    let events = [
        0x90, 0x3C, 0x64, 0x80, 0x80, 0x80, 0x80, 0x00, 0xFF, 0x2F, 0x00,
    ];
    assert_eq!(
        read_song(&item(&events, None)),
        Err(XmidiError::BadVlq { offset: 58 })
    );
}

#[test]
fn program_and_controller_changes_carry_channel_and_tick() {
    let events = [0xC2, 0x05, 0x10, 0xB2, 0x07, 0x64, 0xFF, 0x2F, 0x00];
    let song = read_song(&item(&events, None)).unwrap();
    assert_eq!(
        song.programs,
        [ProgramChange {
            tick: 0,
            channel: 2,
            program: 5,
        }]
    );
    assert_eq!(
        song.controllers,
        [ControllerChange {
            tick: 16,
            channel: 2,
            controller: 7,
            value: 100,
        }]
    );
    assert_eq!(song.end_tick, 16);
}

#[test]
fn dropped_messages_keep_the_stream_in_step() {
    let song = read_song(&item(&DROPPED_EVENTS, None)).unwrap();
    assert_eq!(song.notes, [note(6, 5, 0, 0x3C, 0x64)]);
    assert!(song.programs.is_empty());
    assert!(song.controllers.is_empty());
    assert_eq!(
        song.pitch_bends,
        [PitchBend {
            tick: 2,
            channel: 0,
            value: 8192,
        }]
    );
    assert!(song.meta.is_empty());
    assert_eq!(song.end_tick, 6);
}

#[test]
fn events_keep_their_order_across_kinds_at_one_tick() {
    let events = [
        0xC1, 0x05, 0xE1, 0x7F, 0x7F, 0x91, 0x40, 0x50, 0x02, 0xB1, 0x07, 0x40, 0xE1, 0x00, 0x20,
        0x03, 0xFF, 0x2F, 0x00,
    ];
    let song = read_song(&item(&events, None)).unwrap();
    let kinds: Vec<Event> = song.events().collect();
    assert_eq!(
        kinds,
        [
            Event::Program(ProgramChange {
                tick: 0,
                channel: 1,
                program: 5,
            }),
            Event::PitchBend(PitchBend {
                tick: 0,
                channel: 1,
                value: 16383,
            }),
            Event::Note(note(0, 2, 1, 0x40, 0x50)),
            Event::Controller(ControllerChange {
                tick: 0,
                channel: 1,
                controller: 7,
                value: 0x40,
            }),
            Event::PitchBend(PitchBend {
                tick: 0,
                channel: 1,
                value: 4096,
            }),
        ]
    );
    assert!(kinds.iter().all(|event| event.tick() == 0));
}

#[test]
fn meta_events_are_kept_in_order() {
    let events = [
        0xFF, 0x58, 0x04, 0x04, 0x02, 0x18, 0x08, 0xFF, 0x59, 0x02, 0x00, 0x00, 0x05, 0xFF, 0x21,
        0x01, 0x00, 0xFF, 0x2F, 0x00,
    ];
    let song = read_song(&item(&events, None)).unwrap();
    assert_eq!(
        song.meta,
        [
            MetaEvent {
                tick: 0,
                kind: 0x58,
                data: vec![4, 2, 0x18, 8],
            },
            MetaEvent {
                tick: 0,
                kind: 0x59,
                data: vec![0, 0],
            },
            MetaEvent {
                tick: 5,
                kind: 0x21,
                data: vec![0],
            },
        ]
    );
    assert_eq!(song.end_tick, 5);
    assert_eq!(song.tempo_us_per_quarter(), None);
}

#[test]
fn padding_is_accepted() {
    let mut padded = EVENTS.to_vec();
    padded.push(0x00);
    let song = read_song(&item(&padded, None)).unwrap();
    assert_eq!(song.end_tick, 60);
    assert_eq!(song.timbres, None);

    let mut chunks = iff(*b"RBRN", &[1, 2, 3]);
    chunks.extend_from_slice(&iff(*b"EVNT", &EVENTS));
    let song = read_song(&item_from_chunks(&chunks, 1, 1)).unwrap();
    assert_eq!(song.end_tick, 60);

    let song = read_song(&item(&EVENTS, Some(&[]))).unwrap();
    assert_eq!(song.timbres, Some(vec![]));
}

#[test]
fn bytes_after_the_end_are_refused() {
    let mut events = EVENTS.to_vec();
    events.extend_from_slice(&[0x00, 0x00]);
    assert_eq!(
        read_song(&item(&events, None)),
        Err(XmidiError::TrailingBytes { offset: 73 })
    );

    let mut events = EVENTS.to_vec();
    events.push(0x01);
    assert_eq!(
        read_song(&item(&events, None)),
        Err(XmidiError::TrailingBytes { offset: 73 })
    );

    let mut bytes = item(&EVENTS, None);
    let before = bytes.len();
    bytes.push(0);
    assert_eq!(
        read_song(&bytes),
        Err(XmidiError::TrailingBytes { offset: before })
    );
}

#[test]
fn a_chunk_length_past_its_parent_is_refused() {
    let mut bytes = item(&EVENTS, None);
    bytes[51..55].copy_from_slice(&u32::MAX.to_be_bytes());
    assert_eq!(
        read_song(&bytes),
        Err(XmidiError::ChunkOverrun {
            offset: 47,
            len: u32::MAX,
            available: 18,
        })
    );
}

#[test]
fn a_timbre_count_must_match_its_length() {
    let mut bytes = item(&EVENTS, Some(&[(1, 2)]));
    bytes[55] = 2;
    assert_eq!(
        read_song(&bytes),
        Err(XmidiError::BadTimbres { offset: 47, len: 4 })
    );
}

#[test]
fn an_event_cut_off_by_the_chunk_end_is_refused() {
    assert_eq!(
        read_song(&item(&[0x90, 0x3C, 0x64, 0x81], None)),
        Err(XmidiError::Truncated { offset: 55 })
    );
    assert_eq!(
        read_song(&item(&[0xFF, 0x51, 0x7F, 0x00], None)),
        Err(XmidiError::Truncated { offset: 55 })
    );
}

#[test]
fn the_song_count_must_be_one() {
    let chunks = iff(*b"EVNT", &EVENTS);
    for (declared, forms) in [(2u16, 1usize), (1, 0), (1, 2)] {
        assert_eq!(
            read_song(&item_from_chunks(&chunks, declared, forms)),
            Err(XmidiError::SongCount { declared, forms })
        );
    }
}

#[test]
fn structural_faults_are_typed() {
    assert_eq!(read_song(&[]), Err(XmidiError::Empty));

    let mut bytes = item(&EVENTS, None);
    bytes[0] = 2;
    assert_eq!(read_song(&bytes), Err(XmidiError::NotMusic { kind: 2 }));

    let mut bytes = item(&EVENTS, None);
    bytes[9..13].copy_from_slice(b"XDIZ");
    assert_eq!(
        read_song(&bytes),
        Err(XmidiError::BadChunk {
            offset: 9,
            expected: *b"XDIR",
            found: *b"XDIZ",
        })
    );

    assert_eq!(
        read_song(&item_from_chunks(&iff(*b"TIMB", &[0, 0]), 1, 1)),
        Err(XmidiError::MissingEvents)
    );

    let mut chunks = iff(*b"EVNT", &EVENTS);
    chunks.extend_from_slice(&iff(*b"EVNT", &EVENTS));
    assert_eq!(
        read_song(&item_from_chunks(&chunks, 1, 1)),
        Err(XmidiError::DuplicateChunk {
            offset: 73,
            id: *b"EVNT",
        })
    );

    assert_eq!(
        read_song(&item(&[0x90, 0x3C, 0x64, 0x01, 0x05], None)),
        Err(XmidiError::MissingEnd)
    );
    assert_eq!(
        read_song(&item(&[0x3C, 0xF5], None)),
        Err(XmidiError::UnknownStatus {
            offset: 56,
            byte: 0xF5,
        })
    );
    assert_eq!(
        read_song(&vec![3u8; SONG_BYTES_LIMIT + 1]),
        Err(XmidiError::TooLarge {
            len: SONG_BYTES_LIMIT + 1,
            limit: SONG_BYTES_LIMIT,
        })
    );
}
