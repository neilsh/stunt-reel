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
The final all-film open-model score did not finish: a first attempt was stopped early, and a second wrote no aggregate after loading 487 of the 529 films in about 2h18m.
Neither issue #2525's plan nor the recipe how-to lists it as a requirement.
The seven final review PNGs (the exact-ID sheet, orthographic sheet and five film stills) were attached to the project thread.
The final Opus blind grade is B−: all 17 rows read as the right vessel type, with no design blocker.
Its highest-priority finding (the speedboat read too much like a ferry) led to removing its bow rails, sharpening its wedge bow and changing the windscreen to the project blue swatch.
The 0x413B passenger ship was simplified to one low passenger deck with a single glazing band after Sol confirmed that a compact cruise ship is a plausible interpretation.

The scoped Rust test passed: 360 tests, 2 ignored, and 4 doc tests.
`mise run wasm-player` and `mise run open-model-budget -- --wasm` passed after rebuilding the local WASM player.
The final local budget measured 1,420,872 archive bytes, 8,263,033 placed triangles, 402 ms native fit, 393.5 ms WASM fit and 154,337,280 bytes of WASM heap.
The budget command had no main figures to compare, so these are measurements rather than a gate verdict.
The full `mise run check` passed all Rust steps, including the GPU shard run (seven adapter-dependent tests skipped), but failed four Windows Python tests: `tasklist` timed out, a Prek check timed out, and two worktree-layout tests found the untrusted local `mise.local.toml` in this T3 checkout.
The final full-gate run had 5,133 Python tests pass and 5 skip.
The PR remains draft while a clean local Python gate and per-id `ok` or `Waived:` grades remain open.
