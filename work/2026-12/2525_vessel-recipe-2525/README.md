---
title: "vessel-recipe-2525"
started: 2026-12-21
issue: 2525
outcome: "The 17 vessel shapes draw from one `vessel` recipe; the final Opus blind grade passed all 17."
---

# Vessel recipe

## Question

Can the 17 boat and ship shapes use one procedural recipe while keeping each vessel's recognizable silhouette and details?

## Method

I chose each kind, paint, trim and optional feature by eye from the original shape's top, side and front views, then checked the model against catalogued film frames.
Each row's `seed` field repeats its shape id, but the recipe does not use the seed to make geometry.
The generated models are deterministic from their parameters and box size.
No face or vertex dumps, coordinates or colours were read from game geometry.

The visual corrections followed Neil's direction: 0x3E25 is a frigate rather than a submarine; the carrier flight deck matches the game asset's height; 0x4141 is a two-mast brigantine with corrected sail shapes; and 0x413B is a compact passenger ship.

## Grading

Blind sheets (`mise run blind-sheet -- draw --tile 160`) over all 17 ids, each round a fresh Opus `sheet-grader`:

- Round 1 (at `f319fbe` merged with `main`): 15 ok, 0x413E `wrong-look` (no paddlewheel), 0x414D `too-close`.
- 0x413E gained a stern wheel and twin tall funnels; 0x414D became gaff-rigged with a bowsprit.
- Round 2: 16 ok, 0x3E26 `wrong-look` (read as a ferry).
- 0x3E26 gained a grey-green hull and a lower, darker bridge without portholes.
- Round 3: 17 ok.
- Round 4, after the PR review fixes below (at `27a3fa2`): 17 ok.
- Round 5, after a test-only change: 16 ok, 0x4141 `too-close`, though it drew as in rounds 1 to 4.
- Neil asked to vary the brigantine and set full sail; 0x4141 gained a wooden hull with gunports, a red sterncastle, pennants and more canvas.
- Round 6: 17 ok.
- Neil's go on the rows is recorded on [#2525](https://github.com/neilsh/stunt-reel/issues/2525#issuecomment-7932047690).

## Result

The full `mise run check` passed 11 of 11 steps in a cloud container on 2026-12-22, including the Python tests that had failed on Windows.
An all-corpus `open-model-score` run did not finish on Windows (487 of 529 films loaded in about 2h18m), and neither the plan nor the recipe how-to asks for it.
At `7976029`, against `main` at `8ef61d8` in the same container, the base zip was 3.3% smaller, placed island triangles were unchanged and the native and wasm fit timings overlapped.
The PR's review then found the warship's helideck and the submarine's dive planes hidden inside their hulls, and the rowboat's well z-fighting; all three were fixed.
