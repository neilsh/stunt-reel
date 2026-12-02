# Journal: which terrain patch PLAYONE paints later at each border, and its line's row

## 2026-12-02: the walk's order at terrain borders, and terrain lines that follow it

**Question**: which Ground polygon does `PLAYONE`'s scenery walk paint later where two share an edge: between hills, between faces of one hill, and between a hill and flat ground?
Is the region above the flat ground's edges on `balloon` 804-1178 a hill's foot or a farther flat patch?
Does giving the later polygon's terrain line the shared row close the one-row borders of [`terrain-loss.md` § 5](../../../research/parity/drawing/terrain-loss.md#5-balloon-804-1178-terrain-borders-a-row-short-on-one-side) on the evidence-backed track ([#1633](https://github.com/neilsh/stunt-reel/issues/1633), [plan](plan.md))?

**Method**:

* **The handlers.**
  `mise run re-tool -- disasm 0x2360 0x2410` on the unpatched image: `SP_GLEAF` (`0x23BF`) tests its facing (`0x23C5..0x23EC`, `jns 0x23FC` skips the draw), draws through `lcall 0824:3CE3` at `0x23F6`, then loads `[bp+2]` and jumps through the dispatch table (`0x23FC..0x2406`); `SP_GROUND` (`0x2360`) either enters the leaf code with `bp + 0x0C` (`0x23BC`), so its coarse polygon's `next` is the node's, or calls its finer chain (`0x23A1..0x23A8`) and then jumps to `[bp+0x0E]` (`0x23AD..0x23B7`).
  So a chain paints in order, finer patches before the chain after their node, and with `SP_2NODE`'s `ptr` first and a plane's or slope's far side first, any two polygons have the order of the node where their tree paths part.
* **The census.**
  [`scripts/borders.py`](scripts/borders.py) walks the tree's paths to all 158 Ground polygons and, for each pair with two consecutive anchors in common, names the node where their paths part, or `own-fine` for an `SP_GROUND`'s coarse polygon against one of its own finer patches, which `PLAYONE` never draws together (`0x239C`) ([`borders.txt`](borders.txt)).
* **The frame.**
  The renderer change below was built first, with a sweep switch ([`switches/DBG_WALK.diff`](switches/DBG_WALK.diff), never committed) whose values 5 and 6 write each terrain pixel's area into the shape plane, with the rule on and off, and print the frame's ranks.
  [`scripts/border_owner.py`](scripts/border_owner.py) takes `balloon` 1090's terrain pixels whose index differs from the capture's, finds a 4-neighbouring pixel of another area whose index the capture shows there, and says whether that area is painted later or earlier than ours, and each area's kind from its anchors' heights ([`border-owner-balloon-1090.txt`](border-owner-balloon-1090.txt)); it counts apart a pixel where either area is unranked, and there were none.
  Run over the whole page: `border_owner.py balloon 1090 0,0,320,185 <store> <ranks> <PLAYONE.EXE> <MAP.BIN>`, the ranks from the frame's tick 1089 as rendered.
* **The rule.**
  `GroundOrder` (`crates/stunt-core/src/world/ground_order.rs`) records each Ground polygon the scenery walk reaches (`SP_GLEAF`, and an `SP_GROUND`'s coarse polygon, read inline from `SCENERY.scn`), matches it to a `MAP.BIN` area by its anchors, and ranks the areas per frame by the order above from the frame's eye, a polygon facing away left unranked.
  Each terrain corner carries its area and the area across its edge to the next corner (`TerrainRun`, `terrain_word`); the frame's ranks ride in the camera uniform; a terrain line whose area ranks after the area across takes its plane's depth pulled `TERRAIN_EDGE_NEARER` (5%) nearer, every other line as before.
  `DBG_WALK`: `2` the rule off (baseline), `0` on at 5%, `3` on at 0.5%, `1` the order reversed (control).

Track evidence-backed (the handlers' offsets above). Sweep flags, quoted before it ran: `--var DBG_WALK=2,0,3,1 --track evidence --target balloon:804-1178`.

**Result**:

* **The census** ([`borders.txt`](borders.txt)): 235 pairs share an edge, 21 of them a coarse polygon against its own finer patch, leaving 214 that can be drawn together.
  62 part at a plane or slope, their order turning with the eye: 59 between two sloped polygons, 3 with a raised flat one.
  152 have one order from every eye: 22 pairs of a sea-level patch and a hill parting at an `SP_2NODE` (the patch first), and 130 along one chain or across an `SP_GROUND`, 42 of them between two sloped polygons.
* **`balloon` 1090, rule off**: of the 397 terrain pixels ours gets wrong where the capture shows a neighbouring area's index, that area is the later-painted one at all 397; at 86 ours is a flat sea-level patch and the capture's area is sloped, so the region above the flat ground's edge is a hill's foot, not a farther flat patch.
  95 more show no neighbouring area's index.
* **Rule on (5%)**: the later-painted cases fall to 193 (47 of them at the flat ground's edge), and 10 pixels now show ours a row too far, where the capture keeps the earlier patch.
  An earlier build without the facing test left 175 and overshot at 59 (that run's output was not kept); patches facing away, which `PLAYONE` never draws, had been given rows.
* **The sweep** ([`sweeps/terrain-border-walk-order.toml`](sweeps/terrain-border-walk-order.toml), lavapipe, `b7c2039` plus the change):

| `DBG_WALK` | `ctry` | `intro` | `land` | `balloon` | `traintnl` | `bomb` | `location` | mean | target dIdx | down >0.005 |
|---|---|---|---|---|---|---|---|---|---|---|
| `2` (off) | 0.9722 | 0.9569 | 0.9624 | 0.9444 | 0.9605 | 0.9658 | 0.9480 | 0.9586 | | |
| `0` (5%) | 0.9725 | 0.9578 | 0.9637 | 0.9469 | 0.9608 | 0.9662 | 0.9491 | 0.9596 | +0.0018 | 0 |
| `3` (0.5%) | 0.9724 | 0.9576 | 0.9635 | 0.9456 | 0.9608 | 0.9661 | 0.9490 | 0.9593 | +0.0010 | 0 |
| `1` (reversed) | 0.9713 | 0.9561 | 0.9612 | 0.9428 | 0.9601 | 0.9649 | 0.9471 | 0.9576 | −0.0019 | 65 |

* `0` raises every film, `balloon` most (+0.0025), and puts no frame down by more than 0.005; its worst frame is −0.0031 and its worst target frame `balloon` 1025 −0.0025.
  `location` 4995-5149, where #1613's page side put 13 frames down to −0.0105, rises at all 15 scored frames (+0.0023 to +0.0037).
* The reversed order lowers every film, so the gain follows the order, not the pull.
* Pictures of the winner, capture | rule off | rule on: [`images/balloon-804-terrain-border-walk-order.png`](images/balloon-804-terrain-border-walk-order.png), [`882`](images/balloon-882-terrain-border-walk-order.png), [`1025`](images/balloon-1025-terrain-border-walk-order.png), [`1112`](images/balloon-1112-terrain-border-walk-order.png), [`1178`](images/balloon-1178-terrain-border-walk-order.png); each render panel from `b7c2039` plus the change, with the switch.

**Verdict**: adopted, evidence-backed: `winner: DBG_WALK=0 adopts (evidence, film means; target idx +0.0018 attribution; worst target frame -0.0025 balloon:1025)`, the sweep noting the lead is near its ±0.002 noise floor; every film rises and the reversed control falls on every film.
The remaining 193 pixels at 1090 were not split between a steep edge's span end reaching past our one-pixel line and an edge whose neighbour shares only part of it, which the rule does not pair.

**After review**: the sweep measured a build in which a terrain line cut at its first end, by the eye's near or side planes, took the word of its other end, so it compared its patch with the patch across the next edge; the cut end now keeps the first end's word (`world_stream.rs`, with a test).
`mise run parity` at the fixed head (lavapipe): `balloon` 0.9473 (0.9469 before the fix), every other film as in the `0` row above at four decimals, mean 0.9596.
Pictures of each other film at its most raised frame in the sweep, capture | `main` at `fc49d38` | the fixed head, from `mise run frame`: [`ctry` 309](images/ctry-309-terrain-border-walk-order.png), [`intro` 2916](images/intro-2916-terrain-border-walk-order.png), [`land` 298](images/land-298-terrain-border-walk-order.png), [`traintnl` 56](images/traintnl-56-terrain-border-walk-order.png), [`bomb` 2256](images/bomb-2256-terrain-border-walk-order.png), [`location` 562](images/location-562-terrain-border-walk-order.png).

**Departures from [the plan](plan.md)**: the pixel check ran on `balloon` 1090 alone, not on the looking-along frames (`location` 5127, `land` 320, `intro` 1090), and the renderer was built before it; the sweep's rise at all 15 `location` 4995-5149 frames stands in for the looking-along check.
The neighbour travels on the second vertex stream (`ApexVertex`, location 7), not `GpuCorner`, and the ranks ride in the camera uniform (64 rows, +1,024 B), not a storage buffer.
The order went into a new § 6.11, not § 6.10.
`main` gained #1636 (#1634, docs and a shader comment, no pixel change) during the sweep.

**Lives in**: [`world-scene-ground-pass.md` § 6.11](../../../research/playone-exe/world-scene-ground-pass.md#611-the-later-of-two-ground-polygons-owns-their-shared-row) and [`terrain-loss.md` § 5](../../../research/parity/drawing/terrain-loss.md#5-balloon-804-1178-terrain-borders-a-row-short-on-one-side).
