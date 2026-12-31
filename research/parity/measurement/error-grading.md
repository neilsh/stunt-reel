---
summary: "Records how the vision-model error readout behaves: what its graders find and miss, calibration rules, the actor-pixel floor, grader agreement and repeatability, and its category changes."
sidebar_label: "Error grading by a vision model"
---

# Parity Method: Error Categories Graded by a Vision Model

How the error readout's graders behave, split from [`metric-bench.md`](metric-bench.md), which holds the planted-fault metric bench and recapture noise.
Terms are those of [`GLOSSARY.md`](../../../GLOSSARY.md); what a score cannot yet prove is in [`evidence-limits.md`](evidence-limits.md).

## The readout and what it established

This readout names and grades the large differences.
Each sheet shows capture and render, their overlay and index-mismatch map with its key, and a close-up of the largest actor ([`error-readout.md`](../../../.agents/skills/improving-render-parity/error-readout.md) describes the panels), and a grader gives it a grade 0–3 per category of [`error-categories.toml`](../error-categories.toml) (adding one is one block there).
Each category carries a where-to-look hint, its `look`, and the brief groups the categories by the panel that hint names.
It runs as `mise run parity-bench -- errors-make`, `errors-disputes` and `errors-score` by the [`error-readout`](../../../.agents/skills/improving-render-parity/error-readout.md) procedure.
What it established (`[Bounded Observation]`, 2026-10-31 to 2026-11-01, renders at `2461289`, `CTRY.FLM` and `INTRO.FLM`, on sheets whose third panel was a grey luma difference; the overlay and index map replaced it on 2026-11-26 and were first calibrated on 2026-11-27, CTRY at `6d511d1`, in the `object-misaligned` bullet below):

* **It finds missing or wrong objects, not misregistration.**
  In the first grading neither Haiku nor Sonnet invented an error on a control, both caught most removed aircraft, and neither came near the 4-of-6 bar on a 4-row shift or a 5-tick advance (0 or 1 of 6) at this scale; the metrics of [`metric-bench.md` § 2.2](metric-bench.md#22-the-metric-bench) remain the check for those.
* **Haiku grades as well as Sonnet**: the two agreed within one grade on 610 and 577 of 630 (sheet, category) cells.
* **A category's grade can fall when the error gets worse** (a removed aircraft moved from `aircraft-parts-missing` 3 to `aircraft-absent` 3), so detection compares each category, not the highest grade.
* **One Haiku pass is not reliable on `INTRO.FLM`.**
  Two of four single-pass calibrations failed, their graders marking identical control panels dirty.
  Each sheet is therefore graded twice by Haiku, and the sheets the passes dispute (some category 2 or more in one and not the other) go to one Sonnet grader.
  Two `INTRO.FLM` calibrations graded that way both passed; Sonnet graded half or more of each (21 and 30 of 42 sheets), at roughly twice the subagent cost of one Haiku pass.
* **Calibration rules.**
  A control's difference panel was black, which no real sheet's is, so the control count is reported but does not gate: a calibration passes on actors removed alone (5 of 6), a run with fewer than six actors-removed sheets is inconclusive (below), and an `INTRO.FLM` calibration is a lead until it passes twice in a row.
  Two Haiku passes over the same sheets moved a category's count of frames graded 2 or more by up to 3, so `compare` reports a category only when it moves by 4 or more (`min_change`).

_Source: [2026-10-31: error categories graded by a vision model](../../../work/2026-11/distill-method/journal.md#2026-10-31-error-categories-graded-by-a-vision-model) and [2026-11-01: calibrating the error readout](../../../work/2026-11/distill-method/journal.md#2026-11-01-calibrating-the-error-readout)._

* **An actors-removed sheet needs actors a grader can see** (`[Bounded Observation]`, 2026-11-25, one `CTRY.FLM` and four `INTRO.FLM` calibrations of the lavapipe render of `crates/` `4b5c69c`).
  The first `INTRO.FLM` calibration failed at 4 of 6 actors removed: its two missed sheets removed 1 and 33 actor pixels, and each grading pass graded each of them exactly as it graded the same tick's real sheet, while every caught sheet across both films removed 852 or more.
  A frame carries an actors-removed sheet when its actors, summed, cover at least 64 pixels (`MIN_ACTOR_PIXELS`, an 8×8 block).
  The 64 is a convention, not a measured boundary: no sheet between 34 and 851 pixels has been graded, so a calibration that misses a removal in that range is evidence the floor is too low.
  The 5-of-6 bar was measured on six sheets, so a calibration with fewer than six actors-removed sheets is inconclusive rather than a pass.
  Under the floor, `INTRO.FLM` then passed three calibrations (6 of 6 removals each), the last two in a row graded wholly by DSH; all three plant the same six removals, because the actors-removed ticks do not depend on the seed, so they show the graders repeat on those frames, not that they catch removals elsewhere.
  The `CTRY.FLM` run and the first two `INTRO.FLM` runs (seeds 1 and 2) were graded by Gemini Hydrogen; seeds 3 and 4 by DSH.
  Each of these calibrating runs grades 42 sheets: the 12 real frames, 12 controls and six planted sheets per fault, so the new category's real-sheet evidence is the 12 real sheets per run and the 12 readout sheets per film, not whole films.
  These runs graded the 20-category file, which was reduced to 19 on 2026-11-25 (below): they are the record of the 20-category file, not a calibration of the current one.

_Source: [2026-11-25: an INTRO calibration fails on actors too small to see](../../../work/2026-11/calibration-actor-floor/journal.md#2026-11-25-an-intro-calibration-fails-on-actors-too-small-to-see) and [2026-11-25: INTRO calibrations under the actor floor, and the first new-category example](../../../work/2026-11/calibration-actor-floor/journal.md#2026-11-25-intro-calibrations-under-the-actor-floor-and-the-first-new-category-example)._

* **`object-misaligned` was added on 2026-11-27 (#1110) and graded three real frames 2 or more** (`[Bounded Observation]`, 2026-11-27, `6d511d1`, lavapipe, CTRY recapture for the calibration).
  A census over the 84 readout frames found 20 objects on 13 frames that a fixed-shift test calls misaligned, 3 of them time-explained and 4 the flown aircraft, and none on the 12 recapture-as-render control frames; the graders (two Haiku passes, no tie-break needed) put INTRO 1355 and 2773 and TRAINTNL 232 at 2 or more in the new category, and on INTRO 2773 the flagged object is the flown aircraft's wing, which the definition leaves to `aircraft-misplaced`.
  The calibration printed `calibration PASS` (controls 12/12, `actors_removed` 6/6, `shift_y:4` 6/6, `advance:5` 3/6) and `props_shift:8` was detected on 0 of 6 sheets, reported and not gated, so the planted fault is no evidence for the category.
  Each calibrating run now grades 48 sheets.
  Its example is TRAINTNL 232: both Haiku passes graded it 3 and a blind Sonnet pass over the film's 12 sheets graded it 2, its only sheet at 2 or more there.
  _Source: [2026-11-27: an object-misaligned example from a second model](../../../work/2026-11/1187_object-misaligned-example/journal.md#2026-11-27-an-object-misaligned-example-from-a-second-model)._
  _Source: [2026-11-27: census, calibration and the seven-film re-grade](../../../work/2026-11/1110_object-misaligned/journal.md#2026-11-27-census-calibration-and-the-seven-film-re-grade)._

* **On one render, two passes disagreed less on the #1458 sheets than on the old** (`[Bounded Observation]`, 2026-12-01, `crates/` `1a6bf93`, lavapipe, one pair of Haiku passes per sheet set, #1458).
  Since #1458 the index map paints a mismatch faint when both colours appear within 2 px in the other picture (a near miss) or are within 15 degrees of hue, or two greys, and within 48 luma (shade only), the brief says faint pixels alone are no error, and the close-up frames the largest actor at up to 8x beside its index map.
  On one render's 84 readout sheets, the two passes fell on opposite sides of grade 2 for 19 category grades on the new sheets and 34 on the old, `background-misregistration` for 10 and 24, and their `other` notes fell from 63 to 12 (52 and 4 of them naming shading, palette or colour); which of the changes did it is not separated, and one pair of passes per set is not a measured rate.
  The CTRY calibration of the new sheets passed (controls 12/12, `actors_removed` 6/6, `shift_y:4` 6/6, `advance:5` 4/6, `props_shift:8` 0/6).
  The shade test compares hues, not palette ramps, because a world's ramps are not one width: TRAINTNL's palette holds ramps of 8 to 32 colours that do not start on fixed boundaries (160-167 green, then 168-191 olive), and some indices hold unrelated colours (200-207).
  `run.json` and `readout.json` record each real frame's mismatch pixels per class and layer (`mismatch_classes`), so shading is counted; only a whole ground field a shade off (`ground-shade-wrong`) and the flown aircraft's shading (`aircraft-shading`, #1430) are also graded.
  _Source: [2026-12-01: new sheets against old on one render](../../../work/2026-12/1458_readout-sheet-classes/journal.md#2026-12-01-new-sheets-against-old-on-one-render-and-a-ctry-calibration); figures in [`flips.txt`](../../../work/2026-12/1458_readout-sheet-classes/flips.txt)._

* **The panel-grouped brief with `aircraft-shading` passed calibration on CTRY and INTRO** (`[Bounded Observation]`, 2026-12-01, `8b743b6`, lavapipe, two Haiku passes and a Sonnet tie-break per film, #1430, #1462).
  Each category's `look` names the panel to read first and the brief groups its tables by panel; both films' calibrating runs (48 sheets each) printed `calibration PASS` with controls clean on 12 of 12.
  CTRY detected `actors_removed` 5/6, `shift_y:4` 6/6, `advance:5` 3/6 and `props_shift:8` 2/6.
  INTRO passed twice in a row on the same sheets with fresh passes, as the calibration rules require of it: 6/6, 5/6, 5/6 and 1/6, then 6/6, 6/6, 4/6 and 1/6.
  _Source: [2026-12-01: Calibrating the grouped brief on CTRY and INTRO](../../../work/2026-12/1430_aircraft-shading-category/journal.md#2026-12-01-calibrating-the-grouped-brief-on-ctry-and-intro); figures in [`calibration-ctry.txt`](../../../work/2026-12/1430_aircraft-shading-category/calibration-ctry.txt) [`calibration-intro.txt`](../../../work/2026-12/1430_aircraft-shading-category/calibration-intro.txt) and [`calibration-intro-2.txt`](../../../work/2026-12/1430_aircraft-shading-category/calibration-intro-2.txt)._

* **`opencode-go/deepseek-v4.1-flash` passed calibration on CTRY** (`[Bounded Observation]`, 2026-12-31, `67444fa`, lavapipe, one run of 48 sheets, two passes and a tie-break on 14 disputed sheets, #3903).
  It printed `calibration PASS` with controls clean on 12 of 12, `actors_removed` 6/6, `shift_y:4` 6/6, `advance:5` 5/6 and `props_shift:8` 0/6.
  The run recorded no model or variant: the passes' model is as PR #3905 reports, `#high` as #3906 does, and no report names the tie-break's model ([`calibrations.toml`](../readouts/calibrations.toml)).
  The calibration plants no shading fault, so it does not say whether this grader is as sensitive to `aircraft-shading` as the Haiku baseline before it.
  _Source: [PR #3905](https://github.com/neilsh/stunt-reel/pull/3905)._

* **A sheet's index-mismatch fraction does not separate the sheets the graders cleared from those they graded** (`[Bounded Observation]`, 2026-11-27, the 84 sheets of the 2026-11-27 baseline, `6d511d1`, lavapipe, #1117).
  Over the readout mask, the undisputed sheets no pass graded 2 or more had a median of 0.035 (38 sheets, 0.006 to 0.127), the disputed sheets 0.041 (25) and the undisputed sheets with a category at 2 or more 0.064 (21, 0.025 to 0.190), and the film moves it as much as the grade (BALLOON's median sheet 0.070, CTRY's 0.030).
  All 9 cleared sheets above 0.06 carry an `other` note, 6 of them naming a shading difference, so on those 6 the graders noted the difference and judged it shading.
  The tie-break therefore also grades an undisputed sheet above `ROUTE_MISMATCH` (0.06) that no pass graded 2 or more, or that has a note: a budget of 13 extra sheets on the baseline (BALLOON 7), not a boundary the fraction draws.
  _Source: [2026-11-27: the census and the threshold](../../../work/2026-11/1117_route-unexamined-sheets/journal.md#2026-11-27-the-census-and-the-threshold)._

* **The 20-category DSH passes differed by at most one frame on these readouts** (`[Bounded Observation]`, 2026-11-25, the seven `errors-20cat` runs of the lavapipe render of `crates/` `4b5c69c`).
  Two DSH passes over the same 12 sheets per film moved a category's count of frames graded 2 or more by at most 1 on every film, against the 3 that set `min_change` from two Haiku passes; `min_change` stays 4.
  The readout grades 12 frames per film, not the whole film.
  These runs graded the 20-category file, which changed on 2026-11-25: they are not readouts of the 19-category file.
  _Source: [2026-11-25: the 20-category readouts, DSH repeatability and the missing example](../../../work/2026-11/calibration-actor-floor/journal.md#2026-11-25-the-20-category-readouts-dsh-repeatability-and-the-missing-example); figures in [`readout-repeat.txt`](../../../work/2026-11/calibration-actor-floor/readout-repeat.txt)._

* **DSH and Haiku on the same sheets moved each category's count of frames graded 2 or more by 2 or fewer** (`[Bounded Observation]`, 2026-11-26, seven films, the lavapipe render of `crates/` `4b5c69c`, 12 sheets per film).
  Re-grading the `e09f8ff6` baseline's sheets with two Haiku passes and a Sonnet tie-break moved each category's count of frames graded 2 or more by 2 or fewer against the DSH readout.
  Per frame they disagreed on up to 3 (BOMB `background-misregistration`), so the agreement is in counts, not in which frames.
  The sheets and the graded ticks are the same; the 19-category file is the same.
  _Source: [2026-11-26: splitting the readout change into render and grader](../../../work/2026-11/1118_readout-render-grader-split/journal.md#2026-11-26-splitting-the-readout-change-into-render-and-grader)._

* **`propeller-solid`'s example is `intro-3466`, and the colour category was removed** (`[Bounded Observation]`, 2026-11-25).
  Both passes of the Hydrogen seed 2 calibration and both passes of the DSH seed 3 calibration graded `intro-3466` 2 or more for `propeller-solid`; DSH's seed 4 passes split 2 and 0 and its tie-break gave 2, so the example rests on one run per model under the 20-category file.
  Under the 19-category file, seed 3 graded it 1, 0 and 1 in the two passes and tie-break; seed 4 graded it 0, 0 and 1.
  The colour category added with it, `aircraft-colour-wrong`, had four real sheets that some pass graded 2: both DSH passes of the 20-category readout graded `TRAINTNL` 683 2, the DSH seed 3 second pass graded INTRO 2564 2, the DSH seed 4 tie-break graded INTRO 3246 2, and the first pass of the INTRO 20-category readout graded INTRO 2421 2.
  A Claude Sonnet pass, run independently and over the first three, graded them 1, 0 and 0 (transcribed from the grader reports in the journal), so no sheet had a 2 from two different models; the fourth, INTRO 2421, was cleared by its run's tie-break and was not in the Sonnet pass.
  The category therefore met its example rule on no sheet and is removed, leaving 19 categories.
  The removal changes the categories digest from `5838a280…` to `5f8b01d6…`: the 20-category calibrations and readouts keep their grades as the record of that file, and none of them is a calibration pass or a readout of the 19-category file, which `errors-score` separates by digest.
  The 19-category CTRY and two INTRO calibrations passed, and the seven 12-sheet readouts were scored (below).
  _Source: [2026-11-25: a Sonnet pass denies the colour category an example, and the file drops to 19 categories](../../../work/2026-11/calibration-actor-floor/journal.md#2026-11-25-a-sonnet-pass-denies-the-colour-category-an-example-and-the-file-drops-to-19-categories); inputs in [`prepared-inputs.txt`](../../../work/2026-11/calibration-actor-floor/prepared-inputs.txt)._

* **The 19-category passes diverged on BOMB background misregistration** (`[Bounded Observation]`, 2026-11-25, 12 sheets per film).
  The two DSH passes counted 12 and 0 BOMB frames at grade 2 or more; the 12-frame difference exceeds `min_change` 4.
  Pass 1 graded every BOMB sheet 2, while pass 2 graded each 0 or 1; the three 2+ frames in the saved readout came from the Sonnet tie-break alone.
  The tie-break does not establish the saved readout's repeatability.
  The CTRY calibration and both INTRO calibrations passed; the INTRO runs share the same six actor-removal frames.
  _Source: [19-category calibration and readout repeatability](../../../work/2026-11/calibration-actor-floor/journal.md#2026-11-25-19-category-calibration-and-readout-repeatability); figures in [readout-repeat-19.txt](../../../work/2026-11/calibration-actor-floor/readout-repeat-19.txt)._

## Ruled out

* **The graders or the new categories failing the 2026-11-25 `INTRO.FLM` calibration**: neither grading pass graded an actors-removed category on the two missed sheets above the same tick's real sheet, and neither of the two categories added then is in `actors_removed`'s detection list (the colour one has since been removed); the misses were actors of 1 and 33 pixels (above).
  _Source: [2026-11-25: an INTRO calibration fails on actors too small to see](../../../work/2026-11/calibration-actor-floor/journal.md#2026-11-25-an-intro-calibration-fails-on-actors-too-small-to-see)._

Other rejected measurement approaches are in [`metric-bench.md`](metric-bench.md#ruled-out).

## Open questions

* **How repeatable DSH readouts are for background misregistration**, after the two BOMB passes differed by 12 frames.

* **Where between 34 and 851 actor pixels graders stop seeing a removal**, which would replace `MIN_ACTOR_PIXELS`' convention with a measured floor; a calibration that plants on such a frame answers it in part.
