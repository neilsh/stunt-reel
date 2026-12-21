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
Each row's `seed` field repeats its shape id, but the recipe does not use the seed to make geometry.
The generated models are deterministic from their parameters and box size.
No face or vertex dumps, coordinates or colours were read from game geometry.

The visual corrections followed Neil's direction: 0x3E25 is a frigate rather than a submarine; the carrier flight deck matches the game asset's height; 0x4141 is a two-mast brigantine with corrected sail shapes; and 0x413B is a passenger liner.

## Current handoff

All 17 procedural models and recipe rows are in the current PR diff.
The generated review sheets are local scratch artifacts, not PR files: `build/scratch/vessel-exact/ids.png` and `build/scratch/vessel-exact/ids-views.png`.
The fixed five-film stills are in `build/scratch/vessel-stills/`.
The all-film open-model score is still running.
The final blind grade must use the final PR head and an Opus grader, per the render-parity evidence rule.

The full local quality gate passed 11/11 steps after syncing with `main`.
The local budget measured 1,420,812 archive bytes, 8,263,033 placed triangles, 386.3 ms native fit, 360.4 ms wasm fit and 154,337,280 bytes of wasm heap.
The local budget command had no main figures to compare, so these are measurements rather than a gate verdict.
The PR remains draft until the score and blind-grade evidence are complete.
