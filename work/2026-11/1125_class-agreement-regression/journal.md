# Journal: class agreement after #1099 (#1125)

The first three entries render on `main` `459f46d2` (`crates` `2904ed01`) with the probe switches in [`switches/DBG_SNAP.diff`](switches/DBG_SNAP.diff), on the RTX 4070 Laptop GPU (driver 621.40) and on the canonical lavapipe (`llvmpipe (LLVM 20.1.2, 256 bits)`, `mesa-vulkan-drivers` `25.2.8-0ubuntu0.24.04.5`, WSL 2 clone `~/stunt-reel` at the same commit plus the switch).
Each film renders with `stuntreel --headless` as `render_film` (`parity_pipeline.py`) builds it, over the tick span of the 2026-11-26 batch's render of that film (`.agents/worktrees/agreement`, `crates` `57fa24d`), and is compared on that batch's tick set, so the tick counts equal the issue's table.
The count per tick is `class_agreement.compare`, the batch's own measure: index-plane pixels that differ between the two classes.
`mise run parity` could not score the renders: the data root's LAND and BALLOON captures were replaced on 2026-11-28 (hash `bc159031dd44` against `references.toml`'s `5228fd202345` for LAND), so those three measured no SSIM, and the batch's SSIM gaps in the issue stand for them; the later entries render on `main` `27fab8c5` and are scored against the captures restored to their pins that day.
Raw figures: [`agreement-variants.txt`](agreement-variants.txt).

## 2026-11-28: The rise is the pixel-centre vertex placement

**Question**: is the 2026-11-26 batch's rise in GPU-against-lavapipe pixels (#1125) caused by #1099, which draws each vertex at the centre of the pixel `PLAYONE`'s projector truncates it to?

**Method**: `DBG_SNAP=off` returns early from `playone_vertex` (#1099) and `snap_edges` (#1197, the terrain's copy of the same placement) in `mode13h.wgsl`, so every vertex keeps its own projection, as before #1099; #1197's per-fragment terrain depth stays.
All seven reference films, both classes, with and without the switch.

**Result**: mean differing pixels per tick, GPU against lavapipe; the pin is `agreement.toml` (`crates` `4d18e7a`, 2026-11-22), the batch is the issue's table (`crates` `57fa24d`):

| Film | Pin | Batch | `main` | `DBG_SNAP=off` |
|---|---|---|---|---|
| CTRY | 3.09 | 8.55 | 8.89 | 3.12 |
| INTRO | 2.25 | 11.94 | 12.35 | 2.09 |
| LAND | 5.23 | 49.59 | 50.08 | 5.22 |
| BALLOON | 4.12 | 53.26 | 54.60 | 4.15 |
| TRAINTNL | 3.84 | 8.59 | 8.39 | 3.62 |
| BOMB | 8.40 | 21.30 | 20.89 | 8.43 |
| LOCATION | 8.60 | 8.12 | 7.59 | 6.22 |

`main` reproduces the batch on every film within 1.34 pixels a tick (BALLOON; the others within 0.53, LOCATION), LAND's 6 ticks over 500 pixels included (525 to 532, largest 715 at 531), on a newer GPU driver (621.40 against the batch's 610.88).
With the placement off, six films are within 0.22 pixels a tick of the pin and LOCATION is 2.38 below it, and no film has a tick over 500.
On the GPU alone the placement moves 2,087.21 pixels a tick on LAND and 2,853.56 on BALLOON.

At `main`, 99.8% of LAND 525 to 532's differing pixels and 99.8% of BALLOON's (every tick) have a 4-neighbour of another index on either class: they are edge pixels.
LAND's hot ticks are an actor toward the view's right edge (99.9% of the pixels in rows 40 to 99; 3,953 of them, 90%, in columns 200 to 319), which a picture of tick 531 (not kept) showed as thin broken streaks on both classes covering different pixels: of 4,389 differing pixels at 525 to 532, 3,799 have the actor layer on exactly one class (1,583 sky against actor, 1,000 terrain against actor), and 88% differ in layer.
BALLOON's are 42,676 pixels that are an actor on both classes (66% of 64,372) and 18,744 a prop against the terrain under it.

**Verdict**: control; with the placement off every film is within 0.22 pixels a tick of the pin or below it, on one render per class.
The switch turns off #1099's placement and #1197's copy of it for terrain together; the batch's tree predates #1197, so its rise is #1099's.

**Lives in**: [`research/parity/lavapipe-pixel-centres.md`](../../../research/parity/lavapipe/lavapipe-pixel-centres.md) section 1.

## 2026-11-28: Vertices off the pixel centre by (5, 3)/256 pixel

**Question**: if the disagreement is the two rasterizers' tie rules on sample points that the placed edges pass through, does moving every placed vertex off the pixel centre remove it?

**Method**: `DBG_SNAP=5,3` draws each placed vertex at `(0.5 + 5/256, 0.5 + 3/256)` within its pixel in place of `(0.5, 0.5)`, in `playone_vertex` and `snap_edges`.
If both rasterizers snap to a 1/256-pixel grid (not checked), the offset survives their snapping; an edge between two such vertices then passes through a pixel centre only when it runs along (5, 3), or is long enough that `5q - 3p` is a multiple of 256 for its direction (p, q).
LAND and BALLOON, both classes.

**Result**: LAND 50.08 to 34.11 pixels a tick (9 ticks over 500, largest 762 at 525), BALLOON 54.60 to 19.89 (largest 445 at 809).
BALLOON's pixels that are an actor on both classes fall from 42,676 to 3,499; its prop-against-terrain pixels stay (18,623 against 18,744).
LAND's actor-on-one-class pixels at 520 to 540 stay: 403.19 pixels a tick there against 392.19.
On the GPU the offset itself moves 243.00 pixels a tick on LAND and 176.92 on BALLOON against `main`.

**Verdict**: rejected as a fix: it leaves LAND at 6.5 and BALLOON at 4.8 times the pin, and moves the render by more than the disagreement it removes, so it would need its own adoption on lavapipe.
It supports the tie-rule reading for BALLOON's in-actor pixels only.

**Lives in**: [`research/parity/lavapipe-pixel-centres.md`](../../../research/parity/lavapipe/lavapipe-pixel-centres.md) section 2.

## 2026-11-28: Capping grazing slides at four times the vertex's distance

**Question**: are the pixels the offset leaves (LAND's actor on one class, BALLOON's prop against the terrain) vertices slid along a ray that grazes their plane, which `playone_vertex` moves up to `PLANE_SLIDE_MAX` (10⁶) ray units, so their depth and `w` are far from the vertex's own?

**Method**: `DBG_SLIDE_RATIO=4` makes `playone_vertex` keep a vertex's own projection when the slid point lies more than 4 times the vertex's distance from the eye; alone, and with `DBG_SNAP=5,3`.
LAND and BALLOON, both classes.

**Result**: alone, LAND 50.07 and BALLOON 54.58 pixels a tick, against 50.08 and 54.60 on `main`; with the offset, 34.10 and 19.88, against 34.11 and 19.89.
On the GPU the cap moves 0.23 pixels a tick on LAND and 0.91 on BALLOON.

**Verdict**: rejected: a cap at 4 times the vertex's distance leaves the disagreement as it was; other caps were not run.

**Lives in**: [`research/parity/lavapipe-pixel-centres.md`](../../../research/parity/lavapipe/lavapipe-pixel-centres.md), Ruled out.

## 2026-11-28: The placement's fidelity on both classes

**Question**: does #1099's placement buy fidelity against the captures, now that all seven reference captures match their `references.toml` pins again?

**Method**: `main` `27fab8c5` (#1229 in) with the switches in [`switches/DBG_TIES.diff`](switches/DBG_TIES.diff), a superset of `DBG_SNAP.diff` that applies to that commit; with no switch set it draws `main`.
`DBG_SNAP=off` turns off #1099's placement and #1197's copy together, as before.
One `mise run parity` per class per variant, every reference film: on the RTX 4070 Laptop GPU (driver 621.40) in the worktree, and on the canonical lavapipe (`llvmpipe (LLVM 20.1.2, 256 bits)`) with `--software-only` in the WSL clone `~/stunt-reel` at the same commit plus the same patch.
Scores are each film's `mean_ssim_scored`, `mean_iou_scored` and `mean_index_agreement_scored` from its `report.json`; agreement is `class_agreement.compare` over the two runs' `build/parity/ours` stores, as the batch measures it, now on each store's own tick set (LAND 1,122 ticks, BALLOON 1,180, TRAINTNL 1,221, LOCATION 8,252, against 1,123, 1,179, 1,222 and 8,251 in the entries above).
The lavapipe run without a switch matches every film's `expected/lavapipe.toml` SSIM to within 0.0000001, so the tree draws what the pin measured.
Raw figures: [`placement-variants.txt`](placement-variants.txt).

**Result**: SSIM on the canonical lavapipe, `main` against the placement off, with the change in mask IoU and index agreement and the GPU's change in SSIM:

| Film | `main` | `DBG_SNAP=off` | SSIM | IoU | Index | GPU SSIM |
|---|---|---|---|---|---|---|
| CTRY | 0.9477 | 0.9404 | -0.0073 | +0.0001 | -0.0040 | -0.0073 |
| INTRO | 0.9247 | 0.9080 | -0.0167 | +0.0004 | -0.0090 | -0.0168 |
| LAND | 0.9418 | 0.9322 | -0.0096 | +0.0007 | -0.0057 | -0.0097 |
| BALLOON | 0.9091 | 0.9075 | -0.0016 | -0.0007 | -0.0077 | -0.0016 |
| TRAINTNL | 0.9221 | 0.9168 | -0.0053 | -0.0003 | -0.0009 | -0.0053 |
| BOMB | 0.9216 | 0.9072 | -0.0144 | -0.0036 | -0.0067 | -0.0148 |
| LOCATION | 0.9179 | 0.9017 | -0.0162 | +0.0014 | -0.0081 | -0.0162 |

The disagreement repeats the first entry's to within 0.03 pixels a tick on every film: `main` LAND 50.11 (6 ticks over 500, largest 715 at 531), BALLOON 54.59; with the placement off LAND 5.21, BALLOON 4.15.

**Verdict**: control.
Turning the placement off lowers every film's SSIM and index agreement on both classes, by 0.0016 (BALLOON) to 0.0167 (INTRO) SSIM on lavapipe, while mask IoU rises on four films; neither #1125 nor ADR 0055 sets a bar for this, so the figures are for the owner's choice between pinning and changing the placement.

**Lives in**: [`research/parity/lavapipe-pixel-centres.md`](../../../research/parity/lavapipe/lavapipe-pixel-centres.md) section 2.

## 2026-11-28: A bias up and left of the pixel centre, and an x-major diagonal

**Question**: placed vertices put triangle edges through pixel centres, where coverage follows each rasterizer's tie rule.
`PLAYONE`'s flat filler fills both ends of every span and row ([`sod-vm-lines-spans.md` section 8.11](../../../research/playone-exe/sod-vm-lines-spans.md#811-polygon-spans-include-both-ends)), which our outlines stand in for, and its edge walkers take the outer pixel of each row's run (section 8.12); a pixel centre on an edge is a tie only for our sampling rasterizers, and how far a wide polygon's fill matches `PLAYONE`'s pixel for pixel was not compared (section 8.11).
Does drawing each vertex a fraction of a pixel up and left of its pixel's centre, which settles an edge's tie as the top-left convention does for every non-horizontal edge when the shift is purely left, restore class agreement without moving our render against the capture?
And since `PLAYONE`'s line `0x7511` is x-major when `|dx| >= |dy|` (section 8.10), does a 45-degree outline between two pixel centres, which `widen_line` (`mode13h.wgsl`) orients by comparing `|dx|` and `|dy|` after float rounding, split the classes?

**Method**: as the entry above.
`DBG_SNAP=a,b` draws each placed vertex at `(0.5 + a/256, 0.5 + b/256)` in its pixel, rows counting down: `-1,0`, `0,-1`, `-1,-1`, `-2,-1`, `-8,-1`, `-4,-4` and `-16,-16`.
`DBG_MAJOR=1` makes `widen_line` take a line as x-major when `|dx|` falls short of `|dy|` by less than a quarter pixel, alone and with `-1,-1`, `-4,-4` and `-1,0`.
Both classes, every film; the movement is the same count between a variant's render and `main`'s on one class.

**Result**: mean differing pixels per tick, GPU against lavapipe, and the GPU render's own movement against `main`:

| Variant | CTRY | INTRO | LAND | BALLOON | TRAINTNL | BOMB | LOCATION | GPU moves |
|---|---|---|---|---|---|---|---|---|
| Pin (2026-11-22) | 3.09 | 2.25 | 5.23 | 4.12 | 3.84 | 8.40 | 8.60 | |
| `main` | 8.89 | 12.35 | 50.11 | 54.59 | 8.39 | 20.89 | 7.58 | |
| `-1,0` | 5.52 | 7.57 | 46.94 | 30.34 | 5.40 | 17.05 | 4.13 | 10.04 to 42.10 |
| `0,-1` | 5.70 | 6.34 | 35.81 | 29.88 | 4.53 | 11.82 | 5.23 | 64.11 to 131.84 |
| `-1,-1` | 4.55 | 4.10 | 34.98 | 20.28 | 3.98 | 12.27 | 3.13 | 43.28 to 96.77 |
| `-4,-4` | 4.31 | 4.38 | 32.58 | 19.95 | 3.87 | 14.48 | 3.35 | 61.32 to 133.79 |
| `-16,-16` | 4.88 | 6.06 | 42.11 | 22.17 | 4.59 | 12.12 | 3.98 | 164.66 to 334.56 |
| `DBG_MAJOR=1` | 8.22 | 11.23 | 54.59 | 53.45 | 6.88 | 20.29 | 6.99 | 0.56 to 6.51 |
| `-4,-4` and `DBG_MAJOR=1` | 3.50 | 3.01 | 33.71 | 18.92 | 2.23 | 14.76 | 2.63 | 60.56 to 133.25 |

Lavapipe's render moves by about as much as the GPU's under each variant (`-4,-4` and `DBG_MAJOR=1`: 57.83 to 133.53 pixels a tick).
Its SSIM changes by -0.0001 (LAND) to +0.0007 (BOMB) under `-1,-1`, rises by +0.0001 to +0.0007 on every film under `-4,-4` with `DBG_MAJOR=1`, and rises on every film under `-16,-16` (+0.0001 CTRY to +0.0016 BALLOON and TRAINTNL).
The pure left shift moves either render least, and of the shifts tried `-1,0` is the one that settles a non-horizontal edge's tie as the top-left convention does; it still moves each class by 10 to 49 pixels a tick, which horizontal edges, the outlines or another tie rule could account for (not traced).
`-2,-1` and `-8,-1` leave LAND at 34.36 and 32.91 and BALLOON at 20.15 and 20.93 ([raw figures](placement-variants.txt)).

**Verdict**: rejected as a fix on its own: with `-4,-4` and `DBG_MAJOR=1`, CTRY, INTRO, TRAINTNL and LOCATION rise less than the batch's flag (1 pixel a tick and a quarter of the pin, `class_agreement.flags`, ADR 0055), but LAND (33.71), BALLOON (18.92) and BOMB (14.76) would still flag.
The bias removes most of the triangle-edge disagreement; what is left is the next entry's.

**Lives in**: [`research/parity/lavapipe-pixel-centres.md`](../../../research/parity/lavapipe/lavapipe-pixel-centres.md) section 3.

## 2026-11-28: The rest is the outline cull on placed points

**Question**: what makes the pixels the bias leaves, LAND's actor on one class and BALLOON's prop against the terrain, differ: a depth tie or a coverage rule (open question 2)?

**Method**: as the entries above, and:

* **Depth readout**: `DBG_DEPTH=hi` and `lo` write the high and low 16 bits of each fragment's depth into the shape plane (terrain's per-fragment depth included); `mise run frame` renders LAND 525 to 532 and BALLOON 720, 809 and 816 with each on both classes at `main`'s placement, and each pixel whose index differs is classed by the two winning depths: one of them 0 (the sky, nothing drawn), within 1e-5 of each other relative (a tie), within 1e-3, or further apart.
* **Outlines**: `DBG_LINES=noworld` drops the world's outline line list, `noquads` collapses every line quad (`FLAG_LINE` corners: the outline quads of the shapes drawn per frame, and `ZLINETO` lines, two-sided and shadow outlines with them), `none` both; on `main`'s placement and with `-1,-1` or `-4,-4` with `DBG_MAJOR=1`.
* **Outline cull**: `DBG_QUAD_OWN=1` gives a line quad's endpoints (`ZLINETO` lines' included) and the apex an outline's cull tests against their own projections, `ends` only the endpoints, `apex` only the apex; `DBG_SLIDE_RATIO=1.5` keeps a vertex's own projection when its slid point lies more than 1.5 times its distance from the eye, `DBG_SLIDE_MIN=0.5` when nearer than half of it; LAND 529 on the GPU with `mise run frame`, then `DBG_QUAD_OWN=1` and `apex` on every film and both classes, alone and with `-4,-4` and `DBG_MAJOR=1`.

**Result**:

* **Depth**: of LAND 525 to 532's 3,799 pixels with an actor on exactly one class, 2,135 have depth 0 on the other (the sky: nothing drawn there) and 1,660 differ in depth by more than 1e-3; 3 tie and 1 lies within 1e-3; of its 584 actor-against-actor pixels, 163 tie.
  BALLOON's 136 prop-against-terrain pixels at 809 and 816 differ in depth by more than 1e-3 (4 within it, none tied), while 392 of its 430 actor-against-actor pixels at 720, 809 and 816 tie.
* **Outlines**: with `-4,-4` and `DBG_MAJOR=1`, collapsing the line quads leaves 2.14, 0.71, 1.20, 2.92, 1.57, 1.15 and 1.81 pixels a tick (CTRY, INTRO, LAND, BALLOON, TRAINTNL, BOMB, LOCATION), while dropping the world's line list leaves LAND at 33.41, BALLOON 18.85 and BOMB 16.13; with `-1,-1` and no outlines at all every film is at 3.05 or below.
  On `main`'s placement `noquads` alone leaves LAND at 15.25 and BALLOON at 26.78.
* **The cull**: at LAND 529 `main` draws dotted streaks in a tree's colours left of the tree, which the capture lacks ([picture](images/land-529-line-quad-streaks.png): capture, `main`, `DBG_QUAD_OWN=apex`); the frame tool's index mismatch is 25.1% there, 22.3% with `apex`, 21.3% with `ends` and 21.4% with `1`, and 25.1% under either slide limit.
  On every film, `apex` alone leaves 7.83, 10.70, 18.89, 38.75, 8.07, 11.33 and 6.99 pixels a tick, LAND with no tick over 500; with `-4,-4` and `DBG_MAJOR=1` it leaves 2.43, 1.01, 1.48, 3.49, 1.94, 1.23 and 1.97, every film under its pin, no tick over 500 (largest 360, LOCATION 780).
  That combination moves lavapipe's render 66.00 (INTRO) to 154.23 (LAND) pixels a tick and the GPU's 68.82 to 145.28, and lavapipe's SSIM by +0.0001 (CTRY), +0.0005, -0.0003 (LAND), +0.0006, +0.0007, +0.0011 (BOMB) and +0.0006, mask IoU by -0.0001 to +0.0003.
  At 529 the crop's actor pixels (rows 40 to 99, columns 200 to 319) number 2,213 on `main`, 1,985 with the placement off, 1,948 with `apex`, 1,988 with `ends` and 1,989 with `1`; `DBG_SLIDE_RATIO=1.5` leaves 2,212 and `DBG_SLIDE_MIN=0.5` changes no pixel.
  `DBG_QUAD_OWN=1` on every film leaves LAND at 11.44 and BALLOON at 24.89 pixels a tick, and changes lavapipe's SSIM by -0.0045 (BOMB) to -0.0155 (INTRO); with `-4,-4` and `DBG_MAJOR=1` it leaves BALLOON at 4.57 and changes SSIM by -0.0041 to -0.0152.

**Verdict**: at the ticks read (LAND 525 to 532, BALLOON 809 and 816), LAND's actor-on-one-class pixels and BALLOON's prop-against-terrain pixels are coverage, not depth ties; the coverage that splits the classes after the bias is the shapes' outline quads, and LAND's hot ticks are streaks the capture lacks, which at 529 go when either a line quad's endpoints or its cull apex keep their own projection, and which the apex's own projection removes from every LAND tick over 500.
`[Hypothesis]`, not traced: the cull test (`is_back_facing`) on three placed points misjudges some polygons' facing, so outlines of faces that should be culled draw.
`-4,-4` with `DBG_MAJOR=1` and `DBG_QUAD_OWN=apex` is a candidate for the owner's option (b): on one render per class it raises no mean or tick flag against the 2026-11-22 pin (`class_agreement.flags`; the GPU driver differs from the pin's 610.88, so a batch would still need `--accept`, and the SSIM gap was not measured) and keeps lavapipe's SSIM within 0.0011 of `main`; neither #1125 nor ADR 0055 sets a bar for its movement or its score, and it was not swept under the adoption rule.
Unplacing the whole line quad with the bias leaves BALLOON 0.45 pixels a tick over its pin, which raises no ADR 0055 flag; its SSIM change is stated above, with no bar from #1125 or ADR 0055 to judge it.

**Lives in**: [`research/parity/lavapipe-pixel-centres.md`](../../../research/parity/lavapipe/lavapipe-pixel-centres.md) sections 3 and 4.
