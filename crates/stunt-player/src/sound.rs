//! A film's sound: the samples its own `.ALL` carries, and which cues a frame starts (#2247).

use std::collections::BTreeMap;

use stunt_core::contracts::trajectory::AudioCue;
use stunt_core::flm::FilmTimeline;
use stunt_core::sound::{PcmSample, decode_sample};
use stunt_core::vfs::all_chunks;

/// The `.ALL` chunk ids that hold sounds and music.
const SOUND_CHUNKS: std::ops::RangeInclusive<u16> = 0xC000..=0xCFFF;

/// The decodable samples of one film's `.ALL`, by chunk id.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SoundBank {
    samples: BTreeMap<u16, PcmSample>,
}

impl SoundBank {
    /// Every sound chunk of the archive `all` that decodes; empty when the archive is
    /// unreadable or holds none, since a silent film still plays.
    #[must_use]
    pub fn from_all(all: &[u8]) -> Self {
        let samples = all_chunks(all)
            .unwrap_or_default()
            .into_iter()
            .filter(|(id, _)| SOUND_CHUNKS.contains(id))
            .filter_map(|(id, payload)| decode_sample(payload).map(|sample| (id, sample)))
            .collect();
        Self { samples }
    }

    /// The sample of chunk `id`.
    #[must_use]
    pub fn get(&self, id: u16) -> Option<&PcmSample> {
        self.samples.get(&id)
    }

    /// The chunk ids that have a sample, ascending.
    pub fn ids(&self) -> impl Iterator<Item = u16> + '_ {
        self.samples.keys().copied()
    }

    /// How many of `timeline`'s cues have a sample here, and how many cues it has.
    #[must_use]
    pub fn playable(&self, timeline: &FilmTimeline) -> (usize, usize) {
        let cues = timeline.cues_between(0, timeline.total_ticks().saturating_add(1));
        let playable = cues
            .iter()
            .filter(|cue| self.samples.contains_key(&cue.sample_id))
            .count();
        (playable, cues.len())
    }
}

/// Which cues each frame starts: those the clock passed playing forward since the last frame.
///
/// A seek, a step back or a new film sends nothing: the next frame starts from where the
/// clock is then, so a jump never plays the cues it jumped over.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct CueCursor {
    /// The whole tick the last frame reached; `None` after a reset.
    last: Option<u32>,
}

impl CueCursor {
    /// Forgets the last frame: the next [`Self::advance`] starts nothing.
    pub fn reset(&mut self) {
        self.last = None;
    }

    /// The cues authored in `[last, now)` when the clock moved forward from the last frame's
    /// whole tick `last` to `now`; none after a reset or when it did not move forward.
    pub fn advance(&mut self, timeline: &FilmTimeline, now: u32) -> Vec<AudioCue> {
        let cues = match self.last {
            Some(last) if now > last => timeline.cues_between(last, now),
            _ => Vec::new(),
        };
        self.last = Some(now);
        cues
    }
}

#[cfg(test)]
mod tests {
    use stunt_core::contracts::palette::PaletteControls;
    use stunt_core::contracts::trajectory::{BankVariables, CameraTransform, TrajectoryRecord};
    use stunt_core::flm::SliceKeyframe;
    use stunt_core::vfs::write_all;

    use super::*;

    fn cue(tick: u32, sample_id: u16) -> AudioCue {
        AudioCue {
            tick,
            sample_name: format!("SND_{sample_id:04X}.VOC"),
            sample_id,
            channel: 0,
            looped: false,
            volume: 1.0,
            pan: 0.0,
        }
    }

    /// A film of slices at ticks 0, 10 and 20, with a cue at 10 and one at 20.
    fn film() -> FilmTimeline {
        let slices = [(0, None), (10, Some(0xC41F)), (20, Some(0xC302))]
            .into_iter()
            .map(|(tick, id)| SliceKeyframe {
                tick,
                tick_duration: 10,
                record: TrajectoryRecord {
                    tick,
                    camera: CameraTransform::default(),
                    actors: Vec::new(),
                    audio_cues: id.map_or_else(Vec::new, |id| vec![cue(tick, id)]),
                    palette: PaletteControls::default(),
                    bank: BankVariables::default(),
                },
            })
            .collect();
        FilmTimeline::new(slices, Vec::new())
    }

    fn ids(cues: &[AudioCue]) -> Vec<u16> {
        cues.iter().map(|cue| cue.sample_id).collect()
    }

    #[test]
    fn forward_play_starts_each_cue_once() {
        let timeline = film();
        let mut cursor = CueCursor::default();
        let mut started = Vec::new();
        for now in [0, 4, 9, 10, 11, 15, 21, 30] {
            started.extend(ids(&cursor.advance(&timeline, now)));
        }
        assert_eq!(started, [0xC41F, 0xC302]);
    }

    #[test]
    fn a_paused_frame_starts_nothing_again() {
        let timeline = film();
        let mut cursor = CueCursor::default();
        cursor.advance(&timeline, 9);
        assert_eq!(ids(&cursor.advance(&timeline, 11)), [0xC41F]);
        assert!(cursor.advance(&timeline, 11).is_empty());
    }

    #[test]
    fn a_jump_starts_none_of_the_cues_it_passes() {
        let timeline = film();
        let mut cursor = CueCursor::default();
        cursor.advance(&timeline, 5);
        cursor.reset();
        assert!(cursor.advance(&timeline, 25).is_empty());
        // A step back moves the cursor without starting anything either.
        assert!(cursor.advance(&timeline, 15).is_empty());
        assert_eq!(ids(&cursor.advance(&timeline, 21)), [0xC302]);
    }

    #[test]
    fn a_cue_on_the_first_tick_starts_on_the_next_frame() {
        let timeline = film();
        let mut cursor = CueCursor::default();
        assert!(cursor.advance(&timeline, 10).is_empty());
        assert_eq!(ids(&cursor.advance(&timeline, 11)), [0xC41F]);
    }

    #[test]
    fn the_bank_keeps_the_sound_chunks_that_decode() {
        let all = write_all(&[
            (0x0107, &[0x00, 0x0C, 0x00]),
            (0xC010, b"\x03FORM"),
            (0xC302, &[0x04]),
            (0xC41F, &[0x02, 0x05, 0xF1]),
            (0xC56A, &[0x00, 0x80, 0x81]),
        ])
        .expect("archive writes");
        let bank = SoundBank::from_all(&all);
        assert_eq!(bank.ids().collect::<Vec<_>>(), [0xC41F, 0xC56A]);
        assert_eq!(bank.get(0xC56A).expect("raw").samples, [0x80, 0x81]);
        assert_eq!(bank.playable(&film()), (1, 2));
        assert_eq!(SoundBank::from_all(b"junk"), SoundBank::default());
    }
}
