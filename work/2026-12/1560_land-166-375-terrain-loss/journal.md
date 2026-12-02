# Journal: find what LAND 166-375's terrain loss is

## 2026-12-02: the run's terrain loss is at the borders of terrain polygons, the jet and the props

**Question**: which edges carry `land` 166-375's terrain loss (#1560; 35.6% of the film's on `87f76b8`), what puts each off, and whether #1553's 12-bit angle lookup moves them.

**Method**: `main` at `83e580e` (#1553 merged), lavapipe (`VK_DRIVER_FILES` the lavapipe ICD alone), `mise run parity -- --software-only --films land` (SSIM 0.9496, equal to the pin).
"Without #1553" is [`switches/DBG_BAM16.diff`](switches/DBG_BAM16.diff): `DBG_BAM16=1` makes `angle12` return the whole word, so the view and actor rotations take all 16 bits again (land 0.9452, #1551's figure before the lookup).
Pictures from `mise run frame -- --film land --ticks 166,266,343 --var DBG_BAM16=0,1` and the edge probe over the run's 20 ticks on both renders (`mise run parity-probe -- edges`).
The probe lumps the hills and the flat ground into one terrain class, so its per-class counts came out mixed; three scripts here split them, each run with `mise exec -- uv run python -I <script> <render store with report.json> 166 375 <capture frames dir>`:

- [`edge_rows.py`](edge_rows.py): per column, the capture's row minus ours of two edges: the top of the flat ground (the first row of the frame's ground index, 195 on every frame of the run, the most common index of our terrain in rows 120-184) and the skyline (the first row from the top that is neither sky, 224-239, nor the ocean fill 208); columns where an actor or prop borders either edge are left out.
- [`ground_top.py`](ground_top.py): the ground-top offsets split by what lies just above the ground in the capture: a hill (terrain) or the ocean.
- [`edge_oracle.py`](edge_oracle.py): the terrain loss removed when the capture's indices are pasted into our page in one mask, scored with #1551's [`terrain_split.py`](../1551_terrain-loss-split/terrain_split.py) windows and class rule: within a row of either page's ground top, within a row of either page's skyline (both away from actors and props), within 2 px of our actor layer, within 2 px of our props layer but not of the actor layer, and the rest.
  Each mask is pasted on its own, so the shares overlap a little and need not sum to 100%.

**Result** (raw output in [`raw/`](raw/)):

On `main` the run holds 38.4% of the film's terrain loss (0.6609 of 97 × 0.01773); without #1553 its terrain loss is 1.6% higher, so the lookup barely moves it, as #1551 found.

| Pasted from the capture | `main` | without #1553 |
|---|---|---|
| a row either side of the ground's top edge | **25.7%** | 21.3% |
| a row either side of the skyline | 12.1% | 13.2% |
| both edges together | **36.8%** | 33.7% |
| within 2 px of the jet (actor layer) | 21.3% | 23.5% |
| within 2 px of a prop and not of the jet (runway decals, hangar) | 21.3% | 20.7% |
| everywhere else | 19.8% | 21.5% |

By frame ([`raw/oracle-main.txt`](raw/oracle-main.txt)): 166-221, looking down the runway at the jet's tail, the jet (up to 48%) and the runway decals (28-45%) carry it; from 255 on, with the hills and the shore behind the jet, the ground's top edge carries 14-62% (320: 62%, 343: 50%, 266: 47%).

The edges' offsets over the run's columns ([`raw/edge-rows-main.txt`](raw/edge-rows-main.txt), [`raw/ground-top-main.txt`](raw/ground-top-main.txt)):

- **Skyline**: the capture's is a row or two above ours in 46% of 5,594 columns, the same row in 53%, below in 1% (without #1553: 51%, 48%, under 1%).
- **The ground's top edge under a hill** (the hill's foot): the capture's ground starts a row or more below ours in 73% of 4,695 columns (2,938 one row, 439 two), the same row in 27%, above in 0.1%; without #1553 64% and 34%.
- **The ground's top edge under the ocean** (the shore): the capture's ground starts a row or more above ours in 50% of 971 columns, the same row in 47%, below in 4%.

So the capture's terrain polygons cover about a row more than ours on each of these borders, and the direction does not depend on the side of the centre: a hill reaches higher (skyline) and lower (its foot over the ground), and the ground reaches higher under the ocean.
A page or camera offset would move all three the same way, and truncation toward the projection centre ([`truncated-vertices.md` § 1](../../../research/parity/drawing/truncated-vertices.md#1-where-our-pixels-and-playones-differ)) would move each of these edges down, since all lie above row 92 (our ground's top edge at median rows 30 to 76 over the run, the skyline above it: [`edge_row_range.py`](edge_row_range.py), [`raw/edge-row-range-main.txt`](raw/edge-row-range-main.txt)), which fits only the hills' feet; nor does the angle lookup, which leaves the offsets nearly as they were.
It is what `PLAYONE`'s flat filler predicts, which fills the top and bottom row of every polygon and both ends of every span ([`sod-vm-lines-spans.md` § 8.11](../../../research/playone-exe/sod-vm-lines-spans.md#811-polygon-spans-include-both-ends)), while our terrain and ocean triangles fill only the pixels whose centres they cover and, unlike props and actors, draw no outline in its stead (`outlines_in_world`, `scene_renderer.rs`).
The pictures: [`images/land-343-capture-main.png`](images/land-343-capture-main.png) (capture, `main`; the hill's outline and a full row at its foot differ) and [`images/land-266-capture-main-outlined.png`](images/land-266-capture-main-outlined.png) (capture, `main`, terrain outlined).

**Sweep**: `mise run sweep -- --var DBG_TERRAIN_OUTLINE=0,1,2 --track evidence --target land:166-375 --record work/2026-12/1560_land-166-375-terrain-loss --topic "terrain outlines" --jobs 4`, flags quoted above before it ran; [`switches/DBG_TERRAIN_OUTLINE.diff`](switches/DBG_TERRAIN_OUTLINE.diff) lets `1` outline terrain triangles in the world's line list as props are, `2` ocean too ([figures](sweeps/terrain-outlines.toml)).

| Variant | ctry | intro | land | balloon | traintnl | bomb | location | mean | target dSSIM |
|---|---|---|---|---|---|---|---|---|---|
| `0` (`main`) | 0.9610 | 0.9441 | 0.9496 | 0.9257 | 0.9382 | 0.9577 | 0.9377 | 0.9449 | - |
| `1` terrain | 0.9585 | 0.9448 | 0.9494 | 0.9240 | 0.9383 | 0.9553 | 0.9402 | 0.9443 | −0.0006 |
| `2` terrain and ocean | 0.9584 | 0.9448 | 0.9494 | 0.9240 | 0.9383 | 0.9553 | 0.9402 | 0.9443 | −0.0006 |

Winner line: `none adopts (best DBG_TERRAIN_OUTLINE=1: film-mean guard ctry -0.0026)`; 191 frames fall by more than 0.005, the worst `land` 562 (−0.0345).
On the run, outlining terrain puts the skyline on the capture's row in 83% of columns (from 53%; [`raw/edge-rows-ol.txt`](raw/edge-rows-ol.txt)) and the shore in 75% (from 47%), and halves the skyline's share of the oracle (12.1% to 5.9%), but the hill's foot moves the wrong way (the capture's ground a row or more lower in 82% of columns, from 73%), the terrain loss rises 9% (0.6609 to 0.7184), and the rest of the oracle grows from 19.8% to 28.0% ([`raw/oracle-outline.txt`](raw/oracle-outline.txt)).
In the 266 picture the outlines draw each hill facet's edges as lines in their end vertices' shades inside the hill, where the capture shows none, and speckle the far hills.
`[Hypothesis]`, not tested: the facet lines are the outline drawn after all of a node's triangles, where `PLAYONE`'s spans give a shared edge to whichever polygon draws later; and the foot's line loses to the ground because a line takes its depth from the vertex shader, not from `fs_terrain`'s per-fragment patch plane ([ADR 0059](../../../docs/adr/0059-terrain-takes-its-depth-per-fragment-from-its-own-plane.md)), as the hill's fill does.

**Verdict**: control (a measurement); the outline variant is rejected by the sweep's winner line, as #430's terrain outlines were on 2026-11-12.
The run's terrain loss is the borders of its terrain polygons, about a row narrower in ours than the capture's inclusive spans draw them (37% of the run: the ground's far edge under the hills and the shore, and the skyline), with the jet's (21%) and the props' (21%) edges over the ground; a line-list outline is the wrong form of the span rule for terrain.

**Lives in**: [`research/parity/terrain-loss.md` § 4](../../../research/parity/drawing/terrain-loss.md#4-land-166-375-terrain-polygons-a-row-narrower-than-playones-spans).
