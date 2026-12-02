# Journal: hold a hill's foot line over flat patches but not over flat props

## 2026-12-02: no hold over a flat prop's pixels

**Question**: does holding a terrain line in front of the ground plane only over a flat patch's or the ocean's ground-pass pixels, and not over a flat prop's, draw `intro`'s shore row as the capture does without the losses of #1592's flat-prop nudges?

**Method**: on `main` at `c49c342`, lavapipe.
#1592's loop stopped after two rounds without adoption, naming the tree's order as the next lever; #1602 read that order, and this is the round #1603 files on it, a new loop.
The depth buffer gains a stencil (`Depth24PlusStencil8`).
The ground pass clears the stencil under each slice (`Replace` with reference 0), and a mark pass after each slice increments it under the slice's flat-prop pixels, fill and outline (`fs_ground_prop_mark`, which discards every fragment not of class prop).
The world's outlines then draw twice: through `edge_pipeline` where the stencil is 0, with the hold, and through `edge_over_prop_pipeline` where it is not, with the hold switched off (`TERRAIN_EDGE_HOLD`, a pipeline-overridable constant), so a terrain line there keeps its plane depth pushed 25% farther and loses to the prop.
This treats every flat prop as painted after the hill beside it; `PLAYONE` paints every flat sea-level patch before any hill ([`world-scene-ground-pass.md` section 6.10](../../../research/playone-exe/world-scene-ground-pass.md#610-flat-sea-level-patches-first-then-hills-and-props-in-walk-order)), and at `intro` 1090 and 2366 the shore's tiles after the hills (#1602, `[Hypothesis]`), but a prop on the far side of a hill's split is painted before it.
The switch `DBG_PROP_HOLD` (never committed) gates the mark pass: `0` draws no marks, so the stencil stays 0 and every line takes the hold, as on `main`; `1` draws them.
`mise run frame -- --film intro --ticks 1090 --var DBG_PROP_HOLD=0,1 --crop 160,70,319,89` gives terrain mismatches 221 and 74 in the crop, as #1592's flat-prop outline nudge (`3`) gave 75.
Track: heuristic, since the change paints every flat prop after the hill, which the tree does only for a prop on the eye's side of the split, as #1602's static replay reads it.
Sweep, flags quoted before it runs, `bomb` 2730 to 2795 in the target set as #1603 asks: `mise run sweep -- --var DBG_PROP_HOLD=0,1 --track heuristic --target intro:1079-1090 --target intro:2278-2278 --target intro:2366-2377 --target bomb:2730-2795 --record work/2026-12/1603_prop-hold --topic "no hold over flat props" --images work/2026-12/1603_prop-hold/images --jobs 4`, with `VK_DRIVER_FILES` set to the lavapipe ICD alone.

**Result** ([figures](sweeps/no-hold-over-flat-props.toml)):

| Variant | ctry | intro | land | balloon | traintnl | bomb | location | mean | target dSSIM | target dIdx | down >0.005 |
|---|---|---|---|---|---|---|---|---|---|---|---|
| `0` (`main`) | 0.9722 | 0.9569 | 0.9624 | 0.9444 | 0.9605 | 0.9658 | 0.9480 | 0.9586 | - | - | - |
| `1` (no hold over flat props) | 0.9726 | 0.9577 | 0.9626 | 0.9444 | 0.9605 | 0.9658 | 0.9481 | 0.9588 | +0.0044 | +0.0010 | 0 |

Winner line: `winner: none adopts (best DBG_PROP_HOLD=1: film means short of +0.002 each or +0.004 on one; target idx +0.0010, not above +0.010)`.
`0`'s film means equal #1592's `main` row to four places, so the stencil format alone moves no film mean to four places.
No film falls: `intro` +0.0009, `ctry` +0.0004, `land` +0.0002, `location` and `bomb` under +0.0001, `balloon` and `traintnl` unchanged; no frame falls by more than 0.005 (worst −0.0023), and the 7 frames outside the target that move by more than 0.005 (`intro` 4, `land` 2, `location` 1) all rise.
By range: `intro` 1079-1090 index +0.0020 (SSIM +0.0137, 2 scored frames, both up), 2278 +0.0013 (+0.0013, 1), 2366-2377 +0.0033 (+0.0124, 2, both up); `bomb` 2730-2795 unchanged in all 7 scored frames, so the stencil marks leave their score and index unchanged, unlike #1592's flat-prop nudges (`bomb` −0.0009 and −0.0007).
Without `bomb` in the target set the pooled index gain would be +0.0023, still under +0.010, so the target branch fails on `intro`'s frames alone.
Pictures (capture, `0`, `1`, rendered at `c49c342` with the reverted stencil change): [`intro` 1090](images/intro-1090-no-hold-over-flat-props.png), [2278](images/intro-2278-no-hold-over-flat-props.png), [2366](images/intro-2366-no-hold-over-flat-props.png), [`bomb` 2730](images/bomb-2730-no-hold-over-flat-props.png), [2784](images/bomb-2784-no-hold-over-flat-props.png).

**Verdict**: rejected by the winner line (heuristic track: no film above +0.002 nor one above +0.004, target index +0.0010 under +0.010); the code is reverted and the hold stays over all flat ground.
It is the first form of the foot-line rule with no film down and no frame down by more than 0.005, against #1592's three forms, which each cost the mean, two of them `bomb` by 0.0007 or more.
The gain appears small because the shore row is a single row in a few frames.
A form that follows the tree's order per prop (a prop on the far side of the hill's split keeps the hold), cited at the walk's image offsets, could go on the evidence-backed track, where a film that rises with none falling by more than 0.002 adopts; it was not tried.

**Lives in**: [`terrain-loss.md` § 4](../../../research/parity/drawing/terrain-loss.md#4-land-166-375-terrain-polygons-a-row-narrower-than-playones-spans).
