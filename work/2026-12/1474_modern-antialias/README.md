---
title: "The modern look has jagged edges at 2x and 4x"
started: 2026-12-01
issue: 1474
outcome: "`--look modern` smooths polygon edges by default with an FXAA 3.11 post pass (quality preset 12, Rec. 709 luma) over the finished colour, adding about 20% to a lavapipe frame's `loop` (+22% at 1280x960, +18% at 320x240); `--no-antialias` turns it off and other looks refuse it; planes, bars and credits untouched; the post chain is the one #1479 extends."
---

# The modern look has jagged edges at 2x and 4x

[#1474](https://github.com/neilsh/stunt-reel/issues/1474) asks for an FXAA-style post pass on the modern look, on by default with a flag to turn it off; the plan is the issue's `## Tentative plan` comment.
The pass is `renderer/post.rs` and `shaders/post.wgsl`: the scene pass draws into a scene texture, and one full-screen pass writes the page from it, FXAA 3.11 quality preset 12 at the published defaults over Rec. 709 luma.
It is built only for `--look modern` with `ModernEffects::antialias` on, so every other page takes the code path it took before; `--no-antialias` turns it off.
[#1479](https://github.com/neilsh/stunt-reel/issues/1479)'s bloom extends the same `PostChain`.

## Pictures

[`images/ctry-300-700-1100-antialias-comparison.png`](images/ctry-300-700-1100-antialias-comparison.png) is `CTRY.FLM`, rendered with `--look modern --headless --software-only --tick-range T..=T -o` on lavapipe from the branch's tree, `--no-antialias` on the left and the default (FXAA) on the right:

- ticks 300, 700 and 1100 at 640x480, whole frames;
- tick 700 at 640x480 with `--detail`, and with `--grade --vignette`;
- ticks 300, 700 and 1100 at 1280x960, a 4x crop of the 80x60 window where FXAA changed the most pixels (picked by the script, not by hand: each lands on a distant field or farm edge), with the share of the page's pixels it changed (1.3%, 1.7%, 1.4%);
- tick 700 at 1280x960, a 2x crop of the aircraft.

The modern look keeps the Mode 13h pixel snapping (vertices on the 320x200 raster), so at 4x an edge is a stair of steps several pixels long; FXAA softens each step's corner rather than making the edge straight.
The `--detail` pair is there to judge whether the grain softens.

## Cost

`--report-timing`'s `loop` on `CTRY.FLM` tick 700, `--look modern --headless --software-only -o`, release build, lavapipe in a cloud session, three runs each (median, in ms):

| Page | `--no-antialias` | default (FXAA) | Added |
|---|---|---|---|
| 1280x960 | 166.0 | 202.8 | 22% |
| 320x240 | 55.7 | 65.6 | 18% |

The runs are single frames and spread by up to 28 ms (the 1280x960 FXAA runs span 188 to 216 ms), so this is a smoke figure ([Time a headless render](../../../docs/howto/time-a-headless-render.md)) on a CPU rasteriser, not a GPU figure; it is under the plan's 30% cut-off, and preset 10 was not tried.

## Off is the old page

`--no-antialias` pages equal the parent commit's (`ad98288`, built in release) byte for byte on `CTRY.FLM` tick 700, compared with `cmp` on the written PNGs: `--look modern` at 640x480, and `--look modern --grade --vignette --detail` at 1280x960.
The Mode 13h and diagnostic looks at 640x480 matched too.
