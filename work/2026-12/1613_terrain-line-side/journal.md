# Journal: place terrain lines so the later-painted polygon gains the shared row

## 2026-12-02: a terrain line wins its border row when its patch lies below the edge

**Question**: does letting a terrain line win the border row when its patch lies below the edge on the page (`[Hypothesis]` the patch `PLAYONE` paints later at a hill-against-hill border, [`terrain-loss.md` § 5](../../../research/parity/drawing/terrain-loss.md#5-balloon-804-1178-terrain-borders-a-row-short-on-one-side)) close `balloon` 804-1178's terrain borders (#1613)?

**Why the push may not have** (`[Hypothesis]`, from the planes' geometry, not measured): at a ridge each patch's plane runs in front of the other past the shared edge, so with #1611's push of 0 or −1% either patch's line can win the edge's pixel, not only the lower patch's; #1611 measured the facet edges keeping their direction with either push.
A rule that gives the row to one patch needs to know which side of the edge its patch lies on.

**Method**: [`switches/DBG_SIDE.diff`](switches/DBG_SIDE.diff) (never committed).
A world outline keeps each edge in its triangle's winding order (`numbered_boundary_edges`), so a line's provoking vertex is its first end in that order; `vs_edge` passes that end's NDC position flat, and `edge_depth` takes the direction from it to the fragment.
On a shallow edge (more columns than rows), the patch lies below it when the direction runs left to right (`1`) or right to left (`2`, the opposite sign as a control); such a line takes its plane's depth pulled 5% nearer (`1`, `2`), 25% (`3`) or 0.5% (`5`) rather than pushed 25% farther, still no farther than just in front of the ground plane.
Every other terrain line is unchanged.
At `balloon` 1090 (`mise run frame -- --film balloon --ticks 1090 --var DBG_SIDE=0,1,2,3 --crop 160,0,320,100`) the crop's terrain index mismatch is 348 pixels on `main`, 291 with `1`, 448 with `2` and 340 with `3`, so `1`'s sign is the patch below the edge.

Track heuristic (no `PLAYONE` rule read at an image offset for which patch is painted later at a hill border; the page side stands in, as a `[Hypothesis]`, for the walk order of [`world-scene-ground-pass.md` § 6.10](../../../research/playone-exe/world-scene-ground-pass.md#610-flat-sea-level-patches-first-then-hills-and-props-in-walk-order), which was not read for these borders).
Sweep flags, quoted before it runs: `--var DBG_SIDE=0,1,5 --track heuristic --target balloon:804-1178`.

**Result** ([`sweeps/terrain-line-side.toml`](sweeps/terrain-line-side.toml), lavapipe, `main` at `7910b71`):

| `DBG_SIDE` | `ctry` | `intro` | `land` | `balloon` | `traintnl` | `bomb` | `location` | mean | target dIdx | down >0.005 |
|---|---|---|---|---|---|---|---|---|---|---|
| `0` (`main`) | 0.9722 | 0.9569 | 0.9624 | 0.9444 | 0.9605 | 0.9658 | 0.9480 | 0.9586 | | |
| `1` (5% nearer) | 0.9726 | 0.9579 | 0.9636 | 0.9461 | 0.9608 | 0.9665 | 0.9487 | 0.9595 | +0.0016 | 13 |
| `5` (0.5% nearer) | 0.9727 | 0.9579 | 0.9636 | 0.9458 | 0.9608 | 0.9664 | 0.9487 | 0.9594 | +0.0014 | 5 |

* Every film rises with either pull, by +0.0003 (`traintnl`) to +0.0017 (`balloon`, `1`), and no target frame falls (worst +0.0011).
  The heuristic bars are not met: no film reaches +0.002, none +0.004, and the target's index agreement rises +0.0016, not above +0.010.
* At `balloon` 1090, in 13 columns from 250 to 298 (every fourth), `main` starts the region below its uppermost terrain border (164 against 197 or 162, 197 against 198) a row below the capture's in 12; `1` puts it on the capture's row in 8 of those (250, 254, 258, 270, 274, 282, 290, 298) and leaves 4 a row low (262, 266, 278, 286).
  It also shows isolated pixels of another patch's line through the nearer face where that line lies within 5% behind it (rows 42 and 45 of columns 250 and 254); `5` (0.5%) puts 5 frames down more than 0.005 rather than 13.
  Where the upper patch is the one that reaches lower in the capture (the 162/195 border at column 278), the rule, which only lets the lower patch's line win, cannot move it.
* The 13 frames down more than 0.005 are all `location` 4995-5149 (worst 5127, −0.0105): the eye stands a few metres up, looking along the ground at hills in front of a far grey range, and each hill's top line, its patch below the edge, now wins over the range across the ridge and the flat patches along the horizon row, where the capture keeps the farther patch's row (terrain index mismatch 370 to 442 pixels at 5127, `mise run frame -- --film location --ticks 5127 --var DBG_SIDE=0,1`).
  `[Hypothesis]`: the page side matches the later-painted patch when the eye looks down on the hills (`balloon` 804-1178) and not when it looks along them; the walk's order at these borders was not read.

**Verdict**: rejected on the heuristic track (no variant adopts; best `1`, film means short of +0.002 each and target idx +0.0016); reverted.
The open lever left is the evidence-backed form: the patch `PLAYONE`'s walk paints later at each border ([`world-scene-ground-pass.md` § 6.10](../../../research/playone-exe/world-scene-ground-pass.md#610-flat-sea-level-patches-first-then-hills-and-props-in-walk-order)), for which the page side stood in, and which a rule cited at an image offset would let the evidence track judge.

**Lives in**: [`research/parity/drawing/terrain-loss.md` § 5](../../../research/parity/drawing/terrain-loss.md#5-balloon-804-1178-terrain-borders-a-row-short-on-one-side).
