//! The 50 Hz film clock: the range a playback plays, its wrap rule, the one-tick capture
//! offset, and a wall-clock-driven [`FilmClock`] for live playback.
//!
//! The wrap is `% (total_ticks + 1)` over the inclusive range (T14), and the CLI's headless,
//! window and export modes and the web player all ask this module, so the offset and the wrap
//! exist once. Choosing which samples a CLI command renders stays in the CLI's `playback.rs`.

use stunt_core::flm::{TIMELINE_HZ, TIMELINE_TICK_SECONDS};

/// The authored tick whose page a capture tagged film-clock `tick` shows, one tick earlier.
///
/// The one-tick shift is fitted, not derived: rendering one tick early matched the 2026-10
/// DOSBox-X captures of both films (CTRY 0.7713 -> 0.7732, INTRO 0.6775 -> 0.6793). Whether PLAYONE or the
/// capture harness causes it is open (research/playone-exe/page-timing.md).
#[must_use]
pub fn capture_tick(tick: f32) -> f32 {
    (tick - 1.0).max(0.0)
}

/// The part of a film's 50 Hz clock a playback plays.
///
/// The film clock visits `0..=total_ticks`. `end_hold` is the exclusive end of the
/// tick-per-PNG plan, so it includes the film's final clock tick (the end hold) and can
/// be `total_ticks + 1`. Video and evenly spaced samples stop at the authored length,
/// `video_span`, so they do not render the end hold.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TickRange {
    start: usize,
    end_hold: usize,
    video_span: usize,
}

impl TickRange {
    /// Resolves the inclusive span `(first, last)` of 0-based ticks (the whole film when
    /// `None`) into film-clock bounds, clamping both ticks to the film clock, so a span wholly
    /// past the end plays only the end hold.
    #[must_use]
    pub fn new(span: Option<(usize, usize)>, total_ticks: usize) -> Self {
        let (start, last) = span.unwrap_or((0, total_ticks));
        let start = start.min(total_ticks);
        let end_hold = last.saturating_add(1).min(total_ticks + 1).max(start + 1);
        let video_span = end_hold.min(total_ticks).max(start + 1);
        Self {
            start,
            end_hold,
            video_span,
        }
    }

    /// First played 0-based film-clock tick.
    #[must_use]
    pub fn start(self) -> usize {
        self.start
    }

    /// One past the last film-clock tick the tick-per-PNG plan renders.
    #[must_use]
    pub fn end_hold(self) -> usize {
        self.end_hold
    }

    /// One past the last authored tick video and evenly spaced samples cover.
    #[must_use]
    pub fn video_span(self) -> usize {
        self.video_span
    }

    /// Played duration for a video container, in seconds.
    #[must_use]
    pub fn span_seconds(self) -> f32 {
        (self.video_span - self.start) as f32 * TIMELINE_TICK_SECONDS
    }

    /// Wraps `tick` back into the played range.
    ///
    /// The clock visits every tick in the range, so the loop length is
    /// `end_hold - start`; over the whole film that is `total_ticks + 1`, the rule
    /// T14 records. A narrowed range wraps inside itself.
    #[must_use]
    pub fn wrap(self, tick: f32) -> f32 {
        let length = (self.end_hold - self.start) as f32;
        self.start as f32 + (tick - self.start as f32).rem_euclid(length)
    }
}

/// A looping film clock advanced by elapsed wall-clock seconds `[I4]`; the caller measures
/// the time, so the clock reads no timer itself.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FilmClock {
    range: TickRange,
    tick: f32,
}

impl FilmClock {
    /// A clock at the first tick of `range`.
    #[must_use]
    pub fn new(range: TickRange) -> Self {
        Self {
            range,
            tick: range.start() as f32,
        }
    }

    /// The range this clock loops over.
    #[must_use]
    pub fn range(&self) -> TickRange {
        self.range
    }

    /// The current fractional film-clock tick.
    #[must_use]
    pub fn tick(&self) -> f32 {
        self.tick
    }

    /// Moves `seconds` of film time on at 50 Hz, wrapping inside the range.
    pub fn advance(&mut self, seconds: f32) {
        self.tick = self.range.wrap(self.tick + seconds * TIMELINE_HZ);
    }

    /// Jumps to `tick`, wrapped into the range.
    pub fn seek(&mut self, tick: f32) {
        self.tick = self.range.wrap(tick);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bounds(range: TickRange) -> (usize, usize, usize) {
        (range.start(), range.end_hold(), range.video_span())
    }

    #[test]
    fn default_range_includes_the_final_tick() {
        // CTRY.FLM: 1,342 ticks, and the film clock reaches tick 1342 itself.
        assert_eq!(bounds(TickRange::new(None, 1342)), (0, 1343, 1342));
        // The documented parity command, `--tick-range 0..=1342`.
        assert_eq!(
            bounds(TickRange::new(Some((0, 1342)), 1342)),
            (0, 1343, 1342)
        );
        // Inclusive: 0..=1341 stops at tick 1341, one short of the end hold.
        assert_eq!(
            bounds(TickRange::new(Some((0, 1341)), 1342)),
            (0, 1342, 1342)
        );
        // Both ends are included: 2..=4 plays ticks 2, 3 and 4.
        assert_eq!(bounds(TickRange::new(Some((2, 4)), 1342)), (2, 5, 5));
        // A one-tick range, at the first tick and at the film's last tick.
        assert_eq!(bounds(TickRange::new(Some((0, 0)), 1342)), (0, 1, 1));
        assert_eq!(
            bounds(TickRange::new(Some((1342, 1342)), 1342)),
            (1342, 1343, 1343)
        );
        // Past-the-end ranges clamp.
        assert_eq!(
            bounds(TickRange::new(Some((0, 99999)), 1342)),
            (0, 1343, 1342)
        );
        // A span wholly past the end clamps its first tick too: it plays the end hold,
        // labelled 1342, not a tick 1343 the film clock never reaches.
        assert_eq!(
            bounds(TickRange::new(Some((1343, 1343)), 1342)),
            (1342, 1343, 1343)
        );
    }

    #[test]
    fn wrap_covers_every_film_clock_tick() {
        // The full film clock is 0..=1342, 1343 values; the old % 1342 dropped 1342.
        let full = TickRange::new(None, 1342);
        assert_eq!(full.wrap(0.0), 0.0);
        assert_eq!(full.wrap(1342.0), 1342.0);
        assert_eq!(full.wrap(1343.0), 0.0);
        assert_eq!(full.wrap(1343.5), 0.5);
    }

    #[test]
    fn wrap_stays_inside_a_narrowed_range() {
        // A 2..=4 range plays ticks 2, 3 and 4.
        let narrowed = TickRange::new(Some((2, 4)), 1342);
        assert_eq!(narrowed.wrap(2.0), 2.0);
        assert_eq!(narrowed.wrap(4.5), 4.5);
        assert_eq!(narrowed.wrap(5.0), 2.0);
        assert_eq!(narrowed.wrap(6.0), 3.0);
    }

    #[test]
    fn capture_tick_is_one_behind_the_clock() {
        assert_eq!(capture_tick(0.0), 0.0);
        assert_eq!(capture_tick(1.0), 0.0);
        assert_eq!(capture_tick(1342.0), 1341.0);
    }

    #[test]
    fn film_clock_advances_at_50_hz_and_loops() {
        let mut clock = FilmClock::new(TickRange::new(Some((2, 4)), 1342));
        assert_eq!(clock.tick(), 2.0);
        clock.advance(0.02);
        assert_eq!(clock.tick(), 3.0);
        clock.advance(0.04);
        assert_eq!(clock.tick(), 2.0);
        clock.seek(10.0);
        assert_eq!(clock.tick(), 4.0);
    }
}
