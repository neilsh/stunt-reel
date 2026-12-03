# Journal: exact plane depth for shape decals

## 2026-12-03: tie polygons take their plane's depth

- **Question**: if every filled polygon of a per-frame shape in a decal tie takes its depth from its plane along its pixel's ray, so a decal and its base agree at every pixel, does the `[I5]` pass still need its slope bias, and does `intro` 2410's wing decal (`0x7F04` ordinal 10, [#1689](../1689_decal-slope-leak/journal.md)) stop showing through the fuselage without the seam leak a tolerance gave at 2399 ([#1708](../1708_decal-tolerance/journal.md))?
- **Track**: heuristic; the plane is ours, though the result it aims at is `[I5]`'s painter rule.
- **Variants** ([`switches/DBG_PLANE.diff`](switches/DBG_PLANE.diff), on `main` `e977a74` plus #1709's docs):
  - `0`: today's pipelines and bias.
  - `e<k>`: the parity look's base and decal pipelines write `frag_depth` (`fs_main_plane_tie`).
    A vertex of a filled tie polygon (`decal_tie`) of a draw that is not the world's (`attr.z == 0`) and not a shadow (`model.layer.y == 0`) passes its eye-relative plane, built from its own normal and position, as `terrain_plane` does (ADR 0059).
    Its fragment writes the depth where its pixel's ray meets that plane, a decal's made nearer by `10^-k` of it.
    Any other fragment writes its rasterised depth, a non-tie decal's plus today's bias emulated (`2 * max(|dz/dx|, |dz/dy|) + 2 * 2^-24`), and the decal pipeline's hardware bias is 0.
- **Pre-check**: `mise run frame -- --film intro --ticks 2399,2410,2421 --crop 54,43,200,100 --software-only --var DBG_PLANE=0,e5,e4,e3`.
  In all three variants the 2410 dots are gone and the box's index mismatch falls from 5.2% to 4.8%; 2399's dots go too (3.6% to 3.0%) and its seam does not leak; 2421 falls from 5.8% to 5.6%.
  The three `eps` give the same pictures.
- **Flags**, quoted before the sweep runs: `--var DBG_PLANE=0,e5,e3 --track heuristic --target intro:2380-2440 --target bomb:2652-2740 --topic decal-plane-depth`.
- **Result** (first sweep, figures [`sweeps/decal-plane-depth.toml`](sweeps/decal-plane-depth.toml)): `winner: none adopts (best DBG_PLANE=e3: film means short of +0.002 each or +0.004 on one; target idx +0.0002, not above +0.010)`.
  `ctry` and `intro` rise by 0.0002, `land`, `bomb` and `location` fall by 0.0001 to 0.0003, and 17 frames fall by more than 0.005, 15 of them `location` 124-331.
  At `location` 144 the variant changes 67 pixels, all on the actor's layer, black dots on the runway stripes: the switch zeroed the hardware bias of `decal_depth_stencil`, which the parity look's shadow pipeline shares, so shadows lost their bias.
  A plane-depth clamp to the rasteriser's slope window (`c5`, scratch) moved none of those 67 pixels; giving the shadow pipeline today's bias back leaves one.
  The sweep's guard pictures (capture, `0`, `e3`, rendered on `e977a74` with the switch): [`images/location-144-decal-plane-depth-guard.png`](images/location-144-decal-plane-depth-guard.png), [`images/land-661-decal-plane-depth-guard.png`](images/land-661-decal-plane-depth-guard.png), [`images/bomb-3312-decal-plane-depth-guard.png`](images/bomb-3312-decal-plane-depth-guard.png).
- **Verdict**: the run measured a switch bug, not plane depth; the switch is fixed (shadows keep today's bias) and swept again.
- **Flags** of the second sweep, quoted before it runs: `--var DBG_PLANE=0,e5,e3 --track heuristic --target intro:2380-2440 --target bomb:2652-2740 --topic decal-plane-depth-2`.
- **Result** (second sweep, figures [`sweeps/decal-plane-depth-2.toml`](sweeps/decal-plane-depth-2.toml)): `winner: none adopts (best DBG_PLANE=e3: film means short of +0.002 each or +0.004 on one; target idx +0.0002, not above +0.010)`.
  - Film means against `0` (`e5`): `ctry` +0.0003, `intro` +0.0003, `bomb` -0.0001, the other four within ±0.00002; `e3` and `e5` give the same table.
  - No frame falls by more than 0.005 (worst -0.0048); outside the targets one `location` frame moves by more than 0.005.
  - `intro` targets in index agreement: 2388 +0.0006, 2399 +0.0009, 2410 +0.0006, 2421 +0.0004, 2432 -0.00005; `bomb`'s targets do not move.
  - Pictures (capture, `0`, `e3`, rendered on `e977a74` with the switch): [`images/intro-2388-decal-plane-depth-2.png`](images/intro-2388-decal-plane-depth-2.png), [`images/intro-2432-decal-plane-depth-2.png`](images/intro-2432-decal-plane-depth-2.png), [`images/bomb-2652-decal-plane-depth-2.png`](images/bomb-2652-decal-plane-depth-2.png), [`images/bomb-2708-decal-plane-depth-2.png`](images/bomb-2708-decal-plane-depth-2.png), [`images/bomb-2740-decal-plane-depth-2.png`](images/bomb-2740-decal-plane-depth-2.png).
- **Timing**: `intro` ticks 2000-2600 headless on lavapipe, alternated, two runs each: 4.34 and 4.39 s at `0`, 4.63 and 4.73 s at `e5` (+7%); the prototype writes `frag_depth` from the base pipeline for every fragment, where a pipeline of its own for tie polygons would confine it.
- **Verdict**: not adopted under the heuristic rule: the defect is a few dozen pixels a frame, so no fix of it alone can reach the film-mean (+0.002) or target (+0.010) bars; every guard passes.
  Adopting it is Neil's decision, as ADR 0059's owner waiver was for terrain.

## 2026-12-03: ADR 0066 implemented as tie pipelines

- **Decision**: Neil waived the adoption bar, as ADR 0059's owner waiver did for terrain; a draft ADR 0066 (in closed PR #1721) records it.
- **Implementation**: the prototype's `e5`, confined to the parity look's shapes with a vertex in a decal tie (`GpuModel::ties`), which draw through `tie_base_pipeline` and `tie_decal_pipeline` (`fs_main_tie`, `fs_main_plane_tie`); every other draw, shadows included, keeps today's pipelines and bias.
  The `Modern` and `Diagnostic` looks alias the tie pipelines to their own and keep the slope bias.
- **Regression test**: `a_tied_shape_decal_seen_at_a_grazing_angle_stays_behind_a_nearer_wall` (`tests/gpu/draw_order.rs`), a tied diamond on a horizontal facet seen 3° above its plane behind a wall 0.05 s in front of its tip, near and far.
  On `main` the decal shows through the wall at 3° and at 6°, 10°, 20° (66 pixels over two rows, near, at 3°); with the change it shows at none of 1°, 3°, 6°, 10°, 20°, 45°.
  At 1° on `main` the decal covers no pixel centre at all, so that angle tests nothing; with the wall 0.02 s from the tip, one far pixel at the tip shows under the wall's bottom edge with the change too, edge coverage rather than depth.
- **Timing**: `intro` ticks 2000-2600 headless on lavapipe, alternated, two binaries: `main` 4.14, 4.33, 4.26, 4.32 s; the change 4.67, 4.78, 4.63, 4.74 s (+9 to 13%, +10% on the means, discarding a first cold pair at 5.61 and 6.42 s).
  Ticks 2000-2001 take 0.79 to 0.85 s against 0.90 to 0.96 s, so about 0.1 s is compiling the two pipelines; confining `frag_depth` to shapes with ties did not undercut the prototype's +7% here, since `intro`'s aircraft hold ties and lavapipe shades every fragment on the CPU.
  A hardware GPU was not timed.
- **Parity** (`mise run parity -- --software-only`, against `main`'s lavapipe pins, measured on #1695's tree; #1714 since changes only the modern look): `ctry` +0.00029, `intro` +0.00033, `bomb` -0.00012, `location` +0.00002, `balloon`, `traintnl` and `land` within 0.00002; the prototype's figures to four places.
  Repinned lavapipe from this run.
- **Pictures** (`mise run frame -- --film intro --ticks 2399,2410 --crop 54,43,200,100 --scale 3`, top row capture and `main` at `e9f5fe9`, bottom row capture and this change at `7d8fcbe`): [`images/intro-2399-plane-depth-final.png`](images/intro-2399-plane-depth-final.png), [`images/intro-2410-plane-depth-final.png`](images/intro-2410-plane-depth-final.png); 2410's box mismatch falls from 5.2% to 4.8%.

## 2026-12-03: after #1716, `traintnl`'s top wing loses its red decal

- **Question**: merged with #1716 (REJ gates from replayed registers), does plane depth still cost no film?
- **Parity** (`mise run parity -- --software-only` on `e5b9b43`, against `main`'s lavapipe pins; `main` itself, measured on `traintnl` and `ctry`, scores its pins exactly): `ctry` +0.00029, `intro` +0.00033, `traintnl` -0.00020, `bomb` -0.00012, `location` +0.00002, `land` and `balloon` within 0.00001.
  `traintnl` 661, 673, 683, 694 and 705 fall by 0.0048 to 0.0053 (705 the worst); before the merge `traintnl` moved by -0.00001.
- **Cause** (`traintnl` 705, `mise run frame`, render panel against `main`'s, 28 pixels differ, 22 of which `main` drew as the capture does): the Fokker's top wing, seen almost edge-on, draws dark on rows 60 and 61 where the capture and `main` draw its red decal.
  Writing the bases' rasterised depth and the decals' plane depth leaves 26 of those pixels; the bases' plane depth and the decals' biased rasterised depth leaves 2, none on the wing; both rasterised (today's bias emulated in the shader) leaves none.
  So the decal's own plane depth loses to a nearer face there, which the painter draws before the decal and today's slope bias lets the decal beat (`[Supported Inference]`; the face is not identified).
  It is the fuselage leak's opposite case: the painter's list order decides both, and no depth rule takes the right side in both.
- **Picture** (capture, `main` at `e9f5fe9`, this change at `e5b9b43`, rows 50-71 of the left panel and the render): [`images/traintnl-705-top-wing-plane-depth.png`](images/traintnl-705-top-wing-plane-depth.png).
- **Verdict**: one frame falls by more than 0.005 (705, -0.0053); put to Neil, whose waiver was given on a change that cost no film.

## 2026-12-03: plane depth moves to the viewer looks

- **Decision**: Neil chose to split the fix by look: plane depth for the `Modern` and `Diagnostic` looks, and a list-order prototype for the parity look (#1734); ADR 0066 is rewritten to match and needs no waiver.
- **Why**: the parity look's two cases (`intro` 2410's fuselage, `traintnl` 705's top wing) are decided by the painter's list order in opposite directions, so no depth rule matches both; the viewer looks draw correct 3D, where an exact tie is right in both.
- **Implementation**: `tie_plane` now also skips list-ranked polygons and spheres, and drops the `unsnapped()` test; `tie_depth` scales the fragment's interpolated eye-relative point onto the plane, which needs no pixel grid; `Mode13h` aliases the tie pipelines to its own, and `Diagnostic` runs `vs_diagnostic_tie`, since its outline stage has no inter-stage slot left.
- **Tests**: `a_tied_shape_decal_seen_at_a_grazing_angle_stays_behind_a_nearer_wall` runs `Modern` and `Diagnostic` at 3°, 6°, 10°, 20° and 45°, near and far, and passes; on `main` it fails in `Modern` at 3° near (the decal shows on row 120).
  `a_tied_shape_decal_wins_over_its_base_near_and_far` passes in all three looks.
- **Parity** (`mise run parity -- --software-only` on `9d60b3a`): every film equals `main`'s lavapipe pin to its seven places.

- **Modern look** (`stuntreel --look modern --width 320 --height 200`, `intro` 2410, `main` at `ae7f121` above, this change at `9d60b3a` below): [`images/intro-2410-modern-plane-depth.png`](images/intro-2410-modern-plane-depth.png).
  The modern look shows no fuselage dots at this tick on `main`; 84 pixels differ, 29 of them by more than 60 in summed RGB, most along the fuselage's upper rear edge, where a dark strip that `main` draws in steps above the pink edge runs smoother.
  At 960 × 600, 57 pixels differ.

## 2026-12-03: not needed in the modern look either

- **Question**: does plane depth make a visible difference in the modern look on the films?
- **Method**: `stuntreel --look modern --width 640 --height 400 --software-only` on `intro` ticks 2100, 2200, 2300, 2380 to 2440 every 6, and 2500, with `main` at `ae7f121` and the split change at `9d60b3a`; pixels whose summed RGB moved by more than 60.
- **Result**: 0 to 54 pixels a frame (2416 the most, 2422 41, 2410 15), all along the fuselage's edges; side by side neither Neil nor I could tell the renders apart.
  The modern look does not snap vertices, and at its resolution the slope bias spans little depth, so the fuselage leak the parity look shows does not appear; only the synthetic grazing-angle test showed a modern leak.
- **Verdict**: not adopted in any look; Neil agreed to close PR #1721 (two pipelines, an ADR and lost early depth testing for shapes with ties, for no visible gain).
  The parity look's leak waits on a painter of actor shapes inside their true-depth footprint ([#1736](https://github.com/neilsh/stunt-reel/issues/1736)), after #1734's list-order ranking was ruled out.

