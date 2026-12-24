//! Which camera preview a frame draws, and whether it draws one at all (#2276).

/// The share of frame time the previews may take, by their measured time.
///
/// Well below the 5% frame rate the strip may cost: that time leaves out what the GPU does
/// after the call returns, which on a laptop's integrated GPU could be as much again or more.
const SHARE: f32 = 0.02;

/// The fewest frames from one preview to the next.
///
/// Bounds the GPU's work where a preview's measured time is small beside it.
const MIN_GAP: u32 = 4;

/// The most time a slow preview keeps the next one waiting, in seconds of frames.
const MAX_WAIT: f32 = 2.0;

/// Takes the strip's previews in turn and paces them: at most one every fourth frame, and at
/// most 2% of the frame time.
///
/// Each preview's cost is paid off by the frames after it. A preview over 40 ms passes that
/// share, since none waits more than 2 s of frames.
///
/// After [`Self::restart`] each preview is drawn once, a frame apiece, whatever it costs, so an
/// opened strip fills at once.
#[derive(Debug, Default, Clone, Copy)]
pub struct PreviewPacer {
    /// Preview time not yet paid off, in seconds.
    debt: f32,
    /// The preview the next turn goes to.
    next: usize,
    /// How many turns are still free of the debt and the gap.
    filling: usize,
    /// Frames left before the gap since the last preview is over.
    gap: u32,
}

impl PreviewPacer {
    /// Starts over on `count` previews, the first at index 0.
    pub fn restart(&mut self, count: usize) {
        *self = Self {
            filling: count,
            ..Self::default()
        };
    }

    /// The preview to draw among `count` on a frame `seconds` after the last, or `None` while
    /// earlier previews are unpaid, the last one is too recent, or there are none.
    pub fn turn(&mut self, count: usize, seconds: f32) -> Option<usize> {
        self.debt = (self.debt - seconds.max(0.0) * SHARE).max(0.0);
        self.gap = self.gap.saturating_sub(1);
        if count == 0 || (self.filling == 0 && (self.debt > 0.0 || self.gap > 0)) {
            return None;
        }
        self.filling = self.filling.saturating_sub(1);
        let index = self.next % count;
        self.next = (index + 1) % count;
        Some(index)
    }

    /// Records that the preview just drawn took `seconds`.
    pub fn spent(&mut self, seconds: f32) {
        self.debt = (self.debt + seconds.max(0.0)).min(MAX_WAIT * SHARE);
        self.gap = MIN_GAP;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FRAME: f32 = 0.01;

    /// Runs `frames` frames of [`FRAME`] with previews costing `cost`; the indices drawn.
    fn run(pacer: &mut PreviewPacer, count: usize, frames: usize, cost: f32) -> Vec<usize> {
        (0..frames)
            .filter_map(|_| {
                let index = pacer.turn(count, FRAME);
                if index.is_some() {
                    pacer.spent(cost);
                }
                index
            })
            .collect()
    }

    #[test]
    fn a_restarted_pacer_draws_each_preview_once_however_slow() {
        let mut pacer = PreviewPacer::default();
        pacer.restart(3);
        assert_eq!(run(&mut pacer, 3, 3, 0.02), [0, 1, 2]);
        assert_eq!(pacer.turn(3, FRAME), None);
    }

    #[test]
    fn previews_cost_at_most_their_share_of_the_frame_time() {
        for cost in [0.001, 0.005, 0.02] {
            let mut pacer = PreviewPacer::default();
            pacer.restart(2);
            let frames = 10_000;
            let drawn = run(&mut pacer, 2, frames, cost).len();
            let share = drawn as f32 * cost / (frames as f32 * FRAME);
            assert!(share <= SHARE * 1.05, "{cost}: {share}");
            assert!(share >= SHARE * 0.8, "{cost}: {share}");
        }
    }

    #[test]
    fn a_cheap_preview_still_waits_its_gap() {
        let mut pacer = PreviewPacer::default();
        pacer.restart(1);
        let frames = 1000;
        let drawn = run(&mut pacer, 1, frames, 0.0).len();
        assert_eq!(drawn, frames / MIN_GAP as usize);
    }

    #[test]
    fn a_turn_without_a_preview_starts_no_gap() {
        let mut pacer = PreviewPacer::default();
        pacer.restart(0);
        assert_eq!(pacer.turn(2, FRAME), Some(0));
        assert_eq!(pacer.turn(2, FRAME), Some(1));
    }

    #[test]
    fn the_previews_keep_taking_turns() {
        let mut pacer = PreviewPacer::default();
        pacer.restart(3);
        let drawn = run(&mut pacer, 3, 100, 0.001);
        assert!(drawn.len() > 6);
        assert!(drawn.iter().enumerate().all(|(i, &index)| index == i % 3));
    }

    #[test]
    fn a_very_slow_preview_still_comes_round() {
        let mut pacer = PreviewPacer::default();
        pacer.restart(1);
        assert_eq!(pacer.turn(1, FRAME), Some(0));
        pacer.spent(60.0);
        let mut waited = 0.0;
        while pacer.turn(1, FRAME).is_none() {
            waited += FRAME;
            assert!(waited <= MAX_WAIT + FRAME, "no turn after {waited} s");
        }
    }

    #[test]
    fn no_previews_means_no_turn() {
        assert_eq!(PreviewPacer::default().turn(0, FRAME), None);
    }
}
