//! A film's songs, and the rules for which plays when
//! ([`sound.md` § 4.2](../../../research/playone-exe/sound.md#42-a-songs-life)).
//!
//! Two cue slots and one song. The front ends hand [`Playback`] the film clock and carry its
//! [`Action`]s out. Where we differ from the original: a song follows the film's speed, and a
//! seek resumes the song that would be playing.

use std::collections::{BTreeMap, BTreeSet};

use stunt_core::contracts::trajectory::AudioCue;
use stunt_core::flm::{FilmTimeline, TIMELINE_HZ};
use stunt_core::vfs::all_chunks;
use stunt_core::xmidi::{TICKS_PER_SECOND, read_song};

use crate::is_playable;
use crate::sound::{CueCursor, SOUND_CHUNKS};

/// The gain a rendered song plays at, beside the effects at their cue gains.
///
/// Sets music against effects as the original does under Sound Blaster with `AdLib` music,
/// which quarters the effects: from one DOSBox-X recording of `FARMWAR.FLM`
/// (`work/2026-12/2920_song-playback`). Effects are sent at their own gains, so a loud mix
/// passes full scale: both front ends limit a film with songs, and a limiter turns effects
/// down with it.
pub const MUSIC_GAIN: f32 = 6.3;

/// The type byte of a music chunk.
const MUSIC_TYPE: u8 = 3;

/// The film clock's ticks a second, as an integer.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "the timeline rate is a small whole number"
)]
const FILM_HZ: u64 = TIMELINE_HZ as u64;

/// The relative volume a music cue of gain `gain` plays at: the driver's percent for the
/// cue's volume step (`((flags & 0x0F) + 1) * 100 >> 4`).
///
/// An [`AudioCue`] does not keep the flag byte's low two bits, which no music cue of the
/// corpus films sets.
#[must_use]
pub fn music_volume_percent(gain: f32) -> u32 {
    // Between the four gains of `cue_gain`: 0.22, 0.36, 0.6 and 1.0.
    match gain {
        g if g < 0.29 => 6,
        g if g < 0.48 => 31,
        g if g < 0.8 => 56,
        _ => 81,
    }
}

/// A song that can play.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Song {
    /// The chunk, its type byte first.
    chunk: Vec<u8>,
    end_tick: u32,
}

/// The music chunks of one film's `.ALL`, by chunk id.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Songs {
    /// Every music chunk; `None` when it cannot play.
    songs: BTreeMap<u16, Option<Song>>,
}

impl Songs {
    /// The music chunks of the archive `all`. A song plays when it reads, lasts
    /// ([`is_playable`]) and there is a timbre bank (`has_bank`).
    #[must_use]
    pub fn from_all(all: &[u8], has_bank: bool) -> Self {
        Self::from_chunks(all_chunks(all).unwrap_or_default(), has_bank)
    }

    /// The music chunks of `chunks`, `(cue id, chunk)`, as [`Self::from_all`] takes them.
    #[must_use]
    pub fn from_chunks<'a>(
        chunks: impl IntoIterator<Item = (u16, &'a [u8])>,
        has_bank: bool,
    ) -> Self {
        let songs = chunks
            .into_iter()
            .filter(|(id, chunk)| SOUND_CHUNKS.contains(id) && chunk.first() == Some(&MUSIC_TYPE))
            .map(|(id, chunk)| {
                let song = read_song(chunk)
                    .ok()
                    .filter(|song| has_bank && is_playable(song))
                    .map(|song| Song {
                        chunk: chunk.to_vec(),
                        end_tick: song.end_tick,
                    });
                (id, song)
            })
            .collect();
        Self { songs }
    }

    /// Whether there is a music chunk at all, playable or not.
    #[must_use]
    pub fn has_music(&self) -> bool {
        !self.songs.is_empty()
    }

    /// Whether no song can play.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.songs.values().all(Option::is_none)
    }

    /// The chunk of the playable song `id`, as [`read_song`] takes it.
    #[must_use]
    pub fn chunk(&self, id: u16) -> Option<&[u8]> {
        Some(&self.songs.get(&id)?.as_ref()?.chunk)
    }

    /// The length of the playable song `id`, in 120 Hz intervals.
    fn end_tick(&self, id: u16) -> Option<u32> {
        Some(self.songs.get(&id)?.as_ref()?.end_tick)
    }

    /// How many of `cues` start a song that can play.
    #[must_use]
    pub fn playable(&self, cues: &[AudioCue]) -> usize {
        cues.iter()
            .filter(|cue| self.end_tick(cue.sample_id).is_some())
            .count()
    }
}

/// The song that should be sounding, and from where.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SongNow {
    /// Its chunk id.
    pub id: u16,
    /// The relative volume to render it at.
    pub volume_percent: u32,
    /// It starts again at its end.
    pub looped: bool,
    /// Seconds of song already past.
    pub offset: f32,
    /// Seconds to its end, where a looped song starts again; a rendered one has a release
    /// tail past it.
    pub length: f32,
}

/// What a front end does to its voices, in order.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Action {
    /// Stop the sample playing on `slot`.
    StopSample {
        /// The cue slot, 0 or 1.
        slot: u8,
    },
    /// Play sample `id` on `slot`, replacing what plays there; nothing for an id with no
    /// sample.
    StartSample {
        /// Its chunk id.
        id: u16,
        /// The cue slot, 0 or 1.
        slot: u8,
        /// Gain, 0 to 1.
        gain: f32,
        /// Repeats until replaced.
        looped: bool,
    },
    /// Stop the song.
    StopSong,
    /// Play a song, replacing any other.
    StartSong(SongNow),
}

/// The song the player holds.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Current {
    id: u16,
    volume_percent: u32,
    looped: bool,
    end_tick: u32,
    /// The film tick of its cue.
    start: u32,
    slot: usize,
}

impl Current {
    /// Film time past its cue at tick `now`, and its length, both in 1/(`FILM_HZ` x 120) s.
    fn elapsed_and_length(&self, now: u32) -> (u64, u64) {
        let elapsed = u64::from(now.saturating_sub(self.start)) * u64::from(TICKS_PER_SECOND);
        (elapsed, u64::from(self.end_tick) * FILM_HZ)
    }

    fn is_over(&self, now: u32) -> bool {
        let (elapsed, length) = self.elapsed_and_length(now);
        !self.looped && elapsed >= length
    }

    #[expect(
        clippy::cast_precision_loss,
        reason = "an offset and a length of at most ten minutes of song"
    )]
    fn at(&self, now: u32) -> SongNow {
        let (elapsed, length) = self.elapsed_and_length(now);
        let offset = if self.looped {
            elapsed % length.max(1)
        } else {
            elapsed
        };
        let seconds = (FILM_HZ * u64::from(TICKS_PER_SECOND)) as f32;
        SongNow {
            id: self.id,
            volume_percent: self.volume_percent,
            looped: self.looped,
            offset: offset as f32 / seconds,
            length: length as f32 / seconds,
        }
    }
}

/// The two cue slots and the song, as `PLAYONE` keeps them.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Deck {
    /// Which slots are marked as playing music; a cue on a marked slot stops the song, even
    /// one a cue on the other slot has since started.
    music: [bool; 2],
    song: Option<Current>,
}

impl Deck {
    /// Takes the next cue of the film, adding what it asks of the voices to `actions`.
    pub fn cue(&mut self, songs: &Songs, cue: &AudioCue, actions: &mut Vec<Action>) {
        self.expire(cue.tick);
        let slot = usize::from(cue.channel & 1);
        let marked = self.music.get_mut(slot).is_some_and(std::mem::take);
        if marked && self.song.take().is_some() {
            actions.push(Action::StopSong);
        }
        let slot_id = u8::from(slot == 1);
        if !songs.songs.contains_key(&cue.sample_id) {
            actions.push(Action::StartSample {
                id: cue.sample_id,
                slot: slot_id,
                gain: cue.volume,
                looped: cue.looped,
            });
            return;
        }
        if self.song.take().is_some() {
            actions.push(Action::StopSong);
        }
        actions.push(Action::StopSample { slot: slot_id });
        if let Some(mark) = self.music.get_mut(slot) {
            *mark = true;
        }
        if let Some(end_tick) = songs.end_tick(cue.sample_id) {
            let song = Current {
                id: cue.sample_id,
                volume_percent: music_volume_percent(cue.volume),
                looped: cue.looped,
                end_tick,
                start: cue.tick,
                slot,
            };
            self.song = Some(song);
            actions.push(Action::StartSong(song.at(cue.tick)));
        }
    }

    /// Frees the song that reached its end by tick `now`, and its slot.
    ///
    /// With both slots marked, which one the original frees is unread: we free the slot
    /// whose cue started the song.
    pub fn expire(&mut self, now: u32) {
        if let Some(song) = self.song.filter(|song| song.is_over(now)) {
            self.song = None;
            if let Some(mark) = self.music.get_mut(song.slot) {
                *mark = false;
            }
        }
    }

    /// The song sounding at tick `now`, if any.
    #[must_use]
    pub fn song_at(&self, now: u32) -> Option<SongNow> {
        self.song
            .filter(|song| !song.is_over(now))
            .map(|song| song.at(now))
    }
}

/// The state playing from the film's start to tick `now` reaches, having taken the cues
/// before `now`, and the song sounding then.
#[must_use]
pub fn resume(timeline: &FilmTimeline, songs: &Songs, now: u32) -> (Deck, Option<SongNow>) {
    let mut deck = Deck::default();
    let mut actions = Vec::new();
    for cue in timeline.cues_between(0, now) {
        deck.cue(songs, &cue, &mut actions);
        actions.clear();
    }
    deck.expire(now);
    let song = deck.song_at(now);
    (deck, song)
}

/// The songs the film cues, each id and volume once, in the order to render them: the one
/// sounding at tick `now`, then the rest in film order from there, round to the start.
#[must_use]
pub fn render_order(timeline: &FilmTimeline, songs: &Songs, now: u32) -> Vec<(u16, u32)> {
    let cues = timeline.cues_between(0, timeline.total_ticks().saturating_add(1));
    let (past, ahead) = cues.split_at(cues.partition_point(|cue| cue.tick < now));
    let sounding = resume(timeline, songs, now)
        .1
        .map(|song| (song.id, song.volume_percent));
    let mut seen = BTreeSet::new();
    sounding
        .into_iter()
        .chain(
            ahead
                .iter()
                .chain(past)
                .filter(|cue| songs.end_tick(cue.sample_id).is_some())
                .map(|cue| (cue.sample_id, music_volume_percent(cue.volume))),
        )
        .filter(|&song| seen.insert(song))
        .collect()
}

/// A film's sound as it plays: the cue cursor, the slots and what the voices have yet to do.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Playback {
    cursor: CueCursor,
    deck: Deck,
    actions: Vec<Action>,
    stop: bool,
}

impl Playback {
    /// The clock jumped or a film loaded: drops the actions not yet taken and asks for every
    /// voice to stop. The next [`Self::frame`] resumes from where the clock is then.
    pub fn reset(&mut self) {
        self.cursor.reset();
        self.actions.clear();
        self.stop = true;
    }

    /// The clock is at whole tick `now` of `timeline`.
    pub fn frame(&mut self, timeline: &FilmTimeline, songs: &Songs, now: u32) {
        let fresh = self.cursor.tick().is_none();
        let (cues, wrapped) = self.cursor.advance(timeline, now);
        if wrapped {
            self.actions.clear();
            self.stop = true;
            self.deck = Deck::default();
        }
        for cue in cues {
            self.deck.cue(songs, &cue, &mut self.actions);
        }
        if fresh {
            self.resume(timeline, songs);
        }
    }

    /// Starts the song that should be sounding at the last frame's tick, or stops the song:
    /// for sound turned on mid-film, and a frame that let the film fall behind the sound.
    /// Nothing after a [`Self::reset`], whose next frame does it.
    pub fn resume(&mut self, timeline: &FilmTimeline, songs: &Songs) {
        let Some(now) = self.cursor.tick() else {
            return;
        };
        let (deck, song) = resume(timeline, songs, now);
        self.deck = deck;
        self.actions
            .push(song.map_or(Action::StopSong, Action::StartSong));
    }

    /// The whole tick the last frame reached; `None` after a [`Self::reset`].
    #[must_use]
    pub fn tick(&self) -> Option<u32> {
        self.cursor.tick()
    }

    /// The song that should be sounding at the last frame's tick.
    #[must_use]
    pub fn song_now(&self) -> Option<SongNow> {
        self.deck.song_at(self.cursor.tick()?)
    }

    /// The actions since the last call.
    pub fn take_actions(&mut self) -> Vec<Action> {
        std::mem::take(&mut self.actions)
    }

    /// True once after a [`Self::reset`] or a wrap to the film's start: every voice stops,
    /// before the actions are carried out.
    pub fn take_stop(&mut self) -> bool {
        std::mem::take(&mut self.stop)
    }
}
