# Journal: adopt the per-actor list-order painter in the parity look

## 2026-12-04: the production painter against the #1736 prototype

- **Question**: does the production painter (ADR 0066) draw what #1736's prototype (`DBG_ACTOR_PAINT=3`) drew, and does building the order once at upload and splicing it per draw cost less than the prototype's per-draw sort?
- **Method**: branch `claude/project-thread-03iw4n-pr2` off `9c0de15` (on `main` `8590c8e`), production code at `6c60693`, with the uncommitted switch [`switches/DBG_ACTOR_PAINT.diff`](switches/DBG_ACTOR_PAINT.diff): `0` forces `paint_actors` off (main), `1` paints every shape's decode, the tapped props' included, and freezes a posed actor's `SORT` gates (the prototype's scope), unset or `2` is the committed behaviour.
  The prototype binary was built from [`../1736_actor-painter/switches/DBG_ACTOR_PAINT.diff`](../1736_actor-painter/switches/DBG_ACTOR_PAINT.diff) applied to `9c0de15` and reverted after.
  `mise run ab -- --out work/2026-12/1751_actor-painter-adoption --name actor-painter-vs-prototype --film <data root>/builds/patch3/VAULT/INTRO.FLM --all <data root>/captures/vault-intro/archives/INTRO.ALL --icd /usr/share/vulkan/icd.d/lvp_icd.json --variant "proto binary=build/scratch/proto/stuntreel DBG_ACTOR_PAINT=3" --variant "equiv DBG_ACTOR_PAINT=1" --variant "prod DBG_ACTOR_PAINT=2" --span 2380..=2440 --adapter lavapipe`, on llvmpipe (LLVM 20.1.2), 4 rounds.
- **Result** ([`actor-painter-vs-prototype.csv`](actor-painter-vs-prototype.csv) and its summary beside it):

  | Variant | Loop median ms | Change | Stores |
  |---|---|---|---|
  | proto | 582.3 | baseline | same |
  | equiv | 580.5 | −0.3% | same |
  | prod | 585.4 | +0.5% | same |

  - `equiv` stores the prototype's frames byte for byte on `intro` 2380-2440, and so does `prod`: on this span the `Lit` gate refresh and the actor-only weld scope change no pixel.
  - On identical pixels the splice runs within 0.5% of the per-draw sort (`equiv` −0.3%, `prod` +0.5%), inside the rounds' spread (547 to 658 ms for `proto`), so the CPU sort was not the prototype's cost.
- **Verdict**: control: the port reproduces the prototype; the CPU-sort cost hypothesis is ruled out.
- **Lives in**: [`research/render-perf/lavapipe-render-time.md`](../../../research/render-perf/lavapipe-render-time.md).

## 2026-12-04: the production painter swept on every film

- **Question**: does the committed painter (`DBG_ACTOR_PAINT=2`) adopt against main (`0`) on the heuristic track, as the prototype did, and does it match the prototype-scope variant (`1`)?
- **Track**: heuristic, as #1736's ([`../1736_actor-painter/journal.md`](../1736_actor-painter/journal.md)).
- **Flags**: `--var DBG_ACTOR_PAINT=0,1,2 --track heuristic --target intro:2380-2440 --target traintnl:661-705 --topic actor-painter-production`.
- **Method**: the switch above, on `6c60693`, canonical lavapipe: `mise run sweep -- --var DBG_ACTOR_PAINT=0,1,2 --track heuristic --target intro:2380-2440 --target traintnl:661-705 --record work/2026-12/1751_actor-painter-adoption --topic actor-painter-production --images work/2026-12/1751_actor-painter-adoption/images --crop 40,30,280,130 --jobs 4`, then a scratch script comparing [`sweeps/actor-painter-production.toml`](sweeps/actor-painter-production.toml) frame by frame with [`../1736_actor-painter/sweeps/actor-painter-decal-bias.toml`](../1736_actor-painter/sweeps/actor-painter-decal-bias.toml).
- **Result**:
  - Film means, `0` → `2`: `balloon` 0.9584 → 0.9635 (+0.00508), `intro` 0.9657 → 0.9701 (+0.00440), `traintnl` 0.9642 → 0.9679 (+0.00371), `land` 0.9722 → 0.9745 (+0.00235), `ctry` 0.9748 → 0.9763 (+0.00142), `bomb` 0.9695 → 0.9704 (+0.00093), `location` 0.9527 → 0.9532 (+0.00046): the prototype's figures to five places.
    Target dSSIM +0.0153, target index +0.0030, worst target frame +0.0036 (`traintnl` 661); no frame falls by more than 0.005 (the worst is −0.00058, `bomb` 3290).
  - Winner line: `winner: DBG_ACTOR_PAINT=1 adopts (heuristic, film means; target idx +0.0030; worst target frame +0.0036 traintnl:661) (noise floor +/-0.002; winner is ~within noise)`; `mise run judge -- --recheck` gives the same line.
    `1` and `2` tie in every table figure, so the sweep names the first; `2`'s own film means and worst frame, from the figures file, are the ones above, so it meets the same rule (`intro` and `balloon` above +0.004, no film down).
  - New `0` against the prototype's `0`: identical on every frame of every film, so main has not moved for the parity look since `b8ca02b`.
  - New `1` against the prototype's `3`: film means within 0.00005, largest frame differences |ΔSSIM| 0.0012 (`bomb` 2256) and 0.0011 (`location` 5106), 0.0003 or less elsewhere, `traintnl` identical, `intro` within 0.00002.
    `[Hypothesis]`: the prototype left the list ranks on the world's tapped props, decoded painted inside the world build where its unpaint step never reached them, and the shader draws a ranked vertex at ranked depth; production never sets `list_rank` on a painted shape. It was not isolated.
  - New `2` against new `1` (the `Lit` gate refresh and the actor-only weld scope): film means within 0.00001, largest |ΔSSIM| 0.00076 (`bomb` 2927); `land`, `balloon` and `traintnl` identical.
  - Pictures, capture | `0` | winner: [`intro` 2410](images/intro-2410-actor-painter-production.png), [`traintnl` 661](images/traintnl-661-actor-painter-production.png), [`traintnl` 705](images/traintnl-705-actor-painter-production.png); and capture | `0` | `2` with `mise run frame -- --film <film> --ticks <t> --var DBG_ACTOR_PAINT=0,2` at the tick each moved most: [`ctry` 265](images/ctry-265-actor-painter-production.png), [`balloon` 122](images/balloon-122-actor-painter-production.png) (actor index mismatches 553 → 295).
- **Verdict**: adopted: `DBG_ACTOR_PAINT=2` passes the heuristic film-mean branch with no film down and no frame down by more than 0.005, and is not below `1` on any film.
- **Lives in**: [`research/parity/drawing/render-model.md`](../../../research/parity/drawing/render-model.md), ADR 0066 ([`docs/adr/0066-actor-shapes-are-painted-in-list-order-in-the-parity-look.md`](../../../docs/adr/0066-actor-shapes-are-painted-in-list-order-in-the-parity-look.md)).

## 2026-12-04: the production painter's cost on lavapipe

- **Question**: what does the committed painter cost the render loop on `intro` 2380-2440, against #1736's +35.2% (413.4 → 558.8 ms, LLVM 20.1.2)?
- **Method**: the switch on `6c60693`: `mise run ab -- --out work/2026-12/1751_actor-painter-adoption --name actor-painter-production --film <data root>/builds/patch3/VAULT/INTRO.FLM --all <data root>/captures/vault-intro/archives/INTRO.ALL --icd /usr/share/vulkan/icd.d/lvp_icd.json --variant "base DBG_ACTOR_PAINT=0" --variant "paint DBG_ACTOR_PAINT=2" --span 2380..=2440 --adapter lavapipe`, llvmpipe (LLVM 20.1.2), 4 rounds.
- **Result** ([`actor-painter-production.csv`](actor-painter-production.csv), [summary](actor-painter-production-summary.md)): loop median 485.2 ms → 612.2 ms, +26.2%, slower in 4 of 4 rounds (rounds 430.5 to 542.9 and 584.7 to 763.9 ms).
  - The identity run above timed the splice against the prototype's per-draw sort on identical pixels at −0.3% and +0.5%, so the CPU sort is not the cost, and +26.2% against +35.2% is inside the two runs' round spread rather than a saving.
  - `[Hypothesis]`: the cost is the depth-only second draw, the overdraw of painting with no depth write, and the extra vertices of unwelded polygons; none was isolated.
  The GPU cost is unmeasured, by the owner's choice; no figure gates adoption.
- **Verdict**: control (cost recorded, not a gate).
- **Lives in**: [`research/render-perf/lavapipe-render-time.md`](../../../research/render-perf/lavapipe-render-time.md).

## 2026-12-04: parity on the committed tree and the lavapipe repin

- **Question**: does the committed code, with the switch removed, score what the sweep's `DBG_ACTOR_PAINT=2` scored?
- **Method**: `git restore crates/`, then `mise run parity` on `6c60693` (`crates/` tree `dd51703`), canonical lavapipe, then `mise run parity-repin -- --class lavapipe`, committed alone as `679f590`.
- **Result**: every film's mean SSIM equals the sweep's variant `2` to the figures file's seven places: `ctry` 0.9762658, `intro` 0.9700663, `land` 0.9745368, `balloon` 0.9635228, `traintnl` 0.9678646, `bomb` 0.9704319, `location` 0.9531858; IoU unchanged on every film.
- **Verdict**: control: the repin measures the swept code.
- **Lives in**: [`research/parity/expected/lavapipe.toml`](../../../research/parity/expected/lavapipe.toml).
- **After merging `main`** (#1765, the modern look's aerial haze, which changed `mode13h.wgsl`): `mise run parity` on the combined tree (`crates/` tree `413ab3c`) gives every film the same SSIM and IoU as the repin above to seven places, so the repin was redone only to record the new tree.
