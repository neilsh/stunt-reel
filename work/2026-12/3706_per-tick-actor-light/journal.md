# Journal: actors keep the film's opening light

## 2026-12-27: Actors follow variable 13 per tick

- **Question**: does lighting every actor by the first slice's variable 13 explain `LOCATION`'s dusk mismatches (tick 7712, the helicopter's side window)?
- **Method**: `mise run parity -- --software-only --workers 4` on `5ba680c` (before) and on `5e0f004` (after, `crates/` tree `8230068a3907e1b7eaa35c8f16ea66241f9debfd`), then `mise run judge -- <before> <after> --track evidence`; adapter `llvmpipe (LLVM 20.1.2, 256 bits)`.
  Stills: `mise run frame -- --no-build --software-only --film location --ticks 7712 --look both`, and `--ticks 6500,7154,7300,7712,7713,8000 --look modern`.
  Variable 13: `palette.sky` of each slice of `corpus/stuntisl/VAULT/LOCATION.FLM`, read through `FilmTimeline::from_bytes` by a scratch example.
- **Result** ([judge output](judge-evidence.txt)):
  - `location` SSIM rises from 0.9536031 to 0.9552399; IoU stays 0.9877836; index agreement rises from 0.9766 to 0.9785, with 54 scored frames better, 678 equal and none worse.
  - `location`'s actor loss falls from 0.0020919 to 0.0008841.
  - The other six reference films' `frames.zst` are byte-identical before and after.
  - At tick 7712 the pixels drawn in index 224 where the capture holds 238 fall from 32 to 0, and the mismatched actor or shadow pixels from 2758 to 604.
  - The six modern-look stills are byte-identical before and after.
  - Variable 13 by slice: 45 from tick 0, 0 from 1415, 45 at 1779, 0 from 1780, 12333 from 6166, 11650 from 6463, 12333 from 6700, 13835 from 7154 to the end (8266).
  - ![LOCATION tick 7712: original game, ours on 5ba680c, ours on 5e0f004](images/location-7712-per-tick-light.png)
    Panels: the capture, ours before (`5ba680c`), ours after (`5e0f004`).
- **Verdict**: adopted (`run=candidate adopts (evidence, film means)`).
  The evidence behind it is pages matching better, not a live read of `PLAYONE`'s light on this film.
- **Lives in**: [light.md](../../../research/playone-exe/light.md), [render-model.md](../../../research/parity/drawing/render-model.md), [attribution.md](../../../research/parity/surveys/attribution.md), [modern-look-finishes.md](../../../docs/modern-look-finishes.md).

## 2026-12-27: Scenery does not explain `LOCATION`'s props loss

- **Question**: is any of `LOCATION`'s props loss scenery lit by the wrong light?
- **Method**: the plan's trial, reported on [#3706](https://github.com/neilsh/stunt-reel/issues/3706) and not re-run here, on the canonical lavapipe from a tree not committed: actors kept the per-tick light while every shape of `LOCATION.ALL`, view-facing props included, was decoded under eleven other lights (variable 13 from 1500 to 13835); and a trace of which of those shapes run `SHADES`.
- **Result**: the override changed no scored figure of any frame.
  The control moved through the actors: the same override without the per-tick light took the film to 0.9507.
  Only shapes 1015, 1402 and 15959 of `LOCATION.ALL` run `SHADES`.
  `LOCATION.FLM` creates only shapes 14886, 15959 and 16486 (`created_shape_ids`), so 15959 is an actor; 1015 and 1402 are not, and each has a scored loss in the report (2.44e-06 and 2.26e-06 in `mean_loss_by_shape_scored`).
- **Verdict**: control; scenery is left on the decode light.
  It says little about scenery in other films.
- **Lives in**: [attribution.md](../../../research/parity/surveys/attribution.md).
