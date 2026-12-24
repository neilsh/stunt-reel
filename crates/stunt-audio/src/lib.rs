//! A film's sound: its samples ([`sound`]), which song plays when ([`music`]), and the songs
//! through our version of the game's `AdLib` music driver on an emulated OPL2 chip
//! ([`music-driver.md`](../../../research/formats/audio/music-driver.md)). The native player
//! also takes its voices from here ([`mixer`], driven by [`session`]).
//!
//! No I/O and no audio device: the native and web players take the PCM from here (#2894).

pub mod bounce;
mod driver;
pub mod mixer;
pub mod music;
mod sequencer;
pub mod session;
pub mod sound;

use oplon::Opl2;
use stunt_core::gtl::TimbreBank;
use stunt_core::xmidi::{TICKS_PER_SECOND, XmidiSong};

use driver::Driver;
use sequencer::Sequencer;

/// The longest song that plays, in intervals: ten minutes, far past the longest shipped
/// (3,968 intervals, 33 s), so a corrupt song cannot ask for gigabytes of samples.
pub const MAX_SONG_TICKS: u32 = 10 * 60 * TICKS_PER_SECOND;

/// The longest release tail kept past a song's end, in seconds.
pub const TAIL_SECONDS: u32 = 2;

/// The highest output rate [`render_song`] renders at; a higher one is clamped to it.
pub const MAX_RATE_HZ: u32 = 192_000;

/// The chip's output is `i32`; one full-scale `i16` is `1.0`.
const FULL_SCALE: f32 = 32_768.0;

/// One OPL2 register write and the service interval it happens in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RegWrite {
    /// Interval, 120 a second, from the song's start.
    pub tick: u32,
    /// Register.
    pub register: u8,
    /// Value.
    pub value: u8,
}

/// Whether a song can play at all: it lasts at least one interval and no longer than
/// [`MAX_SONG_TICKS`].
#[must_use]
pub fn is_playable(song: &XmidiSong) -> bool {
    (1..=MAX_SONG_TICKS).contains(&song.end_tick)
}

/// Calls `each` with the writes of every interval of `song`, the chip's start-up writes in the
/// first; `false` when the song is not [`is_playable`].
fn play(
    song: &XmidiSong,
    bank: &TimbreBank,
    volume_percent: u32,
    mut each: impl FnMut(u32, &[(u8, u8)]),
) -> bool {
    if !is_playable(song) {
        return false;
    }
    let mut driver = Driver::new(bank);
    let mut sequencer = Sequencer::new(song, volume_percent);
    for tick in 0..=song.end_tick {
        sequencer.service(tick, &mut driver);
        each(tick, &driver.take_writes());
    }
    true
}

/// The register writes the driver makes playing `song`, the chip's start-up writes first.
///
/// `volume_percent` is the song's relative volume; the game gives 6, 31, 56 or 81 for a
/// music cue. Empty when the song is not [`is_playable`].
#[must_use]
pub fn register_log(song: &XmidiSong, bank: &TimbreBank, volume_percent: u32) -> Vec<RegWrite> {
    let mut log = Vec::new();
    play(song, bank, volume_percent, |tick, writes| {
        log.extend(writes.iter().map(|&(register, value)| RegWrite {
            tick,
            register,
            value,
        }));
    });
    log
}

/// Renders `song` as mono PCM at `rate_hz`: from its start to its end plus at most
/// [`TAIL_SECONDS`] of the notes' release. Deterministic. Empty when the song is not
/// [`is_playable`] or `rate_hz` is 0.
///
/// `volume_percent` scales the channel volumes the song sets, as the driver does, not the
/// mixed output.
#[must_use]
pub fn render_song(
    song: &XmidiSong,
    bank: &TimbreBank,
    volume_percent: u32,
    rate_hz: u32,
) -> Vec<f32> {
    let rate = rate_hz.min(MAX_RATE_HZ);
    if rate == 0 {
        return Vec::new();
    }
    let mut chip = Opl2::new(rate);
    let mut pcm = Vec::new();
    let played = play(song, bank, volume_percent, |tick, writes| {
        for &(register, value) in writes {
            chip.write_reg(register, value);
        }
        // The first sample of the next interval, without rounding drift.
        let until = (u64::from(tick) + 1) * u64::from(rate) / u64::from(TICKS_PER_SECOND);
        while (pcm.len() as u64) < until {
            pcm.push(sample(&mut chip));
        }
    });
    if !played {
        return Vec::new();
    }
    // Counted from the song's end, not from the end of its last interval.
    let longest = u64::from(song.end_tick) * u64::from(rate) / u64::from(TICKS_PER_SECOND)
        + u64::from(TAIL_SECONDS) * u64::from(rate);
    while (pcm.len() as u64) < longest && chip.any_active() {
        pcm.push(sample(&mut chip));
    }
    pcm
}

/// The next mono sample: the OPL2 is mono, so its two outputs are equal.
fn sample(chip: &mut Opl2) -> f32 {
    let (left, _) = chip.render_frame();
    (left as f32 / FULL_SCALE).clamp(-1.0, 1.0)
}
