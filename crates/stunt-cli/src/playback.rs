//! Which film-clock samples a CLI run renders: `--tick-range`, `--at-ticks`, the frame step,
//! `--sample-count` and `--video` plans, and the `--workers` shards. The clock itself (range,
//! wrap, capture offset) is `stunt_scene::clock`.

use stunt_core::flm::TIMELINE_HZ;
use stunt_core::scene::FilmScene;
use stunt_parity::RENDER_CHUNK_TICKS;

use stunt_scene::clock::TickRange;

use crate::config::CliConfig;

/// The authored tick count, capped by --ticks.
fn playback_ticks(config: &CliConfig, scene: &FilmScene) -> usize {
    let total = scene.timeline().total_ticks() as usize;
    config.max_ticks.map_or(total, |limit| limit.min(total))
}

/// The last tick an explicit `--tick-range` or `--at-ticks` may render one PNG at: one past
/// the film clock's last tick, since tick `T` draws the state at `T - 1` (`capture_tick`) and a
/// capture's last page can show the clock's last state; `total_ticks` when `--ticks` cuts the
/// film short.
fn last_named_tick(config: &CliConfig, scene: &FilmScene) -> usize {
    let total = playback_ticks(config, scene);
    if total == scene.timeline().total_ticks() as usize {
        total + 1
    } else {
        total
    }
}

/// The warning for `--at-ticks` past the film's end, which the run does not render.
pub(crate) fn dropped_ticks_warning(config: &CliConfig, scene: &FilmScene) -> Option<String> {
    past_end_warning(config.tick_list.as_deref()?, last_named_tick(config, scene))
}

fn past_end_warning(ticks: &[usize], last_tick: usize) -> Option<String> {
    let past: Vec<String> = ticks
        .iter()
        .filter(|&&tick| tick > last_tick)
        .map(ToString::to_string)
        .collect();
    (!past.is_empty()).then(|| {
        format!(
            "--at-ticks {} not rendered: the last tick is {last_tick}",
            past.join(",")
        )
    })
}

/// One playback run's film clock: the range `--tick-range` selects and the samples it renders.
pub(crate) struct Playback {
    range: TickRange,
    plan: SamplePlan,
}

impl Playback {
    /// Resolves the command line against `scene` into one authored clock.
    #[must_use]
    pub(crate) fn new(config: &CliConfig, scene: &FilmScene) -> Self {
        let total_ticks = playback_ticks(config, scene);
        if let Some(ticks) = config.tick_list.as_deref() {
            let (range, plan) = list_plan(ticks, last_named_tick(config, scene));
            return Self { range, plan };
        }
        let plan = SamplePlan::from_flags(config);
        // Only a headless tick-per-PNG plan reaches past the clock; video, evenly spaced samples
        // and the window's loop stop at the authored length.
        let last = if config.headless
            && matches!(plan, SamplePlan::Ticks { .. })
            && config.tick_span.is_some()
        {
            last_named_tick(config, scene)
        } else {
            total_ticks
        };
        let range = TickRange::new(
            config.tick_span.map(|span| (span.first(), span.last())),
            last,
        );
        Self { range, plan }
    }

    /// The part of the film clock this run plays.
    #[must_use]
    pub(crate) fn range(&self) -> TickRange {
        self.range
    }

    /// The renders this run writes, in playing order.
    #[must_use]
    pub(crate) fn samples(&self) -> Vec<(SampleKey, f32)> {
        self.plan.samples(self.range)
    }
}

/// The samples worker `shard` of `workers` renders: a contiguous run of whole film seconds
/// ([`RENDER_CHUNK_TICKS`] ticks each), the runs balanced by sample count, so each worker's
/// store holds whole chunks and the workers' stores join in order.
///
/// A second goes to the worker whose share of the samples holds the second's middle sample, so
/// a worker can get none when there are fewer seconds than workers. Every sample must be a
/// whole tick, which `--workers` ensures by refusing the other plans.
#[must_use]
pub(crate) fn shard_samples(
    samples: Vec<(SampleKey, f32)>,
    shard: usize,
    workers: usize,
) -> Vec<(SampleKey, f32)> {
    let second = |key: SampleKey| match key {
        SampleKey::Tick(tick) | SampleKey::Index(tick) => tick / RENDER_CHUNK_TICKS as usize,
    };
    let total = samples.len();
    // Each run of samples in one second: the second and its half-open range of positions.
    let mut runs: Vec<(usize, usize, usize)> = Vec::new();
    for (position, &(key, _)) in samples.iter().enumerate() {
        match runs.last_mut() {
            Some((run_second, _, end)) if *run_second == second(key) => *end = position + 1,
            _ => runs.push((second(key), position, position + 1)),
        }
    }
    let mut owners = Vec::with_capacity(total);
    for (_, start, end) in runs {
        // Twice the run's middle position over twice the total, so an odd length rounds alike.
        let owner = ((start + end) * workers / (2 * total)).min(workers - 1);
        owners.extend(std::iter::repeat_n(owner, end - start));
    }
    samples
        .into_iter()
        .zip(owners)
        .filter(|&(_, owner)| owner == shard)
        .map(|(sample, _)| sample)
        .collect()
}

/// Identifies one rendered sample in --out-dir output.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum SampleKey {
    /// A whole 0-based 50 Hz tick, as in PLAYONE.EXE's film clock.
    Tick(usize),
    /// 1-based position among evenly spaced or video-rate samples, which need not
    /// fall on a whole tick.
    Index(usize),
}

impl std::fmt::Display for SampleKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Tick(tick) => write!(f, "tick {tick}"),
            Self::Index(index) => write!(f, "sample {index}"),
        }
    }
}

/// The range and plan for `--at-ticks`: ticks past `last_tick` are dropped first, so a list of
/// only such ticks renders nothing rather than a forced one-tick range.
fn list_plan(ticks: &[usize], last_tick: usize) -> (TickRange, SamplePlan) {
    let kept: Vec<usize> = ticks
        .iter()
        .copied()
        .filter(|&tick| tick <= last_tick)
        .collect();
    let span = match (kept.first(), kept.last()) {
        (Some(&first), Some(&last)) => Some((first, last)),
        _ => None,
    };
    (TickRange::new(span, last_tick), SamplePlan::List(kept))
}

/// How a run selects the film-clock ticks it renders.
#[derive(Debug, Clone, PartialEq)]
enum SamplePlan {
    /// Exactly these ascending ticks (`--at-ticks`), those past [`last_named_tick`] dropped.
    List(Vec<usize>),
    /// One render per `step` ticks, named by 0-based tick.
    Ticks { step: usize },
    /// `count` evenly spaced renders across the video span, named by 1-based sample.
    Even { count: usize },
    /// One render per `1 / fps` of the video span, named by 1-based sample.
    Video { fps: f32 },
}

impl SamplePlan {
    /// Picks the plan the flags ask for; `--sample-count` conflicts with `--video`, and
    /// `--at-ticks` goes through [`list_plan`].
    fn from_flags(config: &CliConfig) -> Self {
        if config.video_path.is_some() {
            Self::Video { fps: config.fps }
        } else if let Some(count) = config.sample_count {
            Self::Even { count }
        } else {
            Self::Ticks {
                step: config.frame_step.max(1),
            }
        }
    }

    /// The samples this plan renders over `range`, in playing order.
    fn samples(&self, range: TickRange) -> Vec<(SampleKey, f32)> {
        match self {
            Self::List(ticks) => ticks
                .iter()
                .filter(|&&tick| tick < range.end_hold())
                .map(|&tick| (SampleKey::Tick(tick), tick as f32))
                .collect(),
            Self::Ticks { step } => (range.start()..range.end_hold())
                .step_by(*step)
                .map(|tick| (SampleKey::Tick(tick), tick as f32))
                .collect(),
            Self::Even { count } => even_sample_ticks(range.start(), range.video_span(), *count)
                .into_iter()
                .enumerate()
                .map(|(index, tick)| (SampleKey::Index(index + 1), tick))
                .collect(),
            Self::Video { fps } => {
                #[expect(
                    clippy::cast_possible_truncation,
                    clippy::cast_sign_loss,
                    reason = "the float-to-int cast saturates, and the loop below stops at the film's end"
                )]
                let count = (range.span_seconds() * fps).ceil() as usize;
                let tick_step = TIMELINE_HZ / fps;
                let mut samples = Vec::new();
                for index in 0..count {
                    let tick = range.start() as f32 + index as f32 * tick_step;
                    if tick >= range.video_span() as f32 {
                        break;
                    }
                    samples.push((SampleKey::Index(index + 1), tick));
                }
                samples
            }
        }
    }
}

/// Evenly spaced ticks covering the half-open range [`start_tick`, `end_tick`),
/// including the first tick and the final tick in the range.
///
/// Used by --sample-count so the final authored tick is represented.
fn even_sample_ticks(start_tick: usize, end_tick: usize, count: usize) -> Vec<f32> {
    let span = end_tick.saturating_sub(start_tick).max(1);
    let last_offset = span.saturating_sub(1) as f32;
    let divisor = count.saturating_sub(1).max(1) as f32;
    (0..count)
        .map(|index| {
            let offset = if count > 1 {
                index as f32 * last_offset / divisor
            } else {
                0.0
            };
            start_tick as f32 + offset
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The ticks each of `workers` shards of ticks `ticks` renders.
    fn shards(ticks: impl IntoIterator<Item = usize>, workers: usize) -> Vec<Vec<usize>> {
        let samples: Vec<(SampleKey, f32)> = ticks
            .into_iter()
            .map(|tick| (SampleKey::Tick(tick), tick as f32))
            .collect();
        (0..workers)
            .map(|shard| {
                shard_samples(samples.clone(), shard, workers)
                    .into_iter()
                    .map(|(key, _)| match key {
                        SampleKey::Tick(tick) => tick,
                        SampleKey::Index(_) => unreachable!("only whole ticks"),
                    })
                    .collect()
            })
            .collect()
    }

    #[test]
    fn shards_split_on_film_seconds_and_cover_every_sample_once() {
        // 12..=300 over 4 workers: 289 ticks in seconds 0..=6, a quarter about 72 ticks.
        let parts = shards(12..=300, 4);
        let firsts: Vec<usize> = parts.iter().map(|part| part[0]).collect();
        assert_eq!(firsts, [12, 100, 150, 250]);
        assert_eq!(parts.concat(), (12..=300).collect::<Vec<_>>());
        for part in &parts {
            let first_second = part[0] / 50;
            let last_second = part[part.len() - 1] / 50;
            for other in parts.iter().filter(|other| *other != part) {
                assert!(
                    other
                        .iter()
                        .all(|t| t / 50 < first_second || t / 50 > last_second)
                );
            }
        }
        // One worker renders everything; with more workers than seconds, some get none.
        assert_eq!(shards(0..=99, 1), [(0..=99).collect::<Vec<_>>()]);
        let sparse = shards([3, 60, 61], 4);
        assert_eq!(sparse, [vec![3], vec![], vec![60, 61], vec![]]);
        assert_eq!(shards([], 2), [Vec::<usize>::new(), vec![]]);
    }

    fn bounds(range: TickRange) -> (usize, usize, usize) {
        (range.start(), range.end_hold(), range.video_span())
    }

    /// `Playback` for `args` against the synthetic three-slice film
    /// (`tests/fixtures/synthetic_timeline.flm`), whose clock is a few ticks long.
    fn fixture_playback(args: &[&str]) -> (Playback, usize) {
        use crate::scene::{SceneSources, build_scene};
        let flm =
            crate::test_support::workspace_root().join("tests/fixtures/synthetic_timeline.flm");
        let scene = build_scene(&SceneSources {
            flm: Some(&flm),
            all: None,
            game: None,
            sod: None,
            sidata: None,
            max_ticks: None,
            scenery_detail: 1,
            paint_actors: false,
            close_seams: false,
            open_models: None,
            kit_layout: false,
            font: None,
            player: None,
        })
        .expect("synthetic film loads");
        let config =
            CliConfig::parse_from(args.iter().map(|a| (*a).to_string())).expect("arguments parse");
        let total = scene.timeline().total_ticks() as usize;
        (Playback::new(&config, &scene), total)
    }

    fn ticks(playback: &Playback) -> Vec<usize> {
        playback
            .samples()
            .iter()
            .map(|&(key, _)| match key {
                SampleKey::Tick(tick) => tick,
                SampleKey::Index(_) => panic!("tick-per-PNG plan names samples by tick"),
            })
            .collect()
    }

    #[test]
    fn test_tick_range_renders_exactly_a_through_b_on_a_fixture_film() {
        let (all, total) = fixture_playback(&["--out-dir", "o"]);
        assert_eq!(ticks(&all), (0..=total).collect::<Vec<_>>());

        // The first tick alone, an interior span, and the film's last tick alone.
        let (first, _) = fixture_playback(&["--out-dir", "o", "--tick-range", "0..=0"]);
        assert_eq!(ticks(&first), vec![0]);
        let (inner, _) = fixture_playback(&["--out-dir", "o", "--tick-range", "2..=5"]);
        assert_eq!(ticks(&inner), vec![2, 3, 4, 5]);
        let last = format!("{total}..={total}");
        let (end, _) = fixture_playback(&["--out-dir", "o", "--tick-range", &last]);
        assert_eq!(ticks(&end), vec![total]);

        // The whole film, last tick included; a span past the end clamps one tick later, where
        // the clock's last state draws (#2411).
        let whole = format!("0..={total}");
        let (full, _) = fixture_playback(&["--out-dir", "o", "--tick-range", &whole]);
        assert_eq!(ticks(&full), (0..=total).collect::<Vec<_>>());
        let (past, _) = fixture_playback(&["--out-dir", "o", "--tick-range", "3..=99999"]);
        assert_eq!(ticks(&past), (3..=total + 1).collect::<Vec<_>>());
        let listed = format!("2,{},{}", total + 1, total + 2);
        let (list, _) = fixture_playback(&["--out-dir", "o", "--at-ticks", &listed]);
        assert_eq!(ticks(&list), vec![2, total + 1]);

        // Evenly spaced samples, and a --ticks cut, stop at the clock as before.
        let (even, _) = fixture_playback(&[
            "--out-dir",
            "o",
            "--sample-count",
            "3",
            "--tick-range",
            &whole,
        ]);
        assert_eq!(even.range().video_span(), total);
        let (cut, _) =
            fixture_playback(&["--out-dir", "o", "--ticks", "5", "--tick-range", "0..=99"]);
        assert_eq!(ticks(&cut), (0..=5).collect::<Vec<_>>());
        let (window, _) = fixture_playback(&["--tick-range", "0..=99"]);
        assert_eq!(window.range().end_hold(), total + 1);
    }

    #[test]
    fn test_tick_samples_follow_the_range_and_step() {
        let range = TickRange::new(Some((2, 6)), 1342);
        assert_eq!(
            SamplePlan::Ticks { step: 2 }.samples(range),
            vec![
                (SampleKey::Tick(2), 2.0),
                (SampleKey::Tick(4), 4.0),
                (SampleKey::Tick(6), 6.0),
            ]
        );
    }

    #[test]
    fn test_tick_list_samples_exactly_those_ticks() {
        // Ticks 48, 92 and 1009 span 48..=1009; a tick past the clock is dropped.
        let range = TickRange::new(Some((48, 1009)), 1342);
        assert_eq!(bounds(range), (48, 1010, 1010));
        assert_eq!(
            SamplePlan::List(vec![48, 92, 1009, 5000]).samples(range),
            vec![
                (SampleKey::Tick(48), 48.0),
                (SampleKey::Tick(92), 92.0),
                (SampleKey::Tick(1009), 1009.0),
            ]
        );
    }

    #[test]
    fn test_tick_list_past_the_clock_renders_nothing() {
        // CTRY.FLM's clock ends at tick 1342, so 1343 is the last tick named: 5000 alone must
        // not be rendered.
        let (range, plan) = list_plan(&[5000], 1343);
        assert_eq!(plan.samples(range), vec![]);
        let (range, plan) = list_plan(&[48, 1343, 5000], 1343);
        assert_eq!(
            plan.samples(range),
            vec![(SampleKey::Tick(48), 48.0), (SampleKey::Tick(1343), 1343.0)]
        );
    }

    #[test]
    fn test_even_sample_ticks_include_endpoints() {
        assert_eq!(even_sample_ticks(0, 3, 3), vec![0.0, 1.0, 2.0]);
        assert_eq!(even_sample_ticks(0, 1342, 3), vec![0.0, 670.5, 1341.0]);
        assert_eq!(even_sample_ticks(5, 6, 1), vec![5.0]);
    }

    #[test]
    fn test_video_samples_stop_before_the_authored_length() {
        // --tick-range 0..=2 spans authored ticks 0..3, so the video is three ticks long.
        let range = TickRange::new(Some((0, 2)), 1342);
        assert_eq!(
            SamplePlan::Video { fps: 50.0 }.samples(range),
            vec![
                (SampleKey::Index(1), 0.0),
                (SampleKey::Index(2), 1.0),
                (SampleKey::Index(3), 2.0),
            ]
        );
    }

    #[test]
    fn ticks_past_the_end_are_named() {
        assert_eq!(past_end_warning(&[1, 3], 3), None);
        assert_eq!(
            past_end_warning(&[1, 4, 9999], 3).as_deref(),
            Some("--at-ticks 4,9999 not rendered: the last tick is 3")
        );
    }
}
