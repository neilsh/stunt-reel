//! A film's sound: the samples its own `.ALL` carries, and which cues a frame starts (#2247).

use std::collections::{BTreeMap, BTreeSet};

use stunt_core::contracts::trajectory::AudioCue;
use stunt_core::flm::FilmTimeline;
use stunt_core::sound::{PcmSample, decode_sample};
use stunt_core::vfs::{ResRegions, all_chunks};

/// The `.ALL` chunk ids that hold sounds and music.
pub(crate) const SOUND_CHUNKS: std::ops::RangeInclusive<u16> = 0xC000..=0xCFFF;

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
        Self::from_chunks(all_chunks(all).unwrap_or_default())
    }

    /// Every sound chunk of `chunks`, `(cue id, chunk)`, that decodes.
    #[must_use]
    pub fn from_chunks<'a>(chunks: impl IntoIterator<Item = (u16, &'a [u8])>) -> Self {
        let samples = chunks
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

/// The samples of `sample` in -1 to 1.
#[must_use]
pub fn pcm(sample: &PcmSample) -> Vec<f32> {
    sample
        .samples
        .iter()
        .map(|&byte| (f32::from(byte) - 128.0) / 128.0)
        .collect()
}

/// The sound chunk of cue id `id` in the game's `RES` files: res index `id >> 8`, item
/// `(id & 0xFF) - 1` of the first file with that index
/// ([`sound-files.md`](../../../research/formats/audio/sound-files.md)).
///
/// `None` for an id ending in `00`, or in `01` (the name list), and for one no file holds.
#[must_use]
pub fn res_sound<'a>(files: &[ResRegions<'a>], id: u16) -> Option<&'a [u8]> {
    let [index, item] = id.to_be_bytes();
    let region = usize::from(item.checked_sub(1)?);
    let file = files.iter().find(|file| file.index == index)?;
    file.regions
        .get(region)
        .copied()
        .filter(|chunk| region != 0 && !chunk.is_empty())
}

/// What a film with no `.ALL` plays from the game's sound files `files`: each cue id of
/// `timeline` they hold ([`res_sound`]), once, ascending, with its chunk.
#[must_use]
pub fn cued_res_sounds<'a>(
    files: &[ResRegions<'a>],
    timeline: &FilmTimeline,
) -> Vec<(u16, &'a [u8])> {
    let cued: BTreeSet<u16> = timeline
        .cues_between(0, timeline.total_ticks().saturating_add(1))
        .iter()
        .map(|cue| cue.sample_id)
        .collect();
    cued.into_iter()
        .filter_map(|id| res_sound(files, id).map(|chunk| (id, chunk)))
        .collect()
}

/// Which cues each frame starts: those the clock passed playing forward since the last frame.
///
/// After a [`Self::reset`] (a seek, a step or a new film) the next frame starts nothing and
/// goes on from where the clock is then, so a jump never plays the cues it jumped over.
/// Without one, a clock behind the last frame has wrapped round to the film's start.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct CueCursor {
    /// The whole tick the last frame reached; `None` after a reset.
    last: Option<u32>,
}

impl CueCursor {
    /// The whole tick the last frame reached; `None` after a reset.
    #[must_use]
    pub fn tick(&self) -> Option<u32> {
        self.last
    }

    /// Forgets the last frame: the next [`Self::advance`] starts nothing.
    pub fn reset(&mut self) {
        self.last = None;
    }

    /// The cues to start now the clock is at whole tick `now`, and whether it wrapped round
    /// to the film's start since the last frame, so what plays should stop first.
    ///
    /// Moving forward from the last frame's tick `last` starts the cues in `[last, now)`;
    /// wrapping starts those in `[0, now)` (the cues after `last`, before the wrap, are
    /// silenced by it, so they are not started); after a reset nothing starts.
    pub fn advance(&mut self, timeline: &FilmTimeline, now: u32) -> (Vec<AudioCue>, bool) {
        let step = match self.last {
            Some(last) if now > last => (timeline.cues_between(last, now), false),
            Some(last) if now < last => (timeline.cues_between(0, now), true),
            _ => (Vec::new(), false),
        };
        self.last = Some(now);
        step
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

    fn ids((cues, _): &(Vec<AudioCue>, bool)) -> Vec<u16> {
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
        assert!(cursor.advance(&timeline, 11).0.is_empty());
    }

    #[test]
    fn a_jump_starts_none_of_the_cues_it_passes() {
        let timeline = film();
        let mut cursor = CueCursor::default();
        cursor.advance(&timeline, 5);
        cursor.reset();
        assert!(cursor.advance(&timeline, 25).0.is_empty());
        cursor.reset();
        // A step back resets too, and starts nothing either.
        assert!(cursor.advance(&timeline, 15).0.is_empty());
        assert_eq!(ids(&cursor.advance(&timeline, 21)), [0xC302]);
    }

    #[test]
    fn wrapping_to_the_start_stops_and_starts_the_cues_after_it() {
        let timeline = film();
        let mut cursor = CueCursor::default();
        cursor.advance(&timeline, 18);
        assert_eq!(ids(&cursor.advance(&timeline, 20)), Vec::<u16>::new());
        // The clock wraps past tick 20 back to 12: stop, then start the cue at 10.
        let wrapped = cursor.advance(&timeline, 12);
        assert!(wrapped.1);
        assert_eq!(ids(&wrapped), [0xC41F]);
        // The next pass plays on as the first did.
        let next = cursor.advance(&timeline, 21);
        assert!(!next.1);
        assert_eq!(ids(&next), [0xC302]);
    }

    #[test]
    fn a_cue_on_the_first_tick_starts_on_the_next_frame() {
        let timeline = film();
        let mut cursor = CueCursor::default();
        assert!(cursor.advance(&timeline, 10).0.is_empty());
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

    #[test]
    fn a_film_cues_each_sound_it_finds_once() {
        let files = [
            ResRegions {
                index: 0xC4,
                regions: vec![&b"names"[..], b"two"],
            },
            ResRegions {
                index: 0xC3,
                regions: vec![&b"names"[..], b"other"],
            },
        ];
        // `film` cues 0xC41F and 0xC302: only the second is in the files.
        assert_eq!(cued_res_sounds(&files, &film()), [(0xC302, &b"other"[..])]);
        assert!(cued_res_sounds(&[], &film()).is_empty());
    }

    #[test]
    fn a_cue_id_names_a_res_item() {
        let file = |index, regions| ResRegions { index, regions };
        let files = [
            file(0xC3, vec![&b"names"[..], b"two", b"", b"four"]),
            file(0xC4, vec![&b"names"[..], b"other"]),
            file(0xC3, vec![&b"names"[..], b"second copy"]),
        ];
        assert_eq!(res_sound(&files, 0xC302), Some(&b"two"[..]));
        assert_eq!(res_sound(&files, 0xC304), Some(&b"four"[..]));
        assert_eq!(res_sound(&files, 0xC402), Some(&b"other"[..]));
        // No item 0 or name list, no empty item, nothing past the end or without its file.
        for id in [0xC300, 0xC301, 0xC303, 0xC305, 0xC502] {
            assert_eq!(res_sound(&files, id), None, "{id:04X}");
        }
    }
}
