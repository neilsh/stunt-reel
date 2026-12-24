//! Reads a type-3 sound item's Miles XMIDI song into timed events
//! ([`xmidi.md`](../../../research/formats/audio/xmidi.md)).

/// Interval ticks a second, whatever the song's tempo (`xmidi.md` § 3.2).
pub const TICKS_PER_SECOND: u32 = 120;

/// The longest item `read_song` accepts, in bytes.
///
/// The longest of the 29 `.XMA` songs is 4,271 bytes; 1 MiB leaves a wide margin for the
/// copies not measured, and bounds the decoded song to about 12 bytes per input byte. Within
/// it no tick can pass `u32::MAX` (127 a byte, plus a 4-byte duration below 2^28).
pub const SONG_BYTES_LIMIT: usize = 1024 * 1024;

/// One `TIMB` (patch, bank) pair.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Timbre {
    /// Patch byte.
    pub patch: u8,
    /// Bank byte.
    pub bank: u8,
}

/// A note-on (`0x9n`) with its XMIDI duration.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Note {
    /// Onset tick at 120 Hz.
    pub tick: u32,
    /// Duration in ticks.
    pub duration: u32,
    /// Status low nibble, `0..=15`.
    pub channel: u8,
    /// Key byte.
    pub key: u8,
    /// Velocity byte.
    pub velocity: u8,
}

/// A program change (`0xCn`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ProgramChange {
    /// Tick at 120 Hz.
    pub tick: u32,
    /// Status low nibble, `0..=15`.
    pub channel: u8,
    /// Program byte.
    pub program: u8,
}

/// A controller change (`0xBn`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ControllerChange {
    /// Tick at 120 Hz.
    pub tick: u32,
    /// Status low nibble, `0..=15`.
    pub channel: u8,
    /// Controller byte.
    pub controller: u8,
    /// Value byte.
    pub value: u8,
}

/// A pitch bend (`0xEn`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PitchBend {
    /// Tick at 120 Hz.
    pub tick: u32,
    /// Status low nibble, `0..=15`.
    pub channel: u8,
    /// The 14-bit wheel value from the two data bytes' low 7 bits; `8192` is centre.
    pub value: u16,
}

/// Which list the next event of a song comes from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EventKind {
    /// [`XmidiSong::notes`].
    Note,
    /// [`XmidiSong::programs`].
    Program,
    /// [`XmidiSong::controllers`].
    Controller,
    /// [`XmidiSong::pitch_bends`].
    PitchBend,
}

/// One channel event of a song.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Event {
    /// A note-on with its duration.
    Note(Note),
    /// A program change.
    Program(ProgramChange),
    /// A controller change.
    Controller(ControllerChange),
    /// A pitch bend.
    PitchBend(PitchBend),
}

impl Event {
    /// The tick the event happens on.
    #[must_use]
    pub fn tick(&self) -> u32 {
        match self {
            Self::Note(e) => e.tick,
            Self::Program(e) => e.tick,
            Self::Controller(e) => e.tick,
            Self::PitchBend(e) => e.tick,
        }
    }
}

/// A meta event (`0xFF`) other than the end (`0x2F`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MetaEvent {
    /// Tick at 120 Hz.
    pub tick: u32,
    /// Meta kind byte.
    pub kind: u8,
    /// Payload bytes.
    pub data: Vec<u8>,
}

/// A song read from a type-3 item.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct XmidiSong {
    /// `TIMB` (patch, bank) pairs; `None` when the song has no `TIMB`.
    pub timbres: Option<Vec<Timbre>>,
    /// Note-ons, in stream order (so equal ticks keep their order).
    pub notes: Vec<Note>,
    /// Program changes (`0xCn`), in stream order.
    pub programs: Vec<ProgramChange>,
    /// Controller changes (`0xBn`), in stream order.
    pub controllers: Vec<ControllerChange>,
    /// Pitch bends (`0xEn`), in stream order.
    pub pitch_bends: Vec<PitchBend>,
    /// The kind of each note, program change, controller change and pitch bend, in stream
    /// order, which [`Self::events`] merges the lists by.
    pub order: Vec<EventKind>,
    /// Meta events (`0xFF`) other than the end (`0x2F`), in stream order.
    pub meta: Vec<MetaEvent>,
    /// Tick of the end event: the song's length, silent tail included.
    pub end_tick: u32,
}

impl XmidiSong {
    /// The notes, program changes, controller changes and pitch bends in stream order.
    pub fn events(&self) -> impl Iterator<Item = Event> + '_ {
        let mut notes = self.notes.iter().copied();
        let mut programs = self.programs.iter().copied();
        let mut controllers = self.controllers.iter().copied();
        let mut bends = self.pitch_bends.iter().copied();
        self.order.iter().filter_map(move |kind| match kind {
            EventKind::Note => notes.next().map(Event::Note),
            EventKind::Program => programs.next().map(Event::Program),
            EventKind::Controller => controllers.next().map(Event::Controller),
            EventKind::PitchBend => bends.next().map(Event::PitchBend),
        })
    }

    /// Microseconds a quarter note from the first tempo event (`0x51`), if it has 3 data bytes.
    #[must_use]
    pub fn tempo_us_per_quarter(&self) -> Option<u32> {
        let tempo = self.meta.iter().find(|event| event.kind == 0x51)?;
        let [d0, d1, d2] = tempo.data.as_slice() else {
            return None;
        };
        Some(u32::from_be_bytes([0, *d0, *d1, *d2]))
    }
}

/// A structural fault in a type-3 item; every `offset` is a byte offset into the item.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum XmidiError {
    /// The item is empty.
    #[error("empty XMIDI item")]
    Empty,
    /// The type byte is not `3`.
    #[error("type byte {kind} is not a music (type 3) item")]
    NotMusic {
        /// The type byte found at offset 0.
        kind: u8,
    },
    /// The item is longer than `SONG_BYTES_LIMIT`.
    #[error("XMIDI item of {len} bytes exceeds the {limit}-byte limit")]
    TooLarge {
        /// Item length in bytes.
        len: usize,
        /// The limit it exceeds.
        limit: usize,
    },
    /// A chunk id or form type is not the expected one.
    #[error("chunk at {offset:#x} is {found:?}, expected {expected:?}")]
    BadChunk {
        /// Offset of the id found.
        offset: usize,
        /// The id expected.
        expected: [u8; 4],
        /// The id found.
        found: [u8; 4],
    },
    /// A chunk header, form type or chunk body needs more bytes than its parent has.
    #[error("chunk at {offset:#x} needs {len} bytes but its parent has {available}")]
    ChunkOverrun {
        /// Offset of the chunk (or form type).
        offset: usize,
        /// Bytes needed.
        len: u32,
        /// Bytes available in the parent.
        available: usize,
    },
    /// `INFO` is shorter than 2 bytes.
    #[error("INFO chunk at {offset:#x} is {len} bytes, shorter than 2")]
    BadInfo {
        /// Offset of the `INFO` chunk.
        offset: usize,
        /// Its declared length.
        len: u32,
    },
    /// `INFO`'s count is not 1, or the `CAT` holds other than one `FORM`.
    #[error("INFO declares {declared} songs and the CAT holds {forms} forms, expected 1 and 1")]
    SongCount {
        /// Count declared by `INFO`.
        declared: u16,
        /// `FORM` chunks found in the `CAT`.
        forms: usize,
    },
    /// `TIMB` is shorter than 2 bytes, or its length is not `2 + 2 x count`.
    #[error("TIMB chunk at {offset:#x} has length {len}, not 2 + 2 x its count")]
    BadTimbres {
        /// Offset of the `TIMB` chunk.
        offset: usize,
        /// Its declared length.
        len: u32,
    },
    /// A second `TIMB` or `EVNT` in the song form.
    #[error("duplicate chunk {id:?} at {offset:#x}")]
    DuplicateChunk {
        /// Offset of the duplicate chunk.
        offset: usize,
        /// Its id.
        id: [u8; 4],
    },
    /// The song form has no `EVNT`.
    #[error("song form has no EVNT chunk")]
    MissingEvents,
    /// A variable-length number is longer than 4 bytes.
    #[error("variable-length number at {offset:#x} is longer than 4 bytes")]
    BadVlq {
        /// Offset of its first byte.
        offset: usize,
    },
    /// An event runs past the end of `EVNT`.
    #[error("event at {offset:#x} runs past the end of EVNT")]
    Truncated {
        /// Offset of the event's status byte.
        offset: usize,
    },
    /// A status byte outside the table in `xmidi.md` § 3.1.
    #[error("unknown status byte {byte:#04x} at {offset:#x}")]
    UnknownStatus {
        /// Offset of the status byte.
        offset: usize,
        /// The status byte found.
        byte: u8,
    },
    /// A tick or tick plus duration passes `u32::MAX`.
    #[error("tick overflow at the event at {offset:#x}")]
    TickOverflow {
        /// Offset of the event's status byte.
        offset: usize,
    },
    /// `EVNT` ends with no `0x2F` end meta event.
    #[error("EVNT ends without an end event")]
    MissingEnd,
    /// Bytes after the end event (other than one `0x00`), or after the `CAT`.
    #[error("unexpected trailing bytes from {offset:#x}")]
    TrailingBytes {
        /// Offset of the first trailing byte.
        offset: usize,
    },
}

/// One IFF chunk inside `item[..end]`, its 8-byte header at `pos`.
#[derive(Debug, Clone, Copy)]
struct Chunk {
    /// The 4-byte chunk id.
    id: [u8; 4],
    /// Offset of the chunk header.
    offset: usize,
    /// Declared body length.
    len: u32,
    /// Offset of the first body byte.
    body_start: usize,
    /// Offset one past the last body byte.
    body_end: usize,
    /// Offset of the next chunk (past the pad byte when the length is odd).
    next: usize,
}

/// The events read from one `EVNT` body.
#[derive(Debug, Default)]
struct Events {
    /// Note-ons, in stream order.
    notes: Vec<Note>,
    /// Program changes, in stream order.
    programs: Vec<ProgramChange>,
    /// Controller changes, in stream order.
    controllers: Vec<ControllerChange>,
    /// Pitch bends, in stream order.
    pitch_bends: Vec<PitchBend>,
    /// The kind of each of the four lists' events, in stream order.
    order: Vec<EventKind>,
    /// Meta events other than the end, in stream order.
    meta: Vec<MetaEvent>,
    /// Tick of the end event.
    end_tick: u32,
}

/// The chunk at `pos` inside `item[..end]`, delimiting its body within `end`.
fn read_chunk(item: &[u8], pos: usize, end: usize) -> Result<Chunk, XmidiError> {
    let available = end.saturating_sub(pos);
    if available < 8 {
        return Err(XmidiError::ChunkOverrun {
            offset: pos,
            len: 8,
            available,
        });
    }
    // The guard above puts 8 header bytes in `item[pos..end]`, so this cannot miss.
    let Some(header) = item.get(pos..end).and_then(<[u8]>::first_chunk::<8>) else {
        return Err(XmidiError::ChunkOverrun {
            offset: pos,
            len: 8,
            available,
        });
    };
    let &[b0, b1, b2, b3, b4, b5, b6, b7] = header;
    let id = [b0, b1, b2, b3];
    let len = u32::from_be_bytes([b4, b5, b6, b7]);
    let body_start = pos.saturating_add(8);
    let body_available = end.saturating_sub(body_start);
    let len_usize = usize::try_from(len).map_err(|_| XmidiError::ChunkOverrun {
        offset: pos,
        len,
        available: body_available,
    })?;
    if len_usize > body_available {
        return Err(XmidiError::ChunkOverrun {
            offset: pos,
            len,
            available: body_available,
        });
    }
    // `len_usize <= body_available`, so this sum cannot saturate.
    let body_end = body_start.saturating_add(len_usize);
    let next = if len % 2 == 1 && body_end < end {
        body_end.saturating_add(1)
    } else {
        body_end
    };
    Ok(Chunk {
        id,
        offset: pos,
        len,
        body_start,
        body_end,
        next,
    })
}

/// The 4-byte id at `pos` inside `item[..end]`, which must equal `expected`.
fn expect_id(item: &[u8], pos: usize, end: usize, expected: [u8; 4]) -> Result<(), XmidiError> {
    let available = end.saturating_sub(pos);
    if available < 4 {
        return Err(XmidiError::ChunkOverrun {
            offset: pos,
            len: 4,
            available,
        });
    }
    // The guard above puts 4 id bytes in `item[pos..end]`, so this cannot miss.
    let Some(found) = item.get(pos..end).and_then(<[u8]>::first_chunk::<4>) else {
        return Err(XmidiError::ChunkOverrun {
            offset: pos,
            len: 4,
            available,
        });
    };
    if *found != expected {
        return Err(XmidiError::BadChunk {
            offset: pos,
            expected,
            found: *found,
        });
    }
    Ok(())
}

/// The byte at `pos` inside `item[..end]`.
fn byte_at(item: &[u8], pos: usize, end: usize) -> Option<u8> {
    if pos >= end {
        return None;
    }
    item.get(pos).copied()
}

/// The `len` bytes at `pos` inside `item[..end]`.
fn slice_at(item: &[u8], pos: usize, len: usize, end: usize) -> Option<&[u8]> {
    let stop = pos.checked_add(len)?;
    if stop > end {
        return None;
    }
    item.get(pos..stop)
}

/// Reads one song from a type-3 sound item, its `0x03` type byte first, as `decode_sample`
/// takes its payload.
///
/// # Errors
/// An [`XmidiError`] naming the first structural fault (see each variant).
pub fn read_song(item: &[u8]) -> Result<XmidiSong, XmidiError> {
    let (&kind, _) = item.split_first().ok_or(XmidiError::Empty)?;
    if kind != 3 {
        return Err(XmidiError::NotMusic { kind });
    }
    if item.len() > SONG_BYTES_LIMIT {
        return Err(XmidiError::TooLarge {
            len: item.len(),
            limit: SONG_BYTES_LIMIT,
        });
    }
    let end = item.len();
    let xdir = read_chunk(item, 1, end)?;
    if xdir.id != *b"FORM" {
        return Err(XmidiError::BadChunk {
            offset: xdir.offset,
            expected: *b"FORM",
            found: xdir.id,
        });
    }
    expect_id(item, xdir.body_start, xdir.body_end, *b"XDIR")?;
    let info_pos = xdir
        .body_start
        .checked_add(4)
        .ok_or_else(|| XmidiError::ChunkOverrun {
            offset: xdir.body_start,
            len: 4,
            available: xdir.body_end.saturating_sub(xdir.body_start),
        })?;
    let info = read_chunk(item, info_pos, xdir.body_end)?;
    if info.id != *b"INFO" {
        return Err(XmidiError::BadChunk {
            offset: info.offset,
            expected: *b"INFO",
            found: info.id,
        });
    }
    if info.len < 2 {
        return Err(XmidiError::BadInfo {
            offset: info.offset,
            len: info.len,
        });
    }
    let count_bytes =
        slice_at(item, info.body_start, 2, info.body_end).ok_or(XmidiError::BadInfo {
            offset: info.offset,
            len: info.len,
        })?;
    let count_array: [u8; 2] = count_bytes.try_into().map_err(|_| XmidiError::BadInfo {
        offset: info.offset,
        len: info.len,
    })?;
    let declared = u16::from_le_bytes(count_array);

    let cat = read_chunk(item, xdir.next, end)?;
    if cat.id != *b"CAT " {
        return Err(XmidiError::BadChunk {
            offset: cat.offset,
            expected: *b"CAT ",
            found: cat.id,
        });
    }
    expect_id(item, cat.body_start, cat.body_end, *b"XMID")?;
    let mut pos = cat
        .body_start
        .checked_add(4)
        .ok_or_else(|| XmidiError::ChunkOverrun {
            offset: cat.body_start,
            len: 4,
            available: cat.body_end.saturating_sub(cat.body_start),
        })?;
    let mut forms: Vec<(usize, usize)> = Vec::new();
    while pos < cat.body_end {
        let form = read_chunk(item, pos, cat.body_end)?;
        if form.id != *b"FORM" {
            return Err(XmidiError::BadChunk {
                offset: form.offset,
                expected: *b"FORM",
                found: form.id,
            });
        }
        forms.push((form.body_start, form.body_end));
        pos = form.next;
    }
    if declared != 1 || forms.len() != 1 {
        return Err(XmidiError::SongCount {
            declared,
            forms: forms.len(),
        });
    }
    if cat.next != end {
        return Err(XmidiError::TrailingBytes { offset: cat.next });
    }
    let &(form_start, form_end) = forms.first().ok_or(XmidiError::SongCount {
        declared,
        forms: forms.len(),
    })?;
    expect_id(item, form_start, form_end, *b"XMID")?;
    let mut pos = form_start
        .checked_add(4)
        .ok_or_else(|| XmidiError::ChunkOverrun {
            offset: form_start,
            len: 4,
            available: form_end.saturating_sub(form_start),
        })?;
    let mut timbres: Option<Vec<Timbre>> = None;
    let mut events_range: Option<(usize, usize)> = None;
    while pos < form_end {
        let chunk = read_chunk(item, pos, form_end)?;
        if chunk.id == *b"TIMB" {
            if timbres.is_some() {
                return Err(XmidiError::DuplicateChunk {
                    offset: chunk.offset,
                    id: chunk.id,
                });
            }
            if chunk.len < 2 {
                return Err(XmidiError::BadTimbres {
                    offset: chunk.offset,
                    len: chunk.len,
                });
            }
            let body = slice_at(item, chunk.body_start, 2, chunk.body_end).ok_or(
                XmidiError::BadTimbres {
                    offset: chunk.offset,
                    len: chunk.len,
                },
            )?;
            let count_array: [u8; 2] = body.try_into().map_err(|_| XmidiError::BadTimbres {
                offset: chunk.offset,
                len: chunk.len,
            })?;
            let count = u16::from_le_bytes(count_array);
            let count_usize = usize::from(count);
            let expected_len = count_usize
                .checked_mul(2)
                .and_then(|doubled| doubled.checked_add(2))
                .ok_or(XmidiError::BadTimbres {
                    offset: chunk.offset,
                    len: chunk.len,
                })?;
            let len_usize = usize::try_from(chunk.len).map_err(|_| XmidiError::BadTimbres {
                offset: chunk.offset,
                len: chunk.len,
            })?;
            if len_usize != expected_len {
                return Err(XmidiError::BadTimbres {
                    offset: chunk.offset,
                    len: chunk.len,
                });
            }
            let pair_start = chunk
                .body_start
                .checked_add(2)
                .ok_or(XmidiError::BadTimbres {
                    offset: chunk.offset,
                    len: chunk.len,
                })?;
            let pairs = slice_at(
                item,
                pair_start,
                count_usize.checked_mul(2).ok_or(XmidiError::BadTimbres {
                    offset: chunk.offset,
                    len: chunk.len,
                })?,
                chunk.body_end,
            )
            .ok_or(XmidiError::BadTimbres {
                offset: chunk.offset,
                len: chunk.len,
            })?;
            let mut parsed = Vec::with_capacity(count_usize);
            for &[patch, bank] in pairs.as_chunks::<2>().0 {
                parsed.push(Timbre { patch, bank });
            }
            timbres = Some(parsed);
        } else if chunk.id == *b"EVNT" {
            if events_range.is_some() {
                return Err(XmidiError::DuplicateChunk {
                    offset: chunk.offset,
                    id: chunk.id,
                });
            }
            events_range = Some((chunk.body_start, chunk.body_end));
        }
        pos = chunk.next;
    }
    let (events_start, events_end) = events_range.ok_or(XmidiError::MissingEvents)?;
    let events = read_events(item, events_start, events_end)?;
    Ok(XmidiSong {
        timbres,
        notes: events.notes,
        programs: events.programs,
        controllers: events.controllers,
        pitch_bends: events.pitch_bends,
        order: events.order,
        meta: events.meta,
        end_tick: events.end_tick,
    })
}

/// A variable-length number at `pos` inside `item[..end]`, for the event at `status_offset`.
fn read_vlq(
    item: &[u8],
    pos: usize,
    end: usize,
    status_offset: usize,
) -> Result<(u32, usize), XmidiError> {
    let first = pos;
    let mut value: u32 = 0;
    let mut at = pos;
    for _ in 0..4 {
        let byte = byte_at(item, at, end).ok_or(XmidiError::Truncated {
            offset: status_offset,
        })?;
        at = at.checked_add(1).ok_or(XmidiError::Truncated {
            offset: status_offset,
        })?;
        value = value
            .checked_mul(128)
            .and_then(|value| value.checked_add(u32::from(byte & 0x7F)))
            .ok_or(XmidiError::BadVlq { offset: first })?;
        if byte & 0x80 == 0 {
            return Ok((value, at));
        }
    }
    Err(XmidiError::BadVlq { offset: first })
}

/// Consumes `len` bytes at `pos` for the event at `status_offset`, returning them and the
/// following position.
fn take(
    item: &[u8],
    pos: usize,
    len: usize,
    end: usize,
    status_offset: usize,
) -> Result<(&[u8], usize), XmidiError> {
    let bytes = slice_at(item, pos, len, end).ok_or(XmidiError::Truncated {
        offset: status_offset,
    })?;
    let next = pos.checked_add(len).ok_or(XmidiError::Truncated {
        offset: status_offset,
    })?;
    Ok((bytes, next))
}

/// Consumes `N` bytes at `pos` for the event at `status_offset`, returning them as a
/// fixed-size array and the following position.
fn take_array<const N: usize>(
    item: &[u8],
    pos: usize,
    end: usize,
    status_offset: usize,
) -> Result<(&[u8; N], usize), XmidiError> {
    let bytes = item
        .get(pos..end)
        .and_then(<[u8]>::first_chunk::<N>)
        .ok_or(XmidiError::Truncated {
            offset: status_offset,
        })?;
    // The `first_chunk` above puts `pos + N` within `end`, so this cannot saturate.
    Ok((bytes, pos.saturating_add(N)))
}

/// The events in `item[start..end]`, stopping at the `0x2F` end meta event.
fn read_events(item: &[u8], start: usize, end: usize) -> Result<Events, XmidiError> {
    let mut events = Events::default();
    let mut pos = start;
    let mut tick: u32 = 0;
    loop {
        if pos >= end {
            return Err(XmidiError::MissingEnd);
        }
        let status_offset = pos;
        let byte = byte_at(item, pos, end).ok_or(XmidiError::MissingEnd)?;
        pos = pos.checked_add(1).ok_or(XmidiError::Truncated {
            offset: status_offset,
        })?;
        if byte < 0x80 {
            tick = tick
                .checked_add(u32::from(byte))
                .ok_or(XmidiError::TickOverflow {
                    offset: status_offset,
                })?;
            continue;
        }
        let channel = byte & 0x0F;
        if byte == 0xF0 || byte == 0xF7 {
            let (size, after_size) = read_vlq(item, pos, end, status_offset)?;
            let size_usize = usize::try_from(size).map_err(|_| XmidiError::Truncated {
                offset: status_offset,
            })?;
            let (_, after) = take(item, after_size, size_usize, end, status_offset)?;
            pos = after;
            continue;
        }
        if byte == 0xFF {
            let (&[kind], after_kind) = take_array::<1>(item, pos, end, status_offset)?;
            let (size, after_size) = read_vlq(item, after_kind, end, status_offset)?;
            let size_usize = usize::try_from(size).map_err(|_| XmidiError::Truncated {
                offset: status_offset,
            })?;
            let (data, after) = take(item, after_size, size_usize, end, status_offset)?;
            pos = after;
            if kind == 0x2F {
                let rest = item.get(pos..end).unwrap_or(&[]);
                if !(rest.is_empty() || rest == [0x00]) {
                    return Err(XmidiError::TrailingBytes { offset: pos });
                }
                events.end_tick = tick;
                return Ok(events);
            }
            events.meta.push(MetaEvent {
                tick,
                kind,
                data: data.to_vec(),
            });
            continue;
        }
        match byte & 0xF0 {
            0x90 => {
                let (&[key, velocity], after) = take_array::<2>(item, pos, end, status_offset)?;
                let (duration, after_duration) = read_vlq(item, after, end, status_offset)?;
                tick.checked_add(duration).ok_or(XmidiError::TickOverflow {
                    offset: status_offset,
                })?;
                events.notes.push(Note {
                    tick,
                    duration,
                    channel,
                    key,
                    velocity,
                });
                events.order.push(EventKind::Note);
                pos = after_duration;
            }
            0xB0 => {
                let (&[controller, value], after) = take_array::<2>(item, pos, end, status_offset)?;
                events.controllers.push(ControllerChange {
                    tick,
                    channel,
                    controller,
                    value,
                });
                events.order.push(EventKind::Controller);
                pos = after;
            }
            0xC0 => {
                let (&[program], after) = take_array::<1>(item, pos, end, status_offset)?;
                events.programs.push(ProgramChange {
                    tick,
                    channel,
                    program,
                });
                events.order.push(EventKind::Program);
                pos = after;
            }
            0xE0 => {
                let (&[low, high], after) = take_array::<2>(item, pos, end, status_offset)?;
                events.pitch_bends.push(PitchBend {
                    tick,
                    channel,
                    value: u16::from(low & 0x7F) | (u16::from(high & 0x7F) << 7),
                });
                events.order.push(EventKind::PitchBend);
                pos = after;
            }
            0x80 | 0xA0 => {
                let (_, after) = take_array::<2>(item, pos, end, status_offset)?;
                pos = after;
            }
            0xD0 => {
                let (_, after) = take_array::<1>(item, pos, end, status_offset)?;
                pos = after;
            }
            _ => {
                return Err(XmidiError::UnknownStatus {
                    offset: status_offset,
                    byte,
                });
            }
        }
    }
}
