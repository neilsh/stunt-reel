//! The native mixer on synthetic samples.

use std::sync::Arc;

use stunt_audio::mixer::{Command, Mixer};
use stunt_audio::music::MUSIC_GAIN;

/// The mixer's rate in these tests, so a source at this rate is read sample by sample.
const RATE: u32 = 100;

fn pcm(samples: &[f32]) -> Arc<[f32]> {
    samples.into()
}

/// A sample on `slot` at the mixer's rate and full gain.
fn sample(slot: u8, samples: &[f32]) -> Command {
    Command::StartSample {
        slot,
        pcm: pcm(samples),
        rate_hz: RATE,
        gain: 1.0,
        looped: false,
    }
}

/// A song of `samples` at the mixer's rate, `length` samples to its end.
fn song(samples: &[f32], offset: u8, length: u8, looped: bool) -> Command {
    Command::StartSong {
        pcm: pcm(samples),
        rate_hz: RATE,
        offset: f32::from(offset) / 100.0,
        length: f32::from(length) / 100.0,
        looped,
    }
}

fn take(mixer: &mut Mixer, count: usize) -> Vec<f32> {
    std::iter::repeat_with(|| mixer.next_sample())
        .take(count)
        .collect()
}

fn mixer(commands: impl IntoIterator<Item = Command>) -> Mixer {
    let mut mixer = Mixer::new(RATE);
    for command in commands {
        mixer.apply(command);
    }
    mixer
}

fn close(got: &[f32], want: &[f32]) {
    assert_eq!(got.len(), want.len(), "{got:?}");
    for (got_sample, want_sample) in got.iter().zip(want) {
        assert!(
            (got_sample - want_sample).abs() < 1e-5,
            "{got:?} != {want:?}"
        );
    }
}

#[test]
fn two_slots_mix_at_their_gains_and_end() {
    let mut both = mixer([
        sample(0, &[0.1, 0.2, 0.3]),
        Command::StartSample {
            slot: 1,
            pcm: pcm(&[0.4, 0.4]),
            rate_hz: RATE,
            gain: 0.5,
            looped: false,
        },
    ]);
    close(&take(&mut both, 4), &[0.3, 0.4, 0.3, 0.0]);
}

#[test]
fn a_slot_is_replaced_and_stopped_alone() {
    let mut held = mixer([sample(0, &[0.1; 8]), sample(1, &[0.2; 8])]);
    held.apply(sample(0, &[0.4; 8]));
    close(&take(&mut held, 1), &[0.6]);
    held.apply(Command::StopSample { slot: 1 });
    close(&take(&mut held, 1), &[0.4]);
}

#[test]
fn a_looped_sample_goes_round() {
    let mut looped = mixer([Command::StartSample {
        slot: 0,
        pcm: pcm(&[0.1, 0.2]),
        rate_hz: RATE,
        gain: 1.0,
        looped: true,
    }]);
    close(&take(&mut looped, 5), &[0.1, 0.2, 0.1, 0.2, 0.1]);
}

#[test]
fn a_slower_source_is_interpolated() {
    let mut slow = mixer([Command::StartSample {
        slot: 0,
        pcm: pcm(&[0.2, 0.4]),
        rate_hz: RATE / 2,
        gain: 1.0,
        looped: true,
    }]);
    // Round the loop, the last sample leads back to the first.
    close(&take(&mut slow, 5), &[0.2, 0.3, 0.4, 0.3, 0.2]);
}

#[test]
fn a_pause_is_silent_and_keeps_every_place() {
    let mut paused = mixer([
        sample(0, &[0.1, 0.2, 0.3]),
        song(&[0.01, 0.02, 0.03], 0, 3, false),
    ]);
    let first = take(&mut paused, 1);
    close(&first, &[0.1 + 0.01 * MUSIC_GAIN]);
    paused.apply(Command::Pause(true));
    close(&take(&mut paused, 3), &[0.0; 3]);
    paused.apply(Command::Pause(false));
    close(&take(&mut paused, 1), &[0.2 + 0.02 * MUSIC_GAIN]);
}

#[test]
fn stopping_all_silences_samples_and_song() {
    let mut all = mixer([
        sample(0, &[0.1; 4]),
        sample(1, &[0.1; 4]),
        song(&[0.01; 4], 0, 4, false),
    ]);
    all.apply(Command::StopAll);
    close(&take(&mut all, 2), &[0.0; 2]);
}

#[test]
fn a_song_starts_at_its_offset_and_plays_at_the_music_gain() {
    let mut song_on = mixer([song(&[0.01, 0.02, 0.03, 0.04], 2, 4, false)]);
    close(
        &take(&mut song_on, 3),
        &[0.03 * MUSIC_GAIN, 0.04 * MUSIC_GAIN, 0.0],
    );
    let mut stopped = mixer([song(&[0.01; 4], 0, 4, false), Command::StopSong]);
    close(&take(&mut stopped, 1), &[0.0]);
}

#[test]
fn a_looped_song_goes_round_at_its_length_not_after_its_tail() {
    let tail = &[0.01, 0.02, 0.09, 0.09];
    let mut looped = mixer([song(tail, 0, 2, true)]);
    let want: Vec<f32> = [0.01, 0.02, 0.01, 0.02].map(|s| s * MUSIC_GAIN).into();
    close(&take(&mut looped, 4), &want);
    let mut once = mixer([song(tail, 0, 2, false)]);
    let want: Vec<f32> = [0.01, 0.02, 0.09, 0.09].map(|s| s * MUSIC_GAIN).into();
    close(&take(&mut once, 4), &want);
}

/// The level `sample` comes out at, in dB below full scale.
fn db(sample: f32) -> f32 {
    20.0 * sample.abs().log10()
}

#[test]
fn without_the_limiter_a_loud_mix_is_clipped() {
    let mut loud = mixer([sample(0, &[1.0; 4]), sample(1, &[1.0; 4])]);
    close(&take(&mut loud, 1), &[1.0]);
}

#[test]
fn the_limiter_holds_a_loud_mix_just_under_full_scale() {
    // Effects at full gain and a song six times full scale, about 18 dB over.
    let mut loud = mixer([
        Command::Limit(true),
        sample(0, &[1.0; 4]),
        sample(1, &[1.0; 4]),
        song(&[1.0; 4], 0, 4, false),
    ]);
    for out in take(&mut loud, 4) {
        // -2 dB plus a twentieth of what is over it.
        assert!((-2.0..-0.9).contains(&db(out)), "{out}");
    }
}

#[test]
fn the_limiter_leaves_a_quiet_mix_alone() {
    let mut quiet = mixer([Command::Limit(true), sample(0, &[0.5, -0.25])]);
    close(&take(&mut quiet, 2), &[0.5, -0.25]);
}

#[test]
fn the_limiter_lets_go_over_its_release() {
    // One peak 6 dB over full scale, then a tone at -6 dB.
    let mut source = vec![2.0];
    source.extend([0.5; 40]);
    let mut held = mixer([Command::Limit(true), sample(0, &source)]);
    let out = take(&mut held, source.len());
    let cut = |k: usize| db(source[k]) - db(out[k]);
    // Turned down at once, then 10 dB back in each 0.25 s: 0.4 dB a sample at 100 Hz.
    assert!(cut(0) > 7.0, "{}", cut(0));
    assert!((cut(1) - (cut(0) - 0.4)).abs() < 1e-3, "{}", cut(1));
    assert!(cut(30) < 1e-3, "{}", cut(30));
}

#[test]
fn nothing_to_read_is_silent() {
    let mut empty = mixer([
        sample(0, &[]),
        Command::StartSample {
            slot: 1,
            pcm: pcm(&[1.0]),
            rate_hz: 0,
            gain: 1.0,
            looped: true,
        },
        song(&[], 0, 0, true),
    ]);
    close(&take(&mut empty, 2), &[0.0; 2]);
}
