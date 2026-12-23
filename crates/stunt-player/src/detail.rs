//! Which detail window's world the player draws and which it builds next (#3158, ADR 0077).

use std::collections::BTreeSet;

use stunt_core::scene::{DetailWindow, window_at};

/// What the frame about to be drawn must do before it is sampled.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Swap {
    /// Install the built window of this index.
    Install(usize),
    /// Put the classic-detail world back.
    Base,
}

/// What to do with a window built at some scenery detail.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fit {
    /// It is within the cap.
    Keep,
    /// Build it again at this lower detail.
    Retry(u8),
    /// It is over the cap at the lowest detail.
    TooLarge,
}

/// Whether a window planned at scenery `detail` in `bytes` is within `max` bytes, and if not,
/// the detail to build it at next.
#[must_use]
pub fn fit_window(detail: u8, bytes: usize, max: usize) -> Fit {
    if bytes <= max {
        return Fit::Keep;
    }
    if detail >= 32 {
        // The share of the full-detail bytes that may stay picks the step, so that one more
        // build is usually enough.
        let (bytes, max) = (bytes as u64, max as u64);
        return Fit::Retry(if max * 4 >= bytes * 3 {
            16
        } else if max * 2 >= bytes {
            8
        } else if max * 20 >= bytes * 7 {
            4
        } else {
            2
        });
    }
    match detail / 2 {
        0 | 1 => Fit::TooLarge,
        lower => Fit::Retry(lower),
    }
}

/// One load's windows: the installed one, the built one held, and the one building.
///
/// A window installs only as the playhead enters it or jumps into it while playing, so the
/// picture never changes mid-shot or paused; a window that is not ready then leaves the
/// classic-detail world in place. The one build asked for is the window after the
/// playhead's, so at most one built window waits, and a late one is not built again until
/// the film comes round to it.
#[derive(Debug, Default)]
pub struct DetailStream {
    windows: Vec<DetailWindow>,
    generation: u32,
    /// The window drawing; `None` for the classic-detail world.
    installed: Option<usize>,
    /// The window of the last frame's tick; `None` before the first.
    current: Option<usize>,
    ready: Option<usize>,
    building: Option<usize>,
    failed: BTreeSet<usize>,
}

impl DetailStream {
    /// The stream over `windows`, the classic-detail world drawing. `generation` tells this
    /// load's builds from an earlier one's.
    #[must_use]
    pub fn new(windows: Vec<DetailWindow>, generation: u32) -> Self {
        Self {
            windows,
            generation,
            ..Self::default()
        }
    }

    /// Whether this load has windows to install.
    #[must_use]
    pub fn has_windows(&self) -> bool {
        !self.windows.is_empty()
    }

    /// The generation [`Self::built`] and [`Self::failed`] answer to.
    #[must_use]
    pub fn generation(&self) -> u32 {
        self.generation
    }

    /// The installed window; `None` while the classic-detail world draws.
    #[must_use]
    pub fn installed(&self) -> Option<usize> {
        self.installed
    }

    /// The built window that waits to be installed; the caller holds its world only while this
    /// names it.
    #[must_use]
    pub fn ready(&self) -> Option<usize> {
        self.ready
    }

    /// Takes up the frame at `tick`: `jumped` says the clock was moved by hand or wrapped
    /// since the last one.
    pub fn on_frame(&mut self, tick: f32, jumped: bool, paused: bool) -> Option<Swap> {
        let current = window_at(&self.windows, tick)?;
        let entered = self.current != Some(current);
        self.current = Some(current);
        let mut swap = None;
        if (entered || jumped) && self.installed != Some(current) {
            if !paused && self.ready == Some(current) {
                self.ready = None;
                self.installed = Some(current);
                swap = Some(Swap::Install(current));
            } else if self.installed.take().is_some() {
                // Another window's world lacks what this one's cameras see, paused or not.
                swap = Some(Swap::Base);
            }
        }
        if self.ready != self.next() {
            self.ready = None;
        }
        swap
    }

    /// The window to build now, marked as building; `None` while one builds or none is wanted.
    pub fn take_build(&mut self) -> Option<usize> {
        let wanted = self.next()?;
        if self.building.is_some()
            || self.installed == Some(wanted)
            || self.ready == Some(wanted)
            || self.failed.contains(&wanted)
        {
            return None;
        }
        self.building = Some(wanted);
        Some(wanted)
    }

    /// Whether a finished build of `index` would be kept, so is worth decoding.
    #[must_use]
    pub fn wants(&self, generation: u32, index: usize) -> bool {
        generation == self.generation && self.building == Some(index) && self.next() == Some(index)
    }

    /// Takes a finished build; whether the caller is to keep its world, as [`Self::ready`].
    /// One the playhead has passed, or of another load, is dropped.
    pub fn built(&mut self, generation: u32, index: usize) -> bool {
        let keep = self.wants(generation, index);
        self.finish(generation, index);
        if keep {
            self.ready = Some(index);
        }
        keep
    }

    /// Takes a failed build, not to be asked for again; whether it was this load's.
    pub fn failed(&mut self, generation: u32, index: usize) -> bool {
        let ours = self.finish(generation, index);
        if ours {
            self.failed.insert(index);
        }
        ours
    }

    /// The classic-detail world was put back outside [`Self::on_frame`].
    pub fn restored(&mut self) {
        self.installed = None;
    }

    /// Ends `index`'s build if it is the one this load has running.
    fn finish(&mut self, generation: u32, index: usize) -> bool {
        let ours = generation == self.generation && self.building == Some(index);
        if ours {
            self.building = None;
        }
        ours
    }

    /// The window after the playhead's, the first after the last: the next the film enters.
    fn next(&self) -> Option<usize> {
        self.current
            .map(|current| (current + 1) % self.windows.len())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Windows of 100 ticks each.
    fn stream(count: u32) -> DetailStream {
        let windows = (0..count)
            .map(|i| DetailWindow {
                ticks: i * 100..if i + 1 == count {
                    u32::MAX
                } else {
                    (i + 1) * 100
                },
                slices: i as usize..i as usize + 1,
            })
            .collect();
        DetailStream::new(windows, 7)
    }

    fn play(stream: &mut DetailStream, tick: f32) -> Option<Swap> {
        stream.on_frame(tick, false, false)
    }

    fn build(stream: &mut DetailStream) -> usize {
        let index = stream.take_build().expect("a build is wanted");
        assert!(stream.built(7, index));
        index
    }

    #[test]
    fn a_ready_window_installs_at_its_cut_and_the_next_builds() {
        let mut s = stream(3);
        assert_eq!(play(&mut s, 0.0), None);
        assert_eq!(build(&mut s), 1);
        assert_eq!(play(&mut s, 99.0), None);
        assert_eq!(play(&mut s, 100.0), Some(Swap::Install(1)));
        assert_eq!((s.installed(), s.ready()), (Some(1), None));
        assert_eq!(s.take_build(), Some(2));
        assert_eq!(s.take_build(), None, "one build at a time");
    }

    #[test]
    fn a_late_window_waits_for_the_next_boundary() {
        let mut s = stream(3);
        play(&mut s, 0.0);
        assert_eq!(s.take_build(), Some(1));
        assert_eq!(play(&mut s, 100.0), None);
        assert!(!s.built(7, 1), "the playhead is inside it already");
        assert_eq!(play(&mut s, 150.0), None);
        assert_eq!(s.take_build(), Some(2));
    }

    #[test]
    fn a_window_not_ready_at_its_cut_puts_the_classic_world_back() {
        let mut s = stream(3);
        play(&mut s, 0.0);
        build(&mut s);
        play(&mut s, 100.0);
        assert_eq!(play(&mut s, 200.0), Some(Swap::Base));
        assert_eq!(s.installed(), None);
    }

    #[test]
    fn a_far_seek_shows_the_classic_world_then_the_window_at_the_next_cut() {
        let mut s = stream(5);
        play(&mut s, 0.0);
        build(&mut s);
        play(&mut s, 100.0);
        assert_eq!(s.on_frame(350.0, true, false), Some(Swap::Base));
        assert_eq!(build(&mut s), 4);
        assert_eq!(play(&mut s, 400.0), Some(Swap::Install(4)));
    }

    #[test]
    fn a_seek_into_the_ready_window_installs_it() {
        let mut s = stream(3);
        play(&mut s, 0.0);
        build(&mut s);
        assert_eq!(s.on_frame(150.0, true, false), Some(Swap::Install(1)));
    }

    #[test]
    fn nothing_installs_while_paused() {
        let mut s = stream(3);
        play(&mut s, 0.0);
        build(&mut s);
        assert_eq!(s.on_frame(150.0, true, true), None);
        assert_eq!(play(&mut s, 151.0), None, "resuming is not a boundary");
        assert_eq!(s.installed(), None);
    }

    #[test]
    fn a_paused_seek_out_of_the_installed_window_puts_the_classic_world_back() {
        let mut s = stream(3);
        play(&mut s, 0.0);
        build(&mut s);
        play(&mut s, 100.0);
        assert_eq!(s.on_frame(120.0, true, true), None, "still inside it");
        assert_eq!(s.on_frame(50.0, true, true), Some(Swap::Base));
    }

    #[test]
    fn the_wrap_builds_and_installs_the_first_window() {
        let mut s = stream(3);
        play(&mut s, 250.0);
        assert_eq!(build(&mut s), 0);
        assert_eq!(s.on_frame(0.0, true, false), Some(Swap::Install(0)));
    }

    #[test]
    fn a_film_with_no_cut_installs_only_at_a_jump() {
        let mut s = stream(1);
        assert_eq!(play(&mut s, 0.0), None);
        assert_eq!(build(&mut s), 0);
        assert_eq!(play(&mut s, 50.0), None);
        assert_eq!(s.on_frame(0.0, true, false), Some(Swap::Install(0)));
        assert_eq!(s.take_build(), None, "it is installed");
    }

    #[test]
    fn a_failed_window_is_not_asked_for_again() {
        let mut s = stream(3);
        play(&mut s, 0.0);
        let index = s.take_build().unwrap();
        assert!(s.failed(7, index));
        assert_eq!(s.take_build(), None);
        assert_eq!(play(&mut s, 100.0), None);
        assert_eq!(s.take_build(), Some(2));
    }

    #[test]
    fn another_loads_replies_are_dropped() {
        let mut s = stream(3);
        play(&mut s, 0.0);
        let index = s.take_build().unwrap();
        assert!(!s.built(6, index));
        assert!(!s.wants(6, index) && s.wants(7, index));
        assert!(!s.failed(6, index));
        assert!(s.built(7, index));
    }

    #[test]
    fn rapid_scrubbing_holds_only_the_next_window() {
        let mut s = stream(6);
        play(&mut s, 0.0);
        build(&mut s);
        assert_eq!(s.on_frame(320.0, true, false), None);
        assert_eq!(s.ready(), None, "the window held is no longer next");
        assert_eq!(s.take_build(), Some(4));
        assert_eq!(s.on_frame(20.0, true, false), None);
        assert!(!s.built(7, 4));
        assert_eq!(s.take_build(), Some(1));
    }

    #[test]
    fn a_window_over_the_cap_is_built_again_at_a_lower_detail() {
        const MIB: usize = 1 << 20;
        for (detail, mib, fit) in [
            (32, 104, Fit::Keep),
            (32, 125, Fit::Keep),
            (32, 141, Fit::Retry(16)),
            (32, 193, Fit::Retry(8)),
            (32, 224, Fit::Retry(8)),
            (32, 300, Fit::Retry(4)),
            (32, 446, Fit::Retry(2)),
            (16, 130, Fit::Retry(8)),
            (2, 130, Fit::TooLarge),
        ] {
            assert_eq!(
                fit_window(detail, mib * MIB, 125 * MIB),
                fit,
                "{mib} at {detail}"
            );
        }
    }

    #[test]
    fn a_stream_with_no_windows_does_nothing() {
        let mut s = DetailStream::default();
        assert_eq!(s.on_frame(10.0, true, false), None);
        assert_eq!(s.take_build(), None);
    }
}
