---
summary: "Records how the parity metrics behave: the planted-fault metric bench, recapture noise of the reference films (with and without sound), and error categories graded by a vision model."
sidebar_label: "Metric bench & recapture noise"
---

# Parity Method: Metric Bench, Recapture Noise and Error Categories

How the scores of [`method.md`](method.md) section 2 behave under planted faults, recapture and grading.
Terms are those of [`GLOSSARY.md`](../../GLOSSARY.md); what a score cannot yet prove is in [`evidence-limits.md`](evidence-limits.md).

## 2.2 The metric bench

`mise run parity-bench -- run --film <film>` (`python/stunt_reel/bench/`) plants 16 render faults (besides the unchanged control) in memory on every scored frame and scores ten candidate metrics against the reference.
Its numpy SSIM reproduces the Rust `ssim` of `report.json` to within 1e-4 on every frame, and a synthetic fixture with golden values from the Rust scorer pins the two together (`tests/fixtures/parity/bench/`).
The yardstick σ is the standard deviation, over the scored ticks two captures both hold, of (metric against one) − (metric against the other) with the unchanged render: per-frame variation no render change caused.
A fault is detected when the metric falls by at least 3σ on average.

What it found (`[Bounded Observation]`; unless a bullet gives its own date and commit, 2026-10-31, one render per film at `2461289`, `CTRY.FLM` and `INTRO.FLM`, references `004` against recaptures `005`):

* **No metric detects every fault**, because a fault can move the render towards the capture (shown at `2461289`).
  There, removing the actors raised `ssim` (15σ on `CTRY.FLM`, 11σ on `INTRO.FLM`) and the differential score on the windows the removal touches was +0.18 on `CTRY.FLM`: our actors then matched the capture worse than the ground behind them.
* **Removing the actors no longer raises `ssim`** (`[Bounded Observation]`, 2026-11-12, renders at `9bc0fb78` against the stubbed Patch 3 references of section 2.2.1, the fault planted on every scored tick of `CTRY.FLM` and `INTRO.FLM`).
  Mean `ssim` falls by 0.029 on `CTRY.FLM` (6 of 114 ticks rise) and by 0.051 on `INTRO.FLM` (26 of 209 rise); index agreement falls by 0.015 and 0.040.
  Both the render and the references changed since `2461289`, and which change reversed the sign is not separated.
  Only this fault was re-tested; the bench's other faults have not been re-scored.
  _Source: [2026-11-12: second-round results: A1b, F1b and R2](../../work/2026-11/440_target-frame-adoption/journal.md#2026-11-12-second-round-results-a1b-f1b-and-r2)._
* **Index agreement is the adoption rule's target metric** (`[Bounded Observation]`, 2026-11-12, one adopted change).
  On the three target frames of #431 (`INTRO` 3279 to 3301, #428's lake), index agreement rose by +0.0193 on average while whole-frame SSIM fell by 0.0011, so a target test in SSIM would have missed the gain the change was adopted for.
  The rule ([`loop-rules.md`](../../.agents/skills/improving-render-parity/loop-rules.md#adoption-rule)) therefore takes target means in index agreement and prints SSIM beside them.
  Per frame, index agreement did not separate that change from the actors-removed fault planted on `CTRY` 485 to 694 (one range, one change): one of #431's target frames fell by 0.0286, close to that fault's falls of 0.026 to 0.036, while every frame of the fault fell by at least 0.045 in SSIM.
  The per-frame bound therefore stays in SSIM ([`evidence-limits.md`](evidence-limits.md) § 3).
  _Source: [spike results for A1–A3](../../work/2026-11/440_target-frame-adoption/journal.md#2026-11-12-spike-results-for-a1a3); [target-frame drops scored](../../work/2026-11/440_target-frame-adoption/journal.md#2026-11-12-the-users-answers-and-target-frame-drops-scored)._
* **Drawn objects may sit left of `PLAYONE`'s.**
  Shifting the render right raises `ssim_actors` at every magnitude tried on `CTRY.FLM`; not yet measured directly.
* **Detection is not monotone in magnitude.**
  On `CTRY.FLM`, whole-frame `ssim` misses a 3-tick advance but detects 1 and 5, and `ssim_props` detects a 1-column shift but misses 2, 4 and 8: read the bench's row per fault, not its smallest detected magnitude.
* **Index agreement** is the most sensitive per layer but reads layers differently: on `CTRY.FLM`, `index_terrain` *improves* by about 240σ under any advance; unexplained.
* **Build floor:** on `CTRY.FLM` a second build of the same revision (`mise run build-at`) rendered all 1,337 ticks with no `.idx` or luma pixel different.
* **`INTRO.FLM`'s σ units are inflated**: its two captures agree so closely (σ 1.7e-5 for `ssim_structured`) that they are not comparable with `CTRY.FLM`'s.

_Source: [2026-10-31: the metric bench](../../work/2026-11/distill-method/journal.md#2026-10-31-the-metric-bench), which holds the table of every metric against every fault._

## 2.2.1 Recapture noise of the reference films

`[Bounded Observation]`, 2026-11-09, one pair per film on the Patch 3 `PLAYONE` from the `MAKEONE` archive its row pins, both captures with the archive's sound range stubbed (ADR 0043), the second started 0.1 s after the first: in that pair every film replayed page for page, so those references showed no recapture noise in one pair per film, and no row carries a `noise_sigma`.
Identical pages are ticks both captures hold whose index pages match pixel for pixel; palettes matched on every page too.

| Film | Identical / shared ticks |
|---|---|
| `vault-ctry` | 121 / 121 |
| `vault-intro` | 347 / 347 |
| `vault-land` | 103 / 103 |
| `vault-balloon` | 108 / 108 |
| `vault-traintnl` | 112 / 112 |
| `vault-bomb` | 339 / 339 |
| `vault-location` | 745 / 745 |

One pair per film bounds this: a rarer divergence than one pair can show is not ruled out.
_Source: [2026-11-09: the seven reference films recaptured stubbed](../../work/2026-11/305_recapture-noise/journal.md#2026-11-09-the-seven-reference-films-recaptured-stubbed)._

`[Bounded Observation]`, 2026-11-28, one recapture per film against its 2026-11-27 pin (the pin is the 2026-11-26/27 recapture of [ADR 0057](../../docs/adr/0057-a-captured-page-is-paired-by-the-slot-pass-before-the-one-that-drew-it.md)), the same settings: six films replayed their pins page for page, and `vault-location`'s recapture did not.
`vault-ctry`, `vault-intro`, `vault-land`, `vault-balloon`, `vault-traintnl` and `vault-bomb` were identical on 121 of 121, 347 of 347, 103 of 103, 108 of 108, 112 of 112 and 339 of 339 shared ticks, palettes equal.
`vault-location`'s recapture B agreed with its pin on pages 1 to 548 of 745 (tags, slot words, `emu_frame` and pixels), then sat 1 to 4 emulated frames later on 59 of the remaining 197 pages, from page 549 (tag 6106, emulated frame 9831 against 9832).
Paired by tag it shares 695 ticks with the pin, 686 identical, with 50 ticks only in each; paired by render tick (`capture-compare --pair render`, the scorer's rule), 690 shared, 686 identical, 55 only in each.
Four pages differ at an equal render tick: render ticks 6106 and 7064 differ only in the on-screen clock's last digit (3 and 1 pixels, the recapture's clock 0.02 s later), 7702 in that digit and the helicopter's rotor blades at another angle (1271 pixels), and 7878 in the rotor blades alone (1166 pixels, with the clock and slot words equal; why is not determined).
`parity-bench` pairs by tag and reports σ 0.00568 over 684 scored ticks, 675 identical: the 675 identical pages add a Δ of exactly 0, so σ is the spread of the other nine tag-paired pages, seven of them another game state under the same tag (the other two are 6106 and 7877, render ticks 6106 and 7878 above).
No `noise_sigma` is set from it: the median |Δ| is 0, so 0.00568 describes nine pages, not a typical frame.
A second recapture of the film, C, matched the pin on all 745 pages, so the divergence did not recur in one repeat: its cause is not found, and a divergence of B's kind is not ruled out in other films.
_Source: [2026-11-28: LOCATION's recapture against its pin](../../work/2026-11/1238_location-recapture/journal.md#2026-11-28-locations-recapture-against-its-pin)._

**With sound, before #305.**
`[Bounded Observation]`, 2026-11-08, renders and scores at `ff576ba`, one recapture per film on the Patch 3 `PLAYONE` from the Patch 3 `MAKEONE` archive its `references.toml` row pins. σ is the bench's whole-frame `ssim` σ of section 2.2 over the scored ticks the reference and the recapture both hold; identical pages are paired ticks whose index pages match pixel for pixel.
`mise run parity-bench -- run --films <films>` prints a table of this shape (to four significant figures) for the films named, reading each recapture from `<data root>/bench/<slug>/recapture/`; `bench.json` also records p90.

| Film | Paired | Identical pages | σ (`ssim`) | Median \|Δ\| | p95 | Largest \|Δ\| |
|---|---|---|---|---|---|---|
| `vault-ctry` | 104 | 77 | 0.0052 | 0 | 0.0143 | 0.026 |
| `vault-intro` | 172 | 94 | 0.0194 | 0 | 0.0529 | 0.113 |
| `vault-land` | 88 | 61 | 0.0051 | 0 | 0.0132 | 0.024 |
| `vault-balloon` | 95 | 56 | 0.0109 | 0 | 0.0264 | 0.063 |
| `vault-traintnl` | 102 | 71 | 0.0062 | 0 | 0.0053 | 0.040 |
| `vault-bomb` | 265 | 153 | 0.0124 | 0 | 0.0230 | 0.087 |
| `vault-location` | 732 | 729 | 0.00012 | 0 | 0 | 0.003 |

* **The noise is heavy-tailed.**
  On every film the median |Δ| is 0: σ comes from the minority of pages that differ, so it overstates the noise of a typical frame and understates the worst.
  As `noise_sigma` it would make `--noise-sigma` call a Δ below 0.005 to 0.019 within noise on six films, which their identical pages argue is mostly not noise (`[Supported Inference]`), so only `vault-location`'s row carried one (0.00012) until the stubbed recapture ([#305](https://github.com/neilsh/stunt-reel/issues/305)).
* **On `BALLOON.FLM` the noise comes from the archive's chunks in `0xC000`–`0xCFFF`** (`[Bounded Observation]`, 2026-11-09): with each cut to one byte, two captures agree page for page.
  On `CTRY.FLM` a stubbed pair agreed on 121 of 121 pages, against 27 differing of 104 here, and the demo archive, whose samples are shortened, also replays identically.
  That `CTRY`'s and the other films' noise has the same cause is `[Supported Inference]`; `vault-location` replays nearly identically with such chunks kept ([`capture-dosbox-automation.md`](../playone-exe/capture-dosbox-automation.md) § 4.4).
  Stubbing also changes what the pages show, so a stubbed capture is a different recording of the film, not a cleaner copy of the one it replaced; the seven headline scores moved by -0.0032 to +0.0034 when the references were swapped.
  _Source: [2026-11-09: sound samples in the archive](../../work/2026-11/305_recapture-noise/journal.md#2026-11-09-sound-samples-in-the-archive-make-replays-differ); [references swapped and repinned](../../work/2026-11/305_recapture-noise/journal.md#2026-11-09-references-swapped-and-repinned)._
* **`CTRY.FLM`'s `ssim` σ rose from 0.00030 to 0.0052.**
  The 0.00030 is section 2.2's pair (`004` against `005`, the demo's unpatched `PLAYONE` and shipped `.ALL`); on Patch 3, 27 of 104 CTRY paired pages differ.
  INTRO's 2026-10 figure (σ 1.7e-5) is for `ssim_structured` and is not directly comparable.
  The demo archive replays identically on either build under the current harness, so the build and harness are not the change; the demo `.ALL` shortens its sound samples and the `MAKEONE` archive carries them, though the two differ in other chunks as well.
* **Unpatched figures, for comparison** (2026-11-07 at `740c608`, unpatched builds, the five `VAULT` films only): σ 0.0154 / 0.0168 / 0.0094 / 0.0126 / 0.00038 for LAND / BALLOON / TRAINTNL / BOMB / LOCATION, with 56 / 76 / 65 / 168 / 731 identical pages of 89 / 100 / 99 / 273 / 732 paired.
  CTRY and INTRO were not measured on the unpatched build: their 2026-10-31 captures sat 3 ticks off the stride plan's goals and shared too few scored ticks with a recapture.
* **Two pages with one label may show different moments** (`[Hypothesis]`, one page checked: unpatched `vault-balloon` tick 265), against [`capture-dosbox-automation.md`](../playone-exe/capture-dosbox-automation.md) § 4.4; open question 15 there.
  None of the seven has an error-readout calibration (section 2.3).

_Source: [2026-11-08: recapture noise on Patch 3](../../work/2026-11/300_patch3-references/journal.md#2026-11-08-recapture-noise-on-patch-3); unpatched figures from [the issue 242 journal](../../work/2026-11/242_vault-parity-films/journal.md#2026-11-07-recapture-noise-and-build-floor)._

## 2.3 Error categories graded by a vision model

This readout names and grades the large differences.
Each sheet shows capture and render, their overlay and index-mismatch map with its key, and a close-up of the largest actor ([`error-readout.md`](../../.agents/skills/improving-render-parity/error-readout.md) describes the panels), and a grader gives it a grade 0–3 per category of [`error-categories.toml`](error-categories.toml) (adding one is one block there).
Each category carries a where-to-look hint, its `look`, and the brief groups the categories by the panel that hint names.
It runs as `mise run parity-bench -- errors-make`, `errors-disputes` and `errors-score` by the [`error-readout`](../../.agents/skills/improving-render-parity/error-readout.md) procedure.
What it established (`[Bounded Observation]`, 2026-10-31 to 2026-11-01, renders at `2461289`, `CTRY.FLM` and `INTRO.FLM`, on sheets whose third panel was a grey luma difference; the overlay and index map replaced it on 2026-11-26 and were first calibrated on 2026-11-27, CTRY at `6d511d1`, in the `object-misaligned` bullet below):

* **It finds missing or wrong objects, not misregistration.**
  In the first grading neither Haiku nor Sonnet invented an error on a control, both caught most removed aircraft, and neither came near the 4-of-6 bar on a 4-row shift or a 5-tick advance (0 or 1 of 6) at this scale; section 2.2's metrics remain the check for those.
* **Haiku grades as well as Sonnet**: the two agreed within one grade on 610 and 577 of 630 (sheet, category) cells.
* **A category's grade can fall when the error gets worse** (a removed aircraft moved from `aircraft-parts-missing` 3 to `aircraft-absent` 3), so detection compares each category, not the highest grade.
* **One Haiku pass is not reliable on `INTRO.FLM`.**
  Two of four single-pass calibrations failed, their graders marking identical control panels dirty.
  Each sheet is therefore graded twice by Haiku, and the sheets the passes dispute (some category 2 or more in one and not the other) go to one Sonnet grader.
  Two `INTRO.FLM` calibrations graded that way both passed; Sonnet graded half or more of each (21 and 30 of 42 sheets), at roughly twice the subagent cost of one Haiku pass.
* **Calibration rules.**
  A control's difference panel was black, which no real sheet's is, so the control count is reported but does not gate: a calibration passes on actors removed alone (5 of 6), a run with fewer than six actors-removed sheets is inconclusive (below), and an `INTRO.FLM` calibration is a lead until it passes twice in a row.
  Two Haiku passes over the same sheets moved a category's count of frames graded 2 or more by up to 3, so `compare` reports a category only when it moves by 4 or more (`min_change`).

_Source: [2026-10-31: error categories graded by a vision model](../../work/2026-11/distill-method/journal.md#2026-10-31-error-categories-graded-by-a-vision-model) and [2026-11-01: calibrating the error readout](../../work/2026-11/distill-method/journal.md#2026-11-01-calibrating-the-error-readout)._

* **An actors-removed sheet needs actors a grader can see** (`[Bounded Observation]`, 2026-11-25, one `CTRY.FLM` and four `INTRO.FLM` calibrations of the lavapipe render of `crates/` `4b5c69c`).
  The first `INTRO.FLM` calibration failed at 4 of 6 actors removed: its two missed sheets removed 1 and 33 actor pixels, and each grading pass graded each of them exactly as it graded the same tick's real sheet, while every caught sheet across both films removed 852 or more.
  A frame carries an actors-removed sheet when its actors, summed, cover at least 64 pixels (`MIN_ACTOR_PIXELS`, an 8×8 block).
  The 64 is a convention, not a measured boundary: no sheet between 34 and 851 pixels has been graded, so a calibration that misses a removal in that range is evidence the floor is too low.
  The 5-of-6 bar was measured on six sheets, so a calibration with fewer than six actors-removed sheets is inconclusive rather than a pass.
  Under the floor, `INTRO.FLM` then passed three calibrations (6 of 6 removals each), the last two in a row graded wholly by DSH; all three plant the same six removals, because the actors-removed ticks do not depend on the seed, so they show the graders repeat on those frames, not that they catch removals elsewhere.
  The `CTRY.FLM` run and the first two `INTRO.FLM` runs (seeds 1 and 2) were graded by Gemini Hydrogen; seeds 3 and 4 by DSH.
  Each of these calibrating runs grades 42 sheets: the 12 real frames, 12 controls and six planted sheets per fault, so the new category's real-sheet evidence is the 12 real sheets per run and the 12 readout sheets per film, not whole films.
  These runs graded the 20-category file, which was reduced to 19 on 2026-11-25 (below): they are the record of the 20-category file, not a calibration of the current one.

_Source: [2026-11-25: an INTRO calibration fails on actors too small to see](../../work/2026-11/calibration-actor-floor/journal.md#2026-11-25-an-intro-calibration-fails-on-actors-too-small-to-see) and [2026-11-25: INTRO calibrations under the actor floor, and the first new-category example](../../work/2026-11/calibration-actor-floor/journal.md#2026-11-25-intro-calibrations-under-the-actor-floor-and-the-first-new-category-example)._

* **`object-misaligned` was added on 2026-11-27 (#1110) and graded three real frames 2 or more** (`[Bounded Observation]`, 2026-11-27, `6d511d1`, lavapipe, CTRY recapture for the calibration).
  A census over the 84 readout frames found 20 objects on 13 frames that a fixed-shift test calls misaligned, 3 of them time-explained and 4 the flown aircraft, and none on the 12 recapture-as-render control frames; the graders (two Haiku passes, no tie-break needed) put INTRO 1355 and 2773 and TRAINTNL 232 at 2 or more in the new category, and on INTRO 2773 the flagged object is the flown aircraft's wing, which the definition leaves to `aircraft-misplaced`.
  The calibration printed `calibration PASS` (controls 12/12, `actors_removed` 6/6, `shift_y:4` 6/6, `advance:5` 3/6) and `props_shift:8` was detected on 0 of 6 sheets, reported and not gated, so the planted fault is no evidence for the category.
  Each calibrating run now grades 48 sheets.
  Its example is TRAINTNL 232: both Haiku passes graded it 3 and a blind Sonnet pass over the film's 12 sheets graded it 2, its only sheet at 2 or more there.
  _Source: [2026-11-27: an object-misaligned example from a second model](../../work/2026-11/1187_object-misaligned-example/journal.md#2026-11-27-an-object-misaligned-example-from-a-second-model)._
  _Source: [2026-11-27: census, calibration and the seven-film re-grade](../../work/2026-11/1110_object-misaligned/journal.md#2026-11-27-census-calibration-and-the-seven-film-re-grade)._

* **On one render, two passes disagreed less on the #1458 sheets than on the old** (`[Bounded Observation]`, 2026-12-01, `crates/` `1a6bf93`, lavapipe, one pair of Haiku passes per sheet set, #1458).
  Since #1458 the index map paints a mismatch faint when both colours appear within 2 px in the other picture (a near miss) or are within 15 degrees of hue, or two greys, and within 48 luma (shade only), the brief says faint pixels alone are no error, and the close-up frames the largest actor at up to 8x beside its index map.
  On one render's 84 readout sheets, the two passes fell on opposite sides of grade 2 for 19 category grades on the new sheets and 34 on the old, `background-misregistration` for 10 and 24, and their `other` notes fell from 63 to 12 (52 and 4 of them naming shading, palette or colour); which of the changes did it is not separated, and one pair of passes per set is not a measured rate.
  The CTRY calibration of the new sheets passed (controls 12/12, `actors_removed` 6/6, `shift_y:4` 6/6, `advance:5` 4/6, `props_shift:8` 0/6).
  The shade test compares hues, not palette ramps, because a world's ramps are not one width: TRAINTNL's palette holds ramps of 8 to 32 colours that do not start on fixed boundaries (160-167 green, then 168-191 olive), and some indices hold unrelated colours (200-207).
  `run.json` and `readout.json` record each real frame's mismatch pixels per class and layer (`mismatch_classes`), so shading is counted; only a whole ground field a shade off (`ground-shade-wrong`) and the flown aircraft's shading (`aircraft-shading`, #1430) are also graded.
  _Source: [2026-12-01: new sheets against old on one render](../../work/2026-12/1458_readout-sheet-classes/journal.md#2026-12-01-new-sheets-against-old-on-one-render-and-a-ctry-calibration); figures in [`flips.txt`](../../work/2026-12/1458_readout-sheet-classes/flips.txt)._

* **The panel-grouped brief with `aircraft-shading` passed calibration on CTRY and INTRO** (`[Bounded Observation]`, 2026-12-01, `8b743b6`, lavapipe, two Haiku passes and a Sonnet tie-break per film, #1430, #1462).
  Each category's `look` names the panel to read first and the brief groups its tables by panel; both films' calibrating runs (48 sheets each) printed `calibration PASS` with controls clean on 12 of 12.
  CTRY detected `actors_removed` 5/6, `shift_y:4` 6/6, `advance:5` 3/6 and `props_shift:8` 2/6.
  INTRO passed twice in a row on the same sheets with fresh passes, as the calibration rules require of it: 6/6, 5/6, 5/6 and 1/6, then 6/6, 6/6, 4/6 and 1/6.
  _Source: [2026-12-01: Calibrating the grouped brief on CTRY and INTRO](../../work/2026-12/1430_aircraft-shading-category/journal.md#2026-12-01-calibrating-the-grouped-brief-on-ctry-and-intro); figures in [`calibration-ctry.txt`](../../work/2026-12/1430_aircraft-shading-category/calibration-ctry.txt) [`calibration-intro.txt`](../../work/2026-12/1430_aircraft-shading-category/calibration-intro.txt) and [`calibration-intro-2.txt`](../../work/2026-12/1430_aircraft-shading-category/calibration-intro-2.txt)._

* **A sheet's index-mismatch fraction does not separate the sheets the graders cleared from those they graded** (`[Bounded Observation]`, 2026-11-27, the 84 sheets of the 2026-11-27 baseline, `6d511d1`, lavapipe, #1117).
  Over the readout mask, the undisputed sheets no pass graded 2 or more had a median of 0.035 (38 sheets, 0.006 to 0.127), the disputed sheets 0.041 (25) and the undisputed sheets with a category at 2 or more 0.064 (21, 0.025 to 0.190), and the film moves it as much as the grade (BALLOON's median sheet 0.070, CTRY's 0.030).
  All 9 cleared sheets above 0.06 carry an `other` note, 6 of them naming a shading difference, so on those 6 the graders noted the difference and judged it shading.
  The tie-break therefore also grades an undisputed sheet above `ROUTE_MISMATCH` (0.06) that no pass graded 2 or more, or that has a note: a budget of 13 extra sheets on the baseline (BALLOON 7), not a boundary the fraction draws.
  _Source: [2026-11-27: the census and the threshold](../../work/2026-11/1117_route-unexamined-sheets/journal.md#2026-11-27-the-census-and-the-threshold)._

* **The 20-category DSH passes differed by at most one frame on these readouts** (`[Bounded Observation]`, 2026-11-25, the seven `errors-20cat` runs of the lavapipe render of `crates/` `4b5c69c`).
  Two DSH passes over the same 12 sheets per film moved a category's count of frames graded 2 or more by at most 1 on every film, against the 3 that set `min_change` from two Haiku passes; `min_change` stays 4.
  The readout grades 12 frames per film, not the whole film.
  These runs graded the 20-category file, which changed on 2026-11-25: they are not readouts of the 19-category file.
  _Source: [2026-11-25: the 20-category readouts, DSH repeatability and the missing example](../../work/2026-11/calibration-actor-floor/journal.md#2026-11-25-the-20-category-readouts-dsh-repeatability-and-the-missing-example); figures in [`readout-repeat.txt`](../../work/2026-11/calibration-actor-floor/readout-repeat.txt)._

* **DSH and Haiku on the same sheets moved each category's count of frames graded 2 or more by 2 or fewer** (`[Bounded Observation]`, 2026-11-26, seven films, the lavapipe render of `crates/` `4b5c69c`, 12 sheets per film).
  Re-grading the `e09f8ff6` baseline's sheets with two Haiku passes and a Sonnet tie-break moved each category's count of frames graded 2 or more by 2 or fewer against the DSH readout.
  Per frame they disagreed on up to 3 (BOMB `background-misregistration`), so the agreement is in counts, not in which frames.
  The sheets and the graded ticks are the same; the 19-category file is the same.
  _Source: [2026-11-26: splitting the readout change into render and grader](../../work/2026-11/1118_readout-render-grader-split/journal.md#2026-11-26-splitting-the-readout-change-into-render-and-grader)._

* **`propeller-solid`'s example is `intro-3466`, and the colour category was removed** (`[Bounded Observation]`, 2026-11-25).
  Both passes of the Hydrogen seed 2 calibration and both passes of the DSH seed 3 calibration graded `intro-3466` 2 or more for `propeller-solid`; DSH's seed 4 passes split 2 and 0 and its tie-break gave 2, so the example rests on one run per model under the 20-category file.
  Under the 19-category file, seed 3 graded it 1, 0 and 1 in the two passes and tie-break; seed 4 graded it 0, 0 and 1.
  The colour category added with it, `aircraft-colour-wrong`, had four real sheets that some pass graded 2: both DSH passes of the 20-category readout graded `TRAINTNL` 683 2, the DSH seed 3 second pass graded INTRO 2564 2, the DSH seed 4 tie-break graded INTRO 3246 2, and the first pass of the INTRO 20-category readout graded INTRO 2421 2.
  A Claude Sonnet pass, run independently and over the first three, graded them 1, 0 and 0 (transcribed from the grader reports in the journal), so no sheet had a 2 from two different models; the fourth, INTRO 2421, was cleared by its run's tie-break and was not in the Sonnet pass.
  The category therefore met its example rule on no sheet and is removed, leaving 19 categories.
  The removal changes the categories digest from `5838a280…` to `5f8b01d6…`: the 20-category calibrations and readouts keep their grades as the record of that file, and none of them is a calibration pass or a readout of the 19-category file, which `errors-score` separates by digest.
  The 19-category CTRY and two INTRO calibrations passed, and the seven 12-sheet readouts were scored (below).
  _Source: [2026-11-25: a Sonnet pass denies the colour category an example, and the file drops to 19 categories](../../work/2026-11/calibration-actor-floor/journal.md#2026-11-25-a-sonnet-pass-denies-the-colour-category-an-example-and-the-file-drops-to-19-categories); inputs in [`prepared-inputs.txt`](../../work/2026-11/calibration-actor-floor/prepared-inputs.txt)._

* **The 19-category passes diverged on BOMB background misregistration** (`[Bounded Observation]`, 2026-11-25, 12 sheets per film).
  The two DSH passes counted 12 and 0 BOMB frames at grade 2 or more; the 12-frame difference exceeds `min_change` 4.
  Pass 1 graded every BOMB sheet 2, while pass 2 graded each 0 or 1; the three 2+ frames in the saved readout came from the Sonnet tie-break alone.
  The tie-break does not establish the saved readout's repeatability.
  The CTRY calibration and both INTRO calibrations passed; the INTRO runs share the same six actor-removal frames.
  _Source: [19-category calibration and readout repeatability](../../work/2026-11/calibration-actor-floor/journal.md#2026-11-25-19-category-calibration-and-readout-repeatability); figures in [readout-repeat-19.txt](../../work/2026-11/calibration-actor-floor/readout-repeat-19.txt)._

## Ruled out

* **Pairing each reference tick with the nearest recapture tick to measure recapture noise** (2026-11-07).
  On `vault-ctry`, whose pinned capture sits off the current plan's ticks (§ 2.2.1 above), pairing within 5 ticks gave σ 0.0121 over 112 pairs, 85 of them 3 ticks apart: that measures how the score changes over a few ticks of motion, not recapture noise.
  _Source: [2026-11-07: recapture noise and build floor](../../work/2026-11/242_vault-parity-films/journal.md#2026-11-07-recapture-noise-and-build-floor)._
* **The graders or the new categories failing the 2026-11-25 `INTRO.FLM` calibration**: neither grading pass graded an actors-removed category on the two missed sheets above the same tick's real sheet, and neither of the two categories added then is in `actors_removed`'s detection list (the colour one has since been removed); the misses were actors of 1 and 33 pixels (§ 2.3).
  _Source: [2026-11-25: an INTRO calibration fails on actors too small to see](../../work/2026-11/calibration-actor-floor/journal.md#2026-11-25-an-intro-calibration-fails-on-actors-too-small-to-see)._
* **A forced-choice Haiku judge** (capture beside two renders, which is closer?): it scored 0.67 on the wrong-tick control, below the 0.9 bar (2026-10-31).
  _Source: [2026-10-31: the metric bench](../../work/2026-11/distill-method/journal.md#2026-10-31-the-metric-bench)._

## Open questions

* **How repeatable DSH readouts are for background misregistration**, after the two BOMB passes differed by 12 frames (section 2.3).

* **Where between 34 and 851 actor pixels graders stop seeing a removal**, which would replace `MIN_ACTOR_PIXELS`' convention with a measured floor; a calibration that plants on such a frame answers it in part.
Open lavapipe and GPU questions are in [`evidence-limits.md`](evidence-limits.md#open-questions).
