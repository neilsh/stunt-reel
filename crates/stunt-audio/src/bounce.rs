//! A film's sound mixed without a device, faster than it plays: the track of an exported video.
//!
//! The same [`Session`] and [`Mixer`] as the native window's, stepped one film tick at a time.

use std::ops::Range;

use stunt_core::flm::{FilmTimeline, TIMELINE_HZ};
use stunt_core::gtl::TimbreBank;
use stunt_core::xmidi::read_song;

use crate::mixer::Mixer;
use crate::render_song;
use crate::session::Session;

/// The film clock's ticks a second, as an integer.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "the timeline rate is a small whole number"
)]
const FILM_HZ: u64 = TIMELINE_HZ as u64;

/// The mono sound of `ticks` of `timeline` at `rate_hz`, one item a tick, each sample -1 to 1.
///
/// The film plays from tick 0 and what comes before `ticks` is dropped, so part of a film
/// sounds as it does in the whole. A cue at tick `T` starts with item `T + 1`, whose picture is
/// the first to show it. `session` is a new one whose first tick is 0; without `timbres` its
/// songs are silent. Every song the film cues is rendered before the first item.
pub fn bounce<'a>(
    mut session: Session,
    timbres: Option<&TimbreBank>,
    timeline: &'a FilmTimeline,
    ticks: Range<u32>,
    rate_hz: u32,
) -> impl Iterator<Item = Vec<f32>> + 'a {
    session.set_song_rate(rate_hz);
    let mut mixer = Mixer::new(rate_hz);
    for command in session.start(timeline, 0) {
        mixer.apply(command);
    }
    while let Some(request) = session.next_song(timeline) {
        let pcm = timbres
            .zip(read_song(&request.chunk).ok())
            .map_or_default(|(bank, song)| {
                render_song(&song, bank, request.volume_percent, rate_hz)
            });
        for command in session.rendered(request.id, request.volume_percent, pcm) {
            mixer.apply(command);
        }
    }
    let first_sample = move |tick: u32| (u64::from(tick) * u64::from(rate_hz) / FILM_HZ) as usize;
    (0..ticks.end).filter_map(move |now| {
        if now > 0 {
            for command in session.frame(timeline, now, false) {
                mixer.apply(command);
            }
        }
        let count = first_sample(now + 1) - first_sample(now);
        let samples = std::iter::repeat_with(|| mixer.next_sample())
            .take(count)
            .collect();
        (now >= ticks.start).then_some(samples)
    })
}
