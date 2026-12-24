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
  Turning that comparison off changes 4.5% of `LOCATION` 2700's pixels, 0.3% by more than 8 levels.
- `docs/ARCHITECTURE.md` is unchanged: it routes by crate and lists no renderer pass.

## Not measured yet

The stop rule needs the owner's machine: mean ms a frame at 1920x1080 in Chrome with vsync off, median of 3 rounds, grows by at most 2 ms (`research/render-perf/instanced-props.md` § 1 has the method), with the native `modern-bench` variant `ambient-occlusion` recorded beside it.
If it fails, try half resolution once; if that fails too, close the PR and record the figures.
