# Journal: TRAINTNL 1189's underside gaps (#1702)

Every run below is on `main` `d94ec9b`, lavapipe (`llvmpipe`), against the cloud `captures` archive's `vault-traintnl` capture, ordinal 108 (film tick 1189).
The probes ran with [`switches/DBG_PROBES.diff`](switches/DBG_PROBES.diff) applied (never committed): #1691's `DBG_WALK_CLIP` and `DBG_NO_WORLD`, #1595's `DBG_CORNER` and #1689's `STUNT_DBG_FACE_ID` (its `tessellate.rs` hunk, with the `mode13h.wgsl` part of `DBG_CORNER` placed by hand), plus `DBG_WALK_CLIP=3`, which draws a clipped fragment as `128 +` its face's ordinal + 1 under the face switch, `=4`, which discards face ordinal 36, and `DBG_PART`: 1 collapses every outline quad, 2 every filled triangle, 3 puts a vertex whose slide misses its plane on its pixel's centre at its own depth, 4 collapses such a vertex, 5 culls an outline quad whose triangle winds back at all.
Pixels are (column, row) of the 320 × 200 page; a face is its display-list ordinal, as the face switch draws it (ordinal + 1).

## 2026-12-03: the faces behind the 19 pixels

- **Question**: which of our primitives draws, or fails to draw, each of the issue's 19 pixels: row 93 columns 168 to 173 (capture 64), row 93 columns 175 to 178 and 180 (capture 16), and column 160 rows 93 to 100 (capture 64, ours 19)?
- **Method**: `mise run frame -- --film traintnl --ticks 1189 --software-only` with `STUNT_DBG_FACE_ID=1` and `--var DBG_WALK_CLIP=1,0`, then `--var DBG_WALK_CLIP=3`, `=4`, and with `DBG_WALK_CLIP=0` `--var DBG_PART=1,2`; corners from a `--var DBG_CORNER=0x,0y,0h,…,7h` run with `DBG_WALK_CLIP=0`.
  [`grid.py`](grid.py) prints a box of each store's index and layer planes beside the capture; [`corners.py`](corners.py) reads each actor face's walked corners as the modal value of each corner render over its pixels; `walk_covers` (`stunt_core::sod::gouraud`) on those corners in a throwaway test gives each face's span.
- **Result**: the underside is two walked faces and a flat one: face 36 (corners `(176, 83) (174, 93) (143, 92) (143, 81)`, index 64), face 42 (`(174, 93) (171, 102) (147, 100) (143, 92)`, index 64) below it, and face 38 (not walked, index 16) right of them; column 160 is face 94, flat, index 19.
  - Row 93, columns 168 to 173: face 42's walk covers row 93 from column 143 to 174, face 36's only column 174 there.
    Unclipped, face 36's fragment wins those six; clipped (`=3`) all six are face 36's clipped fragments; with face 36 discarded (`=4`) face 42 still draws none of them.
    Outline quads alone (`DBG_PART=2`, clipped): face 42's top edge runs on row 92 to column 150, row 93 from 151 to 167 and row 94 from 168 to 174, three rows where its walked corners are a row apart, so its fan and outline place the corner `(174, 93)` near row 94.
  - Row 93, columns 175 to 178 and 180: face 38's top row is 94 in ours; the capture's face 38 starts on row 93.
  - Column 160: face 94's fan draws no pixel (`DBG_PART=1`), its outline quad all eight (`DBG_PART=2`); it wins face 42 there with or without the clip, and on row 93 only the unclipped face 36 covers it.
    Culling its outline when its triangle winds back at all (`DBG_PART=5`) leaves the column, so it faces the eye by its own points.
- **Verdict**: the six and the five share a cause, our underside's corners on other pixels than `PLAYONE`'s: face 42's walk covers the six its fan does not reach, and flat face 38 starts a row lower than the capture's on the five; column 160 is a sliver face's outline that `PLAYONE` does not show.
  `[Bounded Observation]`: one frame.
- **Lives in**: [`aircraft-shading.md`](../../../research/parity/aircraft/aircraft-shading.md) section 1.

## 2026-12-03: an actor's corner whose slide misses its plane, on its pixel

- **Question**: why does the fan put face 42's corner `(174, 93)` near row 94, when the walk, from the same floored point, puts it on row 93?
- **Rule**: `PLAYONE`'s register projectors truncate every unclipped vertex's offset toward the projection centre (`idiv`, `0x9CF1` and `0x9D3A`; [`sod-vm-spans.md`](../../../research/playone-exe/sod-vm-spans.md#projected-points-are-truncated-toward-the-centre)), and the walk walks the polygon's truncated corners.
  `playone_vertex` draws a vertex on that pixel by sliding it along the pixel's ray to the plane through it, the horizontal one for a facet within 26 degrees of horizontal (`slide_normal`), and leaves a vertex whose ray does not meet that plane in front of the eye where it projects, unsnapped ([`truncated-vertices.md`](../../../research/parity/drawing/truncated-vertices.md) § 2).
  The underside is near horizontal, and the eye is 1 cm above the plane's origin (`eye y -4.91`, slot 0 at `-4.92`, #1691's scene walk).
- **Method**: `--var DBG_PART=0,3,4` without the face switch.
  [`nineteen.py`](nineteen.py) prints the 19 pixels from each store and counts the crop's pixels that differ from the capture; output [`raw/nineteen.txt`](raw/nineteen.txt).
- **Result**: under `DBG_PART=4` most of face 42's fill and the top of face 38 move, so vertices of both faces miss their slide.
  Under `DBG_PART=3` all 11 row-93 pixels take the capture's index (64 on 168 to 173, 16 on 175 to 178 and 180), and column 160 keeps 19.
  [The picture](images/traintnl-1189-capture-main-noclip-fixed.png) shows the capture, `main`, `main` without the span clip (#1691's renders) and the change shipped below, crop 109,43 to 213,115, four times.
- **Verdict**: the corners of those faces miss their horizontal slide plane, which their pixel's ray grazes at the eye's height, and are drawn where they project, up to a row off the pixel `PLAYONE` truncates them to: for walked face 42 the span clip then drops the fragments outside the walk and cannot add the six walk pixels the fan does not reach, and flat face 38 starts a row low on the five.
  `[Supported Inference]` that the ray grazes the plane: the miss was seen by collapsing missed vertices, not by reading `t` per corner.
- **Lives in**: [`truncated-vertices.md`](../../../research/parity/drawing/truncated-vertices.md) § 2.

## 2026-12-03: snapping the missed corners, swept

- **Question**: does drawing a vertex whose slide misses on its pixel's centre at its own depth adopt, for actors only or for every vertex?
- **Track**: evidence-backed, the truncation rule above (`0x9CF1`, `0x9D3A`).
- **Variants** ([`switches/DBG_SNAP_MISS.diff`](switches/DBG_SNAP_MISS.diff), never committed): `DBG_SNAP_MISS=0` is `main`; `1` puts a missed vertex of an actor's draw (layer 16 up) on its pixel's centre at its own clip `z` and `w`; `2` does so for every vertex `playone_vertex` places.
  Terrain's `snap_edges` keeps `main`'s fallback in all three ([ADR 0059](../../../docs/adr/0059-terrain-takes-its-depth-per-fragment-from-its-own-plane.md)).
- **Target frames**, #1664's with TRAINTNL's three captured ticks around 1189 (1178, 1189, 1200), as the sweep echoed them when it ran: `--target traintnl:1178-1200 --target bomb:950-1300 --target bomb:1580-1910 --target bomb:2840-3160 --target location:130-1240 --target land:0-20 --target intro:1000-1005`.
- **Command**: `mise run sweep -- --var DBG_SNAP_MISS=0,1,2 --track evidence --record work/2026-12/1702_traintnl-underside-gaps --topic missed-slide-snap --images <dir> <targets> --jobs 4`.
- **Result** (figures in [`sweeps/missed-slide-snap.toml`](sweeps/missed-slide-snap.toml)): `winner: DBG_SNAP_MISS=2 adopts (evidence, film means; target idx +0.0000 attribution; worst target frame -0.0043 location:738; 1 frames down >0.005, listed) (noise floor +/-0.002; winner is ~within noise)`.

  | Variant | ctry | intro | land | balloon | traintnl | bomb | location |
  |---|---|---|---|---|---|---|---|
  | `0` | 0.9734 | 0.9617 | 0.9702 | 0.9514 | 0.9612 | 0.9677 | 0.9505 |
  | `1` | 0.9734 | 0.9618 | 0.9702 | 0.9514 | 0.9612 | 0.9677 | 0.9505 |
  | `2` | 0.9731 | 0.9618 | 0.9703 | 0.9514 | 0.9613 | 0.9678 | 0.9506 |

  - `traintnl` 1189 rises from 0.9392 to 0.9432 under `1` and to 0.9432 under `2`.
  - `1` moves no frame by more than 0.005, its worst target frame is −0.0003 and its worst frame −0.0007; read off the table, no film falls by more than 0.002 and `intro` rises, so it passes every guard and the evidence track's film-mean branch too (the judge prints only the winner's verdict).
  - `2` beats `1` by under 0.0001 on five film means (`intro`, `land`, `traintnl`, `bomb`, `location`), ties on `balloon` and loses 0.0003 on `ctry`; it also raises `bomb` 1079 by 0.0065 and `intro` 2223 by 0.0051, which `1` does not move.
  - `2` lowers `ctry` 1036 by 0.0058: it lays a world edge along the field a pixel off (terrain mismatches 117 to 234) while closing 47 of 52 uncovered pixels; `ctry`'s mean falls 0.0003.
  - The sweep's pictures were of `2` and are not kept.
- **Verdict**: `1` ships.
  This is a judgment, not the rule's verdict: the rule names `2`, but its margin over `1` is inside the 0.002 noise floor, which the line marks as unattributable, and `2` changes world vertices, whose missed-slide fallback ADR 0059 keeps for terrain (its Decision) and whose slide [PR 1695](https://github.com/neilsh/stunt-reel/pull/1695) (#1684, open) bounds for raised props; `1` is the change this evidence is about, and `2` goes under Ruled out.
  `mise run judge -- --recheck` on the figures file gives the same line.
  A GPU test, `an_actor_corner_whose_slide_misses_its_plane_is_drawn_on_its_pixel` (`gouraud_walk.rs`), draws a horizontal triangle 0.09 m below the eye whose far corners truncate onto the centre row: it covers rows 92 and 93 with the change and row 93 alone on `main`.
- **Lives in**: [`truncated-vertices.md`](../../../research/parity/drawing/truncated-vertices.md) § 2, [`aircraft-shading.md`](../../../research/parity/aircraft/aircraft-shading.md) section 1.
