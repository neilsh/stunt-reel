//! A film's sound for a player that mixes its own voices (#2921): [`Playback`]'s actions as
//! [`Mixer`](crate::mixer::Mixer) commands, and which song to render next. The page's
//! `music.ts` does the same for Web Audio.
//!
//! The caller renders the songs [`Session::next_song`] asks for, away from its frame loop,
//! and hands each back to [`Session::rendered`].

use std::collections::BTreeMap;
use std::sync::Arc;

use stunt_core::flm::FilmTimeline;

use crate::mixer::Command;
use crate::music::{Action, Playback, SongNow, Songs, render_order};
use crate::sound::{SoundBank, pcm};

/// A song to render: [`crate::render_song`] of `chunk` at `volume_percent`, at the rate
/// [`Session::set_song_rate`] was given.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SongRequest {
    /// Its chunk id.
    pub id: u16,
    /// The relative volume to render it at.
    pub volume_percent: u32,
    /// The chunk, as [`stunt_core::xmidi::read_song`] takes it.
    pub chunk: Vec<u8>,
}

/// A decoded sample, ready for a voice.
#[derive(Debug, Clone)]
struct Sample {
    pcm: Arc<[f32]>,
    rate_hz: u32,
}

/// One film's sounds and where its playback is.
#[derive(Debug, Clone)]
pub struct Session {
    sounds: SoundBank,
    samples: BTreeMap<u16, Sample>,
    songs: Songs,
    playback: Playback,
    /// The first tick the film clock loops to.
    first_tick: u32,
    song_rate_hz: u32,
    /// The songs rendered so far, by id and volume; `None` for one that renders to nothing.
    rendered: BTreeMap<(u16, u32), Option<Arc<[f32]>>>,
    /// The song asked for and not yet back.
    pending: Option<(u16, u32)>,
    /// Every song the film cues has been rendered.
    complete: bool,
    /// The mixer has been told to play a song and not to stop it.
    playing: bool,
}

impl Session {
    /// A film with samples `sounds` and songs `songs`, whose clock loops back to
    /// `first_tick`.
    #[must_use]
    pub fn new(sounds: SoundBank, songs: Songs, first_tick: u32) -> Self {
        let samples = sounds
            .ids()
            .filter_map(|id| {
                let sample = sounds.get(id)?;
                let held = Sample {
                    pcm: pcm(sample).into(),
                    rate_hz: sample.rate_hz,
                };
                Some((id, held))
            })
            .collect();
        Self {
            sounds,
            samples,
            songs,
            playback: Playback::default(),
            first_tick,
            song_rate_hz: 0,
            rendered: BTreeMap::new(),
            pending: None,
            complete: false,
            playing: false,
        }
    }

    /// Songs render at `rate_hz` from now on; drops those rendered at another rate. Returns
    /// whether it did, so the caller drops a render still under way.
    pub fn set_song_rate(&mut self, rate_hz: u32) -> bool {
        if rate_hz == self.song_rate_hz {
            return false;
        }
        self.song_rate_hz = rate_hz;
        self.rendered.clear();
        self.pending = None;
        self.complete = false;
        true
    }

    /// `(playable, total)`: how many of `timeline`'s cues have a sample or a song that can
    /// play, and how many cues it has.
    #[must_use]
    pub fn cue_counts(&self, timeline: &FilmTimeline) -> (usize, usize) {
        let cues = timeline.cues_between(0, timeline.total_ticks().saturating_add(1));
        let (samples, total) = self.sounds.playable(timeline);
        (samples + self.songs.playable(&cues), total)
    }

    /// Sound was turned on with the clock at whole tick `now`: resumes the song that should
    /// be sounding.
    pub fn start(&mut self, timeline: &FilmTimeline, now: u32) -> Vec<Command> {
        self.playback.reset();
        self.playback.frame(timeline, &self.songs, now);
        let mut commands = vec![Command::Limit(!self.songs.is_empty())];
        commands.extend(self.drain());
        commands
    }

    /// Sound was turned off.
    pub fn stop(&mut self) -> Vec<Command> {
        self.playing = false;
        vec![Command::StopAll]
    }

    /// The clock is at whole tick `now`. `fell_behind` says the frame was longer than the
    /// clock's cap, so the song is started again where the film is.
    pub fn frame(&mut self, timeline: &FilmTimeline, now: u32, fell_behind: bool) -> Vec<Command> {
        // A clock that loops back to a later tick than 0 would otherwise be handed every
        // cue from tick 0: resume there instead.
        if self.first_tick > 0 && self.playback.tick().is_some_and(|last| now < last) {
            self.playback.reset();
        }
        self.playback.frame(timeline, &self.songs, now);
        if fell_behind {
            self.playback.resume(timeline, &self.songs);
        }
        self.drain()
    }

    /// The next song to render, one at a time: the one sounding, then the rest in film order.
    /// `None` while one is under way, before [`Self::start`], or when none is left.
    pub fn next_song(&mut self, timeline: &FilmTimeline) -> Option<SongRequest> {
        if self.pending.is_some() || self.complete {
            return None;
        }
        let now = self.playback.tick()?;
        let next = render_order(timeline, &self.songs, now)
            .into_iter()
            .find(|song| !self.rendered.contains_key(song));
        let Some((id, volume_percent)) = next else {
            self.complete = true;
            return None;
        };
        let chunk = self.songs.chunk(id)?.to_vec();
        self.pending = Some((id, volume_percent));
        Some(SongRequest {
            id,
            volume_percent,
            chunk,
        })
    }

    /// The render of a requested song is back, empty when it could not render. It starts if
    /// it is the one that should be sounding and none is.
    pub fn rendered(&mut self, id: u16, volume_percent: u32, song: Vec<f32>) -> Vec<Command> {
        let key = (id, volume_percent);
        if self.pending == Some(key) {
            self.pending = None;
        }
        self.rendered
            .insert(key, (!song.is_empty()).then(|| song.into()));
        if self.playing {
            return Vec::new();
        }
        self.playback
            .song_now()
            .filter(|now| (now.id, now.volume_percent) == key)
            .and_then(|now| self.song_command(now))
            .into_iter()
            .collect()
    }

    /// The command playing `song`, if it is rendered.
    fn song_command(&mut self, song: SongNow) -> Option<Command> {
        let pcm = self
            .rendered
            .get(&(song.id, song.volume_percent))?
            .as_ref()?;
        let command = Command::StartSong {
            pcm: Arc::clone(pcm),
            rate_hz: self.song_rate_hz,
            offset: song.offset,
            length: song.length,
            looped: song.looped,
        };
        self.playing = true;
        Some(command)
    }

    /// The playback's pending stop and actions, as commands.
    fn drain(&mut self) -> Vec<Command> {
        let mut commands = Vec::new();
        if self.playback.take_stop() {
            self.playing = false;
            commands.push(Command::StopAll);
        }
        for action in self.playback.take_actions() {
            match action {
                Action::StopSample { slot } => commands.push(Command::StopSample { slot }),
                // A cue with no sample leaves its slot as it is.
                Action::StartSample {
                    id,
                    slot,
                    gain,
                    looped,
                } => commands.extend(self.samples.get(&id).map(|sample| Command::StartSample {
                    slot,
                    pcm: Arc::clone(&sample.pcm),
                    rate_hz: sample.rate_hz,
                    gain,
                    looped,
                })),
                Action::StopSong => {
                    self.playing = false;
                    commands.push(Command::StopSong);
                }
                // One not rendered yet starts when it arrives; the song before stops now.
                Action::StartSong(song) => {
                    self.playing = false;
                    let command = self.song_command(song).unwrap_or(Command::StopSong);
                    commands.push(command);
                }
            }
        }
        commands
    }
}
