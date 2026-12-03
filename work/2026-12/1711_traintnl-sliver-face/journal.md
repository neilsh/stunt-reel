# Journal: TRAINTNL 1189's sliver face on the underside (#1711)

Every run below is on `main` `6f9a7ae`, lavapipe (`llvmpipe`), against the cloud `captures` archive's `vault-traintnl` capture, ordinal 108 (film tick 1189).
Probes: #1702's [`DBG_PROBES.diff`](../1702_traintnl-underside-gaps/switches/DBG_PROBES.diff) applied with `git apply --reject` (its `DBG_PART=3,4` hunk, replaced by #1706, dropped), plus [`switches/DBG_FACE_DUMP.diff`](switches/DBG_FACE_DUMP.diff) (never committed): `DBG_FACE_DUMP=<file>` writes each decoded shape's polygon list (ordinal, colour, decal flag, gate, vertices) and each facing gate's float dot and replayed verdict for the fin's gates, and `DBG_UNDECAL=<ordinals>` clears the decal flag of those polygons of `0x7F04`.
Pixels are (column, row) of the 320 × 200 page; a face is its display-list ordinal, drawn as ordinal + 1 under `STUNT_DBG_FACE_ID=1`.

## 2026-12-03: face 94 is the tail fin, behind the underside, painted over it by the decal pass

- **Question**: which face is column 160 rows 93 to 100 at 1189, and why does it beat walked face 42 there?
- **Method**: `mise run frame -- --film traintnl --ticks 1189 --software-only` with `STUNT_DBG_FACE_ID=1` and `DBG_FACE_DUMP` set; the dump of `MODEL_7F04.SOD` is [`raw/7f04-polygons.txt`](raw/7f04-polygons.txt) (the faces named here), the fin's gates at the actor's draw [`raw/fin-gates.txt`](raw/fin-gates.txt).
  Then `DBG_UNDECAL=42` on the same command.
- **Result**:
  - `0x7F04`'s list has 236 polygons, under 255, so ordinal 94 is unique; column 160 rows 93 to 100 read 95 (face 94) and the box around them 43 (face 42), as #1702 found.
  - Face 94 is one side of the tail fin: eight points all at model `x = 0`, `y` 0.51 to 0.66, `z` −0.82 to −0.63, colour 16, normal `+x`; face 95 is the same outline with normal `−x`.
    Both are flagged decals, coplanar with the fin's own faces 27, 29, 32 and 33 (all `x = 0`, not decals).
  - At this draw the eye is at model `(0.035, −0.483, 2.434)`, 3.5 cm off the fin's plane, so the fin is edge-on: its replayed gate (#1716) passes face 94 (float dot −0.00043 against a magnitude of 0.042) and fails face 95.
  - Face 42 lies in the plane `y = 0.2728` (`x` ±0.137 to ±0.117, `z` 0.156 to 0.391), between the lower wing's halves 38 and 40 (and 11 and 13 on the other side), which hold `x` beyond ±0.117 only.
    It is flagged a decal, coplanar with them, but no earlier polygon in its plane lies under it: its side edges meet theirs only at the corners `(±0.137, 0.391)`.
  - The ray from the eye to the fin's point `(0, 0.585, −0.72)` crosses `y = 0.2728` at `(0.010, 0.2728, 0.201)`, inside face 42, so face 42 is nearer than the fin on column 160 and hides it in a depth-ordered draw.
  - Under `DBG_UNDECAL=42`, column 160 rows 93 to 100 read 43 (face 42) like the rest of the box, where the capture shows 64, face 42's index, throughout.
- **Verdict**: the column is the tail fin, seen edge-on through the underside's centre panel.
  The centre panel is a decal over no base, so it writes no depth, and the fin, a decal later in the stream, passes against the base depth behind the panel and paints over it.
  This is the overhang [ADR 0046](../../../docs/adr/0046-coplanar-decals-are-drawn-in-an-ordered-pass.md) names among its consequences ("a decal drawn later behind it can paint over the overhang"), here for a whole decal.
  None of the plan's H1 to H4: the gate passes face 94 as a facing test should for an eye on its side, and our render hides nothing that `PLAYONE` drops; the cause is our decal pass (the plan's H5, painted over, on our side).
  `[Bounded Observation]`: one frame.
  `PLAYONE`'s side is `[Supported Inference]`: the fin lies behind face 42 along these pixels' rays, so a painter that orders the two by depth (the `SORT` branches `0x7F04` is built from) draws the panel over it, whether or not it draws the fin there; not traced live.
- **Lives in**: [`aircraft-shading.md`](../../../research/parity/aircraft/aircraft-shading.md) section 1, and [`render-model.md`](../../../research/parity/drawing/render-model.md) section 3.

## 2026-12-03: a decal only over a polygon it shares area with, swept

- **Question**: does flagging a filled polygon a decal only when it shares area in its plane with an earlier coplanar polygon adopt?
- **Track**: heuristic: the rule follows from the painter (a polygon over nothing coplanar covers nothing), not from a `PLAYONE` routine.
- **Variants** ([`switches/DBG_DECAL_AREA.diff`](switches/DBG_DECAL_AREA.diff), never committed): `DBG_DECAL_AREA=0` is `main`; `1e-6` keeps a filled decal only when an earlier coplanar polygon (taken as convex) shares more than 1 mm² of its area, projected off its normal's main axis; lines are unchanged.
- **Target frames**, #1702's: `--target traintnl:1178-1200 --target bomb:950-1300 --target bomb:1580-1910 --target bomb:2840-3160 --target location:130-1240 --target land:0-20 --target intro:1000-1005`.
- **Command**: `mise run sweep -- --var DBG_DECAL_AREA=0,1e-6 --track heuristic --record work/2026-12/1711_traintnl-sliver-face --topic decal-shared-area --images work/2026-12/1711_traintnl-sliver-face/images --crop 109,43,213,115 <targets> --jobs 4`.
- **Result** (figures in [`sweeps/decal-shared-area.toml`](sweeps/decal-shared-area.toml)): `winner: none adopts (best DBG_DECAL_AREA=1e-6: film-mean guard bomb -0.0022)`.

  | Variant (film SSIM) | ctry | intro | land | balloon | traintnl | bomb | location |
  |---|---|---|---|---|---|---|---|
  | `0` | 0.9748 | 0.9640 | 0.9722 | 0.9584 | 0.9633 | 0.9695 | 0.9512 |
  | `1e-6` | 0.9757 | 0.9638 | 0.9723 | 0.9585 | 0.9627 | 0.9673 | 0.9515 |

  - The target mean moves by +0.0001 in index agreement; the worst target frame falls 0.0031.
  - 91 frames fall by more than 0.005 (`bomb` 42, `location` 25, `traintnl` 13, `intro` 11), `bomb` 1915 most (−0.0277); the sweep's pictures are cropped to the fin's box at `traintnl`, so these falls are not attributed.
  - [`traintnl` 1200](images/traintnl-1200-decal-shared-area.png) (capture, `main`, the variant) loses the fin's column and gains a dark patch on the underside's lower left, another polygon that stops being a decal and now wins its tie by depth; [`traintnl` 771](images/traintnl-771-decal-shared-area-guard.png) is that film's worst guard frame.
- **Verdict**: rejected on the `bomb` film-mean guard; which decals the falling frames lose is not attributed.
  A narrower lever for the overhang (writing depth only where a decal lies over no base, or ordering the fin's and panel's `SORT` branches) is left to a new issue.
- **Lives in**: [`render-model.md`](../../../research/parity/drawing/render-model.md) Ruled out.
