# Journal: a metric tolerance for the decal tie

## 2026-12-03: clamp and view-ray offset against today's slope bias

- **Question**: does bounding the `[I5]` decal tie in distance, rather than in depth-gradient units, clear `intro` 2410's leaked wing decal ([#1689's round](../1689_decal-slope-leak/journal.md)) without losing the decals the slope bias keeps at grazing angles (`intro` 2421)?
- **Track**: heuristic; `PLAYONE` has no depth bias.
- **Variants** ([`switches/DBG_DECAL.diff`](switches/DBG_DECAL.diff), on `main` `e977a74`):
  - `0`: today's bias, `constant: 2, slope_scale: 2.0, clamp: 0`.
  - `clamp`: today's with `clamp: 8e-6`, about 2 cm at 16 m under `0.1 m / w` (`dz = z^2 dd / 0.1`), 0.7 mm at 3 m and 80 m at 1 km.
  - `view1`, `view3`: no hardware bias; the decal pipeline and the parity look's (Mode 13h) shadow pipeline divide each vertex's clip `z` by `1 - f` (`f` = 0.001, 0.003), the depth of the same vertex `f` of its distance nearer along its own ray, so its pixel does not move.
- **Pre-check**: `mise run frame -- --film intro --ticks 2410,2421 --crop 54,43,200,100 --software-only --var DBG_DECAL=0,clamp,view1,view3`: by eye the dotted line at 2410 is gone in all three variants, and 2421's edge-on wing keeps its decal line.
- **Flags**, quoted before the sweep runs: `--var DBG_DECAL=0,clamp,view1,view3 --track heuristic --target intro:2380-2440 --target bomb:2652-2740 --topic decal-tolerance`.
- **Method**: `mise run sweep -- --var DBG_DECAL=0,clamp,view1,view3 --track heuristic --target intro:2380-2440 --target bomb:2652-2740 --record work/2026-12/1708_decal-tolerance --topic decal-tolerance --images work/2026-12/1708_decal-tolerance/images --crop 54,43,200,100 --jobs 4`, canonical lavapipe (llvmpipe), all seven reference films.
  Figures: [`sweeps/decal-tolerance.toml`](sweeps/decal-tolerance.toml).
- **Result**:
  - `winner: none adopts (best DBG_DECAL=view3: film means short of +0.002 each or +0.004 on one; target idx -0.0001, not above +0.010)`.
  - Film means against `0`: `view3` moves each by at most 0.0006 (`ctry` -0.0006, `traintnl` +0.0006); `clamp` drops `traintnl` 0.9619 to 0.9561 and has the worst frame of the three (-0.0767).
  - On the `intro` targets `view3` changes index agreement by under 0.0005 a frame, up at 2410 (+0.0002) and 2421 (+0.0004) and down at 2388, 2399 and 2432; `bomb`'s targets fall at 2708-2730 under all three variants. `clamp` lowers 2410's agreement (-0.0003) though the pre-check shows its dots gone by eye.
  - [`images/intro-2399-decal-tolerance.png`](images/intro-2399-decal-tolerance.png) (capture, `0`, `view3`) shows why: the dots go, but the wing decal now covers a run of pixels along the fuselage's top edge where the capture shows the fuselage.
    Near that seam the fuselage lies within the offset (about 5 cm at 16 m), so the decal wins there (`[Bounded Observation]`, one frame); a tolerance of any form would do the same wherever the gap is smaller than it (`[Hypothesis]`).
  - `view3` lists 7 frames down by more than 0.005, five on `location` (worst 3422, -0.0432); the cropped guard picture [`images/location-3422-decal-tolerance-guard.png`](images/location-3422-decal-tolerance-guard.png) does not show where it falls, so those are not attributed, nor is `clamp`'s `traintnl` loss.
- **Verdict**: rejected; `DBG_DECAL` reverted.
  The projected-decal test (a two-sided metric tolerance read from the depth buffer) is not run: it is expected to fail at the same seam for the same reason (`[Hypothesis]`), and the plan gated it on the offset failing through interpolation error, not through the leak.
  This is the second round with no adoption, so the loop stops; the next round needs ownership, not tolerance (README handoff).
- **Lives in**: [`render-model.md` § 3](../../../research/parity/drawing/render-model.md#3-where-we-imitate-the-painter), Ruled out.
