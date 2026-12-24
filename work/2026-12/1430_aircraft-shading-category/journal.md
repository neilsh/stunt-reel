# Journal

## 2026-12-01: Calibrating the grouped brief on CTRY and INTRO

- **Question**: does the brief with `aircraft-shading`, per-category `look` hints and panel-grouped tables still pass calibration on CTRY and on INTRO (#1462 item 2)?
- **Method**: at `8b743b6`, in a cloud session, recaptured CTRY (`corpus/stuntisl/VAULT/CTRY.FLM`, 121 frames) and INTRO (`corpus/stisldem/VAULT/INTRO.FLM`, 347 frames) with `capture-ref`, rendered both on lavapipe with `mise run parity -- --films ctry,intro --software-only`, then per film `errors-make --calibrate --recapture <dir>` (48 sheets), two Haiku passes, `errors-disputes`, a Sonnet tie-break and `errors-score`.
- **Result**: both print `calibration PASS` with controls clean on 12 of 12.
  CTRY: 17 disputed sheets, 0 routed; planted faults detected `actors_removed` 5/6, `shift_y:4` 6/6, `advance:5` 3/6, `props_shift:8` 2/6 ([calibration-ctry.txt](calibration-ctry.txt)).
  INTRO: 20 disputed, 1 routed; `actors_removed` 6/6, `shift_y:4` 5/6, `advance:5` 5/6, `props_shift:8` 1/6 ([calibration-intro.txt](calibration-intro.txt)).
  `metric-bench.md` § 2.3 holds an INTRO calibration a lead until it passes twice in a row, so INTRO's sheets were made again (the same 48 ids) and graded by two fresh Haiku passes and a fresh tie-break: PASS again, controls 12/12, 21 disputed, 1 routed; `actors_removed` 6/6, `shift_y:4` 6/6, `advance:5` 4/6, `props_shift:8` 1/6 ([calibration-intro-2.txt](calibration-intro-2.txt)).
  `aircraft-shading` was graded 2 or more on 0 of CTRY's 12 real sheets and 1 of INTRO's in each INTRO run.
- **Verdict**: adopted: CTRY passes and INTRO passes twice, which the plan's step 6 requires before the baseline refresh.
- **Lives in**: [`metric-bench.md` § 2.3](../../../research/parity/measurement/metric-bench.md).

## 2026-12-01: The seven-film baseline under the grouped brief

- **Question**: what does the readout grade on the seven reference films under the 21-category, panel-grouped brief; does any BOMB sheet meet the two-model example rule for `aircraft-shading`; how often do two Haiku passes disagree across grade 2 on the new sheets (#1462 item 3); and do the tree notes persist (plan step 9)?
- **Method**: at `57467d8c` (PR 1 merged), in a cloud session, `mise run parity -- --software-only` on the seven films (every film's SSIM and IoU equal to `expected/lavapipe.toml`'s to 7 decimals), `errors-make` per film (seed 1, 12 sheets), two Haiku passes, `errors-disputes`, a Sonnet tie-break, `errors-score` with no `--against` (the categories digest changed). Then each film's sheets, `ids.txt`, `brief.md` and `brief-2.md` were copied to `errors-repeat/` (paths rewritten) and graded by two more Haiku passes, and the 1458 [`flips.py`](../1458_readout-sheet-classes/flips.py) counted sheets whose two passes fall on opposite sides of grade 2 in each pair ([flips.txt](flips.txt)).
- **Result**:
  - Frames graded 2 or more are in [`batch-vault-films.md`](../../../research/parity/surveys/batch-vault-films.md); `aircraft-shading` leads, at BOMB 7 and BALLOON 7 of 12, and `background-misregistration` is graded 2 or more on no film.
  - BOMB `aircraft-shading` per tick, pass 1 / pass 2 / tie-break: 958 1/2/2 and 1904 2/2/2, so both meet the rule (a Haiku pass and the Sonnet tie-break each at 2) and are the category's examples; 2850 is 2/0/2 as well, and 331, 1277, 1585 and 3158 are 2/2 with no tie-break.
  - Flips across grade 2 over the 84 sheets: 25 in the first pair and 35 in the repeat pair; `aircraft-shading` is 11 and 16 of them, `background-misregistration` 7 and 10. Without `aircraft-shading`, which #1458's sheets did not carry, they are 14 and 19, against #1458's 34 on the old sheets and 19 on its new ones. One more sample of two pairs, not a rate.
  - No `other` note names trees at LOCATION 1772 or 3422, BOMB 12 or INTRO 2069, all four among the ticks picked, in either pair.
- **Verdict**: adopted as the baseline from 2026-12-01, with `bomb-0958` and `bomb-1904` as `aircraft-shading`'s examples; the tree notes are gone, so no tree issue is filed and the lone stipple note stays in `other` if it returns.
- **Lives in**: [`batch-vault-films.md`](../../../research/parity/surveys/batch-vault-films.md), [`readouts/baseline.toml`](../../../research/parity/readouts/baseline.toml), [`error-categories.toml`](../../../research/parity/error-categories.toml).
