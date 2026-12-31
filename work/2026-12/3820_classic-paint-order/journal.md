# Journal

## 2026-12-31: the grey surface is a cloud disc PLAYONE drops

- **Question**: why does a cloud actor (`0x3F0F`, `windstrm-twiste2`, ticks 1211, 3246, 3610) cover the trees and smoke the capture shows in front of it?
- **Method**: on `eb7ff37`, lavapipe.
  `mise run exe:scene -- walk TWISTE2.FLM --tick 3246 --slot 36`; renders with the cloud actor moved first or removed from the paint order (a temporary edit, not committed); `mise run debug-x` on the unpatched build with breakpoints at `0x1A90` (queue), `0x1F17` (plane split), `0x1C00` (actor draw), `0x234B` (world object) and `0x1E82` (walk start), capturing the slot record and pending entry; `stuntreel sod-trace` on the shape.
  Pixel figures are the share of the view's pixels whose channels are all within 8 of the capture's.
- **Result**: the slot's flags are `0x13`, without `SIF_MOVES`, so it is never probed; its words `+0x1C..+0x1F` read 0 at the plane split, so the collision-bucket cause of the tentative plan is ruled out.
  In the watched frame (walk started at film tick 3173 to 3177, the same static cloud) `PLAYONE` draws the cloud actor's entry last, over the trees, as our walk orders it.
  So the order is right and the cloud's own pixels differ: the shape is one polygon and 40 `OP_PERFDISK` discs, and `0xA156` drops a disc whole when its rim reaches the eye plane, where our renderer drew the part in front.
  A second `debug-x` run watched it: breakpoints at `0x1C00` (entry words from `DS:SI`), `0xA040`, `0xA08E`, `0xA15A` (the eye-plane exit), `0xA15D` (its pass) and `0x1E82`, armed at film tick 3150, stopped at 3300.
  The draw whose entry holds slot `0x45E2` (the cloud `0x3F0F`, view depth negative) enters `0xA08E` 22 times in every frame from tick 3191 to 3296: 4 reach `0xA15D`, 1 `0xA15A`, and the other 17 return before them, which between `0xA08E` and `0xA156` only the centre-depth cut at `0xA09A` does (`mise run re-tool -- disasm 0xA08E 0xA160`).
  The other cloud (`0x3F12`, slot `0x452E`) enters 17 times: 6 pass, 3 leave at `0xA156`.
  With that skip in the vertex shader, ticks 1211, 3246 and 3610 go from 0.6443, 0.4755 and 0.2754 to 0.9480, 0.9167 and 0.7679.
  Over 83 sampled ticks of the film the mean goes from 0.9064 to 0.9613, 24 ticks better by more than 0.001 and none worse; 81 ticks of `boz-city` and 83 of `collage5-col5-8` do not change, and one of 81 ticks of `egalloc-egalloc4` improves.
  `mise run parity -- --software-only`: all seven reference films' SSIM and IoU equal the lavapipe expected figures to 1e-7.
  The sampled figures come from `film_audit.render` with `main`'s binary and the fix's in turn; the script was not kept.
  The tick 1211, 3246 and 3610 figures are renders of those three frames by the same two builds.
- **Verdict**: adopted, on `PLAYONE`'s rule and the community-film frames; the reference films do not move.
- **Lives in**: [`sod-vm-perfdisk.md`](../../../research/playone-exe/sod-vm-perfdisk.md#the-renderers-disc-pixels).

![windstrm-twiste2 tick 1211: the original, main at eb7ff37, the fix](images/windstrm-twiste2-1211-cloud-disc-eye-plane.png)

![windstrm-twiste2 tick 3610: the original, main at eb7ff37, the fix](images/windstrm-twiste2-3610-cloud-disc-eye-plane.png)
