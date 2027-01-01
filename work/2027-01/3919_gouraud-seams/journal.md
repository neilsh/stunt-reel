# Journal

## 2027-01-01: Gouraud T-junction corners and the shading of split faces

- **Question**: does closing Gouraud T-junction corners, with linearly interpolated shade and normal, remove the 11 pale dots on `twars-tw1-2` 10418, and what moves on the reference films?
- **Method**: `twars-tw1-2` 10418 and the ticks of the seven reference films and `collage4-elbarto` from [the #3893 entry](../../2026-12/3893_hairline-gaps/journal.md), rendered at 320x200 on lavapipe (`llvmpipe (LLVM 21.1.7, 256 bits)`, Mesa 25.2.8) with `--software-only` on a release build of this branch against a release build of `origin/main` `3cd8a7129` (`mise run build-at`).
  Modern stills (`--look modern`) and Mode 13h stores (`--look mode13h`) beside them; strong pixel means any channel differs by more than 24, any means it differs at all.
  `twars-tw1-2` also at 640x400 with `--no-antialias`, with `--no-cel` as the control.
  [`refs.txt`](refs.txt) lists the 61 reference-film and `collage4-elbarto` ticks; [`twars-tw1-2.txt`](twars-tw1-2.txt) records the `twars-tw1-2` 10418 measurements.
- **Result**: on `twars-tw1-2` 10418 the 11 pale pixels (`[215..233, 177..193, 156..171]`) along `(156, 72) -> (109, 129)` are gone at 320x200 (0 pale pixels; pixel `(156, 72)` changes from `[215, 177, 156]` to `[206, 25, 50]`) and at 640x400 (0 pale pixels against 43 before).
  Modern differs from `origin/main` on 1,423 pixels of the 320x200 frame (53 strong); the branch's 320x200 `--no-cel` render differs from its modern render on 24,576 pixels, and the 640x400 modern render from `origin/main` on 5,353 pixels (153 strong).
  Mode 13h stores are byte-identical on all 61 reference-film and `collage4-elbarto` frames and on `twars-tw1-2` 10418.
  14 of the 61 listed modern frames change strongly; the densest are `bomb` 2135 (208), `traintnl` 1057 (108), `collage4-elbarto` 2498 (100), `ctry` 199 (92) and `ctry` 386 (56).
  In each of the ten frames with the most strong changes, seen enlarged side by side, the changed pixels sit on polygon edges and seams with no new step or bump.
  A first cut that moved a smooth-shaded face's fan root from its first corner shifted shading over hundreds of pixels (`collage4-elbarto` 1002: 766 any; `intro` 2729: 233 any); keeping the original fan diagonals brought those to 39 and 17 any pixels, matching the other low-change frames.
- **Verdict**: adopted: it removes the dots, keeps Mode 13h byte-identical, and keeps the fan diagonals each split smooth-shaded face shaded along, with no shading shift seen in the inspected frames.
- **Lives in**: [`render-model.md` section 1](../../../research/parity/drawing/render-model.md#1-the-two-models).
