---
summary: "Instanced props in the modern look (#3139, #3150, #3655): faster dense frames on an RTX 4070; small copies unoutlined save 47-65% frame time on lavapipe."
---
# Render Perf: Instanced Props in the Modern Look

* **Scope**: the modern look's instanced draws of repeated props (`crates/stunt-render/src/world_instances.rs`, [ADR 0060](../../docs/adr/0060-the-static-world-is-streamed-each-frame-not-uploaded.md)) against streaming every prop: timed on `SZ3` with open models, with Mode 13h stores also compared on `CTRY` and `LOCATION` without them; section 6 also covers the streamed ground's outlines, section 7 the shading of the world's outlines, and section 8 the cached ground's outlines.
* **Evidence tier**: `[Bounded Observation]`: sections 1 to 3 time one film, on one laptop GPU and one cloud container; sections 4 and 5 add short runs of other films on lavapipe, sections 5 and 6 runs of `POLICE` on a second laptop GPU, section 7 `POLICE` and `LOCATION` on that one, and section 8 lavapipe stills and a Radeon 610M timing.

## 1. Frame time in Chrome on the GPU

Chrome 159, WebGPU, RTX 4070 Laptop GPU, vsync off, modern look, quality Standard; mean ms a frame over ticks T+1 to T+100, median of 3 rounds, main `084cb9a42` → instanced `5079240cc`.

| Tick T | 1280x960 | 569x427 |
|---|---|---|
| 100 | 30.86 → 19.86 | 30.56 → 8.29 |
| 3500 | 130.13 → 12.35 | 128.12 → 6.46 |
| 8600 | 152.73 → 26.98 | 150.45 → 16.35 |
| 4300 (nothing instanced) | 1.77 → 1.73 | 1.81 → 1.60 |

Main `084cb9a42` has open-model commits the instanced build lacks; the merge base `acdf4c942` timed within 2% of main on the dense spans, and 0.15 ms apart on tick 4300.
_Source: [the timing method and p95 figures](https://github.com/neilsh/stunt-reel/pull/3144#issuecomment-7985173217)._

## 2. Memory and pages on lavapipe

Headless `stuntreel` on canonical lavapipe, main `acdf4c94` against `f4ec8f55`, one run of each row.
The table is `SZ3` in the modern look at detail 32 with `--force-open-models`.

| Tick, size (pages) | Peak RSS MiB | Pages that differ |
|---|---|---|
| 100, 320x200 (10) | 1602 → 1450 | 2 (8 pixels) |
| 3500, 320x200 (10) | 2176 → 1434 | 0 |
| 8600, 320x200 (6) | 2798 → 1497 | 6 (108 pixels) |
| 4300, 320x200 (10) | 1260 → 1293 | 0 |
| 100, 1280x720 (3) | 1833 → 1653 | 3 (29 pixels) |
| 3500, 1280x720 (3) | 2917 → 1531 | 0 |

The differing pixels are inferred to be equal-depth ties; they were not traced.
Mode 13h render stores were byte-identical on `SZ3` ticks 100 and 8600 (10 each) and on `CTRY` and `LOCATION` ticks 100 to 400 without open models.
_Source: [PR 3144](https://github.com/neilsh/stunt-reel/pull/3144)._

## 3. With sun shadows

With `--sun-shadows` ([#3150](https://github.com/neilsh/stunt-reel/issues/3150)) each sun map draws the instanced copies whose box touches it.
`SZ3`, modern look at detail 32 with `--force-open-models`, headless on canonical lavapipe, main `9a85867e` against the #3150 change.

Chrome 159, WebGPU, RTX 4070 Laptop GPU, `?quality=high` (which also turns clouds on in both builds), mean ms a frame over ticks T+1 to T+100, median of 3 rounds, main `9a85867e` → #3150 `e57ac753`; method as in section 1.

| Tick T | 1280x960 | 569x427 |
|---|---|---|
| 100 | 31.55 → 8.59 | 31.63 → 8.52 |
| 660 | 37.73 → 16.23 | 38.04 → 15.88 |
| 1860 | 30.00 → 3.94 | 29.77 → 3.69 |
| 2500 | 27.95 → 6.79 | 27.98 → 6.53 |
| 3500 (no maps) | 45.95 → 6.72 | 45.96 → 6.45 |
| 8600 (no maps) | 161.12 → 31.65 | 151.16 → 16.43 |
| 1260 (light) | 5.31 → 3.51 | 5.22 → 2.77 |
| 2160 (light) | 6.83 → 5.64 | 5.74 → 6.74 |
| 4300 (nothing instanced) | 1.70 → 1.59 | 1.55 → 1.60 |

Tick 2160 missed the plan's bar of at most 0.2 ms slower, and a repeat read 5.95 → 6.68 at 1280x960 and 5.90 → 6.04 at 569x427 (median of rounds).
Both builds read near 5.7 ms in some rounds and near 6.8 ms in others, so this is inferred to be run-to-run variation; no run of main against itself tested that.
The native loop read 5.68 → 5.66 ms at 320x200 and 21.49 → 21.40 ms at 1280x720 on that span.
The owner accepted the miss and chose to merge (2026-12-23).
_Source: [the GPU timing on PR 3172](https://github.com/neilsh/stunt-reel/pull/3172#issuecomment-7991276141), with the p95 figures and the native table._


* All three sun maps hashed the same as a build that streams every prop, on ticks 100, 660, 1860, 2460 and 2500 at 320x200, 100, 660 and 2460 at 1280x720, and 3500 and 8600 at 320x200 under `--sun dawn`.
* The film's sun is too low to cast on ticks 3500, 4300 and 8600, where no map is drawn.
* Mode 13h render stores were byte-identical on `SZ3` ticks 100 to 109 and 8600 to 8609, and on `CTRY` and `LOCATION` every 20th tick from 100 to 400 without open models.

Counts of one frame each at 320x200; MB is bytes streamed that frame, streaming every prop → #3150, and each map column is near / middle / far.

| Tick | Streamed MB | Instances | Instanced triangles | Copies cast per map | Triangles cast per map |
|---|---|--:|--:|---|---|
| 100 | 54.5 → 7.1 | 2756 | 197371 | 5 / 52 / 473 | 340 / 4050 / 34693 |
| 660 | 55.3 → 14.9 | 6957 | 168390 | 6 / 57 / 723 | 490 / 4514 / 22603 |
| 1860 | 55.3 → 1.5 | 2051 | 224222 | 5 / 37 / 47 | 620 / 7204 / 9002 |
| 2460 | 305.5 → 20.6 | 13900 | 1187421 | 4 / 26 / 683 | 1230 / 5548 / 124738 |
| 2500 | 51.7 → 7.7 | 1415 | 183543 | 1 / 16 / 42 | 110 / 3860 / 7808 |
| 3500 | 87.7 → 6.3 | 3053 | 339414 | no maps; dawn 4 / 29 / 41 | no maps; dawn 500 / 16086 / 17248 |
| 8600 | 307.4 → 13.1 | 10144 | 1226191 | no maps; dawn 0 / 26 / 611 | no maps; dawn 0 / 5124 / 124074 |
| 4300 | 0.03 → 0.03 | 0 | 0 | none | none |

| Tick (10 frames, 320x200) | Peak RSS MiB, main → #3150 |
|---|---|
| 100 | 1575 → 1405 |
| 2460 | 2782 → 1495 |
| 3500 | 1813 → 1440 |
| 4300 (nothing instanced) | 1315 → 1316 |

| Size | Pages compared | Ticks whose pages differ | Pixels, at most |
|---|---|---|---|
| 320x200, film's sun | 24 | 2460, 8600 | 32 |
| 1280x720, film's sun | 5 | 100, 660, 2460, 8600 | 286 |
| 320x200, `--sun dawn` | 2 | 8600 | 29 |

The same ticks differ between the instanced and streamed draws without sun shadows.
With the maps equal, the differences come from the main pass; they are inferred to be equal-depth ties and were not traced.
Some differing pixels with shadows are not among those without them.

## 4. Outlines of small copies

A copy draws no outlines when its box's sphere projects to a radius, down the picture, under one Mode 13h column ([#3655](https://github.com/neilsh/stunt-reel/issues/3655), [the rule](../../docs/modern-look.md#geometry)).
Headless `stuntreel` on lavapipe in a cloud container, modern look, `--scenery-detail 32`, `--software-only`, 1280x960, main `a3af77bb` against the #3655 change.
Frame time is the timing loop's total over its frames, median of 3 alternated rounds.
A changed pixel differs by more than 16 in some channel; the share is the mean over the stills.

| Film | Ticks | ms a frame | changed pixels |
|---|---|--:|--:|
| POLICE | 0, 50, 100, 150, 200, 250, 300, 350, 400, 475 | 1213 → 425 | 0.037% |
| LOCATION | 300, 900, 1500, 2100, 2894, 3300, 3700, 3900, 4500, 5100 | 1112 → 585 | 0.096% |
| BALLOON | 100, 300, 500, 800, 1100 | 967 → 478 | 0.772% |

The most changed still of each film had 0.131%, 0.656% and 1.465%.
Mode 13h stores of POLICE and LOCATION ticks 200 to 500, and diagnostic stills (POLICE and LOCATION ticks 300, 900 and 1500, BALLOON 300 and 900), were byte-identical.
No GPU has been timed.

## 5. An outline segment as one quad

A shared mesh's outline segment draws as one quad covering what `edge_brush`'s stamps of it cover ([#3600](https://github.com/neilsh/stunt-reel/issues/3600), `instanced_edge` in `mode13h.wgsl`).
Each stamp ran the full outline shader, and a 1280x960 page takes eight stamps a segment.
An end behind the near plane is pulled up to it, and each end's depth carries on along the segment over the half stamp past it; without that the far of two tied props showed through in a GPU test.

Headless `stuntreel` on lavapipe in a cloud container, modern look, `--software-only`, 1280x960, main `a2541c8` against the change, median of 3 alternated rounds.

| ms a frame | POLICE | LOCATION | BALLOON |
|---|---|---|---|
| our open shapes on the kit island | 455 → 315 | 285 → 204 | 121 → 115 |
| the game's shapes | 380 → 363 | 157 → 162 | 82 → 75 |

The game-shape changes, and BALLOON's on the open shapes, are within the rounds' spread of up to 15%.
The segments are a storage buffer of 40 MB on the open-shape world and 5 MB on the game-shape world.
At most 0.43% of an open-shape still's pixels and 1.7% of a POLICE or LOCATION game-shape still's changed by more than 16 in some channel.
In the web player on `POLICE` at 1280x960, two runs each, the quads took a Radeon 610M frame from 73.5 and 74.1 ms to 68.4 and 69.2 ms; on an RTX 4070 the frame-time difference was within the runs' spread ([figures](https://github.com/neilsh/stunt-reel/issues/3600#issuecomment-8113916787)).
Outlines of the streamed ground and world still stamp; those of the ground kept on the device are quads too (section 8).
_Source: [cheaper outlines in software rendering](../../work/2026-12/3600_quad-outlines/journal.md#2026-12-27-cheaper-outlines-in-software-rendering)._

## 6. The ground outlines' depth draw

The modern look draws the ground outlines once more for depth alone, before any ground fill ([#3705](https://github.com/neilsh/stunt-reel/issues/3705)).
Masking the colour targets did not spare the pixel shader's cost there: moving that draw from the full outline shader to the discard-only one took the web player's `POLICE` frame on a Radeon 610M from 78 to 66 ms, and its main pass from 52 to 44 ms ([PR 3773](https://github.com/neilsh/stunt-reel/pull/3773)).
The draw still costs about 3 ms there.
The cel ink's depth draw, which has no colour target, runs the discard-only shader too ([#3816](https://github.com/neilsh/stunt-reel/issues/3816)); it is not timed.
9 stills each of `POLICE` and `CTRY` (modern look, open shapes, 1280x960, lavapipe) are byte-identical without and with it.
_Source: [the ground outlines' depth draw](../../work/2026-12/3600_quad-outlines/journal.md#2026-12-28-the-ground-outlines-depth-draw), [the cel ink's depth draw](../../work/2026-12/3600_quad-outlines/journal.md#2026-12-28-the-cel-inks-depth-draw-3816)._

## 7. Outlines lit at their corners

The modern look lights the world's outlines, except decals', in the vertex shader, and their fragments only discard, fog and finish ([#3818](https://github.com/neilsh/stunt-reel/issues/3818), `lit_edge` in `mode13h.wgsl`).
On a Radeon 610M in the web player this took the `POLICE` frame from 71.0 to 49.0 ms and the `LOCATION` frame from 77.7 to 50.5 ms; keeping the fragment shader and leaving out of it only what an outline never takes saved 10% on both, and was not kept.
Those figures are of the variant before it gained water's sky reflection, on `ad45069`.
Over 49 stills of the landed change (modern look, lavapipe, 1280x960) at most 0.166% of a still's pixels differ from the per-pixel outlines by more than 16.
_Source: [outline lighting in the vertex stage](../../work/2026-12/3600_quad-outlines/journal.md#2026-12-28-outline-lighting-in-the-vertex-stage-3818)._

## 8. The cached ground's outlines as quads

In the modern look, ground drawn from the ground cache ([#3745](https://github.com/neilsh/stunt-reel/issues/3745)) draws each outline segment as one quad, colour and depth, pulling its two ends from the cache's buffers ([#3817](https://github.com/neilsh/stunt-reel/issues/3817), `ground_edge` in `mode13h.wgsl`).
Ground that goes on the stream keeps the stamps.
The quads are `s` pixels thick like the stamps' line but end at their segment's ends, so each end stops short of where the stamps reach.
Reaching half a width past each end with depth run on to match, as the props' quads do, showed the dark marks along a far road on `CTRY` tick 300 as longer, plainer strips; without the reach they show again (seen by eye; why was not isolated).
On `CTRY` tick 500 some fine ticks are still fainter than with stamps.
The stamps drew every segment once per stamp, so where segments overlap, the picture follows the order of the stamps; a quad follows the order of the segments.
Over 47 stills of `POLICE`, `CTRY`, `LOCATION` and `SZ3` (modern look, 1280x960, lavapipe) at most 0.25% of a still's pixels differ by more than 16: 36 stills on open shapes, and 11 of `CTRY` and `POLICE` on game shapes, where the most is 0.06%.
On a Radeon 610M in the web player at 1280x960, the median `POLICE` main pass fell from 30.99 to 29.44 ms and the frame from 56.10 to 54.32 ms (5 alternating rounds); the `LOCATION` main pass fell from 22.57 to 21.95 ms, and its median frame did not change.
The `POLICE` main pass fell by 1.41 to 1.57 ms in each round; over all 5 rounds main's own spread is 1.57 ms, because the first ran slow for both builds, and over rounds 2 to 5 it is 0.09 ms.
_Source: [ground outlines as one quad](../../work/2026-12/3600_quad-outlines/journal.md#2026-12-29-ground-outlines-as-one-quad-3817), [ground quads end at their segments' ends](../../work/2026-12/3600_quad-outlines/journal.md#2026-12-30-ground-quads-end-at-their-segments-ends-3817), [the 610M timing](../../work/2026-12/3600_quad-outlines/journal.md#2026-12-30-ground-quads-timed-on-a-radeon-610m-3817)._

## Ruled out

### Cheaper outlines that keep the stamps, or drop them

On lavapipe, dropping a to-be-discarded outline in the vertex shader saved at most 23% and testing the width before lighting at most 14%, against the quad's 28% and 24% on the open shapes of POLICE and LOCATION in the same runs, with `cull` and the quad level on LOCATION; widening dark pixels in a post pass instead of drawing outlines saved up to 60% but changed up to 2.4% of pixels; these runs compared against the quad before its near-eye clamp and depth extrapolation.
_Source: [cheaper outlines in software rendering](../../work/2026-12/3600_quad-outlines/journal.md#2026-12-27-cheaper-outlines-in-software-rendering)._

### Sizing the cut by screen area

Cuts by the area of the box's screen rectangle, or by a quarter of its surface area over its squared distance, traded speed for picture about as the sphere did in a lavapipe trial of the same films; the rectangle may be slightly ahead on LOCATION; the threshold matters far more than the measure, so the sphere was kept ([figures](https://github.com/neilsh/stunt-reel/issues/3655#issuecomment-8084654324)).

### A fog cull of far nodes

Planned on [#3105](https://github.com/neilsh/stunt-reel/issues/3105#issuecomment-7986754154) and not built: an estimated, not GPU-timed, saving of at most about 1.3 ms a frame at 1280x720, on 6 of 89 frames.

The rule skipped a node when every point of its box is at least 8,000 m from the eye and the box's top is no higher than the sky's horizon line, testing in `VisibleWalk::walk`:

    let near = eye.clamp(bounds.min, bounds.max) - eye;
    near.length() >= ModernUniform::FOG_END
        && bounds.max.y - eye.y <= SKY_HORIZON_TAN * near.x.hypot(near.z)

`SKY_HORIZON_TAN` is 0.017857.
Since [#3796](https://github.com/neilsh/stunt-reel/issues/3796) an eye above 2,000 m sees past `FOG_END`, so the rule as written would skip nodes that show from up there; the figures here were taken with the fog ending at 8,000 m for every eye.
`GROUND_NODE` nodes and every group holding one have to stay: skipping ground changed up to 529 pixels.
It would be off with the atmosphere off, for an orthographic camera, and while the viewer swaps a placement.

What the cull changes, counted over 89 stills at 320x240, open models, `--scenery-detail 32`, at `f4ec8f55`:

| film | bytes streamed, instancing off | instances | instanced triangles | instanced triangles with #3077 | bytes still streamed |
|---|--:|--:|--:|--:|--:|
| SZ3 | -26.5% | -10.1% | -27.3% | -15.2% | -15.1% |
| LOCATION | -24.8% | -21.2% | -26.0% | -19.8% | -5.3% |
| INTRO | -17.3% | -6.5% | -18.8% | -8.0% | -0.1% |
| BACKSTAB | -37.5% | -19.5% | -39.0% | -21.2% | -14.2% |
| ACCIDENT | -9.2% | -23.3% | -9.1% | -7.9% | -13.0% |
| all | -24.6% | -17.5% | -25.5% | -15.5% | -11.6% |

9 of the 89 stills changed, by at most 164 pixels at the horizon; with prop outlines off none did.

## Open questions

* What the outline cut saves on a GPU.
* Whether outlines snapping on shows in a fast pass over forest: none was seen in clips of BALLOON ticks 800 to 1080 and LOCATION 3820 to 4120, where few trees cross the size.
* Why peak RSS read 33 MiB higher on tick 4300, where nothing is instanced (without sun shadows, `f4ec8f55`; with them on the #3150 change it did not rise).
* A far prop's outline covers pixels of the horizon row that are otherwise drawn too clear: `modern_surface_point` measures fog where the pixel's ray meets the facet's plane, which can be far nearer than the pixel's interpolated position.
  Reading the fog from the interpolated position stopped 6 of the 9 changed stills above from changing.
