//! End-to-end `run` tests over synthetic captures and renders, and in-memory `build_report` tests.

use std::fs;

use serde_json::json;
use stunt_parity::{AdapterClass, ArchiveWaiver, FilmId, RenderAdapter};

use super::Options;
use super::loss::LOSS_CLASSES;
use super::score::FrameMetrics;
use super::test_support::{
    TempDir, read_report, run_parity, write_reference, write_reference_faded, write_render,
    write_render_with_brightness, write_version_1_render,
};
use crate::parity_artifacts::{read_render_record, write_render_record};

#[test]
fn a_render_from_before_the_store_is_an_error_that_says_to_re_render() {
    let tmp = TempDir::new("no_planes");
    write_reference(&tmp.join("ref"), &[12], true);
    let test = tmp.join("test");
    write_version_1_render(&test);
    let error = run_parity(&tmp.join("ref"), &test, &tmp.join("out")).unwrap_err();
    assert!(error.to_string().contains("re-render"), "{error}");
}

#[test]
fn faded_frames_below_the_floor_are_reported_but_not_scored() {
    let tmp = TempDir::new("faded");
    write_reference_faded(&tmp.join("ref"), &[7, 12, 20], true, &[1.0, 0.5, 0.1]);
    let test = tmp.join("test");
    write_render_with_brightness(&test, &[(7, 0x8000), (12, 0x4000), (20, 0x0800)]);

    run_parity(&tmp.join("ref"), &test, &tmp.join("out")).expect("parity runs");
    let report = read_report(&tmp.join("out"));
    assert_eq!(report["scored_frames"], 2);
    assert_eq!(report["excluded_frames"], 1);
    assert_eq!(report["min_fade_level"], 0.25);
    // The 0.5 frame is scored against an unfaded render, so the scored mean misses 0.88.
    assert_eq!(
        report["i6_gate"],
        json!({ "initial": false, "sign_off": false })
    );
    let per_frame = report["per_frame"].as_array().unwrap();
    let scored: Vec<bool> = per_frame
        .iter()
        .map(|f| f["scored"].as_bool().unwrap())
        .collect();
    assert_eq!(scored, vec![true, true, false]);
    let level = |n: usize| per_frame[n]["fade_level"].as_f64().unwrap();
    assert!((level(0) - 1.0).abs() < 0.02);
    assert!((level(1) - 0.5).abs() < 0.02);
    assert!((level(2) - 0.1).abs() < 0.02);
    // `mean_ssim` spans all matched frames; `mean_ssim_scored` only the first two.
    let mean_scored = f64::midpoint(
        per_frame[0]["ssim"].as_f64().unwrap(),
        per_frame[1]["ssim"].as_f64().unwrap(),
    );
    assert!((report["mean_ssim_scored"].as_f64().unwrap() - mean_scored).abs() < 1e-5);
    assert!(report.get("mean_ssim_compensated").is_none());
    let mean_raw = per_frame
        .iter()
        .map(|f| f["ssim"].as_f64().unwrap())
        .sum::<f64>()
        / 3.0;
    assert!((report["mean_ssim"].as_f64().unwrap() - mean_raw).abs() < 1e-5);
    assert!(tmp.join("out").join("contact_0001.png").is_file());
}

#[test]
fn no_scored_frame_reports_null_scored_means() {
    let tmp = TempDir::new("none_scored");
    write_reference_faded(&tmp.join("ref"), &[7], true, &[0.1]);
    let test = tmp.join("test");
    write_render_with_brightness(&test, &[(7, 0x0800)]);

    run_parity(&tmp.join("ref"), &test, &tmp.join("out")).expect("parity runs");
    let report = read_report(&tmp.join("out"));
    assert_eq!(report["scored_frames"], 0);
    assert_eq!(report["excluded_frames"], 1);
    assert!(report["mean_ssim_scored"].is_null());
    assert!(report["mean_iou_scored"].is_null());
    assert_eq!(
        report["i6_gate"],
        json!({ "initial": false, "sign_off": false })
    );
    assert_eq!(report["per_frame"][0]["scored"], false);
}

#[test]
fn the_report_names_the_adapter_its_render_was_drawn_on() {
    let tmp = TempDir::new("adapter");
    write_reference(&tmp.join("ref"), &[7], true);
    let drawn = tmp.join("drawn");
    write_render(&drawn, &[7]);
    let mut record = read_render_record(&drawn).unwrap();
    record.adapter = Some(RenderAdapter {
        name: "Test GPU".to_string(),
        class: AdapterClass::Hardware,
    });
    write_render_record(&drawn, &record).unwrap();

    run_parity(&tmp.join("ref"), &drawn, &tmp.join("out")).expect("parity runs");
    let report = read_report(&tmp.join("out"));
    assert_eq!(report["scored_frames"], 1);
    assert_eq!(
        report["adapter"],
        json!({"name": "Test GPU", "class": "hardware"})
    );

    let unnamed = tmp.join("unnamed");
    write_render(&unnamed, &[7]);
    run_parity(&tmp.join("ref"), &unnamed, &tmp.join("plain")).expect("parity runs");
    let report = read_report(&tmp.join("plain"));
    assert_eq!(report["scored_frames"], 1);
    assert_eq!(report.get("adapter"), Some(&serde_json::Value::Null));
}

#[test]
fn meta_without_film_tick_is_rejected() {
    let tmp = TempDir::new("untagged");
    write_reference(&tmp.join("ref"), &[7, 12], false);
    write_render(&tmp.join("test"), &[7]);

    let error = run_parity(&tmp.join("ref"), &tmp.join("test"), &tmp.join("out"))
        .expect_err("untagged capture must be rejected");
    assert!(error.to_string().contains("film_tick"), "{error}");
    assert!(
        error.to_string().contains("predates film-clock tagging"),
        "{error}"
    );
    assert!(error.to_string().contains("recaptured"), "{error}");
}

#[test]
fn frames_match_renders_by_film_tick() {
    let tmp = TempDir::new("matched");
    write_reference(&tmp.join("ref"), &[7, 12], true);
    let test = tmp.join("test");
    // A neighbouring tick and the capture ordinal (1) must never be picked up.
    write_render(&test, &[1, 7, 12]);

    run_parity(&tmp.join("ref"), &test, &tmp.join("out")).expect("parity runs");
    let report = read_report(&tmp.join("out"));
    assert_eq!(report["frames"], 2);
    assert_eq!(report["unmatched"], 0);
    assert!(report.get("tick_to_frame_offset").is_none());
    assert_eq!(report["sky_indices"], json!([227, 238]));
    assert!(report.get("sky_index").is_none() && report.get("clear_index").is_none());
    let per_frame = report["per_frame"].as_array().unwrap();
    let ticks: Vec<u64> = per_frame
        .iter()
        .map(|f| f["film_tick"].as_u64().unwrap())
        .collect();
    let ordinals: Vec<u64> = per_frame
        .iter()
        .map(|f| f["ordinal"].as_u64().unwrap())
        .collect();
    assert_eq!(ticks, vec![7, 12]);
    assert_eq!(ordinals, vec![1, 2]);
}

#[test]
fn missing_render_for_a_film_tick_is_unmatched() {
    let tmp = TempDir::new("unmatched");
    write_reference(&tmp.join("ref"), &[7, 12], true);
    let test = tmp.join("test");
    // Only the render for the first capture's film tick exists; tick 2, the second
    // capture's ordinal, must not satisfy it.
    write_render(&test, &[2, 7]);

    run_parity(&tmp.join("ref"), &test, &tmp.join("out")).expect("parity runs");
    let report = read_report(&tmp.join("out"));
    assert_eq!(report["frames"], 1);
    assert_eq!(report["unmatched"], 1);
    assert_eq!(report["per_frame"][0]["film_tick"], 7);
}

#[test]
fn the_i6_gate_passes_each_threshold_independently() {
    let gate = |ssim| {
        let g = super::i6_gate(ssim);
        (g.initial, g.sign_off)
    };
    assert_eq!(gate(Some(0.95)), (true, true));
    assert_eq!(gate(Some(0.89)), (true, false));
    assert_eq!(gate(Some(0.5)), (false, false));
    assert_eq!(gate(None), (false, false));
}

/// How `row` splits a frame's `1 - ssim` among [`LOSS_CLASSES`] (sky, terrain, actors), so a
/// class mapped to the wrong slot changes a mean.
const LOSS_SPLIT: [f32; LOSS_CLASSES.len()] = [0.5, 0.0, 0.0, 0.3, 0.0, 0.2, 0.0, 0.0, 0.0, 0.0];

/// A matched frame with the given SSIM, `IoU` and scored flag; the other measurements are
/// derived so each frame's loss array sums to `1 - ssim`.
fn row(ordinal: usize, ssim: f32, iou: f32, scored: bool) -> super::FrameRow {
    let loss_by_class = LOSS_SPLIT.map(|share| share * (1.0 - ssim));
    super::FrameRow {
        ordinal,
        shape_loss: None,
        film_tick: ordinal * 10,
        credits_missing: false,
        metrics: FrameMetrics {
            ssim,
            fade_level: if scored { 1.0 } else { 0.1 },
            authored_fade_level: None,
            scored,
            iou,
            index_agreement: ssim / 2.0,
            loss_by_class,
        },
    }
}

fn assert_close(actual: Option<f32>, expected: f32) {
    let actual = actual.expect("a mean over scored frames");
    assert!((actual - expected).abs() < 1e-6, "{actual} != {expected}");
}

/// Every class's mean loss is its `LOSS_SPLIT` share of `total` (the mean of `1 - ssim`).
fn assert_loss_split(loss: &std::collections::BTreeMap<String, f32>, total: f32) {
    assert_eq!(loss.len(), LOSS_CLASSES.len());
    for (name, share) in LOSS_CLASSES.iter().zip(LOSS_SPLIT) {
        let actual = loss[*name];
        assert!(
            (actual - share * total).abs() < 1e-6,
            "{name}: {actual} != {}",
            share * total
        );
    }
}

#[test]
fn build_report_over_all_scored_frames_has_equal_overall_and_scored_means() {
    let rows = [row(1, 0.9, 0.8, true), row(2, 0.7, 0.6, true)];
    let report = super::build_report(5, &rows, 3, 0.25, None);

    assert_eq!(report.reference_frames, 5);
    assert_eq!(report.frames, 2);
    assert_eq!(report.unmatched, 3);
    assert_eq!(report.min_fade_level, 0.25);
    assert_eq!(report.scored_frames, 2);
    assert_eq!(report.excluded_frames, 0);
    assert!((report.mean_ssim - 0.8).abs() < 1e-6);
    assert!((report.min_ssim - 0.7).abs() < 1e-6);
    assert!((report.mean_iou - 0.7).abs() < 1e-6);
    assert_close(report.mean_ssim_scored, report.mean_ssim);
    assert_close(report.mean_iou_scored, report.mean_iou);
    assert_close(report.mean_index_agreement_scored, 0.4);
    let loss = report.mean_loss_by_class_scored.expect("class losses");
    assert_loss_split(&loss, 0.2);
    assert_eq!(report.per_frame.len(), 2);
    assert_eq!(report.per_frame[1].ordinal, 2);
    assert_eq!(report.per_frame[1].film_tick, 20);
    assert_eq!(report.per_frame[1].scored, Some(true));
}

#[test]
fn build_report_averages_each_shapes_props_loss_over_the_scored_frames() {
    let with_shapes = |mut row: super::FrameRow, losses: &[(u16, f64)]| {
        row.shape_loss = Some(losses.iter().copied().collect());
        row
    };
    let rows = [
        with_shapes(row(1, 0.9, 0.8, true), &[(0, 0.01), (5, 0.03)]),
        with_shapes(row(2, 0.7, 0.6, true), &[(5, 0.05), (9, 0.02)]),
        // Below the fade floor: left out of the scored mean.
        with_shapes(row(3, 0.1, 0.2, false), &[(77, 0.9)]),
    ];
    let report = super::build_report(3, &rows, 0, 0.25, None);
    let by_shape = report.mean_loss_by_shape_scored.expect("shape losses");
    assert_eq!(
        by_shape.keys().map(String::as_str).collect::<Vec<_>>(),
        ["4", "8", "unattributed"]
    );
    assert!((by_shape["4"] - 0.04).abs() < 1e-6);
    assert!((by_shape["8"] - 0.01).abs() < 1e-6);
    assert!((by_shape["unattributed"] - 0.005).abs() < 1e-6);

    // One scored frame from a render with no shape plane drops the field.
    let mixed = [
        with_shapes(row(1, 0.9, 0.8, true), &[(5, 0.03)]),
        row(2, 0.7, 0.6, true),
    ];
    assert!(
        super::build_report(2, &mixed, 0, 0.25, None)
            .mean_loss_by_shape_scored
            .is_none()
    );
}

#[test]
fn build_report_excludes_frames_below_the_fade_floor_from_scored_means() {
    let rows = [
        row(1, 0.9, 0.8, true),
        row(2, 0.7, 0.6, true),
        row(3, 0.1, 0.2, false),
    ];
    let report = super::build_report(3, &rows, 0, 0.25, None);

    assert_eq!(report.frames, 3);
    assert_eq!(report.scored_frames, 2);
    assert_eq!(report.excluded_frames, 1);
    // Overall means span every matched frame; the minimum is the excluded frame's.
    assert!((report.mean_ssim - 1.7 / 3.0).abs() < 1e-6);
    assert!((report.min_ssim - 0.1).abs() < 1e-6);
    assert!((report.mean_iou - 1.6 / 3.0).abs() < 1e-6);
    // Scored means skip it.
    assert_close(report.mean_ssim_scored, 0.8);
    assert_close(report.mean_iou_scored, 0.7);
    assert_close(report.mean_index_agreement_scored, 0.4);
    let loss = report.mean_loss_by_class_scored.expect("class losses");
    assert_loss_split(&loss, 0.2);
    // The per-frame list keeps the excluded frame, flagged unscored.
    let scored: Vec<_> = report.per_frame.iter().map(|f| f.scored).collect();
    assert_eq!(scored, vec![Some(true), Some(true), Some(false)]);
    assert_eq!(report.per_frame[2].fade_level, Some(0.1));
}

#[test]
fn the_report_counts_frames_whose_credits_the_render_did_not_draw() {
    let mut missing = row(2, 0.7, 0.6, true);
    missing.credits_missing = true;
    let rows = [row(1, 0.9, 0.8, true), missing];
    let report = super::build_report(2, &rows, 0, 0.25, None);
    assert_eq!(report.credits_missing_frames, 1);
    report.validate().expect("a consistent report");
}

#[test]
fn build_report_with_no_scored_frame_has_no_scored_means() {
    let rows = [row(1, 0.4, 0.5, false), row(2, 0.2, 0.3, false)];
    let report = super::build_report(2, &rows, 0, 0.25, None);

    assert_eq!(report.scored_frames, 0);
    assert_eq!(report.excluded_frames, 2);
    assert!((report.mean_ssim - 0.3).abs() < 1e-6);
    assert!(report.mean_ssim_scored.is_none());
    assert!(report.mean_iou_scored.is_none());
    assert!(report.mean_index_agreement_scored.is_none());
    assert!(report.mean_loss_by_class_scored.is_none());
    assert_eq!(report.per_frame.len(), 2);
}

#[test]
fn build_report_gate_follows_the_scored_mean_not_the_overall_mean() {
    // The excluded frame drags the overall mean to 0.64, below both thresholds, but the
    // scored mean of 0.91 reaches both.
    let rows = [
        row(1, 0.92, 0.9, true),
        row(2, 0.90, 0.9, true),
        row(3, 0.10, 0.1, false),
    ];
    let report = super::build_report(3, &rows, 0, 0.25, None);
    assert!(report.mean_ssim < 0.88);
    assert_close(report.mean_ssim_scored, 0.91);
    assert_eq!(report.i6_gate, super::i6_gate(report.mean_ssim_scored));
    assert!(report.i6_gate.initial && report.i6_gate.sign_off);

    // A scored mean of 0.89 reaches only the initial threshold.
    let rows = [row(1, 0.89, 0.9, true), row(2, 0.1, 0.1, false)];
    let gate = super::build_report(2, &rows, 0, 0.25, None).i6_gate;
    assert!(gate.initial && !gate.sign_off);

    // No scored frame fails both.
    let gate = super::build_report(1, &[row(1, 0.99, 0.9, false)], 0, 0.25, None).i6_gate;
    assert!(!gate.initial && !gate.sign_off);
}

/// The numpy copy of the scorer (`python/stunt_reel/bench/ssim.py`) is tested against this
/// golden. A scorer change that moves these numbers has to regenerate `golden.json`, which
/// re-tests the numpy copy.
#[test]
fn bench_fixture_matches_its_golden_ssim() {
    let bench = crate::test_support::workspace_root().join("tests/fixtures/parity/bench");
    let tmp = TempDir::new("bench_golden");
    run_parity(
        &bench.join("capture"),
        &bench.join("render"),
        &tmp.join("out"),
    )
    .expect("parity runs");
    let report = read_report(&tmp.join("out"));
    let golden: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(bench.join("golden.json")).unwrap()).unwrap();
    for frame in report["per_frame"].as_array().unwrap() {
        let tick = frame["film_tick"].as_u64().unwrap().to_string();
        let expected = golden["ssim"][&tick].as_f64().unwrap();
        let actual = frame["ssim"].as_f64().unwrap();
        assert!(
            (actual - expected).abs() < 1e-6,
            "tick {tick}: ssim {actual} vs golden {expected}"
        );
    }
}

/// The Rust verdict agrees with the numpy `differential` on the bench fixture.
#[test]
fn verdict_matches_the_numpy_golden() {
    let bench = crate::test_support::workspace_root().join("tests/fixtures/parity/bench");
    let golden: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(bench.join("golden.json")).unwrap()).unwrap();
    let expected = &golden["differential"]["20"];
    let (indices, palette) = super::frames::load_reference(
        &bench.join("capture").join("tick_0002.idx"),
        &bench.join("capture").join("palettes_0002.json"),
    )
    .expect("capture frame");
    let reference = super::score::ReferenceFrame { indices, palette };
    let mut before_store =
        crate::render_store::RenderStore::open(&bench.join("render_before")).unwrap();
    let mut after_store = crate::render_store::RenderStore::open(&bench.join("render")).unwrap();
    let before = super::frames::load_render_frame(&mut before_store, 20).unwrap();
    let after = super::frames::load_render_frame(&mut after_store, 20).unwrap();
    let verdict = super::verdict::frame_verdict(20, &reference, &before, &after, None, 0);
    let close = |actual: f32, wanted: &serde_json::Value, tolerance: f64| {
        let wanted = wanted.as_f64().unwrap();
        assert!(
            (f64::from(actual) - wanted).abs() < tolerance,
            "{actual} vs golden {wanted}"
        );
    };
    close(verdict.changed_idx, &expected["changed_idx"], 1e-6);
    close(verdict.changed_luma, &expected["changed_luma"], 1e-6);
    for (layer, fraction) in &verdict.changed_by_layer {
        close(*fraction, &expected["changed_by_layer"][*layer], 1e-6);
    }
    close(verdict.delta.expect("a delta"), &expected["delta"], 1e-4);
}

/// Scores the reference with its own capture sky mask, with no previous frame to carry from.
fn score_frame(
    reference: &super::score::ReferenceFrame,
    render: &super::score::RenderFrame,
    policy: &super::score::ScorePolicy<'_>,
) -> super::score::FrameScore {
    let sky = super::mask::capture_sky_mask(&reference.indices, None).sky;
    super::score::score_frame(reference, render, &sky, policy)
}

/// A uniform capture with a block of credits ink (index 255), and a render of the same
/// background that leaves the ink out. `credits_in_render` marks the tick as one where the
/// film shows credits, as its render record says, and puts credits elsewhere on its page.
fn credits_frames(
    credits_in_render: bool,
) -> (super::score::ReferenceFrame, super::score::RenderFrame) {
    use stunt_core::contracts::get_palette_rgb;
    use stunt_core::frame::{LAYER_NONE, LAYER_OVERLAY, MODE13H_HEIGHT, MODE13H_WIDTH};

    let ink = 255u8;
    let background = (0..ink)
        .find(|&i| get_palette_rgb(i) != get_palette_rgb(ink))
        .unwrap();
    let pixels = MODE13H_WIDTH * MODE13H_HEIGHT;
    let ink_at = |i: usize| {
        (60..80).contains(&(i / MODE13H_WIDTH)) && (100..140).contains(&(i % MODE13H_WIDTH))
    };
    let reference = super::score::ReferenceFrame {
        indices: (0..pixels)
            .map(|i| if ink_at(i) { ink } else { background })
            .collect(),
        palette: std::array::from_fn(|i| get_palette_rgb(u8::try_from(i).unwrap())),
    };
    let (r, g, b) = get_palette_rgb(background);
    let luminance = super::ssim::rgb_to_luminance(&[r, g, b])[0];
    let mut layers = vec![u16::try_from(LAYER_NONE).unwrap(); pixels];
    if credits_in_render {
        // Credits drawn elsewhere on the page: the tick has credits, this ink is missing.
        layers[10 * MODE13H_WIDTH + 10] = u16::try_from(LAYER_OVERLAY).unwrap();
    }
    let render = super::score::RenderFrame {
        luminance: vec![luminance; pixels],
        indices: vec![background; pixels],
        layers,
        shapes: None,
        controls: None,
        credits: credits_in_render,
    };
    (reference, render)
}

/// Credits ink shares the cursor's index 255: masked as the cursor on a tick whose film
/// shows no credits, scored on a tick whose film shows them.
#[test]
fn score_frame_scores_credits_ink_only_on_a_tick_with_credits() {
    let fade_set = super::fade::fade_reference_set(&credits_frames(false).0.indices);
    let policy = super::score::ScorePolicy {
        fade_set: &fade_set,
        min_fade_level: 0.0,
    };
    let (reference, render) = credits_frames(false);
    let masked = score_frame(&reference, &render, &policy).metrics;
    assert!((masked.ssim - 1.0).abs() < 1e-4, "{}", masked.ssim);
    let (reference, render) = credits_frames(true);
    let scored = score_frame(&reference, &render, &policy).metrics;
    assert!(scored.ssim < 0.99, "{}", scored.ssim);
    assert!(scored.index_agreement < masked.index_agreement);
}

/// A change that drops the credits is judged on the ink it lost, not masked away.
#[test]
fn a_verdict_keeps_the_ink_when_only_the_previous_render_drew_credits() {
    use super::verdict::VerdictClass;

    let (reference, mut before) = credits_frames(true);
    // The previous render drew the ink exactly where the capture has it.
    let (r, g, b) = stunt_core::contracts::get_palette_rgb(255);
    let ink_luminance = super::ssim::rgb_to_luminance(&[r, g, b])[0];
    for (i, &index) in reference.indices.iter().enumerate() {
        if index == 255 {
            before.luminance[i] = ink_luminance;
            before.indices[i] = 255;
            before.layers[i] = u16::try_from(stunt_core::frame::LAYER_OVERLAY).unwrap();
        }
    }
    let (_, after) = credits_frames(false);
    let verdict = super::verdict::frame_verdict(0, &reference, &before, &after, None, 0);
    assert_eq!(verdict.class, VerdictClass::Further);
    assert!(verdict.changed_by_layer["none"] > 0.0);
    // The reverse change is judged on the same pixels.
    let verdict = super::verdict::frame_verdict(0, &reference, &after, &before, None, 0);
    assert_eq!(verdict.class, VerdictClass::Closer);
    assert!(verdict.changed_by_layer["overlay"] > 0.0);
}

/// The render record's credits schedule decides, not the planes: a render that drops its
/// credits on a credits tick is judged on the ink, and stray overlay pixels on a tick
/// without credits do not unmask the cursor.
#[test]
fn the_record_credits_flag_overrides_what_the_render_drew() {
    let fade_set = super::fade::fade_reference_set(&credits_frames(false).0.indices);
    let policy = super::score::ScorePolicy {
        fade_set: &fade_set,
        min_fade_level: 0.0,
    };
    let (reference, render) = credits_frames(false);
    let dropped = super::score::RenderFrame {
        credits: true,
        ..render
    };
    let scored = score_frame(&reference, &dropped, &policy).metrics;
    assert!(scored.ssim < 0.99, "{}", scored.ssim);

    let (reference, render) = credits_frames(true);
    let stray = super::score::RenderFrame {
        credits: false,
        ..render
    };
    let masked = score_frame(&reference, &stray, &policy).metrics;
    assert!((masked.ssim - 1.0).abs() < 1e-4, "{}", masked.ssim);
}

/// Two renders of a credits tick, one of which lost the credits, are scored on one mask
/// when the record says the tick has credits, so `--compare` sees the loss.
#[test]
fn a_render_that_loses_its_credits_scores_lower_on_a_credits_tick() {
    let fade_set = super::fade::fade_reference_set(&credits_frames(false).0.indices);
    let policy = super::score::ScorePolicy {
        fade_set: &fade_set,
        min_fade_level: 0.0,
    };
    let (reference, mut drawn) = credits_frames(true);
    let (r, g, b) = stunt_core::contracts::get_palette_rgb(255);
    let ink_luminance = super::ssim::rgb_to_luminance(&[r, g, b])[0];
    for (i, &index) in reference.indices.iter().enumerate() {
        if index == 255 {
            drawn.luminance[i] = ink_luminance;
            drawn.indices[i] = 255;
        }
    }
    drawn.credits = true;
    let (_, lost) = credits_frames(false);
    let lost = super::score::RenderFrame {
        credits: true,
        ..lost
    };
    let with = score_frame(&reference, &drawn, &policy).metrics;
    let without = score_frame(&reference, &lost, &policy).metrics;
    assert!(
        with.ssim > without.ssim + 0.01,
        "{} vs {}",
        with.ssim,
        without.ssim
    );
}

/// Gives the synthetic capture in `reference` the film identity `capture`, and the render in
/// `test` the identity `render`.
fn identify(
    reference: &std::path::Path,
    test: &std::path::Path,
    capture: &FilmId,
    render: &FilmId,
) {
    let meta_path = reference.join("meta.json");
    let mut meta: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(&meta_path).unwrap()).unwrap();
    let film = serde_json::to_value(capture).unwrap();
    for (key, value) in film.as_object().unwrap() {
        let key = if key == "name" { "film" } else { key.as_str() };
        meta[key] = value.clone();
    }
    fs::write(&meta_path, meta.to_string()).unwrap();
    let mut record = read_render_record(test).unwrap();
    record.film = render.clone();
    write_render_record(test, &record).unwrap();
}

fn film(name: &str, flm_bytes: u64, flm_sha256: &str, all_sha256: Option<&str>) -> FilmId {
    FilmId {
        name: Some(name.to_string()),
        flm_bytes: Some(flm_bytes),
        flm_sha256: Some(flm_sha256.to_string()),
        all_sha256: all_sha256.map(str::to_string),
    }
}

/// Runs parity over a one-frame capture of `capture` and render of `render`.
fn run_identified(
    name: &str,
    capture: &FilmId,
    render: &FilmId,
    waive: bool,
) -> (TempDir, Result<(), String>) {
    run_identified_with(name, capture, render, waive, |_| {})
}

fn run_identified_with(
    name: &str,
    capture: &FilmId,
    render: &FilmId,
    waive: bool,
    extra: impl FnOnce(&mut Options),
) -> (TempDir, Result<(), String>) {
    let tmp = TempDir::new(name);
    write_reference(&tmp.join("ref"), &[7], true);
    write_render(&tmp.join("test"), &[7]);
    identify(&tmp.join("ref"), &tmp.join("test"), capture, render);
    let mut options = Options::new(tmp.join("ref"), tmp.join("test"), tmp.join("out"));
    options.waive_archive_conflict = waive;
    extra(&mut options);
    let result = super::run(&options).map_err(|e| e.to_string());
    (tmp, result)
}

#[test]
fn a_render_of_another_archive_is_refused_naming_both_hashes() {
    let capture = film("CTRY.FLM", 100, "aa", Some("a1a1"));
    let render = film("CTRY.FLM", 100, "aa", Some("b2b2"));
    let (_tmp, result) = run_identified("archive_refused", &capture, &render, false);
    let error = result.unwrap_err();
    assert!(error.contains("a1a1") && error.contains("b2b2"), "{error}");
    assert!(error.contains("--waive-archive-conflict"), "{error}");
}

#[test]
fn the_waiver_scores_another_archive_and_marks_the_report() {
    let capture = film("CTRY.FLM", 100, "aa", Some("a1a1"));
    let render = film("CTRY.FLM", 100, "aa", Some("b2b2"));
    let (tmp, result) = run_identified("archive_waived", &capture, &render, true);
    result.expect("the waiver lets an archive conflict through");
    assert_eq!(
        read_report(&tmp.join("out"))["archive_conflict_waived"],
        true
    );
}

#[test]
fn an_agreeing_film_leaves_the_report_unmarked() {
    let both = film("CTRY.FLM", 100, "aa", Some("a1a1"));
    let (tmp, result) = run_identified("archive_agree", &both, &both, true);
    result.expect("parity runs");
    assert!(
        read_report(&tmp.join("out"))
            .get("archive_conflict_waived")
            .is_none()
    );
}

#[test]
fn a_flm_conflict_refuses_with_and_without_the_waiver() {
    let capture = film("CTRY.FLM", 100, "aa", Some("a1a1"));
    for (name, render) in [
        ("name", film("INTRO.FLM", 100, "aa", Some("a1a1"))),
        ("flm_bytes", film("CTRY.FLM", 101, "aa", Some("a1a1"))),
        ("flm_sha256", film("CTRY.FLM", 100, "bb", Some("a1a1"))),
    ] {
        for waive in [false, true] {
            let (_tmp, result) =
                run_identified(&format!("flm_{name}_{waive}"), &capture, &render, waive);
            let error = result.unwrap_err();
            assert!(
                error.contains(&format!("the capture's {name} is")),
                "{error}"
            );
        }
    }
}

#[test]
fn a_capture_without_an_archive_hash_scores_and_says_the_archive_was_not_checked() {
    let capture = film("CTRY.FLM", 100, "aa", None);
    let render = film("CTRY.FLM", 100, "aa", Some("b2b2"));
    let (tmp, result) = run_identified("archive_unchecked", &capture, &render, false);
    result.expect("an unrecorded archive does not refuse");
    assert!(
        read_report(&tmp.join("out"))
            .get("archive_conflict_waived")
            .is_none()
    );
    let clearance = super::check_film(&capture, &render, ArchiveWaiver::Refuse).unwrap();
    assert_eq!(
        clearance.note.as_deref(),
        Some("[parity] archive not checked: the capture records no archive hash")
    );
}

#[test]
fn the_report_records_the_crates_tree_it_was_given() {
    let both = film("CTRY.FLM", 100, "aa", Some("a1a1"));
    let tree = "9fefa9ea41d4db760901118fcd0fab22d8b946ea";
    let (tmp, result) = run_identified_with("crates_given", &both, &both, false, |options| {
        options.crates = Some(tree.to_string());
    });
    result.expect("parity runs");
    assert_eq!(read_report(&tmp.join("out"))["crates"], tree);
}

#[test]
fn without_a_crates_tree_the_report_says_null() {
    let both = film("CTRY.FLM", 100, "aa", Some("a1a1"));
    let (tmp, result) = run_identified("crates_absent", &both, &both, false);
    result.expect("parity runs");
    let report = read_report(&tmp.join("out"));
    assert!(report["crates"].is_null(), "{}", report["crates"]);
}

#[test]
fn the_report_records_the_reference_pins_it_was_given() {
    let both = film("CTRY.FLM", 100, "aa", Some("a1a1"));
    let sha = "1".repeat(64);
    let all = "2".repeat(64);
    let (tmp, result) = run_identified_with("pins_given", &both, &both, false, |options| {
        options.sha256 = Some(sha.clone());
        options.all_sha256 = Some(all.clone());
    });
    result.expect("parity runs");
    let report = read_report(&tmp.join("out"));
    assert_eq!(report["sha256"], sha);
    assert_eq!(report["all_sha256"], all);
}
