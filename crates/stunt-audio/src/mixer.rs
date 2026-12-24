//! The native player's voices, mixed to one mono stream (#2921): a sample on each cue slot
//! and the song, which the page plays through Web Audio instead.
//!
//! [`Session`](crate::session::Session) says what to play; this only plays it.

use std::sync::Arc;

use crate::music::MUSIC_GAIN;

/// The limiter's threshold, dB below full scale, and its ratio, as the page's.
const LIMIT_DB: f32 = -2.0;
/// Level above [`LIMIT_DB`] comes out divided by this.
const LIMIT_RATIO: f32 = 20.0;
/// The gain reduction the limiter recovers a second, dB: 10 dB in the page's release of
/// 0.25 s, as Web Audio defines a release time.
const RELEASE_DB_PER_SECOND: f32 = 10.0 / 0.25;

/// What a front end tells a [`Mixer`], in order.
#[derive(Debug, Clone, PartialEq)]
pub enum Command {
    /// Play a sample on cue slot `slot`, replacing what plays there.
    StartSample {
        /// The cue slot, 0 or 1.
        slot: u8,
        /// Mono samples, -1 to 1.
        pcm: Arc<[f32]>,
        /// The rate `pcm` is at.
        rate_hz: u32,
        /// The cue's gain.
        gain: f32,
        /// Repeats until replaced.
        looped: bool,
    },
    /// Stop the sample on cue slot `slot`.
    StopSample {
        /// The cue slot, 0 or 1.
        slot: u8,
    },
    /// Play a song at [`MUSIC_GAIN`], replacing any other.
    StartSong {
        /// The rendered song, its release tail included.
        pcm: Arc<[f32]>,
        /// The rate `pcm` is at.
        rate_hz: u32,
        /// Seconds of `pcm` already past.
        offset: f32,
        /// Seconds to the song's end, where a looped song starts again.
        length: f32,
        /// Starts again at its end.
        looped: bool,
    },
    /// Stop the song.
    StopSong,
    /// Stop every voice.
    StopAll,
    /// Put out silence and keep every voice's place, or go on.
    Pause(bool),
    /// Whether the mix goes through the limiter: a film with songs, whose music passes full
    /// scale beside effects at their cue gains.
    Limit(bool),
}

/// One sound being played.
#[derive(Debug, Clone)]
struct Voice {
    pcm: Arc<[f32]>,
    /// Where the next output sample is read, in samples of `pcm`.
    position: f64,
    /// Samples of `pcm` per output sample.
    step: f64,
    gain: f32,
    /// Where a looped voice goes back to the start.
    loop_end: Option<f64>,
}

impl Voice {
    /// The next output sample, interpolated; `None` once over.
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a position is non-negative and below the sample count; samples are f32"
    )]
    fn next(&mut self) -> Option<f32> {
        if let Some(end) = self.loop_end
            && self.position >= end
        {
            self.position %= end;
        }
        let index = self.position as usize;
        let here = *self.pcm.get(index)?;
        let after = match self.loop_end {
            Some(end) if (index + 1) as f64 >= end => self.pcm.first(),
            _ => self.pcm.get(index + 1),
        }
        .copied()
        .unwrap_or(0.0);
        let fraction = (self.position - index as f64) as f32;
        self.position += self.step;
        Some((here + (after - here) * fraction) * self.gain)
    }
}

/// Two sample voices and the song voice.
#[derive(Debug, Clone)]
pub struct Mixer {
    rate_hz: u32,
    samples: [Option<Voice>; 2],
    song: Option<Voice>,
    paused: bool,
    limit: bool,
    /// The limiter's gain reduction now, dB.
    reduction_db: f32,
}

impl Mixer {
    /// A silent mixer putting out `rate_hz` samples a second (at least 1).
    #[must_use]
    pub fn new(rate_hz: u32) -> Self {
        Self {
            rate_hz: rate_hz.max(1),
            samples: [None, None],
            song: None,
            paused: false,
            limit: false,
            reduction_db: 0.0,
        }
    }

    /// Carries out `command`.
    pub fn apply(&mut self, command: Command) {
        match command {
            Command::StartSample {
                slot,
                pcm,
                rate_hz,
                gain,
                looped,
            } => {
                let loop_end = looped.then_some(pcm.len() as f64);
                let voice = self.voice(pcm, rate_hz, gain, 0.0, loop_end);
                if let Some(held) = self.samples.get_mut(usize::from(slot & 1)) {
                    *held = voice;
                }
            }
            Command::StopSample { slot } => {
                if let Some(held) = self.samples.get_mut(usize::from(slot & 1)) {
                    *held = None;
                }
            }
            Command::StartSong {
                pcm,
                rate_hz,
                offset,
                length,
                looped,
            } => {
                let loop_end = looped
                    .then(|| (f64::from(length) * f64::from(rate_hz)).min(pcm.len() as f64))
                    .filter(|&end| end > 0.0);
                let position = f64::from(offset.max(0.0)) * f64::from(rate_hz);
                self.song = self.voice(pcm, rate_hz, MUSIC_GAIN, position, loop_end);
            }
            Command::StopSong => self.song = None,
            Command::StopAll => {
                self.samples = [None, None];
                self.song = None;
                self.reduction_db = 0.0;
            }
            Command::Pause(paused) => self.paused = paused,
            Command::Limit(limit) => {
                self.limit = limit;
                self.reduction_db = 0.0;
            }
        }
    }

    /// A voice reading `pcm` at `rate_hz` from `position`; `None` for nothing to read.
    fn voice(
        &self,
        pcm: Arc<[f32]>,
        rate_hz: u32,
        gain: f32,
        position: f64,
        loop_end: Option<f64>,
    ) -> Option<Voice> {
        (!pcm.is_empty() && rate_hz > 0).then(|| Voice {
            step: f64::from(rate_hz) / f64::from(self.rate_hz),
            pcm,
            position,
            gain,
            loop_end,
        })
    }

    /// The next mono output sample, -1 to 1.
    pub fn next_sample(&mut self) -> f32 {
        if self.paused {
            return 0.0;
        }
        let mut mix = 0.0;
        for held in self.samples.iter_mut().chain([&mut self.song]) {
            if let Some(voice) = held {
                match voice.next() {
                    Some(sample) => mix += sample,
                    None => *held = None,
                }
            }
        }
        if self.limit {
            mix = self.limited(mix);
        }
        mix.clamp(-1.0, 1.0)
    }

    /// `sample` through the limiter: turned down at once when it is over the threshold, and
    /// let up again over the release.
    fn limited(&mut self, sample: f32) -> f32 {
        let over = (20.0 * sample.abs().log10() - LIMIT_DB).max(0.0);
        let wanted = over * (1.0 - 1.0 / LIMIT_RATIO);
        #[expect(
            clippy::cast_precision_loss,
            reason = "an output rate of a few hundred thousand at most"
        )]
        let release = RELEASE_DB_PER_SECOND / self.rate_hz as f32;
        self.reduction_db = wanted.max(self.reduction_db - release);
        sample * 10f32.powf(-self.reduction_db / 20.0)
    }
}
