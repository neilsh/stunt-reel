---
summary: "The SOD VM's `ZLINETO` lines, inclusive polygon spans and their span-test back-face cull, a polygon clipper with no near plane, and projectors that truncate a vertex's offset toward the centre."
sidebar_label: "SOD VM lines & spans"
---

# `PLAYONE.EXE`: SOD VM Lines and Polygon Spans

Part of the SOD VM notes: [`sod-vm.md`](sod-vm.md) lists the files and states the binary and method; section numbers run across the files.
The model frames and two-vertex polygons (sections 8.8 and 8.9) are in [`sod-vm-generators.md`](sod-vm-generators.md).

### 8.10 Lines: `MOVETO`, `ZLINETO` and `LINECOL`

`[Established]` for the instructions, static, in the unpatched image (not run; the Patch #3 image not read).
The dispatch slots ([section 1](sod-vm.md#1-dispatch)) send `MOVETO` (`0x00A2`) to `0x968D`, `ZLINETO` (`0x00BD`) to `0x9696` and `LINECOL` (`0x00B4`) to `0x9BAA`.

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
`vm.rs` emits each line, and each two-vertex polygon (section 8.9), as one polygon of its two endpoints.
Tessellation turns it into a quad of zero world width whose corners are flagged as line vertices (`SodVertex::flags` bits 3 to 5) and carry the vector to the other endpoint, and the vertex shader moves each corner half a pixel across the line's minor screen axis and half a pixel past its endpoint along the major one.
The quad is meant to cover one pixel per column when `|dx| >= |dy|` and one per row otherwise, both ends included (a GPU test checks this for a steep and a shallow line at 200 m and 1000 m; it is not compared with `0x7511` pixel for pixel), at the endpoints' depth, so lines are depth-tested like every other polygon here.
A shadow draw puts lines in index 0, as `0x7FD2` does.
`vm.rs` still takes the pen's point at `MOVETO` time, draws nothing for a zero-length line, and leaves the colour at `OP_COLOR`'s until a `LINECOL` (whether `PLAYONE` resets `work:0x41EA` is not read).

The change was adopted, every reference film's score rising, measured against main's ribbons restored by a temporary switch on the same commit; the journal entry cited below has each film's scores.
Each of `INTRO` camera 1's scored ticks gains 0.0034 to 0.0060: its power line about 437 m away, drawn by `ZLINETO` spans, is two continuous one-pixel cables, as the capture shows, where the 0.03 m ribbons came to scattered dots.

_Source: [the ZLINETO draw path read statically](../../work/2026-11/415_screen-space-lines/journal.md#2026-11-11-the-zlineto-draw-path-read-statically)._ _Source: [one-pixel screen lines scored](../../work/2026-11/415_screen-space-lines/journal.md#2026-11-11-one-pixel-screen-lines-scored-on-the-seven-reference-films)._

### 8.11 Polygon Spans Include Both Ends

`[Established]` for the instructions, static, in the unpatched image (`mise run re-tool -- disasm 0x7571 0x75DB`; the Patch #3 image not read).
The flat filler `0x7571`, which `POLYZ` reaches through the gateway (section 8.9), fills both ends of a polygon on both axes:

* **Rows.**
  It takes the bottom row minus the top row as a count, stores it at `DS:0x10C6`, and after each row runs `dec word [0x10C6]; jns` (`0x75BE`), so it fills the top row, the bottom row and every row between.
* **Spans.**
  Per row it reads the left and right ends, clips them to `[0x2294]` and `[0x2296]`, skips a row whose right end is left of its left (`sub ax,cx; jl` at `0x75A1`), and fills `right − left + 1` pixels (`inc ax` at `0x75A5`).

So every row from top to bottom whose right end is not left of its left is drawn, a row with left equal to right as one pixel, however narrow the polygon.
Which end of an edge's run of pixels each row takes is in section 8.12.
On ten aircraft frames, coverage drawn by these spans from our corner pixels fixes 23% of the silhouette pixels where our actor and the capture disagree, and breaks nearly as many agreeing ones ([`aircraft-shading.md` § 1](../parity/aircraft-shading.md#1-what-the-differing-pixels-are), `[Bounded Observation]`); the spans of other shapes were not compared with ours.

**What it does to thin polygons** (`[Bounded Observation]`, `INTRO.FLM` tick 3301, [#426](https://github.com/neilsh/stunt-reel/issues/426)).
The pines `0x03A3` and `0x03A7` are a type-8 quad (section 8.8) whose `INTV` midpoints make two `POLYZ` triangles: the whole tree, and a sliver outside its right edge at most a sixth of its half-width across.
The capture draws a six-pixel-wide pine's sliver as a strip of light green one to two pixels wide down 14 rows (21 pixels); our renderer, whose rasteriser fills only pixels whose centres a triangle covers, drew 2 pixels of it.
Across the top-left 100 × 100 pixels the four tree colours covered 1,471 pixels in the capture and 815 in ours, with every tree checked in a 60 × 60 part of the crop at the same place in both.
`[Supported Inference]` that the inclusive spans are why the sliver measured is drawn.

The renderer follows it in part.
`stunt-render` draws every edge that exactly one filled triangle of a mesh node uses as a one-pixel screen line (section 8.10), in its end vertices' colours, after the node's triangles, or in a decal node after each fan's triangles ([`outline.rs`](../../crates/stunt-render/src/outline.rs)), so a polygon also covers the pixels its outline crosses.
It does this as line quads for the shapes drawn per frame (actors and view-facing props such as these pines), and as a line list for the world mesh's props (below).
With it the pine's sliver draws 23 pixels and the crop's tree colours 1,188.
The outline lines are wound both ways, like every line here; a line-quad corner culls with the back-facing triangle it bounds unless the polygon is two-sided, the draw is a shadow or the triangle covers under a pixel ([`attribution.md` § 6](../parity/attribution.md#6-back-faces)), so a per-frame one-sided back face of a pixel or more draws no outline, while the world's line list keeps its edges.
`PLAYONE` has no outline apart from the spans, so a back-facing polygon's ends go with its fill, except on the rows section 8.12 names.

**The world mesh.**
Line quads cost four vertices and twelve indices an edge, and outlining `LOCATION`'s world that way grew it from 6.7 million vertices and 7.5 million indices to 32.4 million and 84.7 million and made its render, with terrain excluded, fail with a wgpu out-of-memory error.
The world instead draws the same edges, those exactly one filled triangle of a mesh slice uses, as a `LineList` index buffer over its own vertices, two indices an edge, after the world draw's triangles (a decal slice's outline right after that slice's triangles, [ADR 0046](../../docs/adr/0046-coplanar-decals-are-drawn-in-an-ordered-pass.md)) and with their depth test (a decal slice's outline compares `GreaterEqual`, depth being reversed, without the `[I5]` bias, which wgpu allows only on triangles; [`mesh.rs`](../../crates/stunt-render/src/mesh.rs) `GpuModel::plan_outlined`).
Terrain and ocean triangles are not outlined.
The line list is drawn one pixel wide by the backend's line rules, which need not draw the end pixels a line quad does (not measured).
On a view 480 or more page pixels wide, where a Mode 13h column, rounded to the nearest whole page pixel, is `s` page pixels, each edge is drawn `2s` times, shifted across and down by up to `(s − 1) / 2` page pixels (`edge_brush` in [`mode13h.wgsl`](../../crates/stunt-render/src/shaders/mode13h.wgsl), [#1384](https://github.com/neilsh/stunt-reel/issues/1384)).
A world outline is then `s` page pixels across its minor axis, a Mode 13h column's width.
A steep line quad is as wide, but a shallow one is one Mode 13h row tall, 2.4 page rows at 640x480 and 4.8 at 1280x960, so in some columns it is one page pixel thicker than a shallow world outline: on lavapipe, with the shallow line of test `world_and_shape_outlines_are_one_column_wide_at_1x_and_2x`, its ends left out, each column the world outline crossed held 2 page pixels at 640x480 and 4 at 1280x960, while the line quad held 3 in 38 of 94 columns at 640x480 and 5 in 154 of 192 at 1280x960, and 2 or 4 in the rest.
On `LOCATION` the outline is 6.4 million edges, 51.5 MB of indices, and a whole-film render took about 16 % longer (two runs each).
With line quads on the per-frame shapes every reference film's score rose but `LOCATION`'s, which fell; with the world's line list added every film's rose, and at `LOCATION` tick 4170 the derrick's legs draw a pixel wider, as in the capture (judged by eye).
_Source: [thin polygons measured and outlines drawn](../../work/2026-11/distill-sod-vm/journal.md#2026-11-12-thin-polygons-measured-and-outlines-drawn)._

_Source: [what thins the INTRO conifer field](../../work/2026-11/426_intro-conifers/journal.md#2026-11-12-what-thins-the-intro-conifer-field)._ _Source: [polygon outlines scored](../../work/2026-11/426_intro-conifers/journal.md#2026-11-12-polygon-outlines-scored-on-the-seven-reference-films)._ _Source: [world-mesh slivers](../../work/2026-11/430_world-mesh-slivers/journal.md#2026-11-12-world-mesh-slivers-by-conservative-rasterization-and-by-a-line-list-outline)._

### 8.12 Back Faces: the Span Test

`[Established]`, static, for the row test, the walk order and the instructions the three bullets below cite, in the unpatched image (`mise run re-tool -- disasm 0xC50E 0xD000`, `0x995C 0x9B78` and `0x7571 0x7700`; the Patch #3 image not read, nothing traced live).
Of the routines read, none computes a normal, a cross product or a signed area: the handlers `POLYZ` (`0x9B78`), `OP_GVPOLY` (`0x995C`) and `GVPOLY16` (`0x9A24`), the vertex copiers `0xC9D4` and `0xC50E`, the span-table builder `0xCA5D`, the gateway `0x8010` and the fillers.
The vertex transform and projection that fill the registers' screen words were not read for this.
The cull is the fillers' row test, applied to a table whose two columns come from walking the vertex list in opposite directions.

* **The span table.**
  `0xC9D4` and the clipper `0xC50E` copy the polygon's screen points, in stream order, into `work:0x4250` (row word, then column word), and both run on into the span-table builder `0xCA5D`.
  From the first topmost vertex it walks the list backward (`sub si,4`) into each row's left word (`[work:0x1952] + 0x0A`, stride 4) and forward (`add si,4`) into its right word (`+0x0C`), skipping horizontal edges, until each walk reaches the bottom row.
* **The test.**
  The flat filler `0x7571` skips a row whose right word is less than its left (`sub ax,cx; jl` at `0x75A1`, section 8.11); the Gouraud filler `0x75DB` does the same with `inc ax; jg` (`0x7612`, and `0x76DC` on its other route).
  So a polygon fills where its vertices run clockwise on the screen (rows counting down), and a polygon whose vertices run anticlockwise has its left walk on its right-hand edge and skips every row where its two edges are apart.
* **Which end of a run.**
  In the `POLYZ` walks (`0xCC53`, `0xCDAE`, which flat `GVPOLY` routes use too) the backward walker writes the leftmost pixel of each row's run along a shallow edge and the forward walker the rightmost, each half a step from the edge's line (`sar bx,1` at `0xCCBB`, `0xCD40`, `0xCE17`, `0xCEA2`); steep edges step by a midpoint error term (`0xCCF5`, `0xCD76`, `0xCE4E`, `0xCEE4`).
  A Gouraud `GVPOLY` walks its left edge with its own stepper (`0xCB18`), and its right edge with the `POLYZ` forward walk (`jmp 0xCDE6` at `0xCBA6`) unless its top row is clipped.
* **The backward walk's rows** (`mise run re-tool -- disasm 0xCC53 0xCDB0`, read for #1499).
  For an edge from column `c0` at row `r0` to `c1` over `n` rows, with `s` the 16.16 step `|c1 − c0| / n` by two `div`s: a shallow edge whose column rises writes `c0` on its first row and `floor(c0 + s/2 + s·(k − 1))` on row `k` (`0xCCB5..0xCCDB`), and `c1 − (floor(s) >> 1)` on the polygon's bottom row (`0xCCEC`); a shallow edge whose column falls writes `floor(c0 − s/2 − s·k)` from its first row (`0xCD3C..0xCD5F`); a steep one moves a column each time an error term starting at `n` and losing `2·|c1 − c0|` a row goes below zero (`0xCCF5`, `0xCD76`).
  Every case but the rising shallow one writes `c1` on the bottom row (`movsw`); an edge that ends above the bottom hands its last row to the next edge.
  `[Established]` for the instructions, static; `0xCC53`'s clipped-top path (`0xCC5C..0xCC82`) and the stop at `[41D2]` were not read.

What this does is `[Hypothesis]`: a static reading of the instructions above, not traced live or seen in a capture; the backward walk's rows above are the instructions transcribed, checked against an emulation that shares the reading.

* **Fill and outline go together.**
  The spans' ends are the only edge pixels `PLAYONE` draws for a polygon, so a back face loses its "outline" with its fill.
  A row still draws where the right-end walker's column reaches the left-end walker's: the row of a lone top or bottom vertex (the left walk's column there is at most the vertex's and the right walk's at least, so at least that pixel draws) and any row where the face is narrower than the runs of its two edges.
* **Zero area.**
  A polygon on one screen row (`[0x41D0] == [0x41D2]`) is drawn by `0xCAB4` as one span from its least to its greatest column, whatever its order.
  A polygon whose points lie on one slanted line is drawn along it by both walks, so it has no facing; whether two walks over different edges of the line round a row a column apart was not worked out.
* **Two vertices** (section 8.9).
  Both walks follow the same edge, the left walker taking each row's left end and the right walker its right end, so the line draws whatever its vertex order: a two-vertex polygon has no facing test.
* **Clipping (`[Established]`, static).**
  The outcode and projection are section 8.13's; `0xC6AF` skips bit 0 (`shr cl, 2` at `0xC6BF`) and clips against sides `0` left (`x' = -z'`), `1` top (`y' = -z'`), `2` right (`x' = z'`) and `3` bottom (`y' = z'`), choosing the largest `t` from the outside endpoint.
  `0xC50E` keeps the last exit side, the first entry side and the OR of the visited outside outcodes in `work:0x812C`, `work:0x812A` and `work:0x812B` ([`memory-map-vm.md`](memory-map-vm.md)).
  When `V_{N-1}` starts inside, the loop exits via `0xC567 -> 0xC602` (skipping `0xC5EF`); when `V_{N-1}` starts outside, `0xC5EF` closes `work:0x812C` to `work:0x812A` through `0xC65A`, or falls to `0xC5DA` (`work:0x812B >= 0x1E` and `0xC88E` whole-view test at `0xC5E1`) when `work:0x812C < 0`.
  `0xC65A` steps corners only clockwise (`cl = (cl + 1) & 3` until `cl == ch`, emitting `(col, row) = (-256,-256)` TL for side `0`, `(+256,-256)` TR for `1`, `(+256,+256)` BR for `2`, and `(-256,+256)` BL for `3` relative to `([41C8h], [41CAh])`), and `0xC5FB` (`cmp cl,ch; je 0xC602`) skips it when the exit and re-entry sides are equal, so nothing is emitted then.
  `[Hypothesis]` (not traced live; § 10 lists it open): otherwise it emits `(ch - cl) & 3` clockwise corners, where `1` is `ch` the clockwise-next side of `cl`, `3` the counter-clockwise-next side and `2` the opposite side, so a CCW back face leaving and re-entering two sides gets those corners rather than the one it passed outside.
  In `0xCA5D` (`0xCC84..0xCC9A` backward flat, `0xCDE6..0xCDFB` forward flat, `0xCB18..0xCB2C` backward Gouraud, `0xCBD1..0xCBE4` forward Gouraud), horizontal edges (`y_next == y_start`) advance the start vertex, while upward vertices (`y_next < y_start`) are skipped with `(y_start, x_start)` fixed until reaching `y_next >= y_start` (advancing if equal, else stepping a chord to `y_next > y_start`).
  _Source: [clipper corner insertion and integer span model](../../work/2026-11/1278_nonplanar-quads/journal.md#2026-11-28-clipper-corner-insertion-and-integer-span-model)._
* **Vertex rejection.**
  `0xC9D4` gives up on a polygon with any vertex whose clip-flag byte (register `+0x0A`, `work:0x445A`) is set (`0xC9CB`, carry): `POLYZ` draws nothing, and the Gouraud route of `GVPOLY` and `GVPOLY16` retries it through the flat route (`0x99BB`, `0x9A8A`).
  It is a clip test, not a facing test.

The renderer culls whole triangles by their clip-space winding (`FrontFace::Cw`, [`attribution.md` § 6](../parity/attribution.md#6-back-faces)), the same side.
It culls a per-frame back face's outline with its triangles when the triangle, on its corners' own projections rather than the pixel centres they are drawn at, covers a pixel or more (section 8.11), and draws none of its rows ([`attribution.md` § 6](../parity/attribution.md#6-back-faces)).
So a back-facing polygon of a pixel or more whose placed points lie on one row draws no row, unlike the zero-area reading above: LAND 529's capture has no row for such slivers ([`lavapipe-pixel-centres.md` § 4](../parity/lavapipe-pixel-centres.md#4-a-placement-the-classes-agree-on)).
_Source: [the polygon span builder read for a facing test](../../work/2026-11/850_playone-back-face-cull/journal.md#2026-11-20-the-polygon-span-builder-read-for-a-facing-test)._

### 8.13 The Clip Volume Has No Near Plane

`[Established]`, static, for the instructions, in the unpatched image (`mise run re-tool -- disasm 0x9CF1 0x9DB5` and `0xC50E 0xC9D4`; the Patch #3 image not read, nothing traced live).
`[Supported Inference]` for the clip volume they make: read statically, not traced, and consistent with the `bomb` capture drawing the police car's door nearer the eye than 0.5 m ([`attribution.md` § 2](../parity/attribution.md#2-current-breakdown)).
`PLAYONE`'s polygon clipper cuts only against the four side planes of the view pyramid, which meet at the eye.
It has no near plane: the depth it cuts at is 0, the eye itself, at every `scale_index` and lens.

* **The outcode.**
  The clipping projector (`0x9D3A`, which `0x9100` selects at `0x9173`) adds the origin words `work:0x8084..0x8088` to a register to get its view point `(x', y', z')`.
  It sets bit 0 when `z' ≤ 0` (`jle` at `0x9D50`), bit 1 when `x' ≥ z'`, bit 2 when `x' < −z'`, and bits 3 and 4 likewise for `y'` (`0x9D52..0x9D60`, or `0x9D91..0x9DA9` behind the eye), and projects an unflagged register to `(x' · 256 / z' + work:0x41C8, y' · 256 / z' + work:0x41CA)`.
  When `z' ≤ 0`, `x' ≥ z'` or `x' + z' < 0` holds for every `x'`, and the same for `y'`, so a register behind the eye always has a side bit of each axis as well as bit 0.
* **The edge clip.**
  The clipping vertex copier `0xC50E` copies an unflagged vertex's screen words and hands each edge with a flagged end to `0xC6AF`, unless both ends share an outcode bit, bit 0 included (`test` at `0xC596`), which drops the edge.
  `0xC6AF` shifts the outside end's outcode right by 2 (`0xC6BF`), discarding bit 0.
  For each side bit set it finds where the edge meets that plane (`x' = z'`, `x' = −z'`, `y' = z'`, `y' = −z'`) as a 16-bit fraction of the edge from its outside end (`div si` at `0xC6ED`, `0xC729`, `0xC764`, `0xC7A1`) and keeps the largest.
  It interpolates the crossing's depth and other coordinate (`0xC7B2..0xC7E3`, `0xC81B..0xC84C`), rejects it when the edge's other end is flagged too and the crossing lies outside the other pair of planes (`0xC7E7..0xC7F6`, `0xC850..0xC85F`), and writes it as a point on a screen edge 256 pixels from the centre (`0xC802..0xC80F`, `0xC86B..0xC87B`).
  No instruction in `0xC50E..0xC9D4` compares a depth with a positive constant: depth enters through the side-plane distances `x' ∓ z'` and `y' ∓ z'` and the whole-view test's sign tests below.
* **The whole-view test.**
  When no edge survives and the outcodes of the edges' outside ends OR to at least `0x1E` (`0xC5DA`), `0xC88E` takes the two edges where `x'` changes sign and each one's `y'` and `z'` where it does (`0xC906`).
  It fills the view only when the segment between those points crosses `y' = 0` at `z' ≥ 0` (`0xC8E2..0xC901`): when the polygon meets the view's centre line in front of the eye.

So, in exact arithmetic, the clip volume is the pyramid `−z' ≤ x' < z'`, `−z' ≤ y' < z'`, whose only point at `z' = 0` is the eye.
A polygon crossing the eye plane is cut where it leaves the pyramid's sides, and a polygon however near the eye is drawn where it lies inside them.
Units cannot move that apex: every plane passes through the eye whatever the shift `work:0x806F` or the lens's zoom of `x'` and `y'` and shift of `z'` (section 8.6, `REJVEC`), which change the pyramid's angle, not where it meets.
`[Supported Inference]` for the lens: that the zoom scales `x'` and `y'` and shifts `z'` before the projector sees them is read from `0x12DC` scaling the view matrix's first six words by `work:0x8108` and shifting its depth row by `work:0x810C` ([`lod.md`](lod.md)), not traced; scaling each axis by its own factor keeps every plane `x' = ±z'`, `y' = ±z'` through `(0, 0, 0)`.
What is quantised is the depth: a vertex is in front once `z'` is at least one register unit, and a register unit is set by how far the object lies, not by `scale_index` (the origin words are the object's 16.16 view position shifted right by `0x31CF`'s `s`, [`sod-vm.md` § 4](sod-vm.md#4-register-side-effects)).
For an object whose coordinates relative to the eye are each under 16 m, `s` is at most 5 and the origin's unit, `2^(s − 16)` m, at most `2^-11` m (0.49 mm), before any halving in the rotation `0x0824:06B0` and the lens's depth shift `work:0x810C` (1 on `BALLOON`, [`palette-fade.md`](palette-fade.md)); `[Supported Inference]` for the unit, read from the writers (`0x31CF`'s magnitude and table lookup, `0x31D5..0x3217`), not traced.

The renderer cannot clip at the eye: a perspective projection needs a near distance above 0, and with reversed infinite depth in `Depth24Plus` ([ADR 0054](../../docs/adr/0054-depth-is-reversed-and-infinite.md)) the depth step at distance `z` is `z² / (near × 2²⁴)`.
That is 0.6 m at 1 km for the 0.1 m default, and 6 m at 1 km for 0.01 m.
So the evidence-backed value is the least near distance the depth buffer tolerates.
On the evidence track 0.05 m's largest film-mean change against 0.1 m was `balloon`'s +0.0002, from depth ties rather than cut geometry, and 0.01 m lowered all seven; the default stays 0.1 m, and whether to lower it is [#955](https://github.com/neilsh/stunt-reel/issues/955) ([`attribution.md` § 2](../parity/attribution.md#2-current-breakdown)).
_Source: [the polygon clipper read for a near plane](../../work/2026-11/907_playone-near-plane/journal.md#2026-11-22-the-polygon-clipper-read-for-a-near-plane), [near planes nearer than 0.1 m](../../work/2026-11/907_playone-near-plane/journal.md#2026-11-22-near-planes-nearer-than-01-m-on-the-evidence-track)._

### 8.14 Projected Points Are Truncated Toward the Centre

`[Established]`, static, for the instructions, in the unpatched image (`mise run re-tool -- disasm 0x9CF1 0x9DB5`, `0xAE67 0xB011` and `0xB80E 0xB83A`; the Patch #3 image not read, nothing traced live).
Both register projectors (section 8.13) form a screen word the same way: `DX:AX` is the view coordinate shifted left 8, `idiv bp` divides it by the depth `z'`, and the projection centre is added to the quotient with nothing in between (`0x9CF1`: column `0x9D05..0x9D13`, row `0x9D16..0x9D2B`; `0x9D3A`: column `0x9D69..0x9D77`, row `0x9D7A..0x9D88`).
`idiv` truncates toward zero, so a register's screen point is `(trunc(256 · x' / z') + work:0x41C8, trunc(256 · y' / z') + work:0x41CA)`: its offset from the centre (160, 92) truncated toward that centre, as the disc generator does ([`sod-vm-perfdisk.md`](sod-vm-perfdisk.md#881-op_perfdisk-and-the-disc) section 8.8.1).
The anchor transform `0xAE67`, which projects the anchors a ground leaf (`0xBF23`, [`world-scene.md`](world-scene.md) section 2) and `OP_TAP` ([`sod-vm.md`](sod-vm.md) section 4) read, ends the same way when the anchor's outcode is 0: `0xB80E` shifts the 32-bit `z'` right by the fewest bits `n` that leave it under 2^15, `x'` and `y'` are shifted left `8 − n` bits (right `n − 8`, arithmetically, for `n ≥ 8`), and `idiv` divides each, the centre added to the quotient (`0xAFA7`, `0xAFC5`, `0xAFE8`, `0xB006`).
With `z' < 2^15` that is `trunc(256 · x' / z')` exactly; a deeper point first loses `z'`'s low bits, and for `n > 8` those of `x'` and `y'`, floored, before the same truncation.
`[Supported Inference]`, from those instructions: for `n ≥ 1` the shifted `z'` is at least 2^14, so the quotient differs from `256 · x' / z'` by less than 2^-14 px for the floored `x'` and 2^-14 of itself for the floored `z'`, under 257/16384 px (about 1/64) for a point within the clip volume's 256 px; the loss changes a vertex's pixel only where its exact offset lies that close to a pixel's edge.
_Source: [the worst frames lose to the page they are paired with](../../work/2026-11/1168_edge-offsets/journal.md#2026-11-28-the-worst-frames-lose-to-the-page-they-are-paired-with-not-to-edge-placement)._
So every vertex that reaches the fillers unclipped, of a SOD VM polygon or a ground leaf, sits on its offset truncated toward the centre; where the clippers (`0xC6AF`, and `0xBF82` for a ground leaf) put a crossing on a side of the view was not read.
The polygon walks and line routines read these words as pixel indices, and the flat filler fills a vertex's own row and column (section 8.11).

_Source: [the register projectors truncate toward the centre](../../work/2026-11/1027_projection-truncation/journal.md#2026-11-24-the-register-projectors-truncate-toward-the-centre)._

The renderer draws each vertex so: `playone_vertex` in `mode13h.wgsl` puts it at that pixel's centre and slides it along the pixel's ray to a plane through the vertex, the horizontal one for a world-mesh vertex and for a shape facet within about 26 degrees of horizontal, and the facet's own for a steeper facet, a world prop's polygon in a decal tie included (`SodVertex::decal_tie`).
Terrain in the world's base slice instead takes each fragment's depth from its patch's own plane, no farther than the ground plane's along the pixel's ray ([ADR 0059](../../docs/adr/0059-terrain-takes-its-depth-per-fragment-from-its-own-plane.md)).
Where its pixels then differ from `PLAYONE`'s, the slide planes' scores and limits, and the forms ruled out are in [`truncated-vertices.md`](../parity/truncated-vertices.md).

## Ruled out

The entries' full text, per-film scores included, is in [the journal](../../work/2026-11/distill-sod-vm-lines-spans/journal.md#2026-11-28-the-ruled-out-entries-in-full).

Our renderer's slide planes, decal ties and terrain forms that failed are under [`truncated-vertices.md` Ruled out](../parity/truncated-vertices.md#ruled-out).

* **Conservative rasterization for the world mesh's slivers** (section 8.11): it likely over-covers, taking every pixel a triangle touches (inferred); with the world drawn that way `CTRY` and `LOCATION` fell, and with the per-frame shapes drawn that way too every film fell ([world-mesh slivers](../../work/2026-11/430_world-mesh-slivers/journal.md#2026-11-12-world-mesh-slivers-by-conservative-rasterization-and-by-a-line-list-outline)).
* **Outlining the world's terrain and ocean** (section 8.11): with the line-list outline it moved `LAND` and `BALLOON` below the base without world outlines, where props alone raised both ([world-mesh slivers](../../work/2026-11/430_world-mesh-slivers/journal.md#2026-11-12-world-mesh-slivers-by-conservative-rasterization-and-by-a-line-list-outline)).
* **SOD lines as 0.03 m world ribbons** (section 8.10): they vanish far away and swell up close; one-pixel screen lines score higher on all seven reference films ([one-pixel screen lines scored](../../work/2026-11/415_screen-space-lines/journal.md#2026-11-11-one-pixel-screen-lines-scored-on-the-seven-reference-films)).
* **Missing placements as the cause of `INTRO`'s faint conifer field at tick 3301** (section 8.11): in a 60 × 60 crop of that tick the pines match the capture's in position, judged by eye at 8×, and the slivers explain part of the gap; tick 3290 was not compared ([what thins the INTRO conifer field](../../work/2026-11/426_intro-conifers/journal.md#2026-11-12-what-thins-the-intro-conifer-field)).
* **A per-polygon facing test in `PLAYONE`** (section 8.12): none of the routines section 8.12 lists, with `0xC9D4`'s rejection exit `0xC9CB` and `0xC50E`'s `0xC6AF`, `0xC65A` and `0xC88E`, computes a normal or a signed area; the authored facing flags `REJ`, `REJVEC` and `REJ2D` (section 8.6) gate sections, and the scenery walker's ground-leaf test `CS:0x23BF` gates a ground leaf, not a shape polygon ([the span builder read](../../work/2026-11/850_playone-back-face-cull/journal.md#2026-11-20-the-polygon-span-builder-read-for-a-facing-test)).
* **A near plane at a fixed depth in the polygon clipper** (section 8.13): `0xC6AF` discards the outcode's depth bit and cuts only at the four side planes; no instruction in `0xC50E..0xC9D4` compares a depth with a positive constant ([the polygon clipper read](../../work/2026-11/907_playone-near-plane/journal.md#2026-11-22-the-polygon-clipper-read-for-a-near-plane)).
* **A deep anchor's precision loss, as a cause of whole-pixel offsets** (section 8.14, #1168): it moves a point by about 1/64 px at most ([the worst frames lose to the page](../../work/2026-11/1168_edge-offsets/journal.md#2026-11-28-the-worst-frames-lose-to-the-page-they-are-paired-with-not-to-edge-placement)).
* **Non-planar 4+ vertex polygon triangulation (`DBG_NONPLANAR_QUAD=1,2`)** (section 8.12, #1278): on canonical lavapipe, fanning the `195` non-planar stock shapes from vertex `1` raises `location:7097` by +0.0298 but misses adoption (the target has 2 scored frames of the 3 the bar needs), and dropping those polygons lowers the film mean to `0.9243` ([`crossed-quad-0204.md`](../parity/crossed-quad-0204.md); [round 1 sweep](../../work/2026-11/1278_nonplanar-quads/journal.md#2026-11-28-round-1-triangulation-sweep-on-non-planar-polygons)).

## 10. Open questions

* **Projected points** (section 8.14).
  Open: where the clippers `0xC6AF` and `0xBF82` put a vertex at an edge's crossing, and whether it is truncated too; the renderer's open questions about drawing vertices so are in [`truncated-vertices.md`](../parity/truncated-vertices.md#open-questions).

* **Back faces** (section 8.12).
  Open: how many pixels a back face draws at its apexes and along thin parts; whether live traces confirm `0xC65A`'s `(ch - cl) & 3` CW corner insertion on a corner-clipped back face; whether a collinear polygon of three or more points draws with gaps.
  The 13 frames searched, in `intro`, `balloon` and `bomb`, show a thin part drawn by neither test consistently; the apexes and the other four films' frames were not searched pixel by pixel ([`attribution.md` § 6](../parity/attribution.md#6-back-faces)), so telling the tests apart needs a trace or a capture made for it.

* **Non-planar 4+ vertex polygons** (section 8.12, #1278), decided: no per-vertex polygon index.
  By the owner's decision of 2026-11-28 the world path (the baked remainder and the un-baked props' shared meshes) keeps the vertex-0 fan that `tessellate.rs` gives both, so `1167` keeps its `location` `7097` wedge; `616` polygons across `195` stock shapes (`61` in reference `.ALL`s) deviate more than `1%` of longest edge off their first-three plane ([`crossed-quad-0204.md`](../parity/crossed-quad-0204.md)).
  Still open: whether a tessellation fan change (a separate decision) or a live trace of what `PLAYONE` draws for the quad would change this; Round 1's vertex-1 fan was measured at `bbab7d2a`, before #1291, with every prop baked, and not re-measured under `Bake::Shared`, where no change is expected since the fan is set before the bake, while the winding test's own effect on `7097` is untested.
  _Source: [the owner stops Round 2 at per-frame shapes](../../work/2026-11/1278_nonplanar-quads/journal.md#2026-11-28-the-owner-stops-round-2-at-per-frame-shapes); the reasoning in full: [the journal](../../work/2026-11/distill-sod-vm-lines-spans/journal.md#2026-11-28-the-owner-stops-non-planar-polygons-at-per-frame-shapes)._

* **Polygon outlines** (section 8.11).
  Open: how `0xC9D4` rounds a row's ends; whether the outline matches the inclusive spans pixel for pixel, which on ten aircraft frames it does not, by the measures of [`aircraft-shading.md` § 1](../parity/aircraft-shading.md#1-what-the-differing-pixels-are), though which side is right is not settled; whether `PLAYONE` fills terrain through `0x7571` as well, since outlining terrain scored below the base on `LAND` and `BALLOON`; and whether the world's line-list outline drops end pixels a line quad draws.
  On `location`'s stadium, #1027's truncation prototype lowers the index disagreement of the pixels beside the outlines but raises that of the outline pixels themselves ([`prop-shape-loss.md` § 2.5](../parity/prop-shape-loss.md#25-one-tick-phase-and-lines)), so these questions are what that rule leaves at a polygon's edge.

* **Lines** (section 8.10).
  Open: a zero-length `ZLINETO` or two-vertex polygon, one pixel in `PLAYONE`, draws nothing here; `vm.rs` keeps the pen's point at `MOVETO` rather than reading the register at `ZLINETO`; whether anything resets `work:0x41EA`; whether the pen persists across `RETURN` and subobjects (`work:0x41EC` is global, `vm.rs` keeps one pen per decode); the Patch #3 image's line path.
  The clipping variant `0xBB83`, which `0x9100` puts in `work:0x807E` beside the polygon clipper, was not read, so whether it too cuts only at the side planes (section 8.13) is open.
