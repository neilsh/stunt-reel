# Journal: intro's shore drawn a row high since terrain outlines

## 2026-12-02: which ground a hill's foot line may cover

**Question**: on `intro` 1090, which polygon draws the row the capture shows as flat ground along the shore, and does keeping terrain lines off flat props draw it (#1592, open question 1 of [`terrain-loss.md`](../../../research/parity/drawing/terrain-loss.md#open-questions))?

**What the row is.**
`mise run frame -- --film intro --ticks 1090 --software-only` on `main` at `66b4174`, the pixels read from the capture and the render store (index, layer).
In columns 20 and 280 the capture draws rows 77 to 79 as hill (index 164, 163) and row 80 as the flat ground's top row: green 193 in column 20, sand 89 in column 280; row 81 on is green.
Ours draws hill on rows 77 to 80 and green from row 81, so the hill reaches a row lower, not the ground a row higher.
With terrain left out of the world's line list (a throwaway switch), row 80 is green and sand again, as in the capture: the row is the hill's foot line, which `fs_edge` holds 0.1% in front of the ground plane (`TERRAIN_EDGE_OVER_GROUND`), not the flat ground's outline, which #1584's journal ([`1578_terrain-borders`](../1578_terrain-borders/journal.md#2026-12-02-the-adopted-change-measured-on-main-after-1573)) named.
The green and the sand there are flat props in the ground pass (layer 3).
On `land` 266, where the hold helps, the ground under the hills' feet is a flat `MAP.BIN` patch (index 195, layer 2).
So `PLAYONE` draws a hill's bottom row over a flat patch there and under a flat prop here; [`world-scene-ground-pass.md`](../../../research/playone-exe/world-scene-ground-pass.md) open question 1 says its tree interleaves patches and props, and which comes first at these two places was not read.
`[Hypothesis]` that flat props are painted after the terrain they border.

**Method**: [`switches/DBG_EDGE_HOLD.diff`](switches/DBG_EDGE_HOLD.diff) (never committed) on `main` at `66b4174`, lavapipe.
`0` is `main`; `1` drops the hold, so a terrain line keeps its pushed plane depth and loses to any ground in front of it; `2` keeps the hold and draws the ground pass's flat props (scenery class prop, fill and outline) 0.2% nearer (clip `z` times 1.002), so a terrain line held 0.1% in front of the ground plane loses to a flat prop but still beats a flat patch.
Index mismatches over the whole view at four ticks (`mise run frame`, variants 0, 1, 2): `intro` 1090 1542, 1328, 1338; `intro` 2366 1414, 1214, 1233; `land` 266 1186, 1395, 1189; `land` 343 1311, 1309, 1315.
Track: heuristic, since no `PLAYONE` rule read at an image offset says which of a prop and a patch is painted after the terrain beside it.
Sweep, flags quoted before it runs: `mise run sweep -- --var DBG_EDGE_HOLD=0,1,2 --track heuristic --target intro:1079-1090 --target intro:2278-2278 --target intro:2366-2377 --record work/2026-12/1592_intro-shore-row --topic "terrain foot line hold" --jobs 4`.

**Result** ([figures](sweeps/terrain-foot-line-hold.toml)):

| Variant | ctry | intro | land | balloon | traintnl | bomb | location | mean | target dSSIM | down >0.005 |
|---|---|---|---|---|---|---|---|---|---|---|
| `0` (`main`) | 0.9722 | 0.9569 | 0.9624 | 0.9444 | 0.9605 | 0.9658 | 0.9480 | 0.9586 | - | - |
| `1` (no hold) | 0.9717 | 0.9553 | 0.9611 | 0.9400 | 0.9585 | 0.9657 | 0.9466 | 0.9570 | +0.0107 | 187 |
| `2` (flat props nearer) | 0.9717 | 0.9572 | 0.9618 | 0.9444 | 0.9604 | 0.9649 | 0.9476 | 0.9583 | +0.0075 | 20 |

Winner line: `winner: none adopts (best DBG_EDGE_HOLD=1: film-mean guard balloon -0.0044)`.
Without the hold every film falls (`balloon` −0.0044, `traintnl` −0.0020, `bomb` only −0.0001; 187 frames down more than 0.005), consistent with the hold putting a hill's foot over the flat patch under it, as on `land` 266.
Drawing flat props nearer lifts `intro` by 0.0003 and the target frames by +0.0075 but costs `bomb` 0.0009, `land` 0.0006, `ctry` 0.0005 and `location` 0.0004: the nudge moves the props' fill too, which then beats terrain fills clamped to the ground plane and raised geometry standing on the props.
At `intro` 1090, 2366 and `land` 266 nudging the flat props' outline alone (`3`) gives the whole of `2`'s change and nudging their fill alone (`4`) none of it (index mismatches 1330, 1214, 1189 for `3`; 1550, 1433, 1186 for `4`), so on `intro` 1090 and 2366 the row the capture shows is the flat prop's outline; `land` 266, where the ground is a flat patch, barely changes (+3 pixels under `3`, none under `4`).

**Verdict**: rejected, by the winner line: `1` fails the film-mean guard, and `2` fails the heuristic track's bars (no film above +0.002, target index +0.0020 under +0.010) with the film mean down.
The hold stays.

**Lives in**: [`terrain-loss.md` § 4](../../../research/parity/drawing/terrain-loss.md#4-land-166-375-terrain-polygons-a-row-narrower-than-playones-spans).

## 2026-12-02: a flat prop's outline over a hill's foot line

**Question**: does drawing only the flat props' outline in front of a held terrain line, leaving their fill at the ground plane, keep `2`'s gain on `intro`'s shore without its losses?

**Method**: the same switch, value `3`: the ground pass's flat-prop outline (`ground_edge_pipeline`) 0.2% nearer, its fill as on `main`, on `main` at `66b4174`, lavapipe.
Track: heuristic, as above.
Sweep, flags quoted before it runs: `mise run sweep -- --var DBG_EDGE_HOLD=0,3 --track heuristic --target intro:1079-1090 --target intro:2278-2278 --target intro:2366-2377 --record work/2026-12/1592_intro-shore-row --topic "flat prop outline over foot line" --jobs 4`.

**Result** ([figures](sweeps/flat-prop-outline-over-foot-line.toml)):

| Variant | ctry | intro | land | balloon | traintnl | bomb | location | mean | target dSSIM | down >0.005 |
|---|---|---|---|---|---|---|---|---|---|---|
| `0` (`main`) | 0.9722 | 0.9569 | 0.9624 | 0.9444 | 0.9605 | 0.9658 | 0.9480 | 0.9586 | - | - |
| `3` (flat-prop outline nearer) | 0.9720 | 0.9575 | 0.9622 | 0.9444 | 0.9605 | 0.9651 | 0.9478 | 0.9585 | +0.0082 | 8 |

Winner line: `winner: none adopts (best DBG_EDGE_HOLD=3: film means short of +0.002 each or +0.004 on one; target idx +0.0022, not above +0.010)`.
`intro` rises by 0.0006 and every target range rises (worst target frame −0.0001), but `bomb` falls by 0.0007 and `ctry`, `land` and `location` by 0.0002; of the 8 frames down more than 0.005, four are `bomb` 2730 to 2795 (worst 2795, −0.0087), two `land` 595 and 606, two `location` 4709 and 4797, not examined.
So a flat prop's outline in front of a hill's foot is right on `intro`'s shore and wrong elsewhere, as an order the tree decides per place would be.

Picture: `intro` 1090, columns 160 to 319, rows 70 to 89, capture, then `0`, `1` and `3`, with the index-mismatch panels under them: terrain mismatches 223, 75, 75 ([picture](images/intro-1090-shore-capture-main-nohold-propoutline.png)).

**Verdict**: rejected by the winner line (heuristic track, no film-mean or target bar met).
The switch's diff now holds values `3` and `4` too.
Two rounds in a row adopted nothing, so the loop stops here ([`loop-rules.md`](../../../.agents/skills/improving-render-parity/loop-rules.md)); the next lever is reading which of the flat prop and the hill `PLAYONE`'s tree paints first at these places.

**Lives in**: [`terrain-loss.md` § 4](../../../research/parity/drawing/terrain-loss.md#4-land-166-375-terrain-polygons-a-row-narrower-than-playones-spans).
