# Journal: draw terrain borders as PLAYONE's inclusive spans do

## 2026-12-02: terrain outlines that take their patch's depth

**Question**: does outlining terrain patches with lines whose depth comes from the patch's own plane, as `fs_terrain` fills them ([ADR 0059](../../../docs/adr/0059-terrain-takes-its-depth-per-fragment-from-its-own-plane.md)), widen terrain's outer borders by the row `PLAYONE`'s inclusive spans add ([`terrain-loss.md` § 4](../../../research/parity/drawing/terrain-loss.md#4-land-166-375-terrain-polygons-a-row-narrower-than-playones-spans)) without the line-list outline's faults (#1578)?

**Does `PLAYONE` fill terrain through `0x7571`?**
Our terrain patches are `MAP.BIN`'s areas (`world/terrain.rs`), which `PLAYONE` draws as Ground polygons from the leaf routine `0xBF23` through the gateway `0:8069` (`lcall` at `0xBF76`), and on `CTRY.FLM` every Ground hit of the `ground-driver` plan found the flat filler `0x7571` in that slot ([`world-scene.md` § 2.2](../../../research/playone-exe/world-scene.md#22-the-driver-slot-live)), which fills both ends of every span and the top and bottom rows ([`sod-vm-lines-spans.md` § 8.11](../../../research/playone-exe/sod-vm-lines-spans.md#811-polygon-spans-include-both-ends)).
So yes, `[Bounded Observation]` for the slot on `CTRY` ticks 280-293; `LAND` was not traced.
Track: evidence-backed, `0x7571`.

**Method**: `main` at `79d8ca0`, lavapipe.
[`switches/DBG_TERRAIN_EDGE.diff`](switches/DBG_TERRAIN_EDGE.diff) (never committed): any value from 1 adds terrain triangles to the world's line-list outline (`outlines_in_world`) and draws the world's base outlines through `fs_dbg_edge`, which, for a terrain line, writes the depth of the patch's plane along the pixel's ray, pushed farther by a share `δ` of the ray's length, and then no farther than 0.1% in front of the ground plane (so a hill's foot line beats the flat ground under it, which `vs_edge`'s slid depth lost to in #1560); other lines keep their depth.
Each MAP.BIN area is one patch with vertices of its own, so a patch's outline is its polygon's border, not its fan's diagonals.
`δ` is 0 for value 1, 0.01 for 2, 0.05 for 3 and 0.25 for 4: a larger `δ` keeps a line from winning over the neighbouring patch across a convex ridge, where its plane runs in front, so that only lines over sky, the ground and farther terrain draw.
Sweep, flags quoted before it ran: `mise run sweep -- --var DBG_TERRAIN_EDGE=0,1,2,3,4 --track evidence --target land:166-375 --record work/2026-12/1578_terrain-borders --topic "terrain plane-depth outlines" --jobs 4`.

**Result** ([figures](sweeps/terrain-plane-depth-outlines.toml)):

| Variant | ctry | intro | land | balloon | traintnl | bomb | location | mean | target dSSIM | down >0.005 |
|---|---|---|---|---|---|---|---|---|---|---|
| `0` (`main`) | 0.9610 | 0.9441 | 0.9496 | 0.9257 | 0.9382 | 0.9577 | 0.9377 | 0.9449 | - | - |
| `1` (`δ` 0) | 0.9616 | 0.9482 | 0.9522 | 0.9285 | 0.9394 | 0.9582 | 0.9424 | 0.9472 | +0.0066 | 25 |
| `2` (`δ` 0.01) | 0.9618 | 0.9481 | 0.9524 | 0.9285 | 0.9394 | 0.9585 | 0.9424 | 0.9473 | +0.0071 | 15 |
| `3` (`δ` 0.05) | 0.9618 | 0.9481 | 0.9524 | 0.9285 | 0.9394 | 0.9586 | 0.9423 | 0.9473 | +0.0071 | 15 |
| `4` (`δ` 0.25) | 0.9616 | 0.9478 | 0.9524 | 0.9285 | 0.9394 | 0.9586 | 0.9423 | 0.9472 | +0.0071 | 16 |

Winner line: `DBG_TERRAIN_EDGE=4 adopts (evidence, film means; target idx +0.0022 attribution; worst target frame +0.0007 land:353; 16 frames down >0.005, listed) (noise floor +/-0.002; winner is ~within noise)`; the "within noise" is between the variants, which differ by at most 0.0004 on any film, not between `4` and `main`.
Every film rises with every variant; `δ` above 0 drops the frames down more than 0.005 from 25 to 15 or 16 and lifts the worst target frame from −0.0006 to +0.0007 to +0.0008.
On `land` 343 (`mise run frame -- --film land --ticks 266,343 --software-only --var DBG_TERRAIN_EDGE=0,1,2,4`) the index mismatch the frame draws as terrain falls from 327 pixels to 106 (`δ` 0) and 129 (`δ` 0.01, 0.25): the row at the hill's foot and under the shore now matches; on 266 from 544 to 410 to 430, with no line inside a hill.

**Verdict**: adopted on the evidence-backed track, value `4` (`δ` 0.25) by the winner line; it becomes `fs_edge` (`TERRAIN_EDGE_FARTHER`, `TERRAIN_EDGE_OVER_GROUND`) and `outlines_in_world` outlining terrain, below.

**Lives in**: [`research/parity/terrain-loss.md` § 4](../../../research/parity/drawing/terrain-loss.md#4-land-166-375-terrain-polygons-a-row-narrower-than-playones-spans), [`sod-vm-lines-spans.md` § 8.11](../../../research/playone-exe/sod-vm-lines-spans.md#811-polygon-spans-include-both-ends).

## 2026-12-02: the adopted change measured on `main` after #1573

**Question**: does the change still adopt on `main` once #1573 (the view's angle words blended one by one) moved every film?

**Method**: the switch's value `4` as committed code (`fs_edge` and `fs_edge_plane` in `mode13h.wgsl`, terrain in `outlines_in_world`, and the viewer looks' edge stages clipping terrain lines away, since they draw terrain without the parity look's plane depth), merged with `main` at `fad9ca3`.
Lavapipe (`llvmpipe (LLVM 20.1.2, 256 bits)`): `mise run parity -- --software-only --jobs 4` with `crates/` checked out at `fad9ca3` (every film equal to its pin, "no drift"), its reports copied aside, then the same on the branch's `crates/` (tree `8f5e146`), then `mise run judge -- <baseline reports> build/parity/report --target land:166-375 --track evidence`.
Pictures: `mise run frame` on each tree for the ticks with the largest SSIM gain on `ctry`, `intro`, `land` and `location` and the largest fall (`intro` 1090), cut to capture, before and after with the index-mismatch panels under them ([`images/`](images/)).

**Result**:

| | ctry | intro | land | balloon | traintnl | bomb | location | mean |
|---|---|---|---|---|---|---|---|---|
| `main` `fad9ca3` | 0.9666 | 0.9501 | 0.9589 | 0.9374 | 0.9562 | 0.9641 | 0.9409 | 0.9534 |
| this change | 0.9676 | 0.9539 | 0.9619 | 0.9407 | 0.9586 | 0.9650 | 0.9458 | 0.9562 |

Winner line: `run=candidate adopts (evidence, film means; target idx +0.0027 attribution; worst target frame +0.0006 land:210; 12 frames down >0.005, listed)`; target dSSIM +0.0068.
The terrain class's loss falls on every film (from the two runs' `loss_by_class`, the same as the repinned `expected/lavapipe.toml` against the old pins: `location` −0.0025, `balloon` −0.0023, `intro` −0.0020, `land` −0.0017, `traintnl` −0.0016, `bomb` −0.0004, `ctry` −0.0003), and sky and ocean fall too (`location`'s ocean most, 0.0047 to 0.0034).
The 12 frames down more than 0.005: `intro` 1090 (−0.0105), 2366, 1079, 2278, 2377, `ctry` 804, 793, 771, 1057, 683, `land` 628 and `location` 7437 (−0.0050).
On `intro` 1090 ([picture](images/intro-1090-capture-before-after.png)) the flat ground's far edge, where the capture shows a one-row strip of the hills' feet and the ocean beyond, is now drawn a row higher across the view: the flat ground's outline (`ground_edge_pipeline`, depth `Always`) covers the row on both sides of the edge, where the span rule adds the far row only once.
`[Hypothesis]`, not tested, for the other `intro` frames, which look along the same shore.
Largest gains, pictured: `land` 266 +0.020, `location` 2234 +0.020, `intro` 2927 +0.018, `ctry` 574 +0.008.

**Verdict**: adopts on `main` too; `expected/lavapipe.toml` repinned on tree `8f5e146`.

**Lives in**: [`research/parity/terrain-loss.md` § 4](../../../research/parity/drawing/terrain-loss.md#4-land-166-375-terrain-polygons-a-row-narrower-than-playones-spans).
