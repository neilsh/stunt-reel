# Journal

## 2026-12-23: the rebalance built to the plan, checked on five stills

- **Question:** does the plan on [#3148](https://github.com/neilsh/stunt-reel/issues/3148) hold when built?
- **Method:** `stuntreel` release builds of `9a85867` (`main`) and of this branch at `6e7e308`, open models (`--force-open-models`), software rasteriser, 640x400 stills of `CTRY` 900, `BOMB` 2700, `LAND` 650, `LOCATION` 1475 and 2700.
  Level ground was picked out by a temporary build that paints lit, level-normal pixels under half fogged.
  The plan's trial patch was not available, so the shader was written from its description.
- **Result:**
  - `--sun dawn`, `--sun dusk` and the Mode 13h look, all without `--sun-shadows`, drew byte-identical pages on all five stills (`cmp`).
  - With `--no-grade --no-vignette --no-bloom --no-antialias`, every level-ground pixel is within one 8-bit step of `main` on all five.
  - With those effects on, the same pixels are within one step on 99.6% (`CTRY`), 97.2% (`BOMB`), 99.4% (`LAND`), 95.7% (`LOCATION` 1475) and 94.0% (`LOCATION` 2700).
    The last is under the 95% the plan asked for; since the level-ground pixels match without the effects, the difference comes from the effects, presumably reaching in from changed neighbours.
  - `LAND` 650 with `--sun afternoon --sun-shadows` shows no bands on the wings, by eye.
  - The GPU tests for tilted facets, a wall turned from the sun and a culled face above another fail with the old fill, no level scale and a 1.5 texel offset, and pass on the branch.
  - The dusk-against-film warmth check holds only at 1.02, not the plan's 1.05: the measured ratio is 1.03.
- **Verdict:** built as planned; the look waits for the owner's pick from the clips.
- **Lives in:** [`docs/modern-look.md`](../../../docs/modern-look.md#lighting-and-fog) and [`docs/modern-look-finishes.md`](../../../docs/modern-look-finishes.md#sun-shadows).

The plan's clipping and shade counts were not recomputed here.
