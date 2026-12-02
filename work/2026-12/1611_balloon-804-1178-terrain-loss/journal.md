# Journal: find what balloon 804-1178's terrain loss is

## 2026-12-02: what lies under balloon 804-1178's terrain loss

**Question**: what makes up `balloon` 804-1178's terrain loss (#1611; open question 1 of [`terrain-loss.md`](../../../research/parity/drawing/terrain-loss.md#open-questions), 42% of the film's on `87f76b8`), split by cause as #1560 split `land` 166-375, and does a fix pass the bars?

**Method**: `main` at `0a58eec` (#1556, #1578 and the #1606 note split merged), lavapipe (`VK_DRIVER_FILES` the lavapipe ICD alone), `mise run parity -- --software-only --films balloon` (SSIM 0.9444064, equal to the pin; [`raw/frame-1090.txt`](raw/frame-1090.txt) holds the variants' scores and the 1090 figures below).
The camera rides above the balloon (actor slot 1, about 16,000 pixels of the page) looking over its crown at the parachutist (slot 0) and the hills beyond.
Scripts in this folder, each run with `mise exec -- uv run python -I` from the repository root on the render store with its `report.json` copied in:

- #1551's [`terrain_split.py`](../1551_terrain-loss-split/terrain_split.py) for the film, then [`run_share.py`](run_share.py) for the run's share and window split ([`raw/run-share-main.txt`](raw/run-share-main.txt)).
- [`balloon_oracle.py`](balloon_oracle.py): #1560's paste oracle with this run's masks: within 2 px of the actor layer after a 3×3 opening (the balloon, the parachutist's body), within 2 px of the thin actor pixels the opening removes (ropes and parachute lines), within 2 px of a prop, within a pixel of a terrain index edge between ramps (patch edge) or within one ramp (shade edge) in either page, a row either side of the skyline, and the rest; each pasted on its own ([`raw/oracle-main.txt`](raw/oracle-main.txt)).
- [`patch_offsets.py`](patch_offsets.py): at each terrain pixel on one of our edges, away from actors and props, whose index differs from the capture's, whether the capture's index is our neighbour's above (the region above reaches a row lower in the capture) or below (the region below reaches a row higher), by edge kind, by whether either page holds the frame's flat ground index there, and by quadrant about the centre (160, 92) ([`raw/offsets-main.txt`](raw/offsets-main.txt)).
- [`mismatch_picture.py`](mismatch_picture.py) draws those pixels: [`images/balloon-1090-edges.png`](images/balloon-1090-edges.png) (capture, ours, the mismatches: red and yellow on an edge between ramps, the region above or below reaching further; blue and green the same within one ramp; magenta on actors and props).

**Result**:

The run now holds 45.4% of the film's terrain loss (0.9039 of the film's 1.9897 summed over its 107 scored frames; the run's 35), 18.7% in 804-1012 and 26.7% in 1013-1178, where the loss per frame rises 1.69 times (0.0196 to 0.0332) as the hills fill more of the view.

| Pasted from the capture | 804-1178 | 804-1012 | 1013-1178 |
|---|---|---|---|
| near an actor's fill (the balloon, the parachutist's body) | 24.4% | 30.1% | 20.4% |
| near thin actor parts (ropes, parachute lines) | 8.3% | 9.3% | 7.7% |
| near a prop, not an actor | 12.2% | 15.0% | 10.2% |
| on an edge between ramps | 31.0% | 30.0% | 31.8% |
| on an edge within one ramp | 21.9% | 14.5% | 27.0% |
| both terrain edge kinds | **53.0%** | 44.5% | **58.9%** |
| a row either side of the skyline | 2.0% | 2.0% | 1.9% |
| the rest | 0.4% | 0.0% | 0.6% |

So half the run's terrain loss lies on edges between terrain polygons, a third beside the actors (the balloon, the parachutist and its lines), an eighth beside props, and almost none at the skyline (unlike `land` 166-375).

Which way those edges are off, over the run's 7,994 mismatched terrain-edge pixels:

| Edge | Pixels | The region above reaches a row lower | The region below reaches a row higher |
|---|---|---|---|
| terrain against the flat ground index (between ramps) | 2,148 | **88%** | 7% |
| terrain against the flat ground index (within a ramp) | 1,332 | **88%** | 3% |
| hill against hill (between ramps) | 573 | 11% | **74%** |
| hill against hill (within a ramp, off the flat ground index) | 3,941 | 0% | **98%** |

The direction holds in both upper quadrants, which hold all but 729 of the pixels; below the centre row the hill rows hold 6 and 169 pixels, and the flat-ground rows are mixed in the lower left (46 pixels, 41% down) and 64% to 84% down in the rest.
So a page or camera offset, which would move every edge one way, does not fit the upper half, and truncation toward the centre, which would flip the direction at the centre row, is barely tested, since few edges lie below it: in the capture the polygon over the flat ground (a hill's foot, or the farther of two flat patches) reaches a row further down, and where two hills or two facets meet the lower one on the page (the nearer at 1090, from the picture) reaches a row further up.
In `images/balloon-1090-edges.png` the green lines are the near faces of the grey range reaching a row higher into the faces behind them, and the yellow the green hill's ridges reaching a row higher into the range behind.
`[Hypothesis]`: that is the later-painted polygon owning the shared row, as `PLAYONE`'s inclusive spans would give it ([`sod-vm-lines-spans.md` § 8.11](../../../research/playone-exe/sod-vm-lines-spans.md#811-polygon-spans-include-both-ends)) with flat sea-level patches painted first and hills in the walk's order, the far side of each split first ([`world-scene-ground-pass.md` § 6.10](../../../research/playone-exe/world-scene-ground-pass.md#610-flat-sea-level-patches-first-then-hills-and-props-in-walk-order)); where the region above the ground's edge is a farther flat patch rather than a hill's foot, that order does not explain it, and the script does not tell the two apart.

**Does the terrain line's push decide it?**
`TERRAIN_EDGE_FARTHER` (25%) keeps a terrain line from winning over the patch across a ridge, which is the row the capture gives the nearer facet.
[`switches/DBG_TE_FARTHER.diff`](switches/DBG_TE_FARTHER.diff) (never committed) sets it to 0 (`1`) or −1% (`2`); `balloon` only, rerun through the oracle and the offsets ([`raw/te1.txt`](raw/te1.txt), [`raw/te2.txt`](raw/te2.txt)):

| Variant | `balloon` SSIM | run terrain loss | hill-against-hill pixels off |
|---|---|---|---|
| `0` (`main`, 25%) | 0.9444064 | 0.9039 | 4,514 |
| `1` (0) | 0.9443533 | 0.8767 (−3.0%) | 4,006 |
| `2` (−1%) | 0.9443857 | 0.8601 (−4.8%) | 4,396 |

The film falls by 0.00005 and 0.00002, the hill-against-hill pixels off fall by about 11% at most and keep their direction (the capture's lower region a row higher in 90% of facet pixels with either), and on 1090 the index mismatch on terrain rises from 814 pixels to 851 and 847 (`mise run frame -- --film balloon --ticks 1025,1090 --software-only --var DBG_TE_FARTHER=0,1,2`).
At 1090 column 250 the capture's green hill starts at row 27 and the region below it at row 29; ours at 28 and 30, and at 28 and 31 with either push: the line, drawn through the pixels the edge crosses, does not reach the row the capture adds outside it, so who wins the depth test does not move the edge.
With the target film down, neither push can adopt on either track, so no seven-film sweep ran (a 1% to 25% push was already alike on every film, #1578).

**Verdict**: control (a measurement); both pushes rejected without a sweep, since `balloon`, the film they target, falls.
The run's terrain loss is half the borders between terrain polygons, most of them a row short on one side (88%, 74% and 98% of mismatched edge pixels by edge kind), the side the later-painted polygon would own in the capture (`[Hypothesis]`), and a third the actors' edges; neither push tried (0, −1%) reaches that row, so the open lever is where a terrain line lies on the page, not its depth.

**Lives in**: [`research/parity/drawing/terrain-loss.md` § 5](../../../research/parity/drawing/terrain-loss.md#5-balloon-804-1178-terrain-borders-a-row-short-on-one-side).
