---
summary: "The SOD VM's two-vertex polygons, `ZLINETO` lines and `DOT` points: one pixel wide at any distance, and how the renderer draws them as screen-space line quads."
sidebar_label: "SOD VM lines"
---

# `PLAYONE.EXE`: SOD VM Lines, Two-Vertex Polygons and Dots

Part of the SOD VM notes: [`sod-vm.md`](sod-vm.md#the-sod-vm-notes) lists them and states the binary and method.

## Polygons of Two Vertices

`[Supported Inference]`, static (the unpacked image read with `mise run re-tool -- disasm`; no live trace of a two-vertex polygon, and no capture).
The instruction sequences are `[Established]`; what they do for a count of 2 is read from them.
`POLYZ` (`0x9B78`) has no count test of its own.
It calls the routine at `[0x8080]` and, on no carry, the flat gateway `0:8010` (`0x8010`), which calls the driver slot `[0x2246]`.
`0x9100` ([`light.md` § 1.1](light.md#11-the-entry-decodes-but-it-is-handed-its-light)) sets `[0x8080]` to `0x4794` or `0x42CE`, VM-segment offsets, so image `0xC9D4` (chosen when `0x9100`'s bounding test passes; it rejects a vertex whose flag is set) or `0xC50E` (the clipping variant, read for its operand reads only, [`SHADE` colour](sod-vm.md#polygon-colour-at-shade-time)).
The slot `0x2246` is the fourth word of the vector table copied from `DS:0x10A4` ([`palette-fade.md` § 4](palette-fade.md#4-driver-vector-table)), `0x7571`.

* **The edge builder takes a count of two.**
  `0xC9D4` reads the count into `CX`, copies each vertex's two screen words into a table at `work:0x4250` (written twice, `4 * count` bytes apart, so a walk wraps), and runs its vertex loop with `dec cx` before `loop`.
  That loop is right for two or more vertices.
  For a count of 0 or 1 it wraps `CX` to `0xFFFF` and reads some 65,000 words past the stream, writing 4 bytes per vertex into the table at `work:0x4250` as it goes.
  No shipped shape does (the census finds none), so `vm.rs` still stops on a count below 2.
* **Two edges.**
  It finds the topmost vertex, then fills a left and a right edge table by one walk each from it.
  The `GVPOLY` entry (`[0x812D] = 0xFF`, the Gouraud route) walks its left edge from `0xCAE7`; its right edge uses the same arithmetic from `0xCBA9` only when its top row is clipped, and otherwise jumps to the `POLYZ` forward walk (`jmp 0xCDE6` at `0xCBA6`).
  So left equals right on every row only for a top-clipped `GVPOLY`; unclipped, its right end is that of the `POLYZ` walk below (read, not traced).
  The `POLYZ` entry (`[0x812D] = 0`, walks from `0xCC53` and `0xCDAE`) is symmetric only for steep edges (`|dx| <= dy`, the integer stepper at `0xCCF5` and `0xCE4E`).
  For shallower ones the left walk takes the leftmost pixel of each row's run and the right walk the rightmost, each half a step from the edge's line ([the span test](sod-vm-facing.md#back-faces-the-span-test)), so a `POLYZ` of two vertices is a connected run about `|dx/dy|` pixels wide per row there, in either vertex order (read from the instructions, not traced).
  When both vertices share a row (`[0x41D0] == [0x41D2]`) `0xCAB4` writes a single row spanning the smaller to the larger column.
* **The flat filler draws it.**
  The driver routine `0x7571` skips the table's first two words, reads the top and bottom row (the count is their difference) and, per row, `right - left`, skips a negative span, and `inc ax` before `rep stosw`: spans are inclusive, so left equal to right is one pixel.
  Clipping against `[0x2294]` and `[0x2296]` is applied first.
* **`GVPOLY16`** (`0x9A24`) runs the same edge builder, as does `OP_GVPOLY`'s handler `0x995C`, which differs only in shifting the shade by 1 where `0x9A24` shifts by 2.
  With `[0x806C]` nonzero it takes the flat route (`call [0x8080]`, gateway, colour 0, shade words skipped).
  Otherwise `[0x806B]` clear means the flat route with a colour from the first vertex's shade, and set means Gouraud: `0xC9D4` is called directly.
  The Gouraud route stores one shade per vertex (its loop counts down `CL`, right for two), and calls the Gouraud filler `0x75DB`, which tests `right - left + 1 > 0` per row: a thin line of interpolated shade.
  A vertex with its clip flag set sends the Gouraud route back through the flat route (`0x99BB`, `0x9A8A`).

So the reading is that `PLAYONE` draws a two-vertex polygon as a thin line, with no facing test: its two walks follow the same edge, whatever the vertex order ([the span test](sod-vm-facing.md#back-faces-the-span-test)).
The clipping variant `0xC50E` keeps the order and runs the same builder; the vertex-rejection exit `0xC9CB` (a clip flag set) draws nothing for `POLYZ`.
One pixel per row for steep lines and a top-clipped `GVPOLY` (a shaded one), a connected run for shallow `POLYZ` lines, one row wide when horizontal; whether an unclipped `GVPOLY`'s two steppers agree on a steep line's rows was not worked out.
It is neither skipped nor an error.
`vm.rs` emits it as a line, which the renderer draws one Mode 13h pixel wide at any distance, as it draws `ZLINETO` ([lines](#lines-moveto-zlineto-and-linecol)): one pixel per row when `|dy| > |dx|` and per column otherwise, both ends included.
For steep lines and a top-clipped `GVPOLY` that is the reading above; for a shallow `POLYZ` it is one pixel per column where the reading gives a run about `|dx/dy|` wide per row, which covers about the same pixels (not compared pixel for pixel).
Two coincident vertices draw nothing where `PLAYONE` draws a pixel, and a `GVPOLY` line takes the mean shade level, not a gradient.
No parity reference film is known to place a shape with a two-vertex polygon ([`sod-opcode-coverage.md` § 2.1](../formats/sod-opcode-coverage.md#21-the-side-view-census-shapes-that-do-not-decode-whole)), so the score changes under [lines](#lines-moveto-zlineto-and-linecol) are taken to come from `ZLINETO` lines.

_Source: [two-vertex polygons read](../../work/2026-11/393_two-vertex-polygons/journal.md#2026-11-11-the-two-vertex-polygon-read-statically)._

_Source: [the polygon span builder read for a facing test](../../work/2026-11/850_playone-back-face-cull/journal.md#2026-11-20-the-polygon-span-builder-read-for-a-facing-test)._

## Lines: `MOVETO`, `ZLINETO` and `LINECOL`

`[Established]` for the instructions, static, in the unpatched image (not run; the Patch #3 image not read).
The dispatch slots ([dispatch](sod-vm.md#dispatch)) send `MOVETO` (`0x00A2`) to `0x968D`, `ZLINETO` (`0x00BD`) to `0x9696` and `LINECOL` (`0x00B4`) to `0x9BAA`.

| Image offset | Role |
|---|---|
| `0x968D` | `MOVETO`: stores its operand, a register's byte offset, at `work:0x41EC` (the pen). |
| `0x9696` | `ZLINETO`: `BX` = the pen, the pen = its operand, then `call [0x807E]`. |
| `0x9BAA` | `LINECOL`: stores its word at `work:0x41EA`, the line colour. |
| `0xBBD4`, `0xBB83` | Line routines that `0x9100` puts in `work:0x807E` (at `0x914F` and `0x9167`, beside `work:0x8080`'s polygon routines). `0xBBD4` reads both registers' screen words (`+6`, `+8`), clips the segment to the rectangle at `work:0x41C0..0x41C6` and calls `0:7FD2`. `0xBB83`, the clipping variant, was not read line by line. |
| `0x7FD2` | Line gateway: `DI` = `work:0x41EA`, or 0 when `work:0x806C` is set (the shadow draw, [`actor-shadow.md` § 2](actor-shadow.md#2-shadow-mode-work0x806c)), then the driver slot `DS:[0x2244]`. |
| `0x7511` | The driver's line (third word of the table at `DS:0x10A4`): a Bresenham line over the 320-byte page rows, endpoints ordered by column. When `\|dx\| >= \|dy\|` it stores `\|dx\| + 1` pixels, one per column; otherwise `\|dy\| + 1`, one per row. Both ends are drawn, in the low byte of `DI`, with no depth test. |

So a `ZLINETO` line is one pixel wide at any distance, from the pen register's screen point to the operand's, in the `LINECOL` colour.
The pen is a register, so the line uses that register's value when `ZLINETO` runs.
`0x7511` draws one pixel for coincident endpoints; whether the clipper `0xBBF3` passes such a segment was not read.

The renderer follows it.
`vm.rs` emits each line, and each two-vertex polygon ([two-vertex polygons](#polygons-of-two-vertices)), as one polygon of its two endpoints.
Tessellation turns it into a quad of zero world width whose corners are flagged as line vertices (`SodVertex::flags` bits 3 to 5) and carry the vector to the other endpoint, and the vertex shader moves each corner half a pixel across the line's minor screen axis and half a pixel past its endpoint along the major one.
The quad is meant to cover one pixel per column when `|dx| >= |dy|` and one per row otherwise, both ends included (a GPU test checks this for a steep and a shallow line at 200 m and 1000 m; it is not compared with `0x7511` pixel for pixel), at the endpoints' depth, so lines are depth-tested like every other polygon here.
A shadow draw puts lines in index 0, as `0x7FD2` does.
`vm.rs` still takes the pen's point at `MOVETO` time, draws nothing for a zero-length line, and leaves the colour at `OP_COLOR`'s until a `LINECOL` (whether `PLAYONE` resets `work:0x41EA` is not read).

On `INTRO` camera 1 the power line about 437 m away draws as two continuous one-pixel cables, as in the capture.

_Source: [the ZLINETO draw path read statically](../../work/2026-11/415_screen-space-lines/journal.md#2026-11-11-the-zlineto-draw-path-read-statically)._ _Source: [one-pixel screen lines scored](../../work/2026-11/415_screen-space-lines/journal.md#2026-11-11-one-pixel-screen-lines-scored-on-the-seven-reference-films)._

## Dots: `DOT`

`[Established]` for the instructions, static, in the unpatched image (not run; the Patch #3 image not read).
The dispatch slot sends `DOT` (`0x02D0`) to `0xA3CD`, which reads its operand, a register's byte offset, and plots that register's projected point:

| Image offset | Role |
|---|---|
| `0xA3D1` | Skips the dot when the register's clip-flag byte (`+0x0A`, the outcode the clipping projector stores, [`memory-map-raster.md`](memory-map-raster.md)) is set. |
| `0xA3D8..0xA3F6` | Skips it when its screen column (`+6`) lies outside `work:0x41C0..0x41C2` or its row (`+8`) outside `work:0x41C4..0x41C6`, the viewport, both bounds inclusive. |
| `0xA3F8` | `CX` = `work:0x41EA`, the `LINECOL` colour, then `call 0:7FFB`. |
| `0x7FFB` | Point gateway: returns at once when `work:0x806C` is set (the shadow draw, [`actor-shadow.md` § 2](actor-shadow.md#2-shadow-mode-work0x806c)), so a shadow has no dots; otherwise the driver slot `DS:[0x2248]`. |
| `0x7561` | The driver's point (fifth word of the table at `DS:0x10A4`): one byte, `CL`, at the row table's entry for the row plus the column, with no depth test. |

So a `DOT` is one pixel at the register's projected screen point at any distance, in the line colour, the pixel a coincident pair of `ZLINETO` endpoints would draw.
`OP_SPHERE` and `OP_BLOCK` reach the same gateway when their screen size is 0 ([`sod-vm-generators.md`](sod-vm-generators.md)).

The renderer follows it.
`vm.rs` emits a `DOT` as a line polygon whose two endpoints are the point, and the vertex shader draws a line whose ends share a pixel as that one pixel ([lines](#lines-moveto-zlineto-and-linecol)), depth-tested like the lines; a shadow draws none.
Before, a `DOT` was an octahedron 3 cm in radius, whose half-width projects to under one pixel beyond about 7.7 m (`0.03 · 256 / z < 1`), so past that it could miss every pixel centre.

_Source: [OP_DOT drawn as one pixel](../../work/2026-12/1681_op-dot-pixels/journal.md#2026-12-03-op_dot-drawn-as-playones-one-pixel)._

`[Bounded Observation]` for the colours, from one walk at rest of the patched retail build's shapes: 192 of 2,457 shapes have dots, and 64% of their dots are in entries 216-223, which keep full brightness at night ([`palette-fade.md` § 3](palette-fade.md#3-palette-build)), so most stock dots read as always-lit lamps; 218 is the commonest.
About 5% are in 213-214, which switch to their night colours, so a few lamps light only at night; the rest are mostly in scene entries (3-205).
Open-model lamps take 216-223 as their usual range (`LAMP_ENTRIES` in `world/open_model/shape.rs`).

_Source: [the colours of the stock shapes' dots](../../work/2026-12/2487_open-model-lights/journal.md#2026-12-12-the-colours-of-the-stock-shapes-dots)._

The glTF export writes a dot as a one-index `POINTS` primitive in its line colour, not as a zero-length `LINES` segment, so a viewer can draw it as a point (#1688).

## Ruled out

Each entry in full, with its scores, is in [the journal](../../work/2026-11/distill-sod-vm-lines-spans/journal.md#2026-11-28-the-ruled-out-entries-in-full).

* **SOD lines as 0.03 m world ribbons** ([lines](#lines-moveto-zlineto-and-linecol)): they vanish far away and swell up close; one-pixel screen lines score higher on all seven reference films ([one-pixel screen lines scored](../../work/2026-11/415_screen-space-lines/journal.md#2026-11-11-one-pixel-screen-lines-scored-on-the-seven-reference-films)).

## Open questions

* **Lines** ([lines](#lines-moveto-zlineto-and-linecol)).
  Open: a zero-length `ZLINETO` or two-vertex polygon, one pixel in `PLAYONE`, draws nothing here; `vm.rs` keeps the pen's point at `MOVETO` rather than reading the register at `ZLINETO`; whether anything resets `work:0x41EA`; whether the pen persists across `RETURN` and subobjects (`work:0x41EC` is global, `vm.rs` keeps one pen per decode); the Patch #3 image's line path.
  The clipping variant `0xBB83`, which `0x9100` puts in `work:0x807E` beside the polygon clipper, was not read, so whether it too cuts only at the side planes ([no near plane](sod-vm-spans.md#the-clip-volume-has-no-near-plane)) is open.
