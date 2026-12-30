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

## 2026-12-28: outline lighting in the vertex stage (#3818)

- **Question**: does a cheaper colour shader for outline pixels pay on a weak GPU?
- **Variants**: C1 leaves out of `modern_colour` what an outline never takes (the same picture); C2 lights outline corners in the vertex shader, and the fragment only discards, fogs and finishes.
  The plan drops C2 if a still has more than 0.5% of its pixels differing by more than 16, then keeps C1 if it saves at least 70% of what C2 saves.
- **610M method**: the web player on the Legion laptop, mains power (other Chrome processes and Steam running), Chrome 159.0.8154.113 headed with a fresh profile a cell, vsync and frame limit off, AMD Radeon(TM) Graphics, Modern, Standard, open models, paused, 1280x960.
  `ad45069` against C1 `89ae763` and C2 `8ab99ff`, `POLICE` every 5th tick of `0..=499`, `LOCATION` every 3rd of `3680..=3979`, five rounds in rotating order; frame ms is the median of three passes without timestamp queries, main pass ms the mean per main render pass of a separate run.
  Raw: [`outline-lit-610m.csv`](outline-lit-610m.csv).

| Radeon 610M, frame ms / main pass ms, median | main | C1 | C2 |
|---|---|---|---|
| POLICE | 71.0 / 44.7 | 64.2 / 39.8 | 49.0 / 29.1 |
| LOCATION | 77.7 / 36.3 | 70.0 / 32.4 | 50.5 / 22.5 |

  `POLICE` screenshots at ticks 0, 100, 150, 300 and 450: C1 identical to main, C2 at most 0.151% of pixels over 16.
- **Lavapipe method**: release builds, 4-vCPU cloud container, `--software-only --look modern --width 1280 --height 960 --video --report-timing`, `--player` the patch 3 `PLAYONE.EXE` with open models, seven rounds in rotating order, `POLICE` `0..=475` every 25th, `LOCATION` `3680..=3979` every 13th, `BALLOON` `0..=298` every 13th; raster CPU is the `llvmpipe-*` threads' time.
  Raw: [`outline-lit-variants-lavapipe.csv`](outline-lit-variants-lavapipe.csv), main against C1 and C2, as medians of the per-round ratios: C2 took 6 to 8% off the frame loop and 13 to 19% off raster CPU, C1 -1 to 6% and 0 to 8%.
- **As landed**: C2 redone on `dfe8ccb`, plus the sky reflection on water outlines: without it, shores showed a dark line in `BOMB` and `LAND` stills (seen by eye; those stills were not kept).
  Lavapipe, [`outline-lit-lavapipe.csv`](outline-lit-lavapipe.csv), medians of the per-round ratios: frame loop 4% (POLICE) and 7% (LOCATION) faster, BALLOON within the rounds' spread, raster CPU 20%, 13% and 6% less.
  49 stills against `dfe8ccb`, [`outline-lit-stills.csv`](outline-lit-stills.csv), the same options as the timing, without the video: a name's plain set draws open models (`--player`), `-game` the game's shapes (`--game` the patch 3 build), `-dusk` adds `--sun dusk`, `-shadows` adds `--sun-shadows --ambient-occlusion`.
  Ticks are in the file names.
  At most 0.166% of pixels over 16, 3.1% different at all.
  The 610M was not timed again after the rebase and the water term.
- **Verdict**: C2 adopted: C1 saves 31% of what C2 saves on POLICE, under the plan's 70%.
- **Lives in**: [`research/render-perf/instanced-props.md`](../../../research/render-perf/instanced-props.md#7-outlines-lit-at-their-corners).

## 2026-12-29: ground outlines as one quad (#3817)

- **Change**: the ground cache's outlines draw as one quad a segment, colour and depth; streamed ground keeps the stamps.
- **Stills**: release builds of `origin/main` `4889c48` and of it with the change (`8b971d1`), lavapipe on a 4-vCPU cloud container, `--headless --software-only --look modern --width 1280 --height 960 --at-ticks ... --out-dir`.
  Open shapes (the film with `--force-open-models --player` the patch 3 build): `POLICE` 0 to 480 every 60th; `CTRY` 100, 300 to 900 every 100th, and 1100; `LOCATION` 1300, 1350, 2350, 2450, 3680, 3750, 3810, 3880, 3950; `SZ3` 400, 450, 500, 3000, 5500, 5550, 6180, 6230, 6280.
  Game shapes (the film with `--game` the patch 3 build and `--sidata` FreeFlight's `SIDATA`): `CTRY` 100, 300, 500, 700, 900, 1100 and `POLICE` 0 to 400 every 100th.
  Raw: [`ground-quads-stills.csv`](https://github.com/neilsh/stunt-reel/blob/eace240/work/2026-12/3600_quad-outlines/ground-quads-stills.csv).
- **Result**: at most 0.80% of a still's pixels differ by more than 16 (`CTRY` 300; 1.28% differ at all); `POLICE` 0.18%, `LOCATION` 0.46%, `SZ3` 0.17%; on game shapes `CTRY` 0.25% and `POLICE` 0.46%.
  On `CTRY` 300 the dashes along a far road become longer, plainer strips (seen by eye at 8x).
- **GPU tests**: `modern_ground.rs` compares quads with stamps on thin strips near, far and reaching behind the eye, and under a later fill; with the quad draw disabled they fail.
- **Speed**: not timed; the plan leaves the verdict to the Radeon 610M.
- **Lives in**: [`research/render-perf/instanced-props.md`](../../../research/render-perf/instanced-props.md#8-the-cached-grounds-outlines-as-quads).

## 2026-12-30: ground quads end at their segments' ends (#3817)

- **Question**: does dropping the reach past each end, tried on [PR 3875](https://github.com/neilsh/stunt-reel/pull/3875) (`a175c05`), bring back the far road's marks on `CTRY` 300?
- **Change**: a ground quad no longer reaches `s / 2` pixels past its segment's ends, nor extrapolates depth there; instanced props are unchanged.
- **Stills**: the method and ticks of the entry above, same base `4889c48`, "after" being `eace240` plus this change; raw: [`ground-quads-stills.csv`](ground-quads-stills.csv), which replaces the figures above.
- **Result**: at most 0.253% of a still's pixels differ by more than 16 (`CTRY` 500); `CTRY` 300 0.216% (from 0.799%), `LOCATION` 0.084%, `SZ3` 0.042%, `POLICE` 0.032%; game shapes `POLICE` 0.063% and `CTRY` 0.033%.
  On `CTRY` 300 the far road's dark marks show again (seen by eye at 8x): [`images/ctry-300-ground-quads.png`](images/ctry-300-ground-quads.png), stamps left and quads right.
  On `CTRY` 500 some fine ticks on a sandy strip are still fainter than with stamps (seen by eye at 6x); no gap at a segment join was seen in that crop.
  `CTRY` 500, the still that differs most, stamps left and quads right: [`images/ctry-500-ground-quads.png`](images/ctry-500-ground-quads.png).
- **GPU tests**: a level segment's quad spans fewer columns than its stamps.
- **Speed**: not timed.
- **Verdict**: adopted.
- **Lives in**: [`research/render-perf/instanced-props.md`](../../../research/render-perf/instanced-props.md#8-the-cached-grounds-outlines-as-quads).

## 2026-12-30: ground quads timed on a Radeon 610M (#3817)

- **Question**: does the `POLICE` main pass fall by more than the runs' spread?
- **Method**: web player, `origin/main` `4889c48` against `2e0efa66`, Chrome 159.0.8154.113, mains power, Modern, Standard, open models, paused, 1280x960, 5 rounds alternating the two builds.
  Chrome, T3 Code and Steam were also open.
  An earlier 5 rounds that overlapped another GPU benchmark were discarded.
  The tick paused on, the frame limit and how the two times were read were not recorded here.
- **Raw**: [`ground-quads-610m.csv`](ground-quads-610m.csv).
- **Result**, medians in ms: `POLICE` main pass 30.99 to 29.44 (−5.0%), frame 56.10 to 54.32; `LOCATION` main pass 22.57 to 21.95, frame 60.99 to 61.00.
  The `POLICE` main pass was 4.6 to 5.1% shorter in every round.
  Over all 5 rounds the 1.55 ms median drop is just under main's 1.57 ms spread; over rounds 2 to 5, without the round that ran slow for both builds, each build spreads 0.09 ms.
- **Verdict**: adopted: every paired `POLICE` round is faster, though the all-rounds spread reading is marginally short.
- **Lives in**: [`research/render-perf/instanced-props.md`](../../../research/render-perf/instanced-props.md#8-the-cached-grounds-outlines-as-quads).
