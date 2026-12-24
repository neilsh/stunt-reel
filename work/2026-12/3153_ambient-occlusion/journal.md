# Journal: ambient occlusion (#3153)

## 2026-12-24: the plan's stills, retaken on the #3148 light

- **Question**: do the plan's constants (strength 0.6, radius 3 m) still hold now the light has been rebalanced (#3148)?
- **Method**: stills at 960x600 with the option off and on, lavapipe, `--force-open-models --player PLAYONE.EXE --look modern --software-only`, the branch off `b0106d4`. "Changed" is the share of pixels whose largest channel moves by more than 8 of 255 levels.
- **Result**:

| Still | Changed, this build | Changed, the plan's trial |
|---|---|---|
| `LOCATION` 2700, stadium | 5.8% | 5.4% |
| `LAND` 650, plane on the runway | 5.7% | 5.1% |
| `BOMB` 2700, street | 3.9% | 3.8% |
| `CTRY` 900, barn | 4.7% | not measured |
| `BOMB` 300 | 1.9% | 1.4% |
| `PLANES` 900, in the air | 0.6% | 2.5% |
| `COL3-2` 700, a room | not rendered: the film is not in the cloud data root | 23.8% |

  `PLANES` 900 changes far less than the trial did; why was not looked into.
  A faint dashed line shows along the foot of `BOMB` 2700's low wall: ground-facet pixels over the wall, which take the ground's openness, lighter than the wall's.
  The same pixels are there with the option off, where they are about as bright as the wall.
  By eye the foul line at the stadium stays white, and no outline repeats under `LAND` 650's plane.
  With the option off, `CTRY` 900, `LAND` 650 and `LOCATION` 2700 are byte-identical to `b0106d4` in the modern and Diagnostic looks and in the Mode 13h store.
- **Verdict**: the constants are kept.
- **Lives in**: [Ambient occlusion](../../../docs/modern-look-finishes.md#ambient-occlusion).

## 2026-12-24: how this build departs from the plan

- The search is in `mode13h.wgsl` rather than an `occlusion.wgsl` of its own, so it shares the camera's uniforms and `pixel_ray`.
- Each view, insets included, owns images of its own size rather than sharing grown ones.
- A sample on the pixel's own facet plane, within 0.0005 of the depth, is skipped: without it the depth's rounding rippled a level runway, changing more than half of `LAND` 650's pixels by a level or so instead of 16%.
- Each slice is measured against what it takes with nothing above the facet, so a lone plane comes out exactly open with only three slices.
- No GPU test for: an outline against its facet, a sprite or a lamp over a corner, or the lookup's normal comparison.
  At full size, turning that comparison off changed 4.5% of `LOCATION` 2700's pixels, 0.3% by more than 8 levels.
- `docs/ARCHITECTURE.md` is unchanged: it routes by crate and lists no renderer pass.

## 2026-12-24: the full-size version misses the speed bar

- **Question**: does the option cost at most 2 ms a frame at 1920x1080 in Chrome?
- **Method**: the owner's RTX 4070 laptop, build `dc93f13f7`, mean ms a frame, median of 3 rounds, Chrome 159 with vsync off (`research/render-perf/instanced-props.md` § 1), then native headless and `modern-bench`.
  The film ticks timed, and the three passes' separate costs, were not reported.
  Built from a source export; the native rounds shared the machine with 6 to 14% other load.
- **Result**:

| Run | `LOCATION`, off → on | `BOMB`, off → on |
|---|---|---|
| Chrome, 1920x1080 | 7.96 → 18.47 ms | 10.56 → 18.23 ms |
| Native headless, 1920x1080 | 49.54 → 50.95 ms | 41.87 → 43.36 ms |

  `modern-bench` at 320x200, defaults against the option: 14.0 → 15.1 and 5.4 → 5.3 ms.
  `BOMB`'s option-off Chrome rounds ran from 9.45 to 11.18 ms.
  The native runs write a PNG per frame, which likely hides the GPU's cost.
- **Verdict**: fails; the plan allows one try at half resolution.

## 2026-12-24: the half-size version

- The depth, normal and search passes run at half the page's size each way.
- The 4x4 average moved to a half-size pass of its own, so the main pass reads four texels rather than sixteen.
- Stills at 960x600, share of pixels changed by more than 8 levels: `LOCATION` 2700 5.6%, `LAND` 650 5.7%, `BOMB` 2700 3.9%, `CTRY` 900 4.7%, `BOMB` 300 2.2%, `PLANES` 900 0.5%.
  By eye the darkening looks as it did at full size, and the dashed line at `BOMB` 2700's wall foot is still there.

## 2026-12-24: the half-size version also misses the speed bar

- **Method**: as for the full size, on the same laptop, build `9fbfb247`, before cel shading landed on `main`.
  Ticks in both rounds: Chrome and native headless `LOCATION` 2650..=2850 and `BOMB` 2600..=2800, `modern-bench` 3988..=4287 and 1721..=2020.
- **Result**:

| Run | `LOCATION`, off → on | `BOMB`, off → on |
|---|---|---|
| Chrome, 1920x1080 | 8.27 → 11.44 ms | 9.60 → 12.05 ms |
| Native headless, 1920x1080 | 44.99 → 45.72 ms | 40.13 → 40.98 ms |

  `modern-bench` at 320x200, defaults against the option: 11.3 → 12.3 and 4.7 → 4.9 ms.
  GPU time per render, `LOCATION` and `BOMB`: depth 0.06 and 0.07 ms, search 0.19 and 0.17, average 0.10 and 0.09, the main pass's lookup 1.8 and 2.2 more.
  The split is indicative only: the pass timings seem to overlap.
- **Verdict**: fails, by 0.45 to 1.17 ms; most of the cost looks to be the lookup.
  The owner chose on 2026-12-24 to merge it, off by default, rather than try a cheaper lookup or drop it.

