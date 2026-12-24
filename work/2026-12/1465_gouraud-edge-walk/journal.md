# Journal: Gouraud polygons by PLAYONE's edge walk (#1465)

Every run below is on `main` `c4f596b` plus this branch's uncommitted switch, lavapipe (`llvmpipe` in each store's `render.json`), the cloud `captures` archive, frames rendered with `mise run frame -- --film <film> --ticks <ticks> --software-only --var DBG_GOURAUD_WALK=0,1,2,3`.
`DBG_GOURAUD_WALK` (`crates/stunt-render/src/gouraud.rs`): 0 today's fan, whole vertex levels rounded; 1 the fan with each vertex's 8.8 shade floored (#1434's `DBG_SHADE_FRAC` in the new plumbing); 2 the edge walk for polygons of four or more corners, 1 for triangles; 3 the edge walk for every Gouraud polygon.
The frames are #1434's ten: BOMB 958, 1277, 1585, 1904, 2850 and 3158, LOCATION 134 and 1233, LAND 12, INTRO 1002.

## 2026-12-01: The walk read out of `0xCA5D` and `0x75DB`

- **Question**: how does `PLAYONE` step a Gouraud polygon's columns and shades down its edges and across its spans, exactly?
- **Method**: `mise run re-tool -- disasm 0xCA5D 0xCC53`, `0xCDAE 0xCF39`, `0x995C 0x9A24`, `0xC9C0 0xCA5D` and `0x75DB 0x77E0` on the unpatched image.
- **Result**: the `GVPOLY` Gouraud route builds two span tables with the same builder, columns then shades, and fills from both; the rule, with its addresses, is in [`terrain-shade.md` § 6](../../../research/playone-exe/terrain-shade.md#6-the-filler-writes-an-index-ramp).
  It is coded as `stunt_core::sod::gouraud::walk_value`, whose unit tests are hand-computed cases.
  #1434's simulation (`scan.py`) was not rerun on the code's rule: the render switch measures the rule on the real renders, which the simulation stood in for.
- **Verdict**: `[Established]`, static, for the instructions; what they draw is tested by the next entries.
- **Lives in**: [`terrain-shade.md` § 6](../../../research/playone-exe/terrain-shade.md#6-the-filler-writes-an-index-ramp).

## 2026-12-01: Actor pixels on #1434's ten frames, by variant

- **Question**: before sweeping, does the walk move the actor's pixels toward the capture, and does variant 1 reproduce #1434's `DBG_SHADE_FRAC` figure?
- **Method**: [`summ.py`](summ.py) (#1434's, unchanged) on each variant's store.
  Output: [`raw/actor-mismatch-by-variant.txt`](raw/actor-mismatch-by-variant.txt).
- **Result**: mismatched actor pixels over the ten frames: variant 0 10,461, 1 10,167, 2 6,445, 3 6,164 (#1434: 10,463 by default, 10,162 under `DBG_SHADE_FRAC`).
  BOMB's six frames: 6,136, 5,994, 3,203, 3,090; LOCATION 134 and 1233: 2,117, 2,038, 1,606, 1,488; LAND 12: 1,057, 970, 452, 400; INTRO 1002: 1,151, 1,165, 1,184, 1,186.
  Variant 3 has fewer mismatches than variant 0 on nine of the ten frames; INTRO 1002 has 35 more.
- **Verdict**: control, passed: variant 1 is within 1% of #1434's figure, and the walk removes 41% (variant 3) of the actor mismatches, well past the 15% #1434's approximate simulation gave BOMB's polygons; the sweep is the test.
- **Lives in**: this journal; the sweep's entry below carries the verdict.

## 2026-12-01: Sweep, evidence track

- **Question**: does the edge walk pass the adoption rule?
- **Method**: evidence track, the rule read at `0xCA5D`/`0x75DB` ([`terrain-shade.md` § 6](../../../research/playone-exe/terrain-shade.md#6-the-filler-writes-an-index-ramp)).
  `mise run sweep -- --var DBG_GOURAUD_WALK=0,1,2,3 --track evidence --record work/2026-12/1465_gouraud-edge-walk --topic "gouraud edge walk" --target bomb:950-1300 --target bomb:1580-1910 --target bomb:2840-3160 --target location:130-1240 --target land:0-20 --target intro:1000-1005 --images work/2026-12/1465_gouraud-edge-walk/images --jobs 4 --no-build`.
  Figures: [`sweeps/gouraud-edge-walk.toml`](sweeps/gouraud-edge-walk.toml), judged again by `mise run judge -- --recheck` to the same winner line.
- **Result**: `winner: DBG_GOURAUD_WALK=3 adopts (evidence, film means; target idx +0.0063 attribution; worst target frame -0.0022 bomb:1112) (noise floor +/-0.002; winner is ~within noise)`.
  Mean SSIM over the seven films: variant 0 0.9298, 1 0.9300, 2 0.9305, 3 0.9306; target dSSIM +0.0001, +0.0009, +0.0010 and target dIdx +0.0012, +0.0057, +0.0063 for variants 1, 2, 3.
  Variant 3 against 0, film SSIM unrounded: `balloon` +0.0037, `land` +0.0006, `bomb` +0.0006, `intro` +0.0001, `location` +0.0001, `ctry` and `traintnl` within 0.00002; no frame down by more than 0.005; outside the targets 40 `balloon` frames and one `land` frame moved by more than 0.005.
  Variant 0's SSIM and IoU equal `research/parity/expected/lavapipe.toml`'s pins on all seven films, so the switch at 0 scored as today's renderer (scores, not render hashes, were compared).
  Before/after pictures (capture, variant 0, variant 3): [`images/`](images/).
  `balloon`, which the sweep did not picture, at its most-raised frame 1123 (SSIM +0.011; capture, `main` `c4f596b`, this branch, by `mise run frame -- --film balloon --ticks 1123 --software-only` on each): the frame's index mismatch falls from 13.7% to 6.8%, most of it on the balloon ([`balloon-1123-gouraud-edge-walk.png`](images/balloon-1123-gouraud-edge-walk.png)).
- **Verdict**: adopted, variant 3: every Gouraud polygon of a per-frame shape is filled by the walk, hard-wired; the switch is kept as [`switches/DBG_GOURAUD_WALK.diff`](switches/DBG_GOURAUD_WALK.diff).
  The gain is small against the noise floor, as the rule's "~within noise" note says; it is adopted on the evidence track because it is the rule read from the binary and it moves no film down.
- **Lives in**: [`aircraft-shading.md` § 2](../../../research/parity/aircraft/aircraft-shading.md#2-the-edge-walk-and-the-vertex-fraction), [`render-model.md`](../../../research/parity/drawing/render-model.md), [ADR 0062](../../../docs/adr/0062-per-frame-gouraud-polygons-are-filled-by-playones-edge-walk.md).

## 2026-12-01: What the walk costs and how many corners it meets

- **Question**: what does the walk cost a whole-film render, and does any polygon exceed the shader's 16-corner cap?
- **Method**: `mise run parity -- --films bomb --no-build --jobs 1` timed with the release binary at variant 0 and at variant 3, lavapipe; a temporary line appended to a scratch file (not committed) of each walked polygon's corner count and each world model's Gouraud polygon count over a `mise run parity -- --no-build --jobs 4` of all seven films.
- **Result**: BOMB, render and scoring together: 22.1 s at variant 0, 23.6 s at variant 3 (+7%).
  Walked polygons over the seven films' renders (about 806,000 polygon walks, each counted per decode): 3 corners 316,699, 4 425,958, 5 32,550, 6 24,184, 8 7,145, 10 560; the largest is 10.
  Five more lines read 33 to 63 corners; each is followed by an empty line, and three sit beside lines that ran together, the trace of two render processes writing at once (`6` and `3` from two lines, their newlines after), so they are taken as interleaved writes, not polygons.
  World props: of 1,110 distinct prop shapes in whole lines, two carry Gouraud polygons, `MODEL_03F7` one of five corners and `MODEL_057A` two triangles; they keep the fan.
- **Verdict**: the cost is small; no polygon on the reference films reaches the 16-corner cap, and the world holds few Gouraud polygons (two prop shapes seen); what the walk would do to them is unmeasured.
- **Lives in**: this journal and the pull request.
