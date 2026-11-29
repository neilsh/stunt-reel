---
title: "Give the modern look procedural surface detail"
started: 2026-11-29
issue: 1191
outcome: ""
---

# Give the modern look procedural surface detail

[#1191](https://github.com/neilsh/stunt-reel/issues/1191) asks for procedural surface detail on the modern look; the plan is the issue's `## Tentative plan` comment, approved as written on 2026-11-28.
This is its step 1: the draft details behind `--detail` and the comparison pictures the owner signs off on, before tests or docs.

[`images/detail-comparison-ctry.png`](images/detail-comparison-ctry.png) and [`images/detail-comparison-intro.png`](images/detail-comparison-intro.png) are six stills, three rows each, rendered with `-o --software-only` on lavapipe at 640x400.
CTRY ticks 300, 700 and 1100 are #1189's ticks; INTRO ticks 2850, 3300 and 3400 are the ones with open water (the lower left of 3300 and 3400, the right of 2850).
Each row has four columns:

1. `--look modern`;
2. `--look modern --detail`: ground grain (detail 1) and ocean ripples and sparkle (detail 2);
3. the same at double amplitude;
4. details 1 and 2 plus facade bands (detail 3).

The draft reads `STUNT_DETAIL_DRAFT=<scale>[,bands]` in `ModernUniform::with_effects` for columns 3 and 4, which step 2 removes with whatever the owner turns down.

What the pictures show:

- The grain is visible on CTRY's grass at both amplitudes and weaker on the darker ground of tick 1100; it fades out toward the horizon.
- The ocean ripple is faint at these views, where the water is far or small, and no frame has the sun's reflection in view, so no sparkle shows.
- The facade bands show nothing at these ticks: no frame has a large wall-like prop, and they cannot tell a building from a cliff or a tree.
