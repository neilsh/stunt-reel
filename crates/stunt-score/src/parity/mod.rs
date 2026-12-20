//! Visual parity comparator: `PLAYONE.EXE` Mode 13h captures against rendered frames.
//!
//! Reference frames are palette-index planes (`tick_NNNN.idx` + `palettes_NNNN.json`,
//! numbered by capture order) dumped from the emulator's scanned-out page. Each frame's
//! `meta.json` entry carries `film_tick`, the film clock read when it was captured, and, when the
//! harness logged them, the slot pass's clock and ticks word.
//! Rendered frames come from the render store `stuntreel --out-dir` writes, keyed by the
//! 0-based 50 Hz tick they show, so a capture is compared against the render at its
//! `CapturedFrame::render_tick`: the state before the slot pass that drew the page, or, for a
//! capture without the words, the one at `film_tick - 1`. Captures that predate film-clock
//! tagging are rejected.
//!
//! Each matched pair is scored by `score::score_frame`. Scores follow Invariant `[I6]`:
//! both sides are reduced to Rec. 601 luminance, stretched from 320x200 to the 320x240
//! physical 4:3 raster, and compared window by window with the shared
//! `compute_window_scores` evaluator, whose windows the gate averages itself so the same
//! windows also attribute the loss by class.
//! `IoU` compares each side's non-sky mask, which measures framing agreement independently
//! of shading. A capture's sky is every
//! pixel in the sky bands (`mask::CAPTURE_SKY_INDICES`), not one modal index.
//!
//! The original fades its palette with the film's brightness variable, and so does the
//! render. Each capture's fade level (see `fade::fade_level`) is measured from its captured
//! palette; frames whose level falls below `--min-fade-level` are reported but not
//! scored, because SSIM of near-black frames says little. The floor is applied to the film's
//! authored brightness (var 14) from `render.json` instead, with the measured level kept in the
//! report as a cross-check. The headline is raw SSIM over the scored frames.
//!
//! A render's picture is `palette[index]` over its stored index plane, and `IoU` and loss
//! attribution read its coverage from the stored layer plane, never from its colours
//! (`crate::render_store`, ADR 0027).
//!
//! `--compare <report.json>` additionally matches the fresh scores against a previous
//! run by `film_tick` (see `report_diff::compare_reports`), so a change is judged frame by frame
//! rather than only by the means.

mod compare;
mod error;
mod fade;
mod frames;
mod loss;
mod mask;
mod matched;
mod options;
mod report;
mod report_diff;
#[cfg(test)]
mod report_doc;
mod score;
mod sheets;
mod ssim;
#[cfg(test)]
mod test_support;
#[cfg(test)]
mod tests;
mod verdict;

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use compare::run_compare;
use fade::fade_reference_set;
use frames::{load_render_frame, read_index_plane};
use loss::LOSS_CLASSES;
use mask::{CAPTURE_SKY_INDICES, capture_skies, overlay_drawn};
use matched::{Matching, ReportFrames};
use report::{FrameReport, I6Gate, Report};
use score::{FrameMetrics, RenderFrame, ScorePolicy, score_frame};
use sheets::{ContactSheets, contact_panels};
use stunt_parity::{ArchiveWaiver, CapturedFrame, FilmCheck, FilmField, FilmId, RenderAdapter};

use crate::parity_artifacts;
use crate::render_store::RenderStore;

pub use error::ParityError;
pub use options::{DEFAULT_MIN_FADE_LEVEL, Options};

/// `[I6]` initial acceptance threshold on the scored mean SSIM.
const I6_INITIAL_SSIM: f32 = 0.88;

/// `[I6]` sign-off threshold on the scored mean SSIM.
const I6_SIGN_OFF_SSIM: f32 = 0.90;

/// Whether the scored mean SSIM reaches each `[I6]` threshold; both fail when no frame is scored.
fn i6_gate(mean_ssim_scored: Option<f32>) -> I6Gate {
    let reaches = |threshold: f32| mean_ssim_scored.is_some_and(|ssim| ssim >= threshold);
    I6Gate {
        initial: reaches(I6_INITIAL_SSIM),
        sign_off: reaches(I6_SIGN_OFF_SSIM),
    }
}

/// A film-identity field's value as a message shows it, `?` when the side lacks it.
fn film_value(film: &FilmId, field: FilmField) -> String {
    match field {
        FilmField::Name => film.name.clone(),
        FilmField::FlmBytes => film.flm_bytes.map(|bytes| bytes.to_string()),
        FilmField::FlmSha256 => film.flm_sha256.clone(),
        FilmField::AllSha256 => film.all_sha256.clone(),
    }
    .unwrap_or_else(|| "?".to_string())
}

/// The terms on which a render may be scored against a capture, by their film identities.
#[derive(Debug, PartialEq, Eq)]
struct FilmClearance {
    /// The archives differ and `--waive-archive-conflict` let the score through.
    archive_conflict_waived: bool,
    /// The one line parity prints about the film check, if any.
    note: Option<String>,
}

/// Refuses a render whose film identity conflicts with the capture's ([`FilmId::check`]),
/// naming each conflicting field's two values.
fn check_film(
    capture: &FilmId,
    render: &FilmId,
    waive_archive: ArchiveWaiver,
) -> Result<FilmClearance, ParityError> {
    let archives = || {
        (
            film_value(capture, FilmField::AllSha256),
            film_value(render, FilmField::AllSha256),
        )
    };
    match render.check(capture, waive_archive) {
        FilmCheck::Agree => Ok(FilmClearance {
            archive_conflict_waived: false,
            note: None,
        }),
        FilmCheck::ArchiveUnchecked => {
            let reason = match (&capture.all_sha256, &render.all_sha256) {
                (None, None) => "neither side records an archive hash",
                (None, Some(_)) => "the capture records no archive hash",
                _ => "the render records no archive hash",
            };
            Ok(FilmClearance {
                archive_conflict_waived: false,
                note: Some(format!("[parity] archive not checked: {reason}")),
            })
        }
        FilmCheck::ArchiveWaived => {
            let (captured, rendered) = archives();
            Ok(FilmClearance {
                archive_conflict_waived: true,
                note: Some(format!(
                    "[parity] warning: scoring across archives (--waive-archive-conflict): the \
                     capture played .ALL {captured} but the render read {rendered}"
                )),
            })
        }
        FilmCheck::Refused(fields) => {
            let differences = fields
                .iter()
                .map(|&field| {
                    format!(
                        "the capture's {field} is {} but the render's is {}",
                        film_value(capture, field),
                        film_value(render, field)
                    )
                })
                .collect::<Vec<_>>()
                .join("; ");
            let remedy = if fields == [FilmField::AllSha256] {
                "re-render with the capture's archive, or pass --waive-archive-conflict to score a \
                 deliberate stand-in"
            } else {
                "re-render the capture's film"
            };
            Err(ParityError::Input(format!(
                "the render is not of the captured film: {differences}; {remedy}"
            )))
        }
    }
}

/// A per-class loss array as the report's name-to-value map.
fn loss_by_class(values: [f32; LOSS_CLASSES.len()]) -> BTreeMap<String, f32> {
    LOSS_CLASSES
        .iter()
        .zip(values)
        .map(|(name, value)| ((*name).to_string(), value))
        .collect()
}

/// The mean over `scored` frames of each shape's share of the `props` loss, keyed by shape id
/// (`"unattributed"` for props pixels that carry no shape); `None` when no frame is scored or
/// any scored frame came from a render with no shape plane.
fn mean_loss_by_shape(scored: &[&FrameRow]) -> Option<BTreeMap<String, f32>> {
    if scored.is_empty() {
        return None;
    }
    let mut mean: BTreeMap<u16, f64> = BTreeMap::new();
    for row in scored {
        for (&word, &loss) in row.shape_loss.as_ref()? {
            *mean.entry(word).or_insert(0.0) += loss / scored.len() as f64;
        }
    }
    Some(
        mean.into_iter()
            .map(|(word, loss)| {
                #[expect(
                    clippy::cast_possible_truncation,
                    reason = "the report stores losses as f32, like the class means"
                )]
                let loss = loss as f32;
                let key = word
                    .checked_sub(1)
                    .map_or_else(|| "unattributed".to_string(), |id| id.to_string());
                (key, loss)
            })
            .collect(),
    )
}

/// One matched frame's place in the capture and its measurements.
#[derive(Debug, Clone)]
struct FrameRow {
    /// 1-based capture order.
    ordinal: usize,
    /// Film clock the frame was captured at; selects the stored render tick.
    film_tick: usize,
    metrics: FrameMetrics,
    /// The frame's `props` loss by shape word; `None` without a shape plane.
    shape_loss: Option<BTreeMap<u16, f64>>,
    /// The record expects credits here but the render drew no overlay pixel.
    credits_missing: bool,
}

/// Aggregates the matched frames into the `report.json` document, naming *adapter* as the one
/// the render was drawn on.
///
/// `scores` must not be empty: the means over every matched frame divide by its length.
/// The `*_scored` means cover only the frames that reached the fade floor and have an SSIM
/// window, and are `None` when no frame did.
fn build_report(
    reference_frames: usize,
    scores: &[FrameRow],
    unmatched: usize,
    min_fade_level: f32,
    adapter: Option<RenderAdapter>,
) -> Report {
    let matched = scores.len() as f32;
    let mean_ssim = scores.iter().map(|s| s.metrics.ssim).sum::<f32>() / matched;
    let min_ssim = scores
        .iter()
        .map(|s| s.metrics.ssim)
        .fold(f32::INFINITY, f32::min);
    let mean_iou = scores.iter().map(|s| s.metrics.iou).sum::<f32>() / matched;
    let scored_frames: Vec<&FrameRow> = scores.iter().filter(|s| s.metrics.scored).collect();
    let excluded_frames = scores.len() - scored_frames.len();
    let scored_mean = |value: fn(&FrameRow) -> f32| {
        (!scored_frames.is_empty()).then(|| {
            scored_frames.iter().map(|s| value(s)).sum::<f32>() / scored_frames.len() as f32
        })
    };
    let mean_ssim_scored = scored_mean(|s| s.metrics.ssim);
    let mean_iou_scored = scored_mean(|s| s.metrics.iou);
    let attributed: Vec<[f32; LOSS_CLASSES.len()]> = scored_frames
        .iter()
        .map(|s| s.metrics.loss_by_class)
        .collect();
    let mean_loss_by_class = (!attributed.is_empty()).then(|| {
        let mut mean = [0.0f32; LOSS_CLASSES.len()];
        for loss in &attributed {
            for (total, value) in mean.iter_mut().zip(loss) {
                *total += value / attributed.len() as f32;
            }
        }
        loss_by_class(mean)
    });
    let mean_index_agreement_scored = scored_mean(|s| s.metrics.index_agreement);
    let mean_loss_by_shape = mean_loss_by_shape(&scored_frames);

    Report {
        reference_frames,
        frames: scores.len(),
        unmatched,
        sky_indices: [*CAPTURE_SKY_INDICES.start(), *CAPTURE_SKY_INDICES.end()],
        mean_ssim,
        min_ssim,
        mean_iou,
        min_fade_level,
        mean_ssim_scored,
        i6_gate: i6_gate(mean_ssim_scored),
        mean_iou_scored,
        mean_index_agreement_scored,
        mean_loss_by_class_scored: mean_loss_by_class,
        mean_loss_by_shape_scored: mean_loss_by_shape,
        scored_frames: scored_frames.len(),
        excluded_frames,
        credits_missing_frames: scores.iter().filter(|s| s.credits_missing).count(),
        adapter,
        archive_conflict_waived: false,
        crates: None,
        sha256: None,
        all_sha256: None,
        per_frame: scores
            .iter()
            .map(|s| FrameReport {
                ordinal: s.ordinal,
                film_tick: s.film_tick as u64,
                ssim: s.metrics.ssim,
                iou: s.metrics.iou,
                index_agreement: Some(s.metrics.index_agreement),
                loss_by_class: Some(loss_by_class(s.metrics.loss_by_class)),
                fade_level: Some(s.metrics.fade_level),
                authored_fade_level: s.metrics.authored_fade_level,
                scored: Some(s.metrics.scored),
            })
            .collect(),
    }
}

/// Scores each matched frame against the render at its `render_tick`, offering every scored
/// pair to the contact sheets; rows come back in capture order. The capture's sky is built
/// over every captured frame whose index plane is present, in capture order, and carries
/// each frame's counted zenith pixels to the next, so which ticks the render holds does
/// not change a frame's mask.
fn score_matched(
    reference_dir: &Path,
    store: &mut RenderStore,
    matched: &[&CapturedFrame],
    carry_frames: &[&CapturedFrame],
    policy: &ScorePolicy<'_>,
    sheets: &mut ContactSheets<'_>,
) -> Result<Vec<FrameRow>, ParityError> {
    let render_palettes: BTreeMap<u32, _> = store
        .record()
        .ticks
        .iter()
        .map(|tick| (tick.tick, parity_artifacts::core_palette(tick.palette)))
        .collect();
    let planes = carry_frames
        .iter()
        .map(|frame| read_index_plane(&reference_dir.join(&frame.frame_file)))
        .collect::<Result<Vec<_>, _>>()?;
    let skies: BTreeMap<u32, _> = carry_frames
        .iter()
        .map(|frame| frame.ordinal)
        .zip(capture_skies(&planes))
        .collect();
    let mut rows = Vec::with_capacity(matched.len());
    for frame in matched {
        let capture_sky = skies.get(&frame.ordinal).ok_or_else(|| {
            ParityError::Input(format!("captured frame {} has no sky mask", frame.ordinal))
        })?;
        let reference = matched::load_captured(reference_dir, frame)?;
        let tick = frame.render_tick();
        let render = load_render_frame(store, tick)?;
        let credits_missing = render.credits && !overlay_drawn(&render.layers);
        let credits = render.credits;
        let render_indices = render.indices.clone();
        let layers = render.layers.clone();
        let score = score_frame(
            &reference,
            &RenderFrame {
                controls: render_palettes.get(&tick).copied(),
                ..render
            },
            &capture_sky.sky,
            policy,
        );
        let ordinal = frame.ordinal as usize;
        rows.push(FrameRow {
            ordinal,
            film_tick: frame.film_tick as usize,
            metrics: score.metrics,
            shape_loss: score.shape_loss,
            credits_missing,
        });
        sheets.offer(
            ordinal,
            score.metrics.scored.then_some(score.metrics.ssim),
            contact_panels(
                &score.reference_luminance,
                &score.render_luminance,
                &reference.indices,
                &render_indices,
                &layers,
                credits,
            ),
        )?;
    }
    Ok(rows)
}

/// Prints the run's headline, scored, loss and unmatched lines.
#[expect(
    clippy::print_stdout,
    reason = "`print_summary` reports to the terminal of `stuntreel parity`, as it did in stunt-cli"
)]
fn print_summary(report: &Report, min_fade_level: f32) {
    let (mean_ssim, mean_iou) = (report.mean_ssim, report.mean_iou);
    let excluded_frames = report.excluded_frames;
    println!(
        "[parity] {} frames, mean SSIM {mean_ssim:.3}, mean IoU {mean_iou:.3}",
        report.frames
    );
    match (report.mean_ssim_scored, report.mean_iou_scored) {
        (Some(ssim), Some(iou)) => println!(
            "[parity] {} scored frame(s) (fade level >= {min_fade_level:.2}), mean SSIM {ssim:.3}, mean IoU {iou:.3}; {excluded_frames} excluded",
            report.scored_frames
        ),
        _ => println!(
            "[parity] no frame reaches the fade floor (fade level >= {min_fade_level:.2}); {excluded_frames} excluded"
        ),
    }
    if let Some(loss) = &report.mean_loss_by_class_scored {
        let line = LOSS_CLASSES
            .iter()
            .filter_map(|name| Some(format!("{name} {:.3}", loss.get(*name)?)))
            .collect::<Vec<_>>()
            .join(", ");
        println!("[parity] SSIM loss by class (sums to 1 - mean SSIM over scored frames): {line}");
    }
    if let Some(shapes) = &report.mean_loss_by_shape_scored {
        let mut ranked: Vec<_> = shapes.iter().collect();
        ranked.sort_by(|a, b| b.1.total_cmp(a.1));
        let line = ranked
            .iter()
            .take(5)
            .map(|(id, loss)| format!("{id} {loss:.4}"))
            .collect::<Vec<_>>()
            .join(", ");
        println!(
            "[parity] props loss by shape id, worst {} of {}: {line}",
            ranked.len().min(5),
            ranked.len()
        );
    }
    if let Some(agreement) = report.mean_index_agreement_scored {
        println!("[parity] mean index agreement {agreement:.3} over the scored frames with planes");
    }
    if report.unmatched > 0 {
        println!(
            "[parity] {} frame(s) missing on one side and skipped",
            report.unmatched
        );
    }
}

/// Runs the comparator and writes `report.json` plus contact sheets.
///
/// # Errors
///
/// A message for the terminal when the inputs cannot be read or an output cannot be written.
#[expect(
    clippy::print_stdout,
    clippy::print_stderr,
    reason = "`run` reports to the terminal of `stuntreel parity`, as it did in stunt-cli"
)]
pub fn run(args: &Options) -> Result<(), ParityError> {
    fs::create_dir_all(&args.output)
        .map_err(ParityError::io("create output directory", &args.output))?;

    let capture = parity_artifacts::load_capture(&args.reference)?;
    let mut store = RenderStore::open(&args.test)?;
    let clearance = check_film(
        &capture.film,
        &store.record().film,
        if args.waive_archive_conflict {
            ArchiveWaiver::Waive
        } else {
            ArchiveWaiver::Refuse
        },
    )?;
    if let Some(note) = &clearance.note {
        println!("{note}");
    }
    matched::check_geometry(&capture.geometry, &store.record().geometry)?;
    let frames = &capture.frames;
    let first_frame = frames.first().ok_or_else(|| {
        ParityError::Input(format!(
            "{} has no captured frames",
            args.reference.display()
        ))
    })?;
    let first_plane = read_index_plane(&args.reference.join(&first_frame.frame_file))?;
    let fade_set = fade_reference_set(&first_plane);
    let policy = ScorePolicy {
        fade_set: &fade_set,
        min_fade_level: args.min_fade_level,
    };

    let has_file = |name: &str| args.reference.join(name).is_file();
    // The carry spans every captured frame whose index plane is present, not only the
    // frames the render holds, so a missing render tick does not change a later mask.
    let carry_frames: Vec<&CapturedFrame> = frames
        .iter()
        .filter(|frame| has_file(&frame.frame_file))
        .collect();
    let Matching { matched, unmatched } =
        matched::pair(frames, has_file, |tick, span| store.holds(tick, span));
    let mut sheets = ContactSheets::new(&args.output, frames.len());
    let scores = score_matched(
        &args.reference,
        &mut store,
        &matched,
        &carry_frames,
        &policy,
        &mut sheets,
    )?;
    sheets.finish()?;

    if scores.is_empty() {
        return Err(ParityError::Input(format!(
            "no comparable frames: {} reference frame(s), {unmatched} unmatched",
            frames.len()
        )));
    }

    let report = Report {
        archive_conflict_waived: clearance.archive_conflict_waived,
        crates: args.crates.clone(),
        sha256: args.sha256.clone(),
        all_sha256: args.all_sha256.clone(),
        ..build_report(
            frames.len(),
            &scores,
            unmatched,
            args.min_fade_level,
            store.record().adapter.clone(),
        )
    };
    if let Some(tick) = scores
        .iter()
        .find(|s| s.credits_missing)
        .map(|s| s.film_tick)
    {
        eprintln!(
            "[parity warning] {} frame(s) expect credits the render did not draw, first at tick {tick} (no PFONT.BIN?); their ink is scored",
            report.credits_missing_frames
        );
    }
    let report_path = args.output.join("report.json");
    parity_artifacts::write_report(&report_path, &report)?;

    print_summary(&report, args.min_fade_level);

    if let Some(previous_path) = &args.compare {
        run_compare(
            args,
            previous_path,
            &report,
            &ReportFrames::new(frames),
            &mut store,
        )?;
    }
    Ok(())
}
