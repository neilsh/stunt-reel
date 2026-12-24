---
summary: "Error readouts of the seven Patch #3 references, from the first on 2026-11-16 through the 2026-12-01 `aircraft-shading` baseline, and the 2026-11-26 split of one readout change into render and grader."
sidebar_label: "Reference error readouts"
---

# Parity: Error Readouts of the Patch #3 References

What the vision-model error readout ([`error-grading.md`](../measurement/error-grading.md)) sees on the seven Patch #3 reference films, split from [`batch-vault-films.md`](batch-vault-films.md), which holds the survey's own captures of the ten retail vault films.
The current baseline is in [`readouts/`](../readouts/baseline.toml).

## The readouts

`[Bounded Observation]`, 2026-11-16, `main` at `76872e89` (`vault-ctry`'s row: `3a7afb76`), RTX 4070.
Sections 4 to 6 of [`batch-vault-films.md`](batch-vault-films.md) scored the survey's own captures.
Since then seven of these films have Patch #3 reference captures pinned in [`references.toml`](../references.toml), with their sound range stubbed, and `mise run parity` scores them.
Their scores, loss by render layer and `balloon`'s low mask IoU are in [`attribution.md`](attribution.md) section 2 and [`balloon-mask-iou.md`](../film-scenes/balloon-mask-iou.md).
Here is what the error readout sees on those renders: 12 sheets per film, two Haiku passes, a Sonnet tie-break on the disputed sheets, frames graded 2 or more of 12.

| Film | Ticks | Categories graded 2+ (frames) | `other` notes |
|---|---|---|---|
| `vault-intro` | 1002–3477 | `background-misregistration` 2, `sea-band-wrong` 1 | 5 |
| `vault-land` | 12–903 | `sea-band-wrong` 3, `scenery-missing` 3, `terrain-type-wrong` 1, `shadow-shape-wrong` 1, `ground-shade-edges` 1, `aircraft-misplaced` 1 | 3 |
| `vault-balloon` | 12–1178 | `sun-missing` 3, `frame-blank` 2, `aircraft-absent` 2 | 8 |
| `vault-traintnl` | 12–1233 | `sea-band-wrong` 6 | 7 |
| `vault-bomb` | 12–3477 | `sea-band-wrong` 4, `background-misregistration` 1 | 3 |
| `vault-location` | 134–6161 | `sea-band-wrong` 2, `ground-shade-edges` 2, `terrain-type-wrong` 1, `background-misregistration` 1 | 1 |
| `vault-ctry` | 14–980 | `sea-band-wrong` 7 | 1 |

* **No aircraft category reaches the 3-frame lead threshold** of [`batch-vault-films.md` § 4](batch-vault-films.md#4-error-readout-of-the-retail-vault-films) on any of the seven.
  In that section the top aircraft category reached 5 to 11 frames on each of the five films both readouts graded (`vault-ctry` 8).
  Those readouts graded older renders of other captures, so the counts are not paired frame for frame, and the drop is a lead rather than a measured change.
* **`sea-band-wrong` is a finding on `vault-ctry` (7), `vault-traintnl` (6) and `vault-bomb` (4)**, at 4 frames or more, and the only category graded 2 or more on `vault-ctry` (ticks 14, 100, 452, 716, 804, 892, 980).
  `sea-band-wrong` being a finding does not rest on the tie-break (the first Haiku pass alone gives 6 frames and the second 5, and both agree on 4), but the count of 7 and the "only" do: the first pass also graded `background-misregistration` 2 or more on 6 frames (276, 364, 540, 628, 716, 980) and the Sonnet tie-break cleared all six.
  Its one `other` note (tick 540) names a black speck in the cockpit and different fuselage shading; that section's tents drawn as pink cones are not repeated.
  On `vault-land` it ties with `scenery-missing` at 3, a lead.
  On `vault-bomb` the three `other` notes name a pale grey sky above the horizon where the capture shows light blue.
* **`vault-balloon`'s graded frames fall on the two runs that set its IoU**: `sun-missing` on the zenith-sky frames (12, 122, 221), `frame-blank` and `aircraft-absent` on the straight-down camera (650, 749) ([`balloon-mask-iou.md`](../film-scenes/balloon-mask-iou.md)).

`[Bounded Observation]`, 2026-11-22, `main` at `b9441a06`, lavapipe (`llvmpipe (LLVM 21.1.7, 256 bits)`): the same readout on the seven references, the baseline until the 2026-11-25 19-category refresh ([`readouts/`](../readouts/baseline.toml)) ([`error-readout.md`](../../../.agents/skills/improving-render-parity/error-readout.md)).
No category reaches the 3-frame lead threshold on any of the seven, and `sea-band-wrong` is 0 frames on all of them where the 2026-11-16 readout above graded it 7, 6, 4, 3, 2 and 1 on six of them.
The most frames any category reaches is 2: `background-misregistration` on `vault-intro` and `vault-traintnl`, `scenery-missing` on `vault-bomb`.
`vault-land`'s tick 419 is graded 2 or more on three categories and its `other` note says the camera view differs (a close aircraft and a hill where the capture shows a small distant one).
That readout and this one used other renders (RTX 4070 then, lavapipe now) and sit 58 `crates/` commits apart (`76872e89..b9441a06`, among them #845's sky bands), so the drop is a lead, not a paired change attributed to any one PR.

_Source: [error readout on the Patch 3 references](../../../work/2026-11/477_vault-attribution/journal.md#2026-11-16-error-readout-on-the-patch-3-references), [the baseline readout](../../../work/2026-11/901_error-readout-baseline/journal.md#2026-11-22-the-first-error-readout-baseline-of-the-seven-references); `vault-ctry`'s row: [error readout of vault-ctry](../../../work/2026-11/619_ctry-readout/journal.md#2026-11-16-error-readout-of-vault-ctry)._

`[Bounded Observation]`, 2026-11-25, `e09f8ff6` (19 categories) on the lavapipe render of `dd7e76eb` (`crates/` `4b5c69c`, `llvmpipe (LLVM 20.1.2, 256 bits)`): two DSH passes graded the same 12 sheets per film, with a Sonnet tie-break on the disputed sheets, and it was the baseline until 2026-11-26; the current one is in [`readouts/`](../readouts/baseline.toml).
BOMB's `background-misregistration` reaches 3 of 12, a lead by the 3-frame threshold, but only through the tie-break: the first DSH pass graded the error clear (2 or more) on all 12 sheets and the second on none (0 on 10 sheets and 1 on 2), and Sonnet kept ticks 1585, 1904 and 2850.
The 12-frame pass-to-pass difference exceeds `min_change` 4, which was set from two Haiku passes and is not established as a bound for DSH.
TRAINTNL's `propeller-solid` reaches 2 (ticks 683 and 1123), and no other category reaches 2: CTRY and INTRO reach 1 on `background-misregistration` (INTRO also 1 on `propeller-solid`), and LAND reaches 1 on each of `aircraft-misplaced`, `scenery-missing`, `ground-shade-edges` and `background-misregistration`, all on tick 419.
The solid propeller is the slow `BVGT 0x12` arm, which the recorded slot words cannot rule out on those pages ([`angle-bank.md`](../../playone-exe/angle-bank.md#41-the-arm-the-reference-recording-draws) § 4.1, #1641).
BALLOON, BOMB's other categories and LOCATION reach 0.
The 2026-11-22 baseline graded 18 categories at `b9441a06`; its digest (`f442f579…`) differs from this readout's (`5f8b01d6…`), so `errors-score --against` refuses a comparison across the two series and their counts are not paired.
The refresh also changes the renderer build (LLVM 21.1.7 to 20.1.2) and the fast grader (Haiku to DSH), so it is not a taxonomy-only delta.
_Source: [the 19-category seven-film readout baseline](../../../work/2026-11/1086_seven-film-readout-baseline/journal.md#2026-11-25-the-19-category-seven-film-readout-baseline)._

`[Bounded Observation]`, 2026-11-26, `6486fb67` (19 categories) on its lavapipe render (`llvmpipe (LLVM 20.1.2, 256 bits)`, no drift against `expected/lavapipe.toml`): two Haiku passes graded the same 12 sheets per film, with a Sonnet tie-break on the disputed sheets, and this is the baseline in [`readouts/`](../readouts/baseline.toml) from 2026-11-26.
Sheets graded 2 or more per film, new against the 2026-11-25 baseline: CTRY `background-misregistration` 4 (was 1), INTRO `propeller-solid` 1 as before (`background-misregistration` 1 to 0), LAND `background-misregistration` 2 (was 1) and `ground-shade-edges` 0 (was 1) with `aircraft-misplaced` and `scenery-missing` at 1 as before, BALLOON none, TRAINTNL `propeller-solid` 3 (was 2), BOMB `background-misregistration` 2 (was 3), LOCATION `background-misregistration` 2 (was 0) and `ground-shade-edges` 1 (was 0).
The scorer's `changes since` check printed none for all seven films, because it reports a category's 2-or-more count moving by `min_change` 4 or more and the largest move is 3 (CTRY).
The render change (#1096, #1099) and the change of grader model (DSH to Haiku) both sit between the two baselines, so the change is split by re-grading the 2026-11-25 baseline's own sheets with the current grader: the grader part is re-graded minus DSH, the render part is current minus re-graded.
The disputed sheets moved from 1, 7, 4, 0, 0, 12, 0 (CTRY, INTRO, LAND, BALLOON, TRAINTNL, BOMB, LOCATION) to 7, 3, 3, 0, 2, 2, 2.
_Source: [the refreshed baseline](../readouts/baseline.toml) and its per-film `readouts/<film>.json`._

`[Bounded Observation]`, 2026-11-27, `6d511d1` (20 categories) on its lavapipe render (`llvmpipe (LLVM 20.1.2, 256 bits)`, no drift against `expected/lavapipe.toml`), with the overlay and index-mismatch panels and `pairing: render_tick`: two Haiku passes graded the same 12 sheets per film, with a Sonnet tie-break on the disputed sheets, and it was the baseline from 2026-11-27 until 2026-11-29.
The render, the graders' input, the pairing and the categories all changed since the 2026-11-26 baseline, so no category's move is attributed.
Frames graded 2 or more: CTRY `ground-shade-edges` 3 and `background-misregistration` 2, INTRO `background-misregistration` 4, `propeller-solid` 1 and `object-misaligned` 2, LAND `background-misregistration` 1, BALLOON `background-misregistration` 3, TRAINTNL `background-misregistration` 4, `propeller-solid` 2 and `object-misaligned` 1, BOMB `background-misregistration` 2, LOCATION `scenery-missing` 1 and `background-misregistration` 3.
Disputed sheets: CTRY 8, INTRO 3, LAND 2, BALLOON 4, TRAINTNL 3, BOMB 2, LOCATION 3.
_Source: [the 2026-11-27 re-grade](../../../work/2026-11/1110_object-misaligned/journal.md#2026-11-27-census-calibration-and-the-seven-film-re-grade)._

`[Bounded Observation]`, 2026-11-29, `17b1d60c` (20 categories) on its canonical lavapipe render (`llvmpipe (LLVM 20.1.2, 256 bits)`, every film within 0.0000001 of `expected/lavapipe.toml`), after 21 `crates/` commits since `6d511d1`: two Haiku passes graded the same 12 ticks per film, with a Sonnet tie-break on the disputed sheets and, new since #1186, on the routed ones, and it was the baseline from 2026-11-29 until 2026-11-30.
`errors-score --against` the 2026-11-27 baseline printed `changes since …: none` on all seven films.
Below `min_change` 4, frames graded 2 or more moved on CTRY (`ground-shade-edges` 3 to 4, `background-misregistration` 2 to 1), INTRO (`background-misregistration` 4 to 2), BALLOON (`background-misregistration` 3 to 0; 2 without routing), BOMB (`background-misregistration` 2 to 3) and LOCATION (`background-misregistration` 3 to 1, `scenery-missing` 1 to 0, `shadow-shape-wrong` and `object-misaligned` 0 to 1); LAND and TRAINTNL did not move.
TRAINTNL's render is unchanged at its 12 ticks, and its `background-misregistration` count stayed at 4 while one of the four frames changed, so grader variation alone moves which frames a category lands on.
Disputed sheets: CTRY 6, INTRO 3, LAND 1, BALLOON 2, TRAINTNL 3, BOMB 2, LOCATION 2; routed: INTRO 2, BALLOON 8, BOMB 2, LOCATION 1.
_Source: [the 2026-11-29 readout](../../../work/2026-11/1235_error-readout/journal.md#2026-11-29-the-seven-film-error-readout-after-the-2026-11-27-baseline)._

`[Bounded Observation]`, 2026-11-30, `d1e73e5d` (20 categories) on its canonical lavapipe render (`llvmpipe (LLVM 20.1.2, 256 bits)`), after 20 `crates/` commits since `17b1d60c`: two Haiku passes graded the same 12 ticks per film, with a Sonnet tie-break on the disputed and routed sheets, and this is the baseline in [`readouts/`](../readouts/baseline.toml) from 2026-11-30.
`errors-score --against` the 2026-11-29 baseline printed `changes since …: none` on all seven films, and every film's `render_digest` changed.
Below `min_change` 4, frames graded 2 or more moved on CTRY (`ground-shade-edges` 4 to 3, `background-misregistration` 1 to 4), INTRO (`background-misregistration` 2 to 3), LAND (`scenery-missing` 0 to 1), TRAINTNL (`background-misregistration` 4 to 5, `object-misaligned` 1 to 2), BOMB (`background-misregistration` 3 to 0) and LOCATION (`ground-shade-edges` 0 to 2, `background-misregistration` 1 to 0, `shadow-shape-wrong` and `object-misaligned` 1 to 0); BALLOON did not move.
Disputed sheets: CTRY 7, INTRO 4, LAND 5, BALLOON 1, TRAINTNL 5, BOMB 3, LOCATION 6; routed: INTRO 2, BALLOON 9, BOMB 1.
`other` names shading on the flown aircraft on BOMB 6 frames and LOCATION 2, where the 2026-11-29 readout named it on LAND 11, INTRO 5, BOMB 5 and LOCATION 1 at the same ticks; whether it earns a category is [#1430](https://github.com/neilsh/stunt-reel/issues/1430).
_Source: [the 2026-11-30 readout](../../../work/2026-11/1429_error-readout-refresh/journal.md#2026-11-30-the-seven-film-error-readout-after-the-2026-11-29-baseline)._

`[Bounded Observation]`, 2026-12-01, `57467d8c` (21 categories: `aircraft-shading` added, a `look` panel per category and the brief grouped by panel, #1430 and #1462) on its canonical lavapipe render (`llvmpipe (LLVM 20.1.2, 256 bits)`, every film's SSIM and IoU equal to `expected/lavapipe.toml`'s to 7 decimals): two Haiku passes graded the same 12 ticks per film, with a Sonnet tie-break on the disputed and routed sheets, and this is the baseline in [`readouts/`](../readouts/baseline.toml) from 2026-12-01.
The categories digest changed, so `errors-score --against` refuses the 2026-11-30 baseline and no move is attributed; TRAINTNL's `render_digest` is unchanged, and the other six changed across 7 `crates/` commits.
Frames graded 2 or more: `aircraft-shading` on BOMB 7, BALLOON 7 and 1 on each of the other five; `propeller-solid` TRAINTNL 2 and INTRO 1; `object-misaligned` INTRO 1 and TRAINTNL 1; `aircraft-misplaced` INTRO 1 and BALLOON 1; no other category on any film, `background-misregistration` included (CTRY 4 and TRAINTNL 5 on 2026-11-30).
Disputed sheets: CTRY 6, INTRO 4, LAND 3, BALLOON 0, TRAINTNL 3, BOMB 3, LOCATION 2; routed: INTRO 1, BALLOON 5, TRAINTNL 1, BOMB 1.
No `other` note names tree shape or stipple, at the four ticks that carried one before (LOCATION 1772 and 3422, BOMB 12, INTRO 2069).
_Source: [the 2026-12-01 readout](../../../work/2026-12/1430_aircraft-shading-category/journal.md#2026-12-01-the-seven-film-baseline-under-the-grouped-brief)._

`[Bounded Observation]`, 2026-11-26, the seven films' 12 sheets each, the old render (`crates/` `4b5c69c`) re-made into sheets on `c2b23b4b` (every `render_digest`, tick set and `categories_digest` equals the 2026-11-25 baseline's) and graded by two Haiku passes with a Sonnet tie-break.
Frames graded 2 or more, DSH / re-graded / current (the three columns are 0 in every other category; LAND's `aircraft-misplaced` and `scenery-missing` are 1 in all three):

| film | total | category | grader part | render part |
|---|---|---|---|---|
| CTRY | 1 / 0 / 4 | `background-misregistration` | -1 | +4 |
| INTRO | 2 / 4 / 1 | `background-misregistration` | +2 | -3 |
| | | `black-block` | +1 | -1 |
| | | `propeller-solid` | -1 | +1 |
| LAND | 4 / 4 / 4 | `ground-shade-edges` | 0 | -1 |
| | | `background-misregistration` | 0 | +1 |
| BALLOON | 0 / 0 / 0 | none | 0 | 0 |
| TRAINTNL | 2 / 4 / 3 | `background-misregistration` | +2 | -2 |
| | | `propeller-solid` | 0 | +1 |
| BOMB | 3 / 2 / 2 | `background-misregistration` | -1 | 0 |
| LOCATION | 0 / 0 / 3 | `ground-shade-edges` | 0 | +1 |
| | | `background-misregistration` | 0 | +2 |

The grader part is 2 frames or fewer in every category, below the 3 frames by which two Haiku passes moved a category ([`error-grading.md`](../measurement/error-grading.md)).
The render part is 4 frames in CTRY `background-misregistration`, which equals `min_change`, and 3 or fewer elsewhere.
The pixel residue between the two renders at the 84 graded ticks (12 per film) is 111 to 6031 differing pixels each, so no tick has an identical render and grader noise could not be isolated per tick.
The `6486fb67` sheets were not graded a second time, so the grading noise in both parts is bounded by the 3-frame figure, not measured on these sheets; render parts of 3 or fewer (INTRO -3 included) cannot be told from it, and only CTRY's +4 clears `min_change`.
Per frame the DSH and Haiku grades disagreed on up to 3 (BOMB `background-misregistration`: DSH graded ticks 1585, 1904 and 2850, Haiku 2531 and 2850), so the agreement is in counts, not in which frames.
The GPU-vs-lavapipe agreement batch on `c2b23b4b` did not pin (six films flagged, [#1125](https://github.com/neilsh/stunt-reel/issues/1125)); it does not bear on these lavapipe sheets.
_Source: [2026-11-26: splitting the readout change into render and grader](../../../work/2026-11/1118_readout-render-grader-split/journal.md#2026-11-26-splitting-the-readout-change-into-render-and-grader)._

## Ruled out

None recorded here.

## Open questions

None recorded here; the grader's are in [`error-grading.md`](../measurement/error-grading.md#open-questions).
