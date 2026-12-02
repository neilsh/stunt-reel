# Journal: split the terrain loss on TRAINTNL, LAND and BALLOON

## 2026-12-02: what lies under the terrain loss

**Question**: where in each film, and beside what, the terrain class's SSIM loss lies on `traintnl`, `land` and `balloon` (34.7%, 35.4% and 33.0% of their `1 - SSIM` in `expected/lavapipe.toml` at `crates` `51c262b`), and how far its edges sit from the capture's.

**Method**: `main` at `87f76b8` (#1542 merged; `crates` `51c262b`), lavapipe (`VK_DRIVER_FILES` the lavapipe ICD alone, llvmpipe 20.1.2), `mise run parity -- --software-only --films traintnl,land,balloon`: each film equal to its pin, `no drift`.
[`terrain_split.py`](terrain_split.py) recomputes the scorer's 11 x 11, stride-8 windows on the 320 x 240 rescale from the capture's index plane and palette and the render store's (`score.rs`, `ssim.rs`), splits each window's loss among its pixels' classes as `attribute_loss` does, and splits the terrain class two ways:

- **by window context**, what the whole window holds, first match wins: an actor pixel, a props pixel (scenery and ground decals), sky (render layer empty or a capture sky index), ocean, a terrain index edge between ramps (ours or the capture's, `patch-edge`), a terrain index edge within one ramp (`shade-edge`, a step of at most 3 inside one 8-index block), else `flat`;
- **by pixel**, what lies within 2 px of the terrain pixel, in the same order (sky, ocean, actor, prop, then edges within 1 px), with the index mismatch of each group.

Its terrain total equals the report's on every film to five decimals (land 0.01942 against 0.01943 rounded, the others exact), so the windows and classes are the scorer's.
Edge offsets: `mise run parity-probe -- edges` on every scored frame ([`raw/edges-*.txt`](raw/)), tabulated by [`edges_tab.py`](edges_tab.py), which names a frame's terrain pattern by the `y` neighbour counts (one sign on both sides of the centre row, toward the centre on both, or mixed).
A one-pixel whole-page oracle: `terrain_split.py` with a fifth argument `dx,dy` shifts our index and layer planes by one pixel before scoring; [`shift_oracle.py`](shift_oracle.py) keeps, per frame, the best of the four shifts that gains more than 0.002 SSIM.
Runs: [`runs_tab.py`](runs_tab.py) over tick ranges read off the per-frame table (a run is a stretch whose leading window context and terrain level hold; no shot list was used).

**Result** ([`raw/split-summary.txt`](raw/split-summary.txt), per frame [`raw/split-<film>.csv`](raw/)):

| Window context | `land` | `traintnl` | `balloon` |
|---|---|---|---|
| props | **43%** | **48%** | 18% |
| actor | 15% | 25% | **43%** |
| patch edge | 21% | 22% | 21% |
| shade edge | 11% | 2% | 12% |
| sky | 9% | 2% | 5% |
| ocean | 2% | 0% | 1% |
| flat (no edge in the window) | 0% | 0% | 0% |

- Windows with no edge hold 0.00001 to 0.00003 of the 0.019 to 0.028 terrain loss, and the terrain pixels more than 2 px from any edge or other class match the capture's index on all but a rounding 0%: the ground's flat shade is right, and the class's loss is the edges beside it.
  By pixel, those flat pixels still carry 44% to 48% of the class (a window's loss is spread over all its pixels), so the pixel split overstates "flat" and the window split is the one to read.
- The clear two-sided signature of truncation toward the centre is rare: 3.8% of `land`'s terrain loss, 0.9% of `balloon`'s, none of `traintnl`'s ([`raw/edges-tab.txt`](raw/edges-tab.txt)).
  Frames whose capture edges sit a row above ours on one or both sides of the centre hold 40.7% (`land`), 34.3% (`traintnl`) and 23.4% (`balloon`); a row below, 7.6%, 11.7% and 1.0%; the rest is mixed.
- The best one-pixel page shift per frame removes 10% (`land`), 11% (`traintnl`) and 5% (`balloon`) of the terrain loss and raises mean SSIM by 0.0050, 0.0113 and 0.0038 ([`raw/shift-oracle.txt`](raw/shift-oracle.txt)).
  Of the 108 frames where one helps, 107 want ours moved up or left, `(0, -1)` or `(-1, 0)`; one wants it down.
  Each of the four one-pixel shifts applied to a whole film scores worse than none ([`raw/shift-filmwide.txt`](raw/shift-filmwide.txt); `land` 0.9452 as drawn, 0.8996, 0.8781, 0.9362 and 0.9286 shifted).
  The row-low and row-high buckets are a heuristic on the probe's counts, and a one-sided bucket can hold truncation below the centre, so the 3.8% bounds only the two-sided signature.
- `land` 540 and 606 (SSIM 0.806 and 0.862): terrain, props and actors all sit a row low, the capture's edges a row above ours on both sides of the centre (540 terrain: 304 neighbours above-centre away, 650 below-centre toward, 2 and 19 the other way), whole-class shift `(-1, -1)` gaining 0.298 and 0.288 of edge agreement.

Runs ([`raw/runs.txt`](raw/runs.txt); share of the film's terrain loss, then its leading window contexts):

| Film | Ticks | Frames | Share | Leading contexts |
|---|---|---|---|---|
| `land` | 12-155 | 14 | 20.0% | props, shade edge, patch edge |
| `land` | 166-375 | 20 | **35.6%** | patch edge, actor, props |
| `land` | 386-507 | 12 | 5.8% | props |
| `land` | 518-617 | 10 | 19.7% | props, actor |
| `land` | 628-760 | 13 | 8.1% | props |
| `land` | 771-1071 | 28 | 10.7% | props, patch edge |
| `traintnl` | 12-199 | 18 | 28.7% | props, patch edge |
| `traintnl` | 210-276 | 7 | 13.3% | actor, patch edge (the train 10 px off, #1547) |
| `traintnl` | 287-617 | 31 | 27.3% | props |
| `traintnl` | 628-716 | 9 | 13.8% | actor |
| `traintnl` | 727-1002 | 26 | 10.3% | patch edge, props, actor |
| `traintnl` | 1013-1101 | 9 | 0.0% | (no terrain in view) |
| `traintnl` | 1112-1233 | 12 | 6.6% | props, actor |
| `balloon` | 12-254 | 23 | 0.0% | (no terrain in view) |
| `balloon` | 265-452 | 18 | **36.1%** | actor (the balloon's ropes over the ground) |
| `balloon` | 463-595 | 13 | 14.6% | patch edge, props, sky |
| `balloon` | 606-793 | 18 | 7.5% | actor, patch edge |
| `balloon` | 804-1178 | 35 | **41.9%** | actor, patch edge, props |

**Verdict**: control (a measurement; nothing to adopt).
The one-sided pattern, ours low or right and almost never the other way, is the sign #1553 predicts from `PLAYONE`'s 12-bit angle lookup; the next entry tests it.

**Lives in**: [`research/parity/terrain-loss.md`](../../../research/parity/drawing/terrain-loss.md).

## 2026-12-02: the 12-bit angle lookup removes the row-low run

**Question**: how much of the terrain loss, and of each film's loss, goes when the view and actor rotations take their angle words with the low 4 bits cleared, as `PLAYONE`'s builder `0824:04E5` does (#1553)?

**Method**: [`switches/DBG_BAM12.diff`](switches/DBG_BAM12.diff) on `87f76b8`: `DBG_BAM12=1` makes `bam_to_radians` read `raw & 0xFFF0`, which covers the view slot's rotation and roll and every actor's.
`mise run sweep -- --var DBG_BAM12=0,1 --jobs 4` on lavapipe, every film ([`raw/sweep-bam12.txt`](raw/sweep-bam12.txt); [`raw/sweep-bam12-caf-main.txt`](raw/sweep-bam12-caf-main.txt) is the same sweep on `caf9b98`, before #1542, within 0.0009 of it per film).
Then `DBG_BAM12=1 mise run parity -- --software-only --no-build --films traintnl,land,balloon` and `terrain_split.py` on that render ([`raw/split12-summary.txt`](raw/split12-summary.txt), [`raw/split12-<film>.csv`](raw/)); pictures from `mise run frame -- --software-only --no-build --var DBG_BAM12=0,1`.

**Result**:

| Film | SSIM as drawn | 12-bit | Change |
|---|---|---|---|
| `ctry` | 0.9512 | 0.9610 | +0.0098 |
| `intro` | 0.9272 | 0.9441 | +0.0169 |
| `land` | 0.9452 | 0.9496 | +0.0044 |
| `balloon` | 0.9147 | 0.9257 | +0.0110 |
| `traintnl` | 0.9221 | 0.9382 | +0.0161 |
| `bomb` | 0.9335 | 0.9577 | +0.0242 |
| `location` | 0.9252 | 0.9371 | +0.0119 |
| mean | 0.9313 | 0.9448 | +0.0135 |

Mask IoU rises on every film; 101 frames fall by more than 0.005, the worst `land` 562 (−0.1205), `intro` 2729 (−0.1061), `bomb` 3004 (−0.0722) and `land` 551 (−0.0552).
Terrain loss falls from 0.01942 to 0.01773 on `land` (−8.7%, from the unrounded means), 0.02700 to 0.02292 on `traintnl` (−15.1%) and 0.02819 to 0.02322 on `balloon` (−17.6%).
By run, it falls most on `land` 518-617 (−27%; 540 SSIM 0.806 to 0.906, 606 0.862 to 0.947, 606's index mismatch 7.2% to 2.1% of the page and its terrain mismatch 1,446 to 376 pixels by `terrain_split.py`'s count (terrain layer where the capture is not a sky index; `raw/split-land.csv`, `raw/split12-land.csv`), 1,380 to 310 by the picture's legend, which counts by `mise run frame`'s own rule: [picture](images/land-606-capture-main-12bit.png)), `balloon` 265-452 (−25%; 298 0.868 to 0.917, the ropes landing on the capture's: [picture](images/balloon-298-capture-main-12bit.png)) and `traintnl` 287-617 (−23%).
It leaves `land` 166-375 (−2%) and `traintnl` 210-276 (−2%, #1547's train) nearly as they were, and raises `land` 628-760 (+11%) and 771-1071 (+8%).

**Verdict**: control here, not adopted: #1553 owns the change, and this research issue files no fix.
The figures are evidence for #1553: the lookup is most of what puts `land` 540 and 606 a row off, and it is the largest single lever on the terrain class found on these films.

**Lives in**: [`research/parity/terrain-loss.md`](../../../research/parity/drawing/terrain-loss.md).
