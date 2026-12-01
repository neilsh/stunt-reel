---
summary: "Reads the ten retail vault films through the batch survey: the vision-model error readout, their render-store scores and capture rates, the suspects rescored on the stride plan, and the error readout of the seven Patch #3 references. The 2026-11-26 19-category baseline (`6486fb67`, two Haiku passes and a Sonnet tie-break) has CTRY's `background-misregistration` at 4 of 12 and TRAINTNL's `propeller-solid` at 3, where the 2026-11-25 baseline it replaced (`e09f8ff6`, DSH passes) had BOMB's at 3; the 2026-11-22 18-category baseline had no category at 3 of 12 and `sea-band-wrong` at 0 on all seven, against 7, 6 and 4 frames on three films on 2026-11-16. The 2026-11-27 20-category baseline (`6d511d1`, new panels and pairing) replaced it with no attribution of its moves; the 2026-11-29 readout at `17b1d60c`, after 21 `crates/` commits, moved no category by `min_change` on any film, nor did the 2026-11-30 readout at `d1e73e5d`, after 20 more; the 2026-12-01 baseline at `57467d8c` adds `aircraft-shading` (BOMB and BALLOON 7 of 12 each) under a new categories digest, so it is not compared. Re-grading the 2026-11-25 sheets with the current grader moved each category's count of frames graded 2 or more by 2 or fewer, and the one render move at 4 is CTRY's `background-misregistration`."
---

# Batch Parity Survey: Retail Vault Films

`[Bounded Observation]`.
The retail game's ten vault films, read after the corpus survey of [`batch.md`](batch.md) stopped; the survey's method, results and cost (sections 1 to 3) are there.
Method: [`method.md`](method.md).

## 4. Error readout of the retail vault films

`[Bounded Observation]`, 2026-11-01, render at `ea99618`.
The ten films in the retail game's `VAULT` folder went through the survey (`--only`, slugs by content: `HIGHWAY.FLM` is `vault-highways`, `PLANES.FLM` is `vault-splanes`), then through the error readout ([`metric-bench.md`](metric-bench.md#23-error-categories-graded-by-a-vision-model)): each kept render, `mise run parity-bench -- errors-make --film <slug> --batch`, one Haiku grader per two films, `errors-score --batch`, and the table from `errors-table --films <slugs>`.
Twelve frames per film over its whole length; the table lists the categories graded 2 or more on at least 3 of the 12 (the readout's noise is up to 3 frames per category, so 3 is a lead and 4 or more a finding).

| Film | Ticks | Graded | Categories graded 2+ (frames) | `other` notes | SSIM (scored frames) |
|---|---|---|---|---|---|
| `vault-balloon` | 4–1185 | 12 | `aircraft-absent` 6, `actors-missing` 5, `scenery-missing` 4, `aircraft-shape-broken` 4, `aircraft-parts-missing` 4 | 8 | 0.678 (108) |
| `vault-bomb` | 3–3475 | 12 | `aircraft-too-small` 7, `aircraft-parts-missing` 7, `aircraft-misplaced` 5, `scenery-missing` 4 | 2 | 0.655 (310) |
| `vault-ctry` | 4–1001 | 12 | `aircraft-shape-broken` 8, `aircraft-parts-missing` 8, `shadow-missing` 5, `scenery-missing` 3 | 4 | 0.776 (113) |
| `vault-highways` | 52–1070 | 12 | `scenery-missing` 6, `aircraft-parts-missing` 6 | 2 | 0.745 (91) |
| `vault-land` | 3–898 | 12 | `aircraft-absent` 11, `shadow-shape-wrong` 8 | 0 | 0.750 (95) |
| `vault-splanes` | 3–961 | 12 | `sea-band-wrong` 12, `scenery-missing` 11, `aircraft-absent` 8, `shadow-shape-wrong` 4, `aircraft-shape-broken` 3, `aircraft-parts-missing` 3 | 0 | 0.631 (106) |
| `vault-traintnl` | 4–1229 | 12 | `sea-band-wrong` 5, `aircraft-absent` 5, `shadow-shape-wrong` 4, `actors-missing` 4 | 3 | 0.712 (107) |

* **The aircraft is the common error.**
  It is absent, broken or missing parts on 4 or more frames in all seven films; in `vault-highways` missing aircraft parts tie with missing scenery at 6 frames.
  `vault-land` draws no aircraft on 11 of 12 frames, the same failure `INTRO.FLM` shows.
* **`other` notes name kinds no category covers.**
  `vault-balloon`: the sun disc and sky colour, a missing parachute, two frames drawn flat grey with no ground; `vault-ctry`: tents and hangars drawn as pink cones; `vault-bomb`: black blocks over a wall and sign; `vault-highways`: a missing banner and marker; `vault-traintnl`: train livery drawn dark, a train the capture lacks.
  Three recur on more than one frame and are now categories: `sun-missing` (the balloon's sun), `frame-blank` (its flat grey frames) and `black-block` (black shapes over the bomb film's wall and sign and the balloon's parachute).
* **Three films have no capture.**
  `vault-intro`, `vault-location` and `vault-tod` failed twice, the second time one at a time: the capture script stops with `instruction limit exceeded` about 40 s after the game enters Mode 13h, far short of the long-film limit in [`capture-dosbox-automation.md`](../playone-exe/capture-dosbox-automation.md).
  `vault-highways` failed the same way under `--jobs 3` and passed alone.

The survey then deleted each render after scoring it; the readout needs the render's planes, so the seven were rendered again with the survey's own render stage and kept (about 260 MB each, before the render store).

## 5. Retail vault films on the render store

`[Bounded Observation]`, 2026-11-01, commit `f0e4300` (PR #44, render store, [ADR 0027](../../docs/adr/0027-renders-store-planes-in-per-second-zstd-chunks.md)).
The ten `VAULT` films went through all four stages in a fresh worktree whose ledger was empty (`mise run batch-parity -- --only <ten> --stages archive,capture,render,score --retry-errors --jobs 4`, default `--max-renders`).
The ledger skips stages whose latest record is ok and `batch_parity.py` has no force flag, so a rerun in a worktree with old records would reuse them; this run needed none of that.
Scoring only: no error readout.
Every capture below is a new directory from this run.

| Film | Capture | Frames | `film_tick` | Scored / total | SSIM | IoU | Index agreement | Render | Capture / render / score s |
|---|---|---|---|---|---|---|---|---|---|
| `vault-balloon` | ok | 108 | 4–1185 | 108 / 108 | 0.678 | 0.598 | 0.418 | 1.6 MB, 28 files | 93 / 1.9 / 0.4 |
| `vault-bomb` | ok | 328 | 3–3725 | 305 / 328 | 0.660 | 0.817 | 0.549 | 9.5 MB, 79 | 295 / 4.0 / 1.0 |
| `vault-ctry` | ok | 120 | 4–1335 | 113 / 120 | 0.776 | 0.977 | 0.526 | 3.9 MB, 31 | 97 / 2.1 / 0.5 |
| `vault-highways` | ok | 92 | 52–1068 | 92 / 92 | 0.744 | 0.941 | 0.676 | 1.4 MB, 25 | 89 / 2.0 / 0.3 |
| `vault-land` | ok | 99 | 3–1126 | 94 / 99 | 0.748 | 0.970 | 0.656 | 2.1 MB, 27 | 88 / 2.3 / 0.4 |
| `vault-splanes` | ok | 112 | 3–1240 | 106 / 112 | 0.632 | 0.878 | 0.452 | 1.0 MB, 29 | 92 / 1.9 / 0.4 |
| `vault-traintnl` | ok | 108 | 4–1239 | 108 / 108 | 0.712 | 0.908 | 0.716 | 3.4 MB, 29 | 93 / 2.5 / 0.4 |
| `vault-intro` | capture error | | | | | | | | 177 |
| `vault-location` | capture error | | | | | | | | 133 |
| `vault-tod` | capture error | | | | | | | | 44 |

Seven of ten films are scored; none is a stuck clock or under 2 frames.
SSIM, IoU and index agreement are the scored-frame means from `report.json`; archive was skipped for all ten (sibling `.ALL`).

* **Against section 4.**
  SSIM agrees with the earlier readout to within 0.005 for all seven scored films (balloon 0.678, bomb 0.655 to 0.660, the largest change, ctry 0.776, highways 0.745 to 0.744, land 0.750 to 0.748, splanes 0.631 to 0.632, traintnl 0.712), and scored-frame counts to within 5 (bomb 310 to 305, highways 91 to 92, land 95 to 94, traintnl 107 to 108; the rest equal).
  The two `film_tick` columns measure different things: section 4's is the span of the 12 frames the readout picked (`pick_ticks` in [`errors.py`](../../python/stunt_reel/bench/errors.py) takes scored frames with fade level 0.95 or more), this section's is the capture's own first and last tick, fade tail included.
  Captures run to within 10 ticks of the film's end (`vault-ctry`'s listed runs end at 1332 to 1342 of 1,342) and the closing fade frames are excluded both times, so the two surveys score the same fade-excluded span, give or take capture jitter ([`../playone-exe/capture-speed.md`](../playone-exe/capture-speed.md) § 3).
* **`vault-balloon` is no longer degenerate.**
  [`batch.md` section 2](batch.md#2-results)'s 0.9236 (IoU 0.0, 3 frames at tick 0) is superseded: the current capture has 108 frames over ticks 4 to 1185 and scores 0.678, IoU 0.598.
  That section's remark that the old score predates the validity check is confirmed.
  Balloon also has the lowest IoU of the seven.
* **Render store size.** 1.0 to 9.5 MB and 25 to 79 files per film (`frames.zst`, `layers.zst`, `palettes.zst`, `preview/`, `render.json`), against about 260 MB per film in section 4 and 2 to 5 GB before the store; `vault-bomb` is the largest because it has 328 frames.
  Render time is 2 to 4 s, score under 1 s; capture (88 to 97 s with 4 films at once, 295 s for bomb) is the whole cost.
* **The three failures are unchanged** (cause: open question 2).
  `vault-intro`, `vault-location` and `vault-tod` ended `instruction limit exceeded` (from the capture script, `[string "unnamed"]:32` or `:38`) in the 4-job run and again on the single retry run one at a time, after 177, 133 and 44 s.
  With section 4's two, each of the three films has now failed four attempts the same way (12 in all).

## 6. The suspects on the stride plan

`[Bounded Observation]`, 2026-11-01, uncommitted work on `eb62a1f`.
`egalloc-egallo10` was rescored on its existing capture; `collage4-elbarto`, `flmonly-act5`, `flmonly-act1`, `flmonly-cllction` and `collage3-col3-2` were captured afresh on the current harness (`--only <five> --retry-errors --jobs 3`).
Three things stood in the way before any of them scored:

* **A low-integrity virtualenv.**
  The checkout root carries a Windows `Mandatory Label\Low` that `.venv` inherits, so its Python could not write `build\`, the data root or the temp directory, and each stage failed with `PermissionError`.
  Running with `UV_PROJECT_ENVIRONMENT` pointed at a venv under the unlabelled `.cache\` works around it ([`docs/harness.md`](../../docs/harness.md)); the label is the machine owner's to remove.
  Since [ADR 0036](../../docs/adr/0036-worktrees-reach-shared-state-by-configuration.md) `.cache\` holds no environment and `.venv` is the checkout's own again, so removing the label is the fix ([`docs/harness.md` § A low-integrity virtualenv](../../docs/harness.md#a-low-integrity-virtualenv)).
* **A stale binary.**
  The batch renders and scores with `target\release\stuntreel.exe` and never rebuilds it, so an old binary rejected the current render schema (`frame_file must be a basename`, `render schema 1`).
  Rebuilt with `cargo build --release -p stunt-cli`.
* **The instruction budget.**
  Four of the five are longer than the roughly 7,800 ticks one dense trace script can follow (a length census put 40% of the corpus past it).
  Capture now samples the clock in one pass and reads short windows in later passes ([`capture-dosbox-automation.md`](../playone-exe/capture-dosbox-automation.md) § 4.8).

| Film | Frames | Scored | `film_tick` | SSIM | IoU | Index agreement | Capture s |
|---|---|---|---|---|---|---|---|
| `egalloc-egallo10` | 368 | 343 | 3–4149 | 0.807 | 0.893 | 0.715 | 321 |
| `flmonly-act1` | 1334 | 1256 | 12–14994 | 0.774 | 0.851 | 0.414 | 1271 |
| `collage3-col3-2` | 1639 | 1586 | 26–20793 | 0.727 | 0.874 | 0.512 | 2102 |
| `flmonly-cllction` | 1577 | 1556 | 37–17656 | 0.707 | 0.805 | 0.554 | 1623 |
| `flmonly-act5` | 1090 | 1089 | 13–12016 | 0.671 | 0.803 | 0.480 | 928 |
| `collage4-elbarto` | 950 | 871 | 12–11056 | 0.535 | 0.783 | 0.328 | 821 |

* **The near-zero scores were noise frames.**
  The four films below 0.05 in [`batch.md` section 2](batch.md#2-results) now score 0.535 to 0.807 over hundreds of frames, inside section 2's band; their single scored frame was not a film frame.
* **Capture time follows film length**, about 0.1 s per tick at three films at once: the stride plan keeps one frame per 10 to 12 ticks but plays the film once per pass.
* **`vault-location` captures.**
  Off the known-stalls list, it captured 746 frames over ticks 12 to 8262 in 557 s and scores 0.684 (IoU 0.957, index agreement 0.651, 733 scored), so eight of the ten `VAULT` films now score.
* **`collage4-elbarto`** is the lowest of the six on every measure and the only one under 0.6; it is a lead for the error readout, not yet a finding.

## 7. The Patch #3 references on today's renderer

`[Bounded Observation]`, 2026-11-16, `main` at `76872e89` (`vault-ctry`'s row: `3a7afb76`), RTX 4070.
Sections 4 to 6 scored the survey's own captures.
Since then seven of these films have Patch #3 reference captures pinned in [`references.toml`](references.toml), with their sound range stubbed, and `mise run parity` scores them.
Their scores, loss by render layer and `balloon`'s low mask IoU are in [`attribution.md`](attribution.md) section 2 and [`balloon-mask-iou.md`](balloon-mask-iou.md).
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

* **No aircraft category reaches the 3-frame lead threshold** of section 4 on any of the seven.
  In section 4 the top aircraft category reached 5 to 11 frames on each of the five films both readouts graded (`vault-ctry` 8).
  Those readouts graded older renders of other captures, so the counts are not paired frame for frame, and the drop is a lead rather than a measured change.
* **`sea-band-wrong` is a finding on `vault-ctry` (7), `vault-traintnl` (6) and `vault-bomb` (4)**, at 4 frames or more, and the only category graded 2 or more on `vault-ctry` (ticks 14, 100, 452, 716, 804, 892, 980).
  `sea-band-wrong` being a finding does not rest on the tie-break (the first Haiku pass alone gives 6 frames and the second 5, and both agree on 4), but the count of 7 and the "only" do: the first pass also graded `background-misregistration` 2 or more on 6 frames (276, 364, 540, 628, 716, 980) and the Sonnet tie-break cleared all six.
  Its one `other` note (tick 540) names a black speck in the cockpit and different fuselage shading; section 4's tents drawn as pink cones are not repeated.
  On `vault-land` it ties with `scenery-missing` at 3, a lead.
  On `vault-bomb` the three `other` notes name a pale grey sky above the horizon where the capture shows light blue.
* **`vault-balloon`'s graded frames fall on the two runs that set its IoU**: `sun-missing` on the zenith-sky frames (12, 122, 221), `frame-blank` and `aircraft-absent` on the straight-down camera (650, 749) ([`balloon-mask-iou.md`](balloon-mask-iou.md)).

`[Bounded Observation]`, 2026-11-22, `main` at `b9441a06`, lavapipe (`llvmpipe (LLVM 21.1.7, 256 bits)`): the same readout on the seven references, the baseline until the 2026-11-25 19-category refresh ([`readouts/`](readouts/baseline.toml)) ([`error-readout.md`](../../.agents/skills/improving-render-parity/error-readout.md)).
No category reaches the 3-frame lead threshold on any of the seven, and `sea-band-wrong` is 0 frames on all of them where the 2026-11-16 readout above graded it 7, 6, 4, 3, 2 and 1 on six of them.
The most frames any category reaches is 2: `background-misregistration` on `vault-intro` and `vault-traintnl`, `scenery-missing` on `vault-bomb`.
`vault-land`'s tick 419 is graded 2 or more on three categories and its `other` note says the camera view differs (a close aircraft and a hill where the capture shows a small distant one).
That readout and this one used other renders (RTX 4070 then, lavapipe now) and sit 58 `crates/` commits apart (`76872e89..b9441a06`, among them #845's sky bands), so the drop is a lead, not a paired change attributed to any one PR.

_Source: [error readout on the Patch 3 references](../../work/2026-11/477_vault-attribution/journal.md#2026-11-16-error-readout-on-the-patch-3-references), [the baseline readout](../../work/2026-11/901_error-readout-baseline/journal.md#2026-11-22-the-first-error-readout-baseline-of-the-seven-references); `vault-ctry`'s row: [error readout of vault-ctry](../../work/2026-11/619_ctry-readout/journal.md#2026-11-16-error-readout-of-vault-ctry)._

`[Bounded Observation]`, 2026-11-25, `e09f8ff6` (19 categories) on the lavapipe render of `dd7e76eb` (`crates/` `4b5c69c`, `llvmpipe (LLVM 20.1.2, 256 bits)`): two DSH passes graded the same 12 sheets per film, with a Sonnet tie-break on the disputed sheets, and it was the baseline until 2026-11-26; the current one is in [`readouts/`](readouts/baseline.toml).
BOMB's `background-misregistration` reaches 3 of 12, a lead by the 3-frame threshold, but only through the tie-break: the first DSH pass graded the error clear (2 or more) on all 12 sheets and the second on none (0 on 10 sheets and 1 on 2), and Sonnet kept ticks 1585, 1904 and 2850.
The 12-frame pass-to-pass difference exceeds `min_change` 4, which was set from two Haiku passes and is not established as a bound for DSH.
TRAINTNL's `propeller-solid` reaches 2 (ticks 683 and 1123), and no other category reaches 2: CTRY and INTRO reach 1 on `background-misregistration` (INTRO also 1 on `propeller-solid`), and LAND reaches 1 on each of `aircraft-misplaced`, `scenery-missing`, `ground-shade-edges` and `background-misregistration`, all on tick 419.
BALLOON, BOMB's other categories and LOCATION reach 0.
The 2026-11-22 baseline graded 18 categories at `b9441a06`; its digest (`f442f579…`) differs from this readout's (`5f8b01d6…`), so `errors-score --against` refuses a comparison across the two series and their counts are not paired.
The refresh also changes the renderer build (LLVM 21.1.7 to 20.1.2) and the fast grader (Haiku to DSH), so it is not a taxonomy-only delta.
_Source: [the 19-category seven-film readout baseline](../../work/2026-11/1086_seven-film-readout-baseline/journal.md#2026-11-25-the-19-category-seven-film-readout-baseline)._

`[Bounded Observation]`, 2026-11-26, `6486fb67` (19 categories) on its lavapipe render (`llvmpipe (LLVM 20.1.2, 256 bits)`, no drift against `expected/lavapipe.toml`): two Haiku passes graded the same 12 sheets per film, with a Sonnet tie-break on the disputed sheets, and this is the baseline in [`readouts/`](readouts/baseline.toml) from 2026-11-26.
Sheets graded 2 or more per film, new against the 2026-11-25 baseline: CTRY `background-misregistration` 4 (was 1), INTRO `propeller-solid` 1 as before (`background-misregistration` 1 to 0), LAND `background-misregistration` 2 (was 1) and `ground-shade-edges` 0 (was 1) with `aircraft-misplaced` and `scenery-missing` at 1 as before, BALLOON none, TRAINTNL `propeller-solid` 3 (was 2), BOMB `background-misregistration` 2 (was 3), LOCATION `background-misregistration` 2 (was 0) and `ground-shade-edges` 1 (was 0).
The scorer's `changes since` check printed none for all seven films, because it reports a category's 2-or-more count moving by `min_change` 4 or more and the largest move is 3 (CTRY).
The render change (#1096, #1099) and the change of grader model (DSH to Haiku) both sit between the two baselines, so the change is split by re-grading the 2026-11-25 baseline's own sheets with the current grader: the grader part is re-graded minus DSH, the render part is current minus re-graded.
The disputed sheets moved from 1, 7, 4, 0, 0, 12, 0 (CTRY, INTRO, LAND, BALLOON, TRAINTNL, BOMB, LOCATION) to 7, 3, 3, 0, 2, 2, 2.
_Source: [the refreshed baseline](readouts/baseline.toml) and its per-film `readouts/<film>.json`._

`[Bounded Observation]`, 2026-11-27, `6d511d1` (20 categories) on its lavapipe render (`llvmpipe (LLVM 20.1.2, 256 bits)`, no drift against `expected/lavapipe.toml`), with the overlay and index-mismatch panels and `pairing: render_tick`: two Haiku passes graded the same 12 sheets per film, with a Sonnet tie-break on the disputed sheets, and it was the baseline from 2026-11-27 until 2026-11-29.
The render, the graders' input, the pairing and the categories all changed since the 2026-11-26 baseline, so no category's move is attributed.
Frames graded 2 or more: CTRY `ground-shade-edges` 3 and `background-misregistration` 2, INTRO `background-misregistration` 4, `propeller-solid` 1 and `object-misaligned` 2, LAND `background-misregistration` 1, BALLOON `background-misregistration` 3, TRAINTNL `background-misregistration` 4, `propeller-solid` 2 and `object-misaligned` 1, BOMB `background-misregistration` 2, LOCATION `scenery-missing` 1 and `background-misregistration` 3.
Disputed sheets: CTRY 8, INTRO 3, LAND 2, BALLOON 4, TRAINTNL 3, BOMB 2, LOCATION 3.
_Source: [the 2026-11-27 re-grade](../../work/2026-11/1110_object-misaligned/journal.md#2026-11-27-census-calibration-and-the-seven-film-re-grade)._

`[Bounded Observation]`, 2026-11-29, `17b1d60c` (20 categories) on its canonical lavapipe render (`llvmpipe (LLVM 20.1.2, 256 bits)`, every film within 0.0000001 of `expected/lavapipe.toml`), after 21 `crates/` commits since `6d511d1`: two Haiku passes graded the same 12 ticks per film, with a Sonnet tie-break on the disputed sheets and, new since #1186, on the routed ones, and it was the baseline from 2026-11-29 until 2026-11-30.
`errors-score --against` the 2026-11-27 baseline printed `changes since …: none` on all seven films.
Below `min_change` 4, frames graded 2 or more moved on CTRY (`ground-shade-edges` 3 to 4, `background-misregistration` 2 to 1), INTRO (`background-misregistration` 4 to 2), BALLOON (`background-misregistration` 3 to 0; 2 without routing), BOMB (`background-misregistration` 2 to 3) and LOCATION (`background-misregistration` 3 to 1, `scenery-missing` 1 to 0, `shadow-shape-wrong` and `object-misaligned` 0 to 1); LAND and TRAINTNL did not move.
TRAINTNL's render is unchanged at its 12 ticks, and its `background-misregistration` count stayed at 4 while one of the four frames changed, so grader variation alone moves which frames a category lands on.
Disputed sheets: CTRY 6, INTRO 3, LAND 1, BALLOON 2, TRAINTNL 3, BOMB 2, LOCATION 2; routed: INTRO 2, BALLOON 8, BOMB 2, LOCATION 1.
_Source: [the 2026-11-29 readout](../../work/2026-11/1235_error-readout/journal.md#2026-11-29-the-seven-film-error-readout-after-the-2026-11-27-baseline)._

`[Bounded Observation]`, 2026-11-30, `d1e73e5d` (20 categories) on its canonical lavapipe render (`llvmpipe (LLVM 20.1.2, 256 bits)`), after 20 `crates/` commits since `17b1d60c`: two Haiku passes graded the same 12 ticks per film, with a Sonnet tie-break on the disputed and routed sheets, and this is the baseline in [`readouts/`](readouts/baseline.toml) from 2026-11-30.
`errors-score --against` the 2026-11-29 baseline printed `changes since …: none` on all seven films, and every film's `render_digest` changed.
Below `min_change` 4, frames graded 2 or more moved on CTRY (`ground-shade-edges` 4 to 3, `background-misregistration` 1 to 4), INTRO (`background-misregistration` 2 to 3), LAND (`scenery-missing` 0 to 1), TRAINTNL (`background-misregistration` 4 to 5, `object-misaligned` 1 to 2), BOMB (`background-misregistration` 3 to 0) and LOCATION (`ground-shade-edges` 0 to 2, `background-misregistration` 1 to 0, `shadow-shape-wrong` and `object-misaligned` 1 to 0); BALLOON did not move.
Disputed sheets: CTRY 7, INTRO 4, LAND 5, BALLOON 1, TRAINTNL 5, BOMB 3, LOCATION 6; routed: INTRO 2, BALLOON 9, BOMB 1.
`other` names shading on the flown aircraft on BOMB 6 frames and LOCATION 2, where the 2026-11-29 readout named it on LAND 11, INTRO 5, BOMB 5 and LOCATION 1 at the same ticks; whether it earns a category is [#1430](https://github.com/neilsh/stunt-reel/issues/1430).
_Source: [the 2026-11-30 readout](../../work/2026-11/1429_error-readout-refresh/journal.md#2026-11-30-the-seven-film-error-readout-after-the-2026-11-29-baseline)._

`[Bounded Observation]`, 2026-12-01, `57467d8c` (21 categories: `aircraft-shading` added, a `look` panel per category and the brief grouped by panel, #1430 and #1462) on its canonical lavapipe render (`llvmpipe (LLVM 20.1.2, 256 bits)`, every film's SSIM and IoU equal to `expected/lavapipe.toml`'s to 7 decimals): two Haiku passes graded the same 12 ticks per film, with a Sonnet tie-break on the disputed and routed sheets, and this is the baseline in [`readouts/`](readouts/baseline.toml) from 2026-12-01.
The categories digest changed, so `errors-score --against` refuses the 2026-11-30 baseline and no move is attributed; TRAINTNL's `render_digest` is unchanged, and the other six changed across 7 `crates/` commits.
Frames graded 2 or more: `aircraft-shading` on BOMB 7, BALLOON 7 and 1 on each of the other five; `propeller-solid` TRAINTNL 2 and INTRO 1; `object-misaligned` INTRO 1 and TRAINTNL 1; `aircraft-misplaced` INTRO 1 and BALLOON 1; no other category on any film, `background-misregistration` included (CTRY 4 and TRAINTNL 5 on 2026-11-30).
Disputed sheets: CTRY 6, INTRO 4, LAND 3, BALLOON 0, TRAINTNL 3, BOMB 3, LOCATION 2; routed: INTRO 1, BALLOON 5, TRAINTNL 1, BOMB 1.
No `other` note names tree shape or stipple, at the four ticks that carried one before (LOCATION 1772 and 3422, BOMB 12, INTRO 2069).
_Source: [the 2026-12-01 readout](../../work/2026-12/1430_aircraft-shading-category/journal.md#2026-12-01-the-seven-film-baseline-under-the-grouped-brief)._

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

The grader part is 2 frames or fewer in every category, below the 3 frames by which two Haiku passes moved a category ([`metric-bench.md` § 2.3](metric-bench.md#23-error-categories-graded-by-a-vision-model)).
The render part is 4 frames in CTRY `background-misregistration`, which equals `min_change`, and 3 or fewer elsewhere.
The pixel residue between the two renders at the 84 graded ticks (12 per film) is 111 to 6031 differing pixels each, so no tick has an identical render and grader noise could not be isolated per tick.
The `6486fb67` sheets were not graded a second time, so the grading noise in both parts is bounded by the 3-frame figure, not measured on these sheets; render parts of 3 or fewer (INTRO -3 included) cannot be told from it, and only CTRY's +4 clears `min_change`.
Per frame the DSH and Haiku grades disagreed on up to 3 (BOMB `background-misregistration`: DSH graded ticks 1585, 1904 and 2850, Haiku 2531 and 2850), so the agreement is in counts, not in which frames.
The GPU-vs-lavapipe agreement batch on `c2b23b4b` did not pin (six films flagged, [#1125](https://github.com/neilsh/stunt-reel/issues/1125)); it does not bear on these lavapipe sheets.
_Source: [2026-11-26: splitting the readout change into render and grader](../../work/2026-11/1118_readout-render-grader-split/journal.md#2026-11-26-splitting-the-readout-change-into-render-and-grader)._

## Ruled out

None recorded here.
Rejected survey approaches are in [`batch.md`](batch.md#ruled-out).

## Open questions

1. ~~Why does a scored single-frame film show IoU 0.83 and index agreement 0.001?~~ Answered: the one frame was not a film frame, and recaptured whole the films score normally (section 6).
2. Why do `vault-intro`, `vault-location` and `vault-tod` stop with `instruction limit exceeded` about 40 s into Mode 13h, on every attempt (section 4)?
   Answered: the trace script has a fixed budget of one million Lua instructions and ends only once the film clock holds above 0.
   `TOD.FLM` and `INTRO.FLM` come from `siarchive/Films/NewPLAY/`, whose folder ships Patch #3's `PLAYONE.EXE`; that build stalls on those two retail archives (TOD's clock falls back to 0, INTRO holds a title card), while the unpatched build or a `make-all` archive plays both, and `--game-root builds/unpatched` captured them (`vault-tod/frames/001`, `vault-intro/frames/006`).
   The batch first captured those two on that build with a hand-kept list; the capture lifecycle's fallback is expected to find it by itself (a stall exception on patch3, then the unpatched build, and a suggested `references.toml` row), pending a capture run that shows patch3 raising one for these films.
   It has run only against a mock emulator; a patch3 attempt that completes normally is published and is not retried, and `TOD.FLM` is not an example of a stall the fallback sees, because the trace script ends only once the film clock holds above 0.
   `LOCATION.FLM` plays but, at 8,266 ticks, was too long for one trace script; on the clock and window passes it captures (section 6).
   Open: what in those archives stalls the patched build ([`../playone-exe/capture-dosbox-automation.md`](../playone-exe/capture-dosbox-automation.md#47-the-instruction-budget-and-three-retail-archives) § 4.7).
3. ~~Why does a capture's end tick differ by 100 to 400 ticks between runs?~~ Answered: it does not; section 4's column was the readout's picked span, not the capture's ([`../playone-exe/capture-speed.md`](../playone-exe/capture-speed.md) § 3).
4. ~~Section 4's error readout graded renders from `ea99618` of older captures; should the Haiku readout be rerun on the render-store renders and the fresh captures?~~ Rerun on 2026-11-16 for all seven pinned Patch #3 references, against their reference captures (section 7).
   Open: the three films that are not references (`vault-highways`, `vault-splanes`, `vault-tod`).
