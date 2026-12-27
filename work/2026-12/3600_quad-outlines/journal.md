# Journal

## 2026-12-27: cheaper outlines in software rendering

- **Question**: which change to the modern look's outlines makes a software-rendered frame cheaper (#3600).
- **Method**: release builds of `origin/main` `a2541c8` and of it with the change, lavapipe (Mesa 25.2.8) on a 4-vCPU cloud container, `stuntreel --headless --software-only --look modern --width 1280 --height 960 --no-sound --report-timing`, the frames taken with `--video`.
  Films and ticks: `POLICE.FLM` every 25th of `0..=475`, `LOCATION` every 13th of `3680..=3979`, `BALLOON` every 13th of `0..=299`.
  Open shapes: the film alone, so our open models on the kit island, as #3721 timed.
  Game shapes: `--game` the patch 3 build and `--sidata` FreeFlight's `SIDATA`.
  A frame's time is the timing loop's total over its frames; variants alternate order between rounds, after one warm-up still each.
  `quads` draws each instanced prop outline segment as one quad.
  The other variants were probe builds: `cull` drops an outline corner the width test will discard in the vertex shader, `early` tests the width before lighting in the fragment shader, `dilate` draws no outlines and widens dark pixels in a post pass, `noedges` draws no outlines.
  Stills: clean build against `quads`, open shapes on all three films, game shapes on POLICE and LOCATION only (BALLOON's were not rendered), a pixel counted when some channel differs by more than 16.
- **Result**: [`quads.csv`](quads.csv), three rounds with the final code; medians:

  | ms a frame | POLICE | LOCATION | BALLOON |
  |---|---|---|---|
  | open shapes, main to quads | 455 to 315 | 285 to 204 | 121 to 115 |
  | game shapes, main to quads | 380 to 363 | 157 to 162 | 82 to 75 |

  The other variants, [`variants.csv`](variants.csv), two rounds, medians against main, with the change still lacking its near-eye clamp and depth extrapolation:

  | Variant | open: POLICE / LOCATION / BALLOON | game: POLICE / LOCATION / BALLOON |
  |---|---|---|
  | `noedges` | -61% / -52% / -35% | -8% / -17% / -10% |
  | `cull` | -9% / -23% / +3% | +4% / -2% / -2% |
  | `early` | -4% / -14% / +2% | -1% / 0% / -5% |
  | `dilate` | -60% / -45% / -16% | +3% / -17% / +2% |

  `dilate` changed 0.3 to 2.4% of pixels.
  Pixels changed by `quads`, [`stills.csv`](stills.csv), with the final code: open shapes 0 to 0.424%, game shapes POLICE 0.017 to 0.071% and LOCATION (ticks 3700, 3850) 0.785 and 1.621%.
  The outline segment buffer is 40,395,608 bytes on the open-shape world and 5,066,160 on the game-shape world.
  Against streaming every prop, counting a pixel whose shape differs or whose colour differs by more than 16, the GPU tests' instanced frames differ on at most 192 of 921,600 pixels at 1280x720 (the outline reaching behind the eye; 30 in the others), 4 of 64,000 at 320x200 and 6 of 76,800 in the occlusion test.
  Without the depth extrapolation the far of two tied props showed through, by 50 pixels in `tied_props_show_the_visible_one_from_every_eye`.
- **Verdict**: `quads` adopted: the saving on open shapes, which the web player draws, at a picture close to main's.
  `dilate` set aside for changing the picture, `cull` and `early` for saving less than `quads` on POLICE and BALLOON's open shapes (`cull` was level with it on LOCATION's).
  No GPU was timed.
- **Lives in**: [`research/render-perf/instanced-props.md`](../../../research/render-perf/instanced-props.md).
