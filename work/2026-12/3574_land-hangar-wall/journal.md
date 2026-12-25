# Journal

## 2026-12-25: the classic look settles the pair

- **Question**: does drawing the winner of each clear tied pair first give the wall `PLAYONE` shows, without costing any film?
- **Method**: evidence track, on the rule `PLAYONE.EXE` runs for `SP_XPLANE` and `SP_ZPLANE` (handlers at `0x1EF2` and `0x1EF6`).
  The pair's two hangars part at node `0x75C6`, an `SP_ZPLANE` at `z = 6846`.
  Seven reference films scored on lavapipe (LLVM 20.1.2) in a cloud container, `main` at `3bf9496` against commit `6735f4f`.
- **Result**: only `land` differs: 262 of 1,122 ticks, at most 250 pixels.
  LAND mean SSIM 0.9746 to 0.9750; the other six films are identical.
  `mise run judge -- --track evidence` adopts, with no frame down by more than 0.005.
  LAND 309, original, ours before and ours after:

  ![LAND tick 309: original, before, after](images/land-309-hangar-wall.png)

  The same wall, enlarged:

  ![LAND tick 309 crop](images/land-309-hangar-wall-crop.png)

  Modern-look stills of LAND 302 and 408 are byte-identical to `main`.
  `renderer_open`, two sets of three interleaved runs: LOCATION about 0.55 s on `main` and 0.6 s on the branch, INTRO no slower (noisy).
  With the reorder switched off, the GPU test `tied_props_show_the_visible_one_from_every_eye` fails in the classic look.
- **Not checked**: community films, whose captures this container does not hold.
  A winner drawn after a placed sprite while its loser is in the main draw is in another list, so that pair stays tied.
- **Verdict**: adopted (evidence track).
- **Lives in**: [`render-model.md`](../../../research/parity/drawing/render-model.md), `[I5]` in [`SPEC.md`](../../../docs/SPEC.md).
