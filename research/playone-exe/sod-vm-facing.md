---
summary: "The SOD VM's facing flags and gates (`OP_REJ`, `OP_IFVIS`, `BVIS`, `REJ2D`, `REJVEC`, `BZLT`) and the back-face cull that the span fillers make, with no per-polygon facing test."
sidebar_label: "SOD VM facing & back faces"
---

# `PLAYONE.EXE`: SOD VM Facing Flags and Back Faces

Part of the SOD VM notes: [`sod-vm.md`](sod-vm.md#the-sod-vm-notes) lists them and states the binary and method.

## Facing Flags: `OP_REJ` and `OP_IFVIS`

`[Established]` for the instruction sequences, static, read from `build/re/playone.img` with iced-x86 (2026-11-05, [#74](https://github.com/neilsh/stunt-reel/issues/74)); nothing observed live.
`OP_IFVIS` is not a level-of-detail gate.
Its first operand is the byte offset of a facing flag in `work:0x7C68`, one byte per face, which three earlier opcodes write from the vertex registers.
The section runs while its face points at the eye.

| Opcode | Handler | Reads | Does |
|---|---|---|---|
| `0x017A` `OP_IFVIS` | `0x9BCC` | `flag, size` | `cmp byte [flag + 0x7C68], 0`: nonzero runs the section, zero skips `size` bytes from the size word. |
| `0x0183` `OP_BVIS` | `0x9BB3` | `flag, size` | The inverse: zero runs the section. |
| `0x01B9` `REJ` | `0x9567` | `first, count, count × (a, b, c)` | Normal `n = (a - b) × (c - b)` (`0xB621`, registers at `work:0x4450 + reg`; its three 32-bit components shifted right by one more than the bit length of the largest magnitude's high word, so they fit 15 bits), then `n · (b + o)` in 32 bits, `o` the words at `work:0x8084..0x8088` (read as the object's origin relative to the eye, `[Supported Inference]`: the sign measurement below fits it); flag `first + i` = `0xFF` when negative (`shl dx, 1; sbb al, al`), else 0. |
| `0x01B0` `REJVEC` | `0x94D8` | `first, count, count × (p, b, e)` | The same flag from `(e - b) · (p + o)`, the normal given as two registers; the z term is scaled by `work:0x810A` and the x, y terms shifted by `work:0x810C`. |
| `0x01C2` `REJ2D` | `0x95C0` | `first, count, count × (a, b, c)` | The flag from the sign of the 2D cross product of the projected points (`+6`, `+8` of each register): the screen winding. |
| `0x0318` `BZLT` | `0x9BE5` | `reg, val, size` | `cmp [reg + 0x4454], (val >> work:0x806F) - work:0x8088` (signed, `jg`): a register depth `z` with `z + work:0x8088` above `val >> work:0x806F` runs the section, otherwise it skips `size` bytes from the size word. |

`SORTON` (`0x9183`, operands `first, second, flag`) reads the same table to order its two branches.
It pushes the continuation, the first operand's address plus `first`, then tests `[flag + 0x7C68]`: set (`js`), it runs the branch after the operands, then the one at the second operand's address plus `second`; clear, it swaps them (`xchg cx, si`); each branch's `RETURN` resumes the next.
The reconstruction's VM runs the inline branch first whatever the flag and records each `SORT`'s branches; in the parity look an actor's shape is then painted with each `SORT`'s branches in its flag's order ([ADR 0066](../../docs/adr/0066-actor-shapes-are-painted-in-list-order-in-the-parity-look.md)), and every other shape leaves the cover order to the depth buffer; a CPU painter in `PLAYONE`'s order changed 20 of 49,095 pixels of `location`'s canyon rock 1145 at tick 7019 against a z-buffer.

_Source: [list order explains the BOMB trees, not the canyon rock](../../work/2026-11/1030_close-shape-order/journal.md#2026-11-24-list-order-explains-the-bomb-trees-not-the-canyon-rock)._

The renderer keeps each `REJ` face as `VisibilityCondition::FacesEye { point: b, normal: n }` in model space and draws the section while `n · (b - eye) < 0`, with the eye taken into each actor's space, and into the world's for scenery props, every frame, where no replay below decides it.
An actor's `REJ` face is decided on `PLAYONE`'s integer registers instead, where the decoder can replay them: the decode records the shape's register program (`RegisterTape`: the `OP_VECTORS` points and computed `OP_IPG` cube corners, the cube's negated corners, the vector and centre ops, and each face), and each draw runs it in 16 bits with the draw's words, the Q15 matrix `V · R` with the lens's row scales ([`scene-walk-actors.md` § 7](scene-walk-actors.md#7-the-unit-a-close-actor-is-drawn-in)), the shift `scale_index + s − 16` (held at 0 or more, [the unit a close actor is drawn in](scene-walk-actors.md#7-the-unit-a-close-actor-is-drawn-in)) and the floored origin lifted by the ground offset, then `REJ`'s arithmetic above on the result.
The tape runs every vector op the decode walks, those inside an `IFVIS`, `BVIS` or `BZLT` section included and `SORT` branches in walk order, where `PLAYONE` skips a section whose flag is clear, so a register such a section writes and a later `REJ` reads may differ from `PLAYONE`'s; whether any shape has such a register is unchecked.
The tape also models the `OP_IPG` ground quad `0xB41E`, which floors each product's high word apart before it sums or differences them ([`sod-vm.md`](sod-vm.md#vector-accumulator)).
A face on a register the tape does not model (one `OP_TAP`, the vertical quad, the `OP_IPG` streamer or a `ROT*`-turned load wrote, or a value computed from one, the origin moved by one included) keeps the float test, as do the shadow draw, `REJ2D` and `REJVEC`.

A scenery prop's `REJ` face is replayed too, in the Mode 13h look under a film's camera, unless the shape faces the view (drawn per frame, outside the world walk), the draw's words do not fit, or the shape's scale index is 0 and the shift would be negative (a fallback of ours, not the game's): the world keeps each tape beside the nodes it gates, and the walk runs it with the words `PLAYONE` draws a scenery object with (`0x220B..0x2270` for `SP_LEAF`, `0x2152..0x21D8` for a far `SP_1NODE` stand-in): the view matrix `work:0x80C0` as it is, the object's eye-relative position normalised at `0x31CF` and turned by that matrix, and the shift `scale_index + s − 16` of `0x1B0C`.
The other looks and the free camera keep the plane test.
The far town stand-in `0x06C8` sits behind one `REJ` of this kind: on `TRAINTNL` tick 12 the replay clears its flag, as the capture shows no town there, and on `LAND` tick 12 it sets it, as the capture draws it.
_Source: [world-prop `REJ` replay on the town stand-in](../../work/2026-12/3764_traintnl-horizon-dots/journal.md#2026-12-31-world-prop-rej-replay-on-the-town-stand-in-0x06c8)._
On `BALLOON`'s canopy `0x7F08` the replay with the traced words of #1703 sets flag 150 and clears flag 149 on the three draws checked, our own words at tick 758, two ticks before the first traced draw and then rounded from a float matrix, were within 3 of the traced matrix words and 1 of its origin with the same verdicts, and on lavapipe each of the seven reference films' mean SSIM holds or rises to four places (`traintnl` 0.9620 to 0.9625), no frame down by more than 0.005 (`[Bounded Observation]`, one shape checked against a trace).
_Source: [an integer register replay decides `REJ`'s gates per draw](../../work/2026-12/1707_rej-replay/journal.md#2026-12-03-an-integer-register-replay-decides-rejs-gates-per-draw)._
The float test's sign was measured 2026-11-05: CTRY 0.8645 -> 0.8646, INTRO 0.7973 -> 0.7986; the opposite sign gives 0.8061 / 0.7366, which fixes the sign.
_Source: [parity log](../../work/2026-10/parity-log/log.md)._
The old reading (condition 1 as `D^2 <= 1000 m^2`, everything else drawn) had no binary basis.

The in-shape depth gate is `BZLT` (`0x0318`, handler `0x9BE5`), not `IFVIS`: it reads `reg, val, size` and skips `size` bytes when the register's view depth `z + work:0x8088` is at most `val >> work:0x806F`, so its section is drawn only when far.
The census once stepped over it by 2 words, one short.

**The rest of the gates in `vm.rs`** (2026-11-12, [#235](https://github.com/neilsh/stunt-reel/issues/235)).
`[Established]` for the instruction sequences above, static, read from `build/re/playone.img` with `mise run re-tool -- disasm`; the five gate handlers (`BVIS`, `IFVIS`, `BZLT`, `REJVEC`, `REJ2D`) occur byte for byte in the Patch #3 image the references ran (at `0x8DBE`, `0x8DD7`, `0x8DF0`, `0x87CF`, `0x88B7`).
How each becomes a gate:

* **Sections end `size` bytes from the size word.**
  All three skip with `add si, [es:si]` while `SI` points at the size word (`0x9BBE`, `0x9BD7`, `0x9BFB`).
  `vm.rs` counted from the word after it, one word late, so the opcode at the true end was still gated.
  A section that starts inside another pushes the outer gate, which comes back when the inner section ends; a polygon in the inner section takes the inner gate only, since a mesh node carries one condition.
* **`BVIS`** is the `IFVIS` gate with the face's normal negated: the section draws while the face points away.
  A flag the shape never set leaves the section ungated, as for `IFVIS`.
* **`REJ2D`** is the `REJ` gate of the same triple.
  The handler computes `P2 − P1` with `P1 = (a.x − b.x)(b.y − c.y)` and `P2 = (a.y − b.y)(b.x − c.x)` on the projected points, flag set when negative, so when `cross2(a − b, c − b) < 0` on screen.
  The projector (`0x9CF1`) stores `(x + o.x) · 256 / (z + o.z)` and the same for y, with no sign change.
  For points in front of the eye, that screen sign equals the sign of `((a − b) × (c − b)) · b` in view space, the `REJ` test.
  `[Supported Inference]`: the equality is algebra on the handlers.
  For a triple with a point behind the eye the two can differ, and the renderer keeps the `REJ` form.
* **`REJVEC`** sets `FacesEye { point: p, normal: e − b }`.
  Registers carry the lens zoom: x and y scaled by `m = work:0x8108 / 0x8000`, z shifted right by `c = work:0x810C`.
  The handler shifts the x and y products right by `2c` (`shl cx, 1` at `0x9524`) and multiplies the z product's point term by `work:0x810A = m² · 0x8000` (`0x953F`).
  Each term is then the unzoomed product times `m² / 2^(2c)`, so the sign is that of the model-space `(e − b) · (p − eye)`.
  `[Supported Inference]` for the unit reading.
* **`BZLT`** sets `VisibilityCondition::BeyondDepth { point: reg, depth: val × scale }`, with `scale` the shape's metres per raw unit.
  The vertex loaders store each register as the high word of the Q15 matrix product, shifted right by `work:0x806F` ([cube corners and `OP_VECTORS`](sod-vm-generators.md#model-frame-cube-corners-and-op_vectors)).
  That is half the rotated raw coordinate, and the zoomed depth row also shifts it right by `c`.
  `0x806F` is `CH − CL` from the object entry (`0x9111..0x9113`): the header's scale shift less the view-position shift.
  The origin word `0x8088` is in the same register units.
  So the compare is, to rounding, `true depth / 2^(1 + c) ≤ val × scale` in metres, the same halving and lens shift as the `SP_1NODE` gate ([`lod.md`](lod.md) section 2.2).
  The renderer tests it per frame with [`CameraTransform::view_depth_exceeds`](../../crates/stunt-core/src/contracts/trajectory.rs), from the view taken into the model's space for actors and view-facing props and the world's for gated scenery props.
  `[Supported Inference]` for the units: they are read from the loaders and the entry, and no `BZLT` was traced live.

**`REJ` in the shadow draw** (`[Supported Inference]`, 2026-11-22, [#840](https://github.com/neilsh/stunt-reel/issues/840)).
`REJ` reads the vertex registers, which hold the points the draw matrix produced, so in the shadow draw (`0x1C0D`, [`actor-shadow.md`](actor-shadow.md#1-the-scene-walk-queues-a-shadow)) it tests each face as flattened onto the ground plane, with `o` the shadow's ground point.
Flattened along `y` onto a plane of normal `p`, a face's normal is `(n_y / p_y) p`: with the eye above the plane a face passes when its world normal points up, whatever the eye's side of the unflattened face.
That a handler reads the registers is `[Established]` (static, `0x9567`); that the shadow's registers are the flattened ones follows from `0x1C0D`'s matrix and is not observed in a register dump.
The renderer's shadow draw tests its `FacesEye` gates this way (`faces_flattened` in `stunt-render`'s `mesh.rs`); the view slot of `BRETT.FLM`, whose eye is inside its car, then draws 4,809 of the capture's 4,856 index-0 pixels in rows 150 to 184 on each of its 20 view-slot frames, from 22 (`[Bounded Observation]`, one film), and the seven reference films' `mean_ssim_scored` does not fall (ctry 0.9377 to 0.9385).
`REJVEC` and `REJ2D` are not covered: no census walk reaches them.
_Source: [the shadow draw's facing gates](../../work/2026-11/840_brett-view-slot-shadow/journal.md#2026-11-22-the-shadow-draws-facing-gates-test-the-flattened-face)._

**No census walk reaches any of them.**
On the `sod-census` walk of the corpus's 3,703 unique models, which follows `SORTON`, `GOTO`, `GOSUB` and, with a temporary switch, both arms of every `BVGT`, no walk reaches `BZLT`, `BVIS`, `REJVEC` or `REJ2D`.
With the corrected end, no section starts inside another.
No drawing opcode stands at any section's true end.
The words there are 102,536 `IFVIS`, 13,845 `RETURN`, 3,070 `SORTON`, 713 `LINECOL`, 79 `COLOR`, 37 `PUSHCENTRE`, 36 `BVGT`, 31 `IPG`, 24 `MOVETO`, 3 `GOSUB` and one `0x0333`.
No opcode at a true end draws by itself, though the targets of the 3 `GOSUB` and 36 `BVGT` there were not checked, and `0x0333` is not decoded.
A sweep of the old end against the corrected one scored the seven reference films identically to four decimals.
`[Bounded Observation]` for this walk: `BVLT`'s branch is not followed, and code no branch reaches is not walked.
A raw byte scan for `0x0318` finds hundreds of matches in the `.RES` files, but they are register offsets, since `0x0318` is register 66, not opcodes.
So, on the paths the census walks, the props loss the seven reference films measure ([`attribution.md`](../parity/surveys/attribution.md) section 2) does not come from `BZLT`, `BVIS`, `REJVEC` or `REJ2D`.
A gate behind a `BVLT` branch or in code no branch reaches is not covered.

_Source: [the gate handlers](../../work/2026-11/235_sod-gates/journal.md#2026-11-12-the-gate-handlers), [which stock shapes reach the gates](../../work/2026-11/235_sod-gates/journal.md#2026-11-12-which-stock-shapes-reach-the-gates), [scoring the section end](../../work/2026-11/235_sod-gates/journal.md#2026-11-12-scoring-the-section-end-and-the-gates)._

_Found 2026-11-05 for [#74](https://github.com/neilsh/stunt-reel/issues/74); see the [parity log](../../work/2026-10/parity-log/log.md)._

## Engine Flags After the Facing Flags

`[Established]` for the instructions, static, both builds (2026-12-02, [#1643](https://github.com/neilsh/stunt-reel/issues/1643)); `[Hypothesis]` for the names.
The facing-flag readers index `work:0x7C68` by the stream's operand with no bound, so operands `0x400` to `0x404` read the five bytes after the table's 1024: `work:0x8068`, `0x8069` and `0x806A`, which startup sets to `0xFF` (`0x0DFF..0x0E0B`, Patch #3 `0x0F13..0x0F1F`) and no other instruction names, then the Gouraud byte `0x806B` and the shadow-draw byte `0x806C` ([`memory-map-vm.md`](memory-map-vm.md)).
The `SITools` `.SOD` sources gate sections with `iftrue`/`iffalse` on four names, `complex2`, `complex3`, `gouraudflag` and `shadowflag` (`complex1` is inferred from the byte count, and appears nowhere), and close them with the `ifend` that closes an `ifvis`; the macro file defining them (`\stunt\sodmacs.sod`) is not in the archive, and no compiled copy of a source that uses them was found.
So `iftrue complexN` most likely assembled to `IFVIS 0x3FF + N`, a section `PLAYONE` runs while the byte holds its startup `0xFF`; a `REJ` with a face operand of `0x400` or more would overwrite it, and no `REJ` operand was checked.
No `IFVIS` or `BVIS` in the walked corpus has an operand at `0x400` or above, nor in the scanned corpus one at `0x400..0x404`, so no shape there carries such a section (`SORTON` and the two-flag line handler's operands were not scanned): [`sod.md`](../formats/sod.md) Q-SOD-05 has the census.
`BVLT` and `BVGT` read the bank `work:0x810E + operand` instead, whose operands `0x00`..`0x0E` nothing writes ([`angle-bank.md`](angle-bank.md)).

_Source: [five engine flag bytes follow the facing-flag table](../../work/2026-12/1643_sod-detail-flags/journal.md#2026-12-02-five-engine-flag-bytes-follow-the-facing-flag-table)._

## Back Faces: the Span Test

`[Established]`, static, for the row test, the walk order and the instructions the three bullets below cite, in the unpatched image (`mise run re-tool -- disasm 0xC50E 0xD000`, `0x995C 0x9B78` and `0x7571 0x7700`; the Patch #3 image not read, nothing traced live).
Of the routines read, none computes a normal, a cross product or a signed area: the handlers `POLYZ` (`0x9B78`), `OP_GVPOLY` (`0x995C`) and `GVPOLY16` (`0x9A24`), the vertex copiers `0xC9D4` and `0xC50E`, the span-table builder `0xCA5D`, the gateway `0x8010` and the fillers.
The vertex transform and projection that fill the registers' screen words were not read for this.
The cull is the fillers' row test, applied to a table whose two columns come from walking the vertex list in opposite directions.

* **The span table.**
  `0xC9D4` and the clipper `0xC50E` copy the polygon's screen points, in stream order, into `work:0x4250` (row word, then column word), and both run on into the span-table builder `0xCA5D`.
  From the first topmost vertex it walks the list backward (`sub si,4`) into each row's left word (`[work:0x1952] + 0x0A`, stride 4) and forward (`add si,4`) into its right word (`+0x0C`), skipping horizontal edges, until each walk reaches the bottom row.
* **The test.**
  The flat filler `0x7571` skips a row whose right word is less than its left (`sub ax,cx; jl` at `0x75A1`, [inclusive spans](sod-vm-spans.md#polygon-spans-include-both-ends)); the Gouraud filler `0x75DB` does the same with `inc ax; jg` (`0x7612`, and `0x76DC` on its other route).
  So a polygon fills where its vertices run clockwise on the screen (rows counting down), and a polygon whose vertices run anticlockwise has its left walk on its right-hand edge and skips every row where its two edges are apart.
* **Which end of a run.**
  In the `POLYZ` walks (`0xCC53`, `0xCDAE`, which flat `GVPOLY` routes use too) the backward walker writes the leftmost pixel of each row's run along a shallow edge and the forward walker the rightmost, each half a step from the edge's line (`sar bx,1` at `0xCCBB`, `0xCD40`, `0xCE17`, `0xCEA2`); steep edges step by a midpoint error term (`0xCCF5`, `0xCD76`, `0xCE4E`, `0xCEE4`).
  Over `n` rows with `s = |c1 − c0| / n` in 16.16, the backward walk `0xCC53` writes, on a shallow edge whose column rises, `c0` then `floor(c0 + s/2 + s·(k − 1))` on row `k` and `c1 − (floor(s) >> 1)` on the bottom row; on one whose column falls, `floor(c0 − s/2 − s·k)` from row 0 and `c1` on the bottom row. _Source: [read for #1499](../../work/2026-12/1499_edge-coverage/journal.md#2026-12-01-playones-spans-as-a-render-flat-faces-included)._
  The forward walk `0xCDAE` writes, on a shallow edge (`|c1 − c0| > n`) whose column rises, `floor(c0 + s/2 + s·k)` from row 0 (`0xCE0D..0xCE34`), and on one whose column falls, `c0` then `floor(c0 + s/2 − s·k)` on row `k` (`0xCE91..0xCEC4`).
  On a steep edge both walks keep an error term that starts at `n`, loses `2·|c1 − c0|` a row and, on going below zero, gains `2n` and moves the column a step (`0xCCF5`, `0xCD76`, `0xCE4E`, `0xCEE4`), so row `k` takes `c0 ± ceil(t − 1/2)` with `t = k·|c1 − c0| / n`: the nearest column, a half toward `c0`.
  These are the unclipped rows; each walk's end mirrors the other's, so along shallow edges the spans widen a polygon on both sides alike and along steep edges take the nearest column. _Source: [the forward walk read for #1563](../../work/2026-12/1563_prop-edge-columns/journal.md#2026-12-02-the-column-bias-follows-the-blended-view-angles-low-bits)._
  A Gouraud `GVPOLY` walks its left edge with its own stepper (`0xCB18`), and its right edge with the `POLYZ` forward walk (`jmp 0xCDE6` at `0xCBA6`) unless its top row is clipped.

What this does is `[Hypothesis]`: a static reading of the instructions above, not traced live or seen in a capture.

* **Fill and outline go together.**
  The spans' ends are the only edge pixels `PLAYONE` draws for a polygon, so a back face loses its "outline" with its fill.
  A row still draws where the right-end walker's column reaches the left-end walker's: the row of a lone top or bottom vertex (the left walk's column there is at most the vertex's and the right walk's at least, so at least that pixel draws) and any row where the face is narrower than the runs of its two edges.
* **Zero area.**
  A polygon on one screen row (`[0x41D0] == [0x41D2]`) is drawn by `0xCAB4` as one span from its least to its greatest column, whatever its order.
  A polygon whose points lie on one slanted line is drawn along it by both walks, so it has no facing; whether two walks over different edges of the line round a row a column apart was not worked out.
* **Two vertices** ([two-vertex polygons](sod-vm-lines.md#polygons-of-two-vertices)).
  Both walks follow the same edge, the left walker taking each row's left end and the right walker its right end, so the line draws whatever its vertex order: a two-vertex polygon has no facing test.
* **Clipping (`[Established]`, static).**
  The outcode and projection are [the clipper's](sod-vm-spans.md#the-clip-volume-has-no-near-plane); `0xC6AF` skips bit 0 (`shr cl, 2` at `0xC6BF`) and clips against sides `0` left (`x' = -z'`), `1` top (`y' = -z'`), `2` right (`x' = z'`) and `3` bottom (`y' = z'`), choosing the largest `t` from the outside endpoint.
  `0xC50E` keeps the last exit side, the first entry side and the OR of the visited outside outcodes in `work:0x812C`, `work:0x812A` and `work:0x812B` ([`memory-map-vm.md`](memory-map-vm.md)).
  When `V_{N-1}` starts inside, the loop exits via `0xC567 -> 0xC602` (skipping `0xC5EF`); when `V_{N-1}` starts outside, `0xC5EF` closes `work:0x812C` to `work:0x812A` through `0xC65A`, or falls to `0xC5DA` (`work:0x812B >= 0x1E` and `0xC88E` whole-view test at `0xC5E1`) when `work:0x812C < 0`.
  `0xC65A` steps corners only clockwise (`cl = (cl + 1) & 3` until `cl == ch`, emitting `(col, row) = (-256,-256)` TL for side `0`, `(+256,-256)` TR for `1`, `(+256,+256)` BR for `2`, and `(-256,+256)` BL for `3` relative to `([41C8h], [41CAh])`), and `0xC5FB` (`cmp cl,ch; je 0xC602`) skips it when the exit and re-entry sides are equal, so nothing is emitted then.
  `[Hypothesis]` (not traced live; [Open questions](#open-questions) lists it): otherwise it emits `(ch - cl) & 3` clockwise corners, where `1` is `ch` the clockwise-next side of `cl`, `3` the counter-clockwise-next side and `2` the opposite side, so a CCW back face leaving and re-entering two sides gets those corners rather than the one it passed outside.
  `[Bounded Observation]` (one film): `egalloc-egalloc0`'s capture shows a black square seen all but edge-on, not sky, around what else covers the view, and in a render that gives its back face these corners at most 0.73% of the top 168 rows is black in the capture and not ours, on each captured tick from 826 to 1541.
  _Source: [egalloc-egalloc0's black square](../../work/2026-12/3846_back-face-eye-cut/journal.md#2026-12-28-egalloc-egalloc0s-black-square-fits-the-clippers-clockwise-corners)._
  In `0xCA5D` (`0xCC84..0xCC9A` backward flat, `0xCDE6..0xCDFB` forward flat, `0xCB18..0xCB2C` backward Gouraud, `0xCBD1..0xCBE4` forward Gouraud), horizontal edges (`y_next == y_start`) advance the start vertex, while upward vertices (`y_next < y_start`) are skipped with `(y_start, x_start)` fixed until reaching `y_next >= y_start` (advancing if equal, else stepping a chord to `y_next > y_start`).
  _Source: [clipper corner insertion and integer span model](../../work/2026-11/1278_nonplanar-quads/journal.md#2026-11-28-clipper-corner-insertion-and-integer-span-model)._
* **Vertex rejection.**
  `0xC9D4` gives up on a polygon with any vertex whose clip-flag byte (register `+0x0A`, `work:0x445A`) is set (`0xC9CB`, carry): `POLYZ` draws nothing, and the Gouraud route of `GVPOLY` and `GVPOLY16` retries it through the flat route (`0x99BB`, `0x9A8A`).
  It is a clip test, not a facing test.
  The flat route then fills the polygon with one colour: `GVPOLY16`'s from its first corner's shade, `GVPOLY`'s without reading a shade ([`terrain-shade.md` § 5](terrain-shade.md#5-index-composition)).

The renderer culls whole triangles by their clip-space winding (`FrontFace::Cw`, [`attribution.md` § 6](../parity/surveys/attribution.md#6-back-faces)), the same side.
It culls a per-frame back face's outline with its triangles when the triangle, on its corners' own projections rather than the pixel centres they are drawn at, covers a pixel or more ([inclusive spans](sod-vm-spans.md#polygon-spans-include-both-ends)), and draws none of its rows ([`attribution.md` § 6](../parity/surveys/attribution.md#6-back-faces)).
So a back-facing polygon of a pixel or more whose placed points lie on one row draws no row, unlike the zero-area reading above: LAND 529's capture has no row for such slivers ([`lavapipe-pixel-centres.md` § 4](../parity/lavapipe/lavapipe-pixel-centres.md#4-a-placement-the-classes-agree-on)).
One back face it does fill: in the parity look under the film's camera, a flat polygon of an actor cut at the eye that leaves the view by one side and returns by another takes the corners above ([`back_face.rs`](../../crates/stunt-render/src/back_face.rs)).
_Source: [the polygon span builder read for a facing test](../../work/2026-11/850_playone-back-face-cull/journal.md#2026-11-20-the-polygon-span-builder-read-for-a-facing-test)._

## Ruled out

Each entry in full, with its scores, is in [the journal](../../work/2026-11/distill-sod-vm-lines-spans/journal.md#2026-11-28-the-ruled-out-entries-in-full).

* **`REJ`'s integer rounding as what passes a face our float test fails** (#1703): on `BALLOON`'s canopy wall face at 749, about 0.9 degrees off edge-on (cosine 0.0151), `REJ`'s arithmetic on the model points floored through the view keeps the float sign at 749 on each of 2,592 floor combinations of its modelled registers (`[Supported Inference]`); the face `PLAYONE` passes is set by the floors of the shape's vector program instead ([`sod-vm.md`](sod-vm.md#vector-accumulator); [`REJ`'s own rounding](../../work/2026-12/1703_canopy-rej-integer/journal.md#2026-12-03-rejs-own-rounding-cannot-pass-the-end-walls-face)).
  `REJ` on the traced registers gives the handler's dot on all six draws traced ([the live trace](../../work/2026-12/1703_canopy-rej-integer/journal.md#2026-12-03-the-canopys-vector-program-sets-the-walls-facing-flag)).

* **A per-polygon facing test in `PLAYONE`** ([the span test](#back-faces-the-span-test)): none of the routines [the span test](#back-faces-the-span-test) lists computes a normal or a signed area; the authored facing flags gate sections ([the span builder read](../../work/2026-11/850_playone-back-face-cull/journal.md#2026-11-20-the-polygon-span-builder-read-for-a-facing-test)).
* **Non-planar 4+ vertex polygon triangulation (`DBG_NONPLANAR_QUAD=1,2`)** ([the span test](#back-faces-the-span-test), #1278): on lavapipe neither a vertex-1 fan of the `195` shapes nor dropping their polygons was adopted ([`crossed-quad-0204.md`](../parity/drawing/crossed-quad-0204.md); [round 1 sweep](../../work/2026-11/1278_nonplanar-quads/journal.md#2026-11-28-round-1-triangulation-sweep-on-non-planar-polygons)).

## Open questions

* **Facing flags and depth sections** ([facing flags](#facing-flags-op_rej-and-op_ifvis), [#74](https://github.com/neilsh/stunt-reel/issues/74), [#235](https://github.com/neilsh/stunt-reel/issues/235)).
  Ruled out: `OP_IFVIS` as a distance gate; on the paths the census walks, any of `BZLT`, `BVIS`, `REJVEC`, `REJ2D` or a nested section as a parity lever, since no census walk of the stock shapes reaches one (`[Bounded Observation]`; `BVLT`'s branch and code no walked branch reaches are unchecked).
  Open: a polygon in a nested section takes only the inner gate, and a `GOSUB` or `SORTON` resume restores the current gate but not the outer ones; at `n · (b − eye) = 0` `BVIS` draws in PLAYONE and in neither form here; an `IFVIS` or `BVIS` on a flag its shape never set is drawn, where PLAYONE reads a stale byte; `REJ2D` for a triple with a point behind the eye; no `BZLT` has been traced live.
  The `INTRO.FLM` "conifers drawn as round bushes" grader note (tick 3295, not in the current capture) no longer shows at ticks 3290 and 3301, where ours draws conifers since [#399](https://github.com/neilsh/stunt-reel/issues/399); the capture's conifer field there is denser than ours ([#426](https://github.com/neilsh/stunt-reel/issues/426)).

* **Back faces** ([the span test](#back-faces-the-span-test)).
  Open: how many pixels a back face draws at its apexes and along thin parts; whether live traces confirm `0xC65A`'s `(ch - cl) & 3` CW corner insertion on a corner-clipped back face; whether a collinear polygon of three or more points draws with gaps.
  The 13 frames searched, in `intro`, `balloon` and `bomb`, show a thin part drawn by neither test consistently; the apexes and the other four films' frames were not searched pixel by pixel ([`attribution.md` § 6](../parity/surveys/attribution.md#6-back-faces)), so telling the tests apart needs a trace or a capture made for it.

* **Non-planar 4+ vertex polygons** ([the span test](#back-faces-the-span-test), #1278), decided: no per-vertex polygon index.
  The world path (the baked remainder and the un-baked props' shared meshes) keeps the vertex-0 fan `tessellate.rs` gives both, so `1167` keeps its `location` `7097` wedge; the census and the Round 1 sweep are in [`crossed-quad-0204.md`](../parity/drawing/crossed-quad-0204.md).
  Still open: whether a fan change (a separate decision) or a live trace of what `PLAYONE` draws for the quad would change this; Round 1's vertex-1 fan was measured before #1291 with every prop baked, not under `Bake::Shared`, where no change is expected since the fan is set before the bake, and the winding test's own effect on `7097` is untested.
  _Source: [the owner stops Round 2 at per-frame shapes](../../work/2026-11/1278_nonplanar-quads/journal.md#2026-11-28-the-owner-stops-round-2-at-per-frame-shapes); the reasoning in full: [the journal](../../work/2026-11/distill-sod-vm-lines-spans/journal.md#2026-11-28-the-owner-stops-non-planar-polygons-at-per-frame-shapes)._
