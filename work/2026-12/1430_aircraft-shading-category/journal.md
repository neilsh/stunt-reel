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
- **Lives in**: [`metric-bench.md` § 2.3](../../../research/parity/metric-bench.md).
