# Journal: paint actor shapes in list order inside their true depth in the parity look

## 2026-12-04: a per-actor painter with facing-order `SORT`

- **Question**: does painting each actor shape in display-list order, inside its true depth against other objects, with each `OP_SORT`'s branches in the order its facing flag picks, clear `intro` 2410's fuselage dots and keep `traintnl` 705's top-wing decal without costing a film?
- **Track**: heuristic: list order inside a shape is `PLAYONE`'s painter ([`render-model.md` § 2](../../../research/parity/drawing/render-model.md)), and `SORTON`'s branch order is read from `0x9183` ([`sod-vm-facing.md`](../../../research/playone-exe/sod-vm-facing.md#facing-flags-op_rej-and-op_ifvis)), but where an actor's painted pixels sit among other objects is our approximation, read from no rule.

### Step 3a: ADR 0056's form on one shape

- **Prototype** ([`switches/DBG_ACTOR_PAINT-3a.diff`](switches/DBG_ACTOR_PAINT-3a.diff), on `main` at `b8ca02b`, not committed under `crates/`): `DBG_ACTOR_PAINT_SHAPES=7F04` ranks `MODEL_7F04`'s polygons and `ZLINETO` lines as ADR 0056 ranks a sphere shape (one near-side depth, a step per list place), and `DBG_ACTOR_SORT=1` runs each of its `SORT`s' second branch first.
- **Method**: `mise run frame` on the canonical lavapipe, `intro` 2399, 2410, 2718 (crop `40,30,280,130`) and `traintnl` 661, 705, 1013, 1189, panels capture | `DBG_ACTOR_SORT=0` | `1`, then capture | unranked | ranked.
- **Result**, the frame's "actor or its shadow" index mismatches (unranked | inline first | second first):

  | Frame | Unranked | Inline first | Second first |
  |---|---|---|---|
  | `intro` 2399 (crop) | 492 | 992 | 538 |
  | `intro` 2410 (crop) | 527 | 1,111 | 674 |
  | `traintnl` 661 | 299 | 433 | 649 |
  | `traintnl` 705 | 363 | 428 | 694 |
  | `traintnl` 1189 | 375 | 510 | 446 |

  - Inline first, the cockpit's interior and pilot draw over the fuselage's top in `intro` 2399 and 2410, as #1734 found; second first, they do not, and the dots go.
  - At `traintnl` 705 (the aircraft seen from ahead), second first puts the propeller behind the fuselage, where the capture shows it in front.
  - At `traintnl` 1189, column 160, rows 94 to 100, the capture shows the underside panel (RGB 61, 53, 32); unranked and inline first show the tail fin (97, 20, 36), second first the panel, as the [#1711 journal](../1711_traintnl-sliver-face/journal.md) predicted.
  - The counts also hold the struts and pole the ranked fills cover (below), so the orders are told apart by the features above, not the totals.
  - So no fixed order fits: `intro` 2399, 2410 and `traintnl` 1189 need the second branch first, `traintnl` 705 the inline one, which is what a facing flag gives.
    The struts and the grey pole break where the ranked fills, flattened to the near side, cover them: ADR 0056's form, not list order.

### Step 3 and 5: the painter

- **Prototype** ([`switches/DBG_ACTOR_PAINT.diff`](switches/DBG_ACTOR_PAINT.diff), on `main` at `b8ca02b`, not committed under `crates/`), variant 1 of the plan (no stencil):
  - `DBG_ACTOR_PAINT` not 0 ranks every polygon and `ZLINETO` line of each shape named in `DBG_ACTOR_PAINT_SHAPES` (hex ids; default `all`) by its list place, as a CPU sort key only: the uploaded vertices carry rank 0, so the shape keeps its own depth.
    ADR 0056's sphere shapes keep their path, and scene construction strips the ranks from the world build and from every shape no actor uses.
  - The VM records each `SORT`'s inline and second branches as polygon ranges, with its flag's facing gate.
  - Per draw, the renderer orders the visible triangles by list place, each polygon's outline after its fill, swapping each `SORT`'s two ranges where its flag is clear: `DBG_ACTOR_PAINT=1` runs every inline branch first (our VM's order), `2` decides each flag as the `IFVIS` gates are decided (the draw's register verdict where the register tape models the face, else the face tested at the eye).
  - It draws them through a pipeline that tests `Greater` against the depth drawn so far and writes none, so the actor's own polygons cover each other in list order and other objects keep true depth; then its base and decal slices again, writing depth and no colour, so later objects test against it.
    Writing the decals' depth too was needed: without it, at `traintnl` 1189 the houses behind showed through holes in the wings (prop mismatches 511 to 893), since a decal whose base is gated off covers nothing in the depth buffer.
  - The actor's decals are painted at their list place, with no bias pass; shadows are unchanged.
- **Gate** (step 4, by eye, `MODEL_7F04` alone, then every actor; `mise run frame` pictures, not committed): 2410's dots go, the cabane struts and the pole stay whole, 705's red decal stays and its propeller is in front, and 1189 shows the panel: the gate passes.
  The first every-actor run painted ADR 0056's sphere shapes too and lost the `bomb` trees' list order (prop mismatches 871 to 1,360 at 2652), so its frame counts are not kept; sphere shapes now keep their path.
  The same frames read from the second sweep's figures file ([`sweeps/actor-painter-decal-bias.toml`](sweeps/actor-painter-decal-bias.toml), `DBG_ACTOR_PAINT=0` → `3`), index agreement and the SSIM change:

  | Frame | Index agreement | SSIM |
  |---|---|---|
  | `intro` 2399 | 0.9818 → 0.9867 | +0.0098 |
  | `intro` 2410 | 0.9787 → 0.9814 | +0.0066 |
  | `intro` 2718 | 0.9818 → 0.9844 | +0.0043 |
  | `traintnl` 661 | 0.9876 → 0.9890 | +0.0036 |
  | `traintnl` 705 | 0.9889 → 0.9920 | +0.0255 |
  | `traintnl` 1013 | 0.9721 → 0.9758 | +0.0092 |
  | `traintnl` 1189 | 0.9810 → 0.9829 | +0.0059 |
  | `balloon` 243 | 0.9680 → 0.9703 | +0.0072 |
  | `bomb` 2652, 2740 | unchanged | 0.0000 |

  Over `bomb` 2652-2740, the plan's guard run, the SSIM change is 0 to +0.0004.

### Step 6: the sweep

- **Flags**, quoted before the sweep runs: `--var DBG_ACTOR_PAINT=0,1,2 --track heuristic --target intro:2380-2440 --target traintnl:661-705 --topic actor-painter`.
  `DBG_ACTOR_PAINT=1` is the painter with our VM's inline-first `SORT` order, `2` with facing order; `#1066`'s facing order alone on actors (the plan's `DBG_ACTOR_PAINT=0 DBG_ACTOR_SORT=2`) is not a variant here, since this prototype orders `SORT` only inside the painter.
- **Method**: `mise run sweep -- --var DBG_ACTOR_PAINT=0,1,2 --track heuristic --target intro:2380-2440 --target traintnl:661-705 --record work/2026-12/1736_actor-painter --topic actor-painter --images work/2026-12/1736_actor-painter/images --crop 40,30,280,130 --jobs 4` on the canonical lavapipe, all seven reference films.
- **Result** ([`sweeps/actor-painter.toml`](sweeps/actor-painter.toml), adapter `llvmpipe`):

  | `DBG_ACTOR_PAINT` | ctry | intro | land | balloon | traintnl | bomb | location | target idx | frames down >0.005 |
  |---|---|---|---|---|---|---|---|---|---|
  | 0 (`main`) | 0.9748 | 0.9657 | 0.9722 | 0.9584 | 0.9642 | 0.9695 | 0.9527 | | |
  | 1 (inline first) | 0.9755 | 0.9659 | 0.9727 | 0.9600 | 0.9666 | 0.9697 | 0.9526 | −0.0024 | 56 |
  | 2 (facing order) | 0.9763 | 0.9701 | 0.9745 | 0.9635 | 0.9679 | 0.9700 | 0.9532 | +0.0030 | 9 |

  `winner: DBG_ACTOR_PAINT=2 adopts (heuristic, film means; target idx +0.0030; worst target frame +0.0036 traintnl:661; 9 frames down >0.005, listed)`.
  Every film rises under facing order, `balloon` by 0.0051 and `intro` by 0.0044, `ctry`, `bomb` and `location` by less than the 0.002 noise floor; the target branch does not hold (pooled index +0.0030, short of +0.010), so the film-mean branch adopts it.
  Inline first, `location` falls by 0.0001 and the target index by 0.0024: the target frames' gain needs each `SORT` in facing order.
- **The nine falls are one `bomb` run, 3389 to 3477** (−0.0083 to −0.0164), [picture](images/bomb-3466-actor-painter-guard.png): a light flat surface at the bottom right, which the capture and `main` show, gives way to the road prop `0x06DC` under it (prop mismatches at 3466: 405 under `main`, 1,002 painted).
  The painter draws an actor's decals with no bias, so a decal that ties a prop's surface loses the tie that the `[I5]` bias won it.
  Painting the actor's decal runs through the decal pipeline (`GreaterEqual`, the `[I5]` bias, still no depth write; `DBG_ACTOR_PAINT=3`) gives back `main`'s 3466 (1.3% index mismatch, against 2.3% painted unbiased) and keeps `intro` 2410's crop (350 actor mismatches under both, 527 under `main`).

### Step 6, second sweep: the actor's decals keep the bias against other objects

- **Flags**, quoted before the sweep runs: `--var DBG_ACTOR_PAINT=0,2,3 --track heuristic --target intro:2380-2440 --target traintnl:661-705 --topic actor-painter-decal-bias`.
- **Method**: the same command as the first sweep with those flags, `--record work/2026-12/1736_actor-painter --images work/2026-12/1736_actor-painter/images --crop 40,30,280,130 --jobs 4`.
- **Result** ([`sweeps/actor-painter-decal-bias.toml`](sweeps/actor-painter-decal-bias.toml), adapter `llvmpipe`):

  | `DBG_ACTOR_PAINT` | ctry | intro | land | balloon | traintnl | bomb | location | target idx | frames down >0.005 |
  |---|---|---|---|---|---|---|---|---|---|
  | 0 (`main`) | 0.9748 | 0.9657 | 0.9722 | 0.9584 | 0.9642 | 0.9695 | 0.9527 | | |
  | 2 (no bias) | 0.9763 | 0.9701 | 0.9745 | 0.9635 | 0.9679 | 0.9700 | 0.9532 | +0.0030 | 9 |
  | 3 (decal runs biased) | 0.9763 | 0.9701 | 0.9745 | 0.9635 | 0.9679 | 0.9705 | 0.9532 | +0.0030 | 0 |

  `winner: DBG_ACTOR_PAINT=3 adopts (heuristic, film means; target idx +0.0030; worst target frame +0.0036 traintnl:661) (noise floor +/-0.002; winner is ~within noise)`.
  Variant 3 matches variant 2 on six films to the fourth place and takes `bomb` from 0.9700 to 0.9705; the nine `bomb` frames leave the list, and no frame falls by more than 0.005 (the worst, −0.0011).
  Against `main` every film rises: `balloon` 0.0051, `intro` 0.0044, `traintnl` 0.0037, `land` 0.0023, `ctry` 0.0014, `bomb` 0.0010, `location` 0.0004; the last three are under the 0.002 noise floor.
  The sweep counts frames outside the target moved by more than 0.005: `intro` 65, `balloon` 56, `traintnl` 22, `bomb` 21, `location` 10, `land` 4, `ctry` 0.
- **Pictures**, capture | `main` | painter: [`intro` 2399](images/intro-2399-capture-main-painter.png) (the dots, cockpit and struts as the capture shows them), [`intro` 2410](images/intro-2410-actor-painter-decal-bias.png), [`traintnl` 705](images/traintnl-705-actor-painter-decal-bias.png) (the red top-wing decal and the propeller in front of the fuselage), [`traintnl` 1189](images/traintnl-1189-capture-main-painter.png) (the underside panel, no fin column).

### Step 7: cost

- `mise run ab -- --out work/2026-12/1736_actor-painter --name actor-painter --film <data root>/builds/patch3/VAULT/INTRO.FLM --all <data root>/captures/vault-intro/archives/INTRO.ALL --icd /usr/share/vulkan/icd.d/lvp_icd.json --variant "base DBG_ACTOR_PAINT=0" --variant "paint DBG_ACTOR_PAINT=3" --span 2380..=2440 --adapter lavapipe` ([summary](actor-painter-summary.md)): the render loop's median rises from 413 ms to 559 ms (+35%), 4 of 4 rounds slower, on the cloud container's lavapipe (llvmpipe, LLVM 20.1.2).
  These 61 ticks are a close-up, the aircraft filling much of the view; `[Hypothesis]`: the cost is the CPU sort of each painted actor's triangles per draw, one `draw_indexed` per decal run, and a second, depth-only draw of the actor.
  Not measured on a span without a close actor, nor on a GPU.

### Verdict

- **Adopts** on the heuristic film-mean branch (`DBG_ACTOR_PAINT=3`): every reference film rises (`ctry`, `bomb` and `location` by less than the 0.002 noise floor), no frame falls by more than 0.005, and `intro` 2410's dots, `traintnl` 705's decal and `traintnl` 1189's panel all come out as the capture shows them.
- **What it is**: an actor shape painted in list order, with each `OP_SORT`'s branches in the order its facing flag picks, tested per pixel against what is drawn before it (`Greater`, no depth write), its decal runs keeping the `[I5]` bias against other objects; then its own depth written, decals included.
  With every `SORT` inline first (variant 1) the target index turns negative (−0.0024): `SORT` in facing order is part of the form.
- **Not adopted here**: the prototype stays a switch diff ([cost rule 8](../../../.agents/skills/improving-render-parity/cost-rules.md)).
  Production is an ADR-sized change for the owner (README handoff), so `crates/` and `expected/lavapipe.toml` are unchanged.
- **Lives in**: [`render-model.md`](../../../research/parity/drawing/render-model.md) § 3 (Near surfaces) and § 2 (Sorting inside a shape).
