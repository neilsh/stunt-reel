# Journal: a wing decal leaks through the fuselage on INTRO 2410

## 2026-12-03: the dots are a wing decal, let through by the slope bias

- **Question**: which primitive draws the dotted black line on the biplane's fuselage at `intro` 2410 (columns about 100 to 124, rows 62 to 72), and why `PLAYONE` does not show it ([#1689](https://github.com/neilsh/stunt-reel/issues/1689)).
- **Method**: `mise run frame -- --film intro --ticks 2410 --crop 54,43,200,100 --software-only` on the canonical lavapipe, `main` `e2c1eb1`, then the index plane of each render store read over columns 98 to 126, rows 60 to 74:
  - the default render;
  - [`switches/DBG_FACE_ID.diff`](switches/DBG_FACE_ID.diff) (#1499's switch, rebased onto `GouraudPolygon::normals`), `DBG_VWEIGHT=face`, which paints each polygon its display-list ordinal plus one;
  - #1628's `DBG_NOOUTLINE.diff` (`work/2026-12/1628_flat-face-trace/switches/`) with the shader constant at 1, which drops the outline quads;
  - a scratch switch that drops one polygon by shape and ordinal (`MODEL_7F19.SOD`, `MODEL_7F1A.SOD` and `MODEL_7F04.SOD` ordinal 10, the shapes in the film with 138 or more polygons);
  - [`switches/DBG_BS.diff`](switches/DBG_BS.diff), which reads the decal pass's constant (`DBG_BC`), slope scale (`DBG_BS`) and clamp (`DBG_BCL`) from the environment, at slope scales 2.0 (today's), 1.0, 0.5 and 0.
- **Result**:
  - Under the face-ordinal switch the dots take index 11, ordinal 10, over faces 26 and 24 (indices 27 and 25), so a polygon draws them, not a `ZLINETO` line, which keeps index 16 under that switch.
  - Without outline quads the same dots remain, as index 16 and as ordinal 10, so no outline quad draws them.
  - Dropping `MODEL_7F04.SOD` ordinal 10 removes every dot; dropping ordinal 10 of `0x7F19` or `0x7F1A` removes none.
    `0x7F04`'s ordinal 10 is a black coplanar decal (flags `0x81`, palette 16) on the middle wing's plane `y = 0.5072` of the Fokker DR.1 triplane (the three wings lie at `y` 0.742, 0.507 and 0.273), over the base face at ordinal 9, its inner edge at `x = -0.1367`, the fuselage's side.
    The faces it shows through, ordinals 24 and 26, are fuselage sides that come later in the list.
  - At slope scale 1.0 and 0.5 the box holds no index 16 off the wing; at 0 the wing's own edge moves too (one to three pixels a row along it).
  - So the decal pass's slope-scaled bias, two pixels of the decal's own depth gradient, pulls the wing decal in front of the nearer fuselage where the eye looks along the wing's plane, as [`render-model.md` § 3](../../../research/parity/drawing/render-model.md#3-where-we-imitate-the-painter) supposed ("Near surfaces", more at grazing angles).
    `PLAYONE` paints the fuselage sides after the decal, so they cover it.
- **Verdict**: cause found (`[Bounded Observation]`: one frame, one shape); the slope scale is swept in the next entry.
- **Lives in**: [`render-model.md` § 3](../../../research/parity/drawing/render-model.md#3-where-we-imitate-the-painter), "Near surfaces".

## 2026-12-03: sweep the decal slope scale

- **Question**: does a smaller slope scale in the `[I5]` decal pass's depth bias clear the leak at `intro` 2410 without losing decals elsewhere?
- **Track**: heuristic: no `PLAYONE` rule sets a depth bias; the painter has none.
- **Flags**, quoted before the sweep runs: `--var DBG_BS=2.0,1.5,1.0,0.5 --track heuristic --target intro:2380-2440 --topic decal-slope`.
- **Method**: `mise run sweep -- --var DBG_BS=2.0,1.5,1.0,0.5 --track heuristic --target intro:2380-2440 --record work/2026-12/1689_decal-slope-leak --topic decal-slope --images work/2026-12/1689_decal-slope-leak/images --crop 54,43,200,100 --jobs 4` with [`switches/DBG_BS.diff`](switches/DBG_BS.diff) on `main` `e2c1eb1`, canonical lavapipe (llvmpipe), all seven reference films.
  Figures: [`sweeps/decal-slope.toml`](sweeps/decal-slope.toml).
- **Result**:
  - `winner: none adopts (best DBG_BS=1.5: film means short of +0.002 each or +0.004 on one; target idx -0.0001, not above +0.010)`.
  - Every film's mean falls or holds as the slope scale falls, except `location`, which rises by at most 0.0004 (0.9505 to 0.9509 at 0.5); `ctry` falls most (0.9734 to 0.9725 at 0.5).
  - The target range holds 5 scored frames (2388, 2399, 2410, 2421, 2432).
    At 1.0 each one's index agreement falls, 2410's included (by 0.0002): the dots go, but the frame loses agreement elsewhere; the loss is not located.
    At 0.5 every target frame falls in index agreement and SSIM, the worst 2388 at -0.0029 SSIM.
  - Pictures of the best variant, 1.5 (capture, baseline, variant): [`images/intro-2388-decal-slope.png`](images/intro-2388-decal-slope.png), [`images/intro-2421-decal-slope.png`](images/intro-2421-decal-slope.png).
    At 2421 the edge-on wing and its decals, drawn as a thin dark line along the fuselage, lose pixels at the lower slope.
- **Verdict**: rejected; `DBG_BS` reverted.
  No tested global slope separates the leak at 2410 from what a lower slope costs; that the cost is decals losing to their own base where the eye looks along it is a `[Hypothesis]`, suggested by the edge-on wing at 2421.
- **Lives in**: [`render-model.md` § 3](../../../research/parity/drawing/render-model.md#3-where-we-imitate-the-painter), "Near surfaces", and its Ruled out.
