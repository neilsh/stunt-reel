# Journal: which of flat ground and the hill beside it PLAYONE paints later

## 2026-12-02: the tree paints flat patches first and the shore's tiles after the hill

**Question**: at `intro` 1090 and 2366 and `land` 266, which does `PLAYONE`'s scenery walk paint later, the hill whose foot line our render holds in front of the ground plane or the flat ground under it ([`terrain-loss.md`](../../../research/parity/drawing/terrain-loss.md#open-questions) open question 1, [`world-scene-ground-pass.md`](../../../research/playone-exe/world-scene-ground-pass.md#open-questions) open question 1)?

**Method**: a replay of the walk from the frame's eye, read off the image, with no breakpoint run.
[`scripts/fullwalk.py`](scripts/fullwalk.py) extends `scene_tree.walk_slot`'s walk (far side of a plane or slope first, `SP_2NODE` `ptr` then `next`, as [`scene-walk-actors.md`](../../../research/playone-exe/scene-walk-actors.md) section 2 reads them) with the Ground polygons in visit order.
A `SP_GLEAF` is drawn when `n · floor(eye) − d < 0`: `0x23C5..0x23EC` sums the products of the normal with the eye words `[0x2A6A]`, `[0x2A6E]`, `[0x2A72]`, subtracts the 32-bit distance and `jns 0x23FC` skips the draw (`mise run re-tool -- disasm 0x23BF 0x2400`, unpatched).
The eye, target and camera come from `mise run scene-walk -- corpus/stuntisl/VAULT/<FILM>.FLM --tick <t>` and `stuntreel export-gltf --film` on `main` at `0569a64`, with the capture's `.ALL`; rows are ray-cast from that camera with the projection centred on row 92.5 of the 185-row view ([`scripts/shore.py`](scripts/shore.py), [`scripts/foot.py`](scripts/foot.py)), so a row may be off by one.
Every script runs from the repository root as `mise exec -- uv run python -I <script> <scripts dir> <PLAYONE.EXE> <MAP.BIN> ...` (each file's docstring); `PLAYONE.EXE` is the data root's unpatched `corpus/stuntisl/PLAYONE.EXE`, `MAP.BIN` FreeFlight's `SIDATA` copy.

**The films' tree is the one replayed.**
The reference films play the Patch #3 build; its tree, found at image `0x20730`, equals the unpatched image's at `0x22860` in all 29,558 words ([`scripts/patch3_tree.py`](scripts/patch3_tree.py)).

**Every flat sea-level patch is painted before any hill and any prop, from any eye.**
The root `SP_2NODE` (`0x0000`) has `ptr` `0x0006` and `next` `0x0622` ([`scripts/split.py`](scripts/split.py)).
The `ptr` subtree holds 49 `SP_GLEAF` and 7 `SP_GROUND` nodes and nothing else: no plane, no slope, no `SP_LEAF`.
Its 56 polygons are all flat at height 0 (normal `(0, n, 0)`, distance 0).
The `next` subtree holds the other 102 Ground polygons, 13 flat but raised (distance not 0) and 89 sloped, with all 680 `SP_LEAF` nodes and every plane and slope.
`SP_2NODE` visits `ptr` and then `next` with no eye test ([`world-scene-ground-pass.md`](../../../research/playone-exe/world-scene-ground-pass.md) section 6.6), so the 56 flat patches come first in every frame.

**`land` 266: the hill is painted after the flat patch.**
`foot.py` with the eye `(-5693.46, -15.09, 6893.42)` (DOS axes) finds the hill-to-flat step at rows 46 to 48 in 23 of the 32 columns 5 to 315 every 10 (the others, 195 to 275, show no hill over flat ground): hills `MAP.BIN` 26, 3 and 2 (walk positions 16,489, 16,942 and 16,940) over flat patches 25, 28 and 1 (positions 6, 29 and 30; colour 195).
That order is the root split's, so the hold that puts a hill's foot line over a flat patch is `PLAYONE`'s order everywhere, not on `land` 266 alone.

**`intro` 1090 and 2366: the shore's tiles are painted after the hill.**
The eye is `(-3490.99, -0.39, 2489.94)` at both ticks.
`shore.py` in columns 10 to 310 every 30 (1090) and every 50 (2366) finds the hill's foot at row 79 (1090) or 80 (2366) in every column `shore.py` read but one (1090 column 70, 2366 column 10, where the step is at row 61 or 67 onto something other than flat ground), on `MAP.BIN` 46 (`SP_GLEAF` `0x1CE6`, colour 164) in the left columns and 5 (`0x7620`, 163) in the rest, 681 to 4,371 m away.
Under the foot row the ground ray meets `MAP.BIN` record 4 (flat, colour 195), and the `SCENERY2` tiles `0x0395`, `0x0398`, `0x039B`, `0x039F` and `0x03A0`, flat at height 0 (`export-gltf --shape` of each), cover the ray, the farthest of them out to between 570 and 1,010 m.
At 1090 the tiles' walk positions are 51,843 to 52,010 and the hills' 47,800 (46) and 50,900 (5) of 52,209 steps; at 2366, 51,505 to 51,672 against 47,818 and 50,562.
In every column read, every tile on the ray is painted after the hill.
Their paths part at slopes, not at `SP_2NODE`s ([`scripts/paths.py`](scripts/paths.py)): hill 5 from the tiles at `SP_VSLOPE` `0x75E8` (words −8960, −3514) and hill 46 from them at `SP_HSLOPE` `0x062C` (11233, 2064), each hill on the slope's greater (`ptr`) side and the tiles on its lesser (`next`) side.
The eye is on the lesser side of both ([`scripts/sides.py`](scripts/sides.py)), and the walk visits the far side first, so the order is the eye's: from the shore's side of these slopes the hills are painted first and the tiles over them.
`[Hypothesis]` that the capture's row 80 is the tiles' top row painted over the hill's last row; in ours it is their outline, by #1592's outline-alone split (green 193, sand 89).

**Why ours differs.**
Our ground pass draws the tiles and patches first with `CompareFunction::Always`, and `fs_edge` then holds the hill's foot line 0.1% in front of the ground plane along the pixel's ray (`TERRAIN_EDGE_OVER_GROUND`), so the line covers any flat ground there, patch or prop.
That is `PLAYONE`'s order for a patch, and the reverse of it for a prop the walk paints after the hill.
At 1090, column 20 and 280, the ray through row 80's top edge meets the ground plane 213 m out and its centre 103 m out ([`scripts/ground_hit.py`](scripts/ground_hit.py)), inside the footprint of tile `0x0398` (walk position 52,002) by `shore.py`'s test; which ground-pass slice drew our pixel there was not read.

**Not read**: `intro` 1079, 2278 and 2377; which flat props `bomb` 2730 to 2795 hold, where #1592's flat-prop outline in front of the hold lost (`shore.py` finds the hill foot at `bomb` 2730 in columns 160 to 310 with every flat prop on the ray painted after the hill, but those props lie 18 to 158 m out against a hill 1.9 to 4.1 km away; at 2795, looking down, it finds no hill foot).

**Tier**: `[Established]` for the tree's shape and so for the sea-level patches coming first; `[Hypothesis]` for the hill-then-tiles order, a static replay at one eye that takes an `SP_1NODE` as far past twice its `splitdist`.
The handlers were read in the unpatched build; in Patch #3 the leaf handler is at `0x24D2` and differs only in its `DS` offsets and call target (the fresh review's read), and the plane and slope handlers were not compared.

**Verdict**: the order is the tree's, and a renderer rule could follow it (untested): flat sea-level patches always first, then hills and props in the walk's eye-dependent order, where a prop on the eye's side of the split is painted after the hill.
The renderer change is [#1603](https://github.com/neilsh/stunt-reel/issues/1603).

**Lives in**: [`terrain-loss.md` § 4](../../../research/parity/drawing/terrain-loss.md#4-land-166-375-terrain-polygons-a-row-narrower-than-playones-spans) and [`world-scene-ground-pass.md` section 6.10](../../../research/playone-exe/world-scene-ground-pass.md#610-flat-sea-level-patches-first-then-hills-and-props-in-walk-order).
