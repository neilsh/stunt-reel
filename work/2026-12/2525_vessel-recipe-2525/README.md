---
title: "vessel-recipe-2525"
started: 2026-12-21
issue: 2525
outcome: ""
---

# Vessel recipe

## Question

Can the 17 boat and ship shapes use one procedural recipe while keeping each vessel's recognizable silhouette and details?

## Method

I chose each kind, paint, trim and optional feature by eye from the original shape's top, side and front views, then checked the model against catalogued film frames.
Each row uses its shape id as the deterministic seed.
No face or vertex dumps, coordinates or colours were read from game geometry.

The visual corrections followed Neil's direction: 0x3E25 is a frigate rather than a submarine; the carrier flight deck matches the game asset's height; 0x4141 is a two-mast brigantine with corrected sail shapes; and 0x413B is a passenger liner.

## Current handoff

All 17 recipe rows and the replacement views are in the current PR diff.
The exact comparison sheets are `build/scratch/vessel-exact/ids.png` and `build/scratch/vessel-exact/ids-views.png`.
The fixed five-film stills are in `build/scratch/vessel-stills/`.
The all-film open-model score is still running.
The final blind grade must use the final PR head and an Opus grader, per the render-parity evidence rule.

The full local quality gate is running after the provenance documentation update.
The PR remains draft until the score, budget note and blind-grade evidence are complete.
