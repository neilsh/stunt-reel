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

## 2026-12-28: The ground outlines' depth draw

- **Question**: what does the modern look's depth-only draw of the ground outlines save by not shading ([PR 3773](https://github.com/neilsh/stunt-reel/pull/3773))?
- **610M method**: the web player on the Legion laptop, mains power, headed Chrome with a fresh profile, vsync and frame limit off, Modern, Standard, open models, `POLICE.FLM` paused, 1280x960, every 5th tick of 0..499.
  Parent `0ef7ed7` against `f1bd492`, five rounds in rotating order; frame ms is the median of three passes a round without timestamp queries, main pass ms from separate runs with them.
  A third row skipped the depth draw on the `f1bd492` build.
  The laptop had another Chrome window open.
  No raw log of this run was kept here; the table holds the figures as reported.

| Radeon 610M | frame ms (round range) | main pass ms (round range) |
|---|---|---|
| parent | 78.4 (76.9-82.6) | 52.4 (52.0-54.0) |
| discard-only shader | 66.3 (65.2-71.0) | 44.1 (43.6-45.3) |
| depth draw skipped | 63.1 (62.1-66.8) | 41.4 (41.1-41.8) |

  Parent and change screenshots matched exactly at ticks 0, 100, 150, 300 and 450; skipping the draw changed all but tick 0.
- **Lavapipe method**: cloud container, 4 vCPUs, `--software-only --look modern` at 1280x960 with `--video`, one warm-up and 6 rounds in rotating order, raw times in [`depth-draw.csv`](depth-draw.csv).
  Before is `f1bd492` with that pipeline's fragment shader put back to `scene_fragment`, after is `f1bd492`, and skipped is a probe build of it without the draw.
  Ticks: `POLICE` `0..=475` at 2 fps (20 frames), `LOCATION` `3680..=3979` at 4 fps (24), `BOMB` `0..=3730` at 0.25 fps (19).

| loop ms a frame, median | before | after | draw skipped |
|---|---|---|---|
| POLICE, open | 305.4 | 279.4 | 249.2 |
| POLICE, game | 311.8 | 298.4 | 293.6 |
| LOCATION, open | 184.2 | 175.4 | 169.9 |
| LOCATION, game | 127.9 | 122.4 | 126.6 |
| BOMB, open | 272.1 | 264.2 | 237.6 |
| BOMB, game | 119.0 | 116.6 | 114.5 |

  Rounds of one variant spread 4 to 20%; after was faster than before in every round of the POLICE and LOCATION rows, in 4 of 6 on BOMB open and 5 of 6 on BOMB game.
  Before and after videos decoded identically.
- **Verdict**: adopted: 12 ms a frame saved on the 610M, faster medians in all six lavapipe rows, and no pixel changed in the compared pictures.
- **Lives in**: [`research/render-perf/instanced-props.md`](../../../research/render-perf/instanced-props.md#6-the-ground-outlines-depth-draw).

## 2026-12-28: the cel ink's depth draw (#3816)

- **Change**: `stunt_ink_depth_pipeline`, which has no colour target, runs `fs_modern_decal_depth` in place of the scene fragment shader (`fs_modern` or `fs_modern_plane`).
- **Stills**: release builds of `origin/main` `b7c999b` and of it with the change, lavapipe on a 4-vCPU cloud container, modern look, open shapes, 1280x960.
  `POLICE` ticks `0..=480` every 60th and `CTRY` 100, 300 to 900 every 100th, and 1100: 9 of 9 stills of each film byte-identical.
  Whether any of them has an actor decal where the ink shows was not checked; the GPU tests in `modern_cel.rs` cover the draw.
- **Speed**: not timed.
- **Verdict**: adopted: less shader code for the same stills.
- **Lives in**: [`research/render-perf/instanced-props.md`](../../../research/render-perf/instanced-props.md#6-the-ground-outlines-depth-draw).

## 2026-12-28: cached ground outlines as one quad a segment (#3817)

- **Change**: based on `4b4a702`, split `vs_modern_edge_instanced` in `mode13h.wgsl` around `segment_quad_of` / `segment_quad` (keeping `prop_outline_facing` and `EDGE_FACING_PULL` strictly on instanced props), added `vs_modern_ground_edge` reading `GroundCache`'s vertex, apex and outline-index buffers directly at `@group(3)` bindings 7, 8 and 9 (with `gouraud_corners` at binding 0, all 4 vertex-stage storage buffers in `downlevel_defaults`), and added `GroundEdgePipelines` (`colour` and discard-only `depth`) in `pipeline/instanced.rs`.
  `GroundCache` owns a quad index buffer (`0 1 2 1 3 2`) sized to the world's largest ground slice (capped to `capacity.edges / 2`, at least 1 segment) and binds no copy of the segments; `draw_edge_quads` restores the triangle index buffer and its callers (`SceneRenderer::paint_ground` and `outline_ground_depth`) restore `@group(3)` to `&pipelines.no_gouraud`.
  Frames falling back to the stream (`ground_cache_budget: Some(0)`, eye clip, or a slice past the empty cache) keep the stamped pipelines.
- **Verification**: on canonical Ubuntu 24.04 lavapipe (`llvmpipe (LLVM 20.1.2, 256 bits)`), `mise run test-rust -- -p stunt-render` passed 305 unit tests and 5 integration tests (including `shader::tests`), and `mise run test-gpu` passed 447 tests (0 failed, 1 ignored), including three new tests in `tests/gpu/modern_ground.rs` comparing cached quads against the stamped stream fallback near, far, with one end behind the eye, over the sky and under a later fill, and across a multi-tile page.
- **Not run here**: `~/stunt-reel.data` is absent on this VM, so the `POLICE`, `CTRY`, `LOCATION` and `SZ3` stills (and the CTRY tick 300 before/after stills) were not rendered, and Radeon 610M main-pass timing was not run.
- **Verdict**: awaiting Radeon 610M timing and full-film still comparison before landing.
- **Lives in**: [`research/render-perf/instanced-props.md`](../../../research/render-perf/instanced-props.md#5-an-outline-segment-as-one-quad).
