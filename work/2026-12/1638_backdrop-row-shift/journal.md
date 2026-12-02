# Journal: our backdrop's one-row-low shift on current main

## 2026-12-02: a page shift no longer wins the one-row-low shift on the readout ticks

`[Bounded Observation]`

- **Question**: Does #990's one-row vertical shift, ours low, still recur on the readout ticks now that the renderer draws truncated vertices (#1064), reads the 12-bit angle lookup (#1553) and blends the view per word (#1556)?
- **Method**:
  - **Render.** `mise run parity -- --software-only` on `main` at `fc49d38`, every reference film, adapter `llvmpipe (LLVM 20.1.2, 256 bits)` (class `cpu`, the canonical lavapipe); every film's SSIM and IoU equal its `lavapipe` expected row (delta 0.0000000, [`parity-summary.txt`](parity-summary.txt)).
  - **Ticks.** The twelve ticks of each film's readout (`research/parity/readouts/<film>.json`), 84 in all, the same ticks as #990's run.
  - **Probe.** `parity_probe.py register` through #990's [`run_register.py`](../../2026-11/990_bg-misregistration/run_register.py) (`--time-reach 4 --shift-reach 6 --pad 8`), once without and once with `--with-props`, classified by #990's [`classify.py`](../../2026-11/990_bg-misregistration/classify.py) with its thresholds (fewer than 500 compared pixels `few`; `neither` when both gains are under 0.02; `time` or `page` when one beats the other by 0.02; else `either`).
    The probe now pairs each captured tick with the page ADR 0057 dates it to (`frame.render_tick`), where #990's run paired by the tag, and #990 rendered on the GPU; both differ from the 2026-11-23 run besides the three renderer changes.
  - **Sign per half.** `parity_probe.py edges --reach 2` ([`run_edges.py`](run_edges.py)) on the same 84 ticks plus LAND 540 and BOMB 2971 (#1168's frames), summed per film and layer class by [`tally_edges.py`](tally_edges.py): the vertical four-neighbours where the capture shows our index, on the upper and lower half of the view, toward and away from the centre.
    `edges` applies no pad and counts four-neighbours, not pixels, so its population differs from `register`'s.
  - **#1168's frames.** `register` on LAND 540 and BOMB 2971, without and with props ([`register-1168-frames.txt`](register-1168-frames.txt)).
- **Result**:
  Raw output: [`register-backdrop.txt`](register-backdrop.txt), [`register-with-props.txt`](register-with-props.txt), [`classify-backdrop.txt`](classify-backdrop.txt), [`classify-with-props.txt`](classify-with-props.txt), [`edges.txt`](edges.txt), [`edges-tally.txt`](edges-tally.txt), [`register-1168-frames.txt`](register-1168-frames.txt), [`parity-summary.txt`](parity-summary.txt).

  Backdrop only, against #990's 2026-11-23 counts in brackets:

  | Film | Ticks compared | Neither | Time wins | Page wins | Tie |
  |---|---|---|---|---|---|
  | ctry | 11 (11) | 11 (7) | 0 (1) | 0 (3) | 0 (0) |
  | intro | 9 (9) | 6 (4) | 1 (2) | 1 (2) | 1 (1) |
  | land | 9 (9) | 9 (4) | 0 (3) | 0 (1) | 0 (1) |
  | balloon | 10 (10) | 9 (5) | 0 (0) | 1 (5) | 0 (0) |
  | traintnl | 8 (8) | 8 (3) | 0 (0) | 0 (2) | 0 (3) |
  | bomb | 11 (11) | 10 (7) | 0 (0) | 1 (3) | 0 (1) |
  | location | 11 (11) | 10 (10) | 1 (0) | 0 (1) | 0 (0) |
  | all | 69 (69) | 63 (40) | 2 (6) | 3 (17) | 1 (6) |

  - **The page shift wins or ties on 4 ticks, against 23.**
    Their `dy`: INTRO 3125 -3 (`dx` -5, tie with `k` +2), INTRO 3477 -1 (`dx` +2, +0.145), BALLOON 441 0 (`dx` -1, +0.027), BOMB 331 0 (`dx` +1, +0.020).
    On 2026-11-23 `dy` was -1 on 13 of 23.
    Taking every tick's best page shift that gains anything, `dy` is 0 on 21, -1 on 1 and -3 on 1 (on 2026-11-23: -1 on 14, 0 on 23, +1 on 3, one each at -3, -2 and +5).
  - **Agreement as rendered rose.** Of the 69 ticks, 53 agree at 0.95 or more (16 on 2026-11-23), 10 between 0.90 and 0.95, 6 below 0.90 (41); mean 0.967 (0.862).
    Of the 63 `neither` ticks, 51 are at 0.95 or more and 3 below 0.90: LAND 584 0.870, BALLOON 1068 0.883, LOCATION 3972 0.892.
  - **With props**: 81 ticks compared; `neither` 79, `page` 2 (INTRO 1355 `dx` +4 `dy` -4 +0.216, TRAINTNL 1013 `dx` -1 `dy` 0 +0.108), against 2026-11-23's 23 `page` or `either` ticks with `dy` -1 on 12.
    Agreement as rendered 0.95 or more on 29 of 81 (1), mean 0.931 (0.785).
  - **#1168's frames.** LAND 540's padded backdrop agrees at 0.990 as rendered (1,778 pixels) and 0.940 with props (5,566), and BOMB 2971 at 0.927 with props (it has no backdrop edge beyond the 8 px pad); no render tick or page shift gains on either.
    Unpadded, `edges` finds LAND 540's sky's 23 mismatched edge pixels all with the capture's index a row above (the sign #1168 reported), its terrain at 0.918 and props at 0.914, and BOMB 2971's terrain at 0.911 and props at 0.928, none gaining from a 1 px whole-class shift.
  - **Sign per half (`edges`).** Summed over the 86 ticks, the backdrop classes' (uncovered, ocean, terrain) vertical four-neighbours lie away from the centre on both halves (upper 6,977 of 11,455, 0.61; lower 2,596 of 4,583, 0.57); the props' lie downward on both halves (upper toward 7,871 of 12,017, 0.65; lower away 5,824 of 9,787, 0.60).
    The backdrop's is a sign flip at the centre, but the reverse of truncation's toward-the-centre one; the props' has one sign on both halves.
    A whole-class 1 px shift gains 0.02 or more on 14 backdrop class lines, `dy` -1 on 10 of them; those 10 hold 255 mismatched pixels in all, nine are ocean or sky bands of 1 to 29 pixels and the tenth CTRY 980's terrain (145 pixels, +0.026).
    By film, the backdrop's share of four-neighbours that put ours a row low is 0.74 on CTRY and 0.68 on INTRO, and 0.46 to 0.56 on the other five.
- **Verdict**: control.
  The one-row-low shift no longer wins a page shift on current `main`'s readout ticks: a page shift wins or ties on 4 of 69 backdrop ticks, with `dy` -1 on one.
  Which change ended the page-shift wins (#1064's truncation, #1553, #1556, ADR 0057's pairing, or the move from the GPU to lavapipe) this run does not separate.
  The ticks a whole-page move still helps are INTRO 3125 and 3477 and, with props, INTRO 1355 and TRAINTNL 1013; the unpadded edge mismatches still lean ours-low (0.56, CTRY 0.74, INTRO 0.68).
- **Lives in**: [`framing-and-actors.md` § 4](../../../research/parity/drawing/framing-and-actors.md#4-background-misregistration-is-neither-one-time-offset-nor-one-page-shift) and its open question 5.
