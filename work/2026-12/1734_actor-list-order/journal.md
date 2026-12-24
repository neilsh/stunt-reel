# Journal: actor shapes in list order in the parity look

## 2026-12-03: rank every polygon of an actor shape

- **Question**: does drawing each per-frame actor shape in display-list order (ADR 0056's ranking, extended from sphere shapes to every actor shape, near-side depth) clear `intro`'s fuselage dots (2399 to 2421) and keep `traintnl`'s top-wing decal (661 to 705) without costing a film?
- **Track**: heuristic: list order within a shape is `PLAYONE`'s painter ([`render-model.md` § 2](../../../research/parity/drawing/render-model.md)), but one near-side depth per shape against other objects is our approximation, read from no rule.
- **Flags**, quoted before the sweep runs: `--var DBG_ACTOR_ORDER=0,1,2 --track heuristic --target intro:2380-2440 --target traintnl:661-705 --topic actor-list-order`.
- **Prototype** ([`switches/DBG_ACTOR_ORDER.diff`](switches/DBG_ACTOR_ORDER.diff), on `main` at `ac267d2`, not committed under `crates/`):
  - `DBG_ACTOR_ORDER=1` makes `list_ranks` rank every shape; `2` every shape holding a coplanar decal.
  - Scene construction then strips the ranks again from every shape short of ADR 0056's sphere share, for the world build and for every per-frame shape that no actor uses, so only actor shapes (and their relit decodes) change.
- **Method**: `mise run sweep -- --var DBG_ACTOR_ORDER=0,1,2 --track heuristic --target intro:2380-2440 --target traintnl:661-705 --record work/2026-12/1734_actor-list-order --topic actor-list-order --images work/2026-12/1734_actor-list-order/images --crop 40,30,280,130 --jobs 4` on the canonical lavapipe (llvmpipe), all seven reference films.
  Figures: [`sweeps/actor-list-order.toml`](sweeps/actor-list-order.toml).
- **Result**:
  - `winner: none adopts (best DBG_ACTOR_ORDER=2: target-frame guard intro:2399 -0.0280)`.
  - Every film falls under both variants: `balloon` by 0.0111 (variant 1) or 0.0029 (variant 2), `traintnl` 0.0059, `intro` 0.0053, `land` 0.0024, `ctry` 0.0021, `bomb` 0.0016, `location` 0.0005 to 0.0006.
    The two variants differ on `balloon` (by 0.0082) and, by 0.0001, `location`; `[Hypothesis]`: most actor shapes hold a coplanar decal.
    Variant 2 lists 214 frames down by more than 0.005, variant 1 268.
  - Target frames: `intro` 2388 to 2432 each fall by 0.019 to 0.028 in SSIM and 0.007 to 0.011 in index agreement.
    `traintnl` 673 to 705 rise by 0.005 to 0.010 in SSIM, but 661 falls by 0.0077, and index agreement falls on 661, 673 and 705 and rises by under 0.0006 on 683 and 694.
  - The `bomb` 2652-2740 guard frames fall by 0.0006 to 0.0029 in SSIM (read from the figures file).
- **What goes wrong** (pictures of variant 2: capture, baseline, variant, then overlay and index-mismatch rows):
  - **The fuselage dots go**, as the painter's order predicts: [`images/intro-2399-actor-list-order.png`](images/intro-2399-actor-list-order.png).
  - **Order inside the shape is not `PLAYONE`'s**: in the same picture the cockpit's interior and the pilot draw over the fuselage's top, where the capture shows the fuselage.
    `[Hypothesis]`: these polygons sit in an `OP_SORT` branch, which our VM runs inline-first whatever the facing, as #1066 found for the propeller of `0x7F19` ([its journal](../../2026-11/1066_sphere-list-order/journal.md#2026-11-27-near-side-depth-clears-locations-forest-sort-in-facing-order-fixes-the-propeller-but-costs-every-film)).
  - **One near-side depth for a whole actor beats nearer objects**: at `intro` 2399 the grey pole in front of the aircraft breaks where the fuselage now covers it; at `balloon` 243 the striped envelope covers the burner and basket that the capture draws over it ([picture](images/balloon-243-actor-list-order-guard.png)).
  - **Unranked `ZLINETO` lines lose to their own shape's flattened fills**: the balloon's rigging and the aircraft's struts vanish where they cross a fill (same two pictures), since a line keeps its own depth, which lies behind the shape's near side.
  - **A surface under the camera gives way**: at `traintnl` 1013 the crop ([picture](images/traintnl-1013-actor-list-order-guard.png)) shows prop mismatches rising from 295 to 2,529 pixels and 415 uncovered ones.
    In the whole frame (`mise run frame -- --film traintnl --ticks 1013 --var DBG_ACTOR_ORDER=0,1`, the render stores' shape plane), 8,904 pixels that no prop drew in the baseline go to props `0x05F3` (8,665) and `0x05E7` (239), and the grey-blue surface under the camera gives way to them and the sky.
    `[Hypothesis]`: that surface is the camera's own vehicle, an actor whose rank sphere holds the eye, so its near side is clamped to 5 cm from the eye; why its polygons are then lost is not traced.
- **Verdict**: rejected; `DBG_ACTOR_ORDER` reverted.
  List order inside an actor fixes `intro`'s dots only where the VM's order is `PLAYONE`'s, and ADR 0056's one-depth-per-shape form, safe for trees, breaks actors against everything near them.
  A faithful form needs three things this prototype lacks: `OP_SORT` branches in facing order for actor shapes, lines ranked with the fills, and true depth between an actor and other objects (one depth per shape cannot give it).
- **Lives in**: [`render-model.md`](../../../research/parity/drawing/render-model.md#ruled-out), Ruled out.
