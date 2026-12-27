---
summary: "Where a whole lavapipe frame goes by stage and by what is drawn (#3721): outlines are the largest thing drawn on POLICE and LOCATION; the geometry thread was busy 87% of POLICE's frame."
---
# Parity: Where a Lavapipe Frame Goes

* **Scope**: how the time of one software-rendered frame divides over lavapipe's stages and over what is drawn, in the modern look and Mode 13h.
  Which renderer changes cut render time is in [`lavapipe-render-time.md`](lavapipe-render-time.md), and what the world's draws cost in [`lavapipe-world-draws.md`](lavapipe-world-draws.md).
* **Sources**: `perf` samples and timed renders of `9ca0ae3` on a 4-vCPU cloud container, Mesa 25.2.8, the modern look at 1280x960 and Mode 13h at 320x200 (185 view rows).
  * **Evidence tier**: `[Bounded Observation]`; each figure holds for this tree, machine and span, and says nothing about a GPU.
* **Shapes**: the films were rendered without `--game`, so these are our open shapes on the kit island, as the web player draws them; with the game's shapes, skipping outlines saves much less.
  _Source: [cheaper outlines in software rendering](../../work/2026-12/3600_quad-outlines/journal.md#2026-12-27-cheaper-outlines-in-software-rendering)._
* **Spans**: `POLICE` `0..=475` (20 frames), `LOCATION` `3680..=3979` (24 frames in the modern look, 300 in Mode 13h), `BALLOON` `0..=299` (24 frames).

## 1. By stage

CPU milliseconds a frame, summed over threads, so a column adds up to more than its wall time.
The modern columns are the mean of two traced runs; Mode 13h is one.

| Stage | POLICE | LOCATION | BALLOON | Mode 13h LOCATION |
|---|---|---|---|---|
| **Wall time a frame** | **490** | **293** | **145** | **19** |
| Raster threads: pixel shaders, with texture sampling | 584 | 598 | 221 | 8.5 |
| Raster threads: coverage and fills | 155 | 107 | 32 | 3.1 |
| Geometry thread: line setup and binning | 166 | 67 | 24 | 1.7 |
| Geometry thread: vertex and setup shaders | 92 | 38 | 17 | 2.7 |
| Geometry thread: draw module | 66 | 25 | 8 | 1.0 |
| Geometry thread: triangle setup and binning | 49 | 22 | 7 | 1.1 |
| Geometry thread: libc and kernel | 40 | 23 | 19 | 7.1 |
| Geometry thread: other driver work | 16 | 9 | 9 | 0.8 |
| Main thread: our app and `wgpu` | 50 | 28 | 31 | 5.2 |
| Raster threads: sync and kernel | 14 | 7 | 7 | 0.4 |

The geometry thread is lavapipe's one queue thread, which runs vertex work, setup and binning.
In the modern look it was busy 87% of `POLICE`'s wall time, 63% of `LOCATION`'s and 58% of `BALLOON`'s.
The table leaves out ffmpeg's share, which took the video frames, and any thread that is neither lavapipe's nor the main one.
The main thread's Mode 13h figure includes writing the render store.

_Source: [the measurement](../../work/2026-12/3721_software-frame-breakdown/journal.md#2026-12-27-where-a-lavapipe-frame-goes-by-stage-and-by-what-is-drawn)._

## 2. By what is drawn

Change in wall time a frame, in the modern look, when one kind of drawing is skipped, the mean of two untraced runs each.

| Skipped | POLICE | LOCATION | BALLOON |
|---|---|---|---|
| All outlines, decal outlines included | -65% | -50% | -26% |
| Prop and terrain outlines | -50% | -39% | -26% |
| Post passes | -10% | -13% | -29% |
| Decals, fill and outline | -12% | -13% | -8% |

The four baseline runs spread 450-552 ms on `POLICE`, 287-318 ms on `LOCATION` and 119-150 ms on `BALLOON`.
Both runs fell below the lowest baseline run for the outline rows on all three films, for `BALLOON`'s post passes and actor shapes (-19%), and for `LOCATION`'s decals; treat the last two as hints.
On `POLICE` and `LOCATION` outlines are the largest thing drawn; on `BALLOON` the post passes save about as much (-29% against -26%).
Mode 13h was not skipped.
A skip also uncovers what it hid, so the rows do not add up: without prop and terrain fills `LOCATION` ran 17% slower.

With every outline skipped (one traced run against the mean of two), CPU ms a frame went:

| | POLICE | LOCATION | BALLOON |
|---|---|---|---|
| Pixel shaders | 584 to 365 | 598 to 352 | 221 to 180 |
| Coverage and fills | 155 to 38 | 107 to 21 | 32 to 17 |
| Geometry thread | 428 to 101 | 184 to 53 | 84 to 31 |

These bound from above what cheaper outlines (#3600) could save.

_Source: [the measurement](../../work/2026-12/3721_software-frame-breakdown/journal.md#2026-12-27-where-a-lavapipe-frame-goes-by-stage-and-by-what-is-drawn)._
