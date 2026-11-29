---
title: "Give the modern look procedural surface detail"
started: 2026-11-29
issue: 1191
outcome: ""
---

# Give the modern look procedural surface detail

[#1191](https://github.com/neilsh/stunt-reel/issues/1191) asks for procedural surface detail on the modern look; the plan is the issue's `## Tentative plan` comment, approved as written on 2026-11-28.
Step 1 is the draft detail behind `--detail` and the comparison pictures the owner signs off on.
Steps 2 to 4 (settle the constants, tests, docs, and removing `STUNT_DETAIL_DRAFT`) land in the same pull request before it merges.

## Decisions

Owner sign-off on step 1 (2026-11-29):

- Detail 2 (ocean ripples and sparkle) is dropped.
  The modern look's ocean fragments are fogged in full, so a brightness change on the lit base never shows: on `LOCATION.FLM` tick 6500, 22 m over water, every layer-1 fragment probed has a fog mix of 1 with `length(eye_pos)` at or past 20 km.
  The cause is unconfirmed; the ocean's fog is [#1362](https://github.com/neilsh/stunt-reel/issues/1362).
  `INTRO.FLM` holds layer-1 pixels only at 500 m, in ticks 2800 to 3075 of a render sampled every 25 ticks, and they change by at most one level.
- Detail 3 (facade bands) is dropped: the bands cannot tell a building from a cliff, a tree or a parked plane, and on INTRO ticks 3300 and 3400 they skip the large STUNT and ISLAND letters and land on trees.
- Ground grain stays, at double the first amplitude as the default (`ModernUniform::DETAIL_SCALE` 2.0, up to 10% on green ground; the first draft's 5% is scale 1).

Their code and shader paths are removed.

## The grey slope fix

At double amplitude the grey mountain face at the top left of `CTRY.FLM` tick 700 looked speckled.
Two causes: the grain had a 1% floor on any colour, so grey ground took it, and it was applied to the lit base before the fog mix without regard to the fog, so far fogged ground took it too.
Now the amplitude is 5% times a greenness ramp (`smoothstep(0.04, 0.12, g - max(r, b))`) with no floor, times one minus the fog mix, so grey slopes, runways and roads and fogged ground stay clean.

[`images/ctry-700-mountain-face-detail-crop.png`](images/ctry-700-mountain-face-detail-crop.png) is the top-left 320x160 of the tick-700 render at 2x, before the fix and after, both at double amplitude: the face is clean after, the grass keeps its grain.

## Pictures

[`images/ctry-land-300-700-1100-0-detail-default.png`](images/ctry-land-300-700-1100-0-detail-default.png) is `CTRY.FLM` ticks 300, 700 and 1100 and `LAND.FLM` tick 0, each `--look modern` (left) and `--look modern --detail` (right) at the new default amplitude, rendered with `-o --software-only` on lavapipe at 640x400 from the tree of the commit that adds the file.
The grain shows on the grass, is weaker on the dark ground of CTRY tick 1100, and fades out toward the horizon.

The shimmer check is a moving clip of `LAND.FLM` ticks 0 to 200 (121 frames, 480x300, lavapipe), `--look modern` and `--look modern --detail`.
It is not committed: [`NOTICE.md`](../../../NOTICE.md#illustrative-comparison-images) allows no video in the repository.
It sits in the data root's `scratch/1191-land-clip/` as `land-0-200-modern.mp4` and `land-0-200-modern-detail.mp4`.
