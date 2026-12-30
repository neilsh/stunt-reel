---
summary: "The SOD VM's inclusive polygon spans and our outlines, a polygon clipper with no near plane, and projectors that truncate a vertex's offset toward the centre."
sidebar_label: "SOD VM spans & clipping"
---

# `PLAYONE.EXE`: SOD VM Polygon Spans, Clipping and Projection

Part of the SOD VM notes: [`sod-vm.md`](sod-vm.md#the-sod-vm-notes) lists them and states the binary and method.

## Polygon Spans Include Both Ends

`[Established]` for the instructions, static, in the unpatched image (`mise run re-tool -- disasm 0x7571 0x75DB`; the Patch #3 image not read).
The flat filler `0x7571`, which `POLYZ` reaches through the gateway ([two-vertex polygons](sod-vm-lines.md#polygons-of-two-vertices)), fills both ends of a polygon on both axes:

* **Rows.**
  It takes the bottom row minus the top row as a count, stores it at `DS:0x10C6`, and after each row runs `dec word [0x10C6]; jns` (`0x75BE`), so it fills the top row, the bottom row and every row between.
* **Spans.**
  Per row it reads the left and right ends, clips them to `[0x2294]` and `[0x2296]`, skips a row whose right end is left of its left (`sub ax,cx; jl` at `0x75A1`), and fills `right − left + 1` pixels (`inc ax` at `0x75A5`).

So every row from top to bottom whose right end is not left of its left is drawn, a row with left equal to right as one pixel, however narrow the polygon.
Which end of an edge's run of pixels each row takes is in [the span test](sod-vm-facing.md#back-faces-the-span-test).
Drawn from our corners on ten aircraft frames, they fix 23% of the silhouette pixels that differ and break nearly as many ([`aircraft-shading.md` § 1](../parity/aircraft/aircraft-shading.md#1-what-the-differing-pixels-are)).

**What it does to thin polygons** (`[Bounded Observation]`, `INTRO.FLM` tick 3301, [#426](https://github.com/neilsh/stunt-reel/issues/426)).
The pines `0x03A3` and `0x03A7` are a type-8 quad ([the other generators](sod-vm-generators.md#model-frame-the-other-generators)) whose `INTV` midpoints make two `POLYZ` triangles: the whole tree, and a sliver outside its right edge at most a sixth of its half-width across.
The capture draws a six-pixel-wide pine's sliver as a strip of light green one to two pixels wide down 14 rows (21 pixels); our renderer, whose rasteriser fills only pixels whose centres a triangle covers, drew 2 pixels of it.
Across the top-left 100 × 100 pixels the four tree colours covered 1,471 pixels in the capture and 815 in ours, with every tree checked in a 60 × 60 part of the crop at the same place in both.
`[Supported Inference]` that the inclusive spans are why the sliver measured is drawn.

The renderer follows it in part.
`stunt-render` draws every edge that exactly one filled triangle of a mesh node uses as a one-pixel screen line ([lines](sod-vm-lines.md#lines-moveto-zlineto-and-linecol)), in its end vertices' colours, after the node's triangles, or in a decal node after each fan's triangles ([`outline.rs`](../../crates/stunt-render/src/outline.rs)), so a polygon also covers the pixels its outline crosses.
It does this as line quads for the shapes drawn per frame (actors and view-facing props such as these pines), and as a line list for the world mesh's props (below).
With it the pine's sliver draws 23 pixels and the crop's tree colours 1,188.
The outline lines are wound both ways, like every line here; a line-quad corner culls with the back-facing triangle it bounds unless the polygon is two-sided, the draw is a shadow or the triangle covers under a pixel ([`attribution.md` § 6](../parity/surveys/attribution.md#6-back-faces)), so a per-frame one-sided back face of a pixel or more draws no outline, while the world's line list keeps its edges.
`PLAYONE` has no outline apart from the spans, so a back-facing polygon's ends go with its fill, except on the rows [the span test](sod-vm-facing.md#back-faces-the-span-test) names.

**The world mesh.**
Line quads cost four vertices and twelve indices an edge, and outlining `LOCATION`'s world that way grew it from 6.7 million vertices and 7.5 million indices to 32.4 million and 84.7 million and made its render, with terrain excluded, fail with a wgpu out-of-memory error.
The world instead draws the same edges, those exactly one filled triangle of a mesh slice uses, as a `LineList` index buffer over its own vertices, two indices an edge, after the world draw's triangles (a decal slice's outline right after that slice's triangles, [ADR 0046](../../docs/adr/0046-coplanar-decals-are-drawn-in-an-ordered-pass.md)) and with their depth test (a decal slice's outline compares `GreaterEqual`, depth being reversed, without the `[I5]` bias, which wgpu allows only on triangles; [`mesh.rs`](../../crates/stunt-render/src/mesh.rs) `GpuModel::plan_outlined`).
Terrain is outlined at its patch's plane depth, in the parity look only ([`terrain-loss.md` § 4](../parity/drawing/terrain-loss.md#4-land-166-375-terrain-polygons-a-row-narrower-than-playones-spans)); the ocean is not.
The line list is drawn one pixel wide by the backend's line rules, which need not draw the end pixels a line quad does (not measured).
On a view 480 or more page pixels wide, where a Mode 13h column, rounded to the nearest whole page pixel, is `s` page pixels, each edge is drawn `2s` times, shifted across and down by up to `(s − 1) / 2` page pixels (`edge_brush` in [`mode13h.wgsl`](../../crates/stunt-render/src/shaders/mode13h.wgsl), [#1384](https://github.com/neilsh/stunt-reel/issues/1384)); an instanced prop, and ground drawn from the ground cache ([instanced props § 8](../render-perf/instanced-props.md#8-the-cached-grounds-outlines-as-quads)), in the modern look instead draw each segment once, as a quad `s` page pixels wide at any view width ([instanced props § 5](../render-perf/instanced-props.md#5-an-outline-segment-as-one-quad)).
A world outline is then `s` page pixels across its minor axis, a Mode 13h column's width.
A steep line quad is as wide, but a shallow one is one Mode 13h row tall, 2.4 page rows at 640x480 and 4.8 at 1280x960, so in some columns it is one page pixel thicker than a shallow world outline on lavapipe. _Source: [widths counted by hand](../../work/2026-12/distill-sod-vm-lines-spans/journal.md#2026-11-30-line-widths-counted-at-640x480-and-1280x960)._
Adding the world's line list to the shapes' line quads raised every reference film's score, and at `LOCATION` tick 4170 the derrick's legs draw a pixel wider, as in the capture (judged by eye).
_Source: [thin polygons measured and outlines drawn](../../work/2026-11/distill-sod-vm/journal.md#2026-11-12-thin-polygons-measured-and-outlines-drawn)._

_Source: [what thins the INTRO conifer field](../../work/2026-11/426_intro-conifers/journal.md#2026-11-12-what-thins-the-intro-conifer-field)._ _Source: [polygon outlines scored](../../work/2026-11/426_intro-conifers/journal.md#2026-11-12-polygon-outlines-scored-on-the-seven-reference-films)._ _Source: [world-mesh slivers](../../work/2026-11/430_world-mesh-slivers/journal.md#2026-11-12-world-mesh-slivers-by-conservative-rasterization-and-by-a-line-list-outline)._

## The Clip Volume Has No Near Plane

`[Established]`, static, for the instructions, in the unpatched image (`mise run re-tool -- disasm 0x9CF1 0x9DB5` and `0xC50E 0xC9D4`; the Patch #3 image not read, nothing traced live).
`[Supported Inference]` for the clip volume they make: read statically, not traced, and consistent with the `bomb` capture drawing the police car's door nearer the eye than 0.5 m ([`attribution.md` § 2](../parity/surveys/attribution.md#2-current-breakdown)).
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
Units cannot move that apex: every plane passes through the eye whatever the shift `work:0x806F` or the lens's zoom of `x'` and `y'` and shift of `z'` ([facing flags](sod-vm-facing.md#facing-flags-op_rej-and-op_ifvis), `REJVEC`), which change the pyramid's angle, not where it meets.
`[Supported Inference]` for the lens: that the zoom scales `x'` and `y'` and shifts `z'` before the projector sees them is read from `0x12DC` scaling the view matrix's first six words by `work:0x8108` and shifting its depth row by `work:0x810C` ([`lod.md`](lod.md)), not traced; scaling each axis by its own factor keeps every plane `x' = ±z'`, `y' = ±z'` through `(0, 0, 0)`.
What is quantised is the depth: a vertex is in front once `z'` is at least one register unit.
A register unit is set by how far the object lies (the origin words are the object's 16.16 view position shifted right by `0x31CF`'s `s`, [`sod-vm-tap.md`](sod-vm-tap.md#register-side-effects)), but never finer than the shape's own, so a close object of a coarse scale has a coarse one ([`scene-walk-actors.md` § 7](scene-walk-actors.md#7-the-unit-a-close-actor-is-drawn-in)).
For an object whose coordinates relative to the eye are each under 16 m, and whose `scale_index` is at least 11, `s` is at most 5 and the origin's unit, `2^(s − 16)` m, at most `2^-11` m (0.49 mm), before any halving in the rotation `0x0824:06B0` and the lens's depth shift `work:0x810C` (1 on `BALLOON`, [`palette-fade.md`](palette-fade.md)); `[Supported Inference]` for the unit, read from the writers (`0x31CF`'s magnitude and table lookup, `0x31D5..0x3217`), not traced.

The renderer cannot clip at the eye: a perspective projection needs a near distance above 0, and with reversed infinite depth in `Depth24Plus` ([ADR 0054](../../docs/adr/0054-depth-is-reversed-and-infinite.md)) the depth step at distance `z` is `z² / (near × 2²⁴)`.
That is 0.6 m at 1 km for the 0.1 m default, and 6 m at 1 km for 0.01 m.
So the evidence-backed value is the least near distance the depth buffer tolerates.
The default stays 0.1 m (the modern look takes 0.0125 m, [ADR 0082](../../docs/adr/0082-the-modern-look-takes-32-bit-depth.md)), and whether to lower it globally was closed at [#955](https://github.com/neilsh/stunt-reel/issues/955) ([`attribution.md` § 2](../parity/surveys/attribution.md#2-current-breakdown)); in the parity look under the film's camera, a frame with part of a visible game actor closer than 0.1 m inside `EyeClip`'s side planes lowers its near plane to 0.9 times that part's depth, no less than 0.02 m ([`truncated-vertices.md` § 2](../parity/drawing/truncated-vertices.md#2-the-slide-plane)).
_Source: [the polygon clipper read for a near plane](../../work/2026-11/907_playone-near-plane/journal.md#2026-11-22-the-polygon-clipper-read-for-a-near-plane), [near planes nearer than 0.1 m](../../work/2026-11/907_playone-near-plane/journal.md#2026-11-22-near-planes-nearer-than-01-m-on-the-evidence-track), [close-actor near plane](../../work/2026-12/3695_close-actor-near-clip/journal.md#2026-12-26-per-frame-near-plane-lowered-for-close-visible-game-actors)._

## Projected Points Are Truncated Toward the Centre

`[Established]`, static, for the instructions, in the unpatched image (`mise run re-tool -- disasm 0x9CF1 0x9DB5`, `0xAE67 0xB011` and `0xB80E 0xB83A`; the Patch #3 image not read).
Both register projectors ([no near plane](#the-clip-volume-has-no-near-plane)) form a screen word the same way: `DX:AX` is the view coordinate shifted left 8, `idiv bp` divides it by the depth `z'`, and the projection centre is added to the quotient with nothing in between (`0x9CF1`: column `0x9D05..0x9D13`, row `0x9D16..0x9D2B`; `0x9D3A`: column `0x9D69..0x9D77`, row `0x9D7A..0x9D88`).
`idiv` truncates toward zero, so a register's screen point is `(trunc(256 · x' / z') + work:0x41C8, trunc(256 · y' / z') + work:0x41CA)`: its offset from the centre (160, 92) truncated toward that centre, as the disc generator does ([`sod-vm-perfdisk.md`](sod-vm-perfdisk.md#op_perfdisk-and-the-disc)).
The anchor transform `0xAE67`, which projects the anchors a ground leaf (`0xBF23`, [`world-scene.md`](world-scene.md) section 2) and `OP_TAP` ([`sod-vm-tap.md`](sod-vm-tap.md#register-side-effects)) read, ends the same way when the anchor's outcode is 0: `0xB80E` shifts the 32-bit `z'` right by the fewest bits `n` that leave it under 2^15, `x'` and `y'` are shifted left `8 − n` bits (right `n − 8`, arithmetically, for `n ≥ 8`), and `idiv` divides each, the centre added to the quotient (`0xAFA7`, `0xAFC5`, `0xAFE8`, `0xB006`).
With `z' < 2^15` that is `trunc(256 · x' / z')` exactly; a deeper point first loses `z'`'s low bits, and for `n > 8` those of `x'` and `y'`, floored, before the same truncation.
`[Supported Inference]`, from those instructions: for `n ≥ 1` the shifted `z'` is at least 2^14, so the quotient differs from `256 · x' / z'` by less than 2^-14 px for the floored `x'` and 2^-14 of itself for the floored `z'`, under 257/16384 px (about 1/64) for a point within the clip volume's 256 px; the loss changes a vertex's pixel only where its exact offset lies that close to a pixel's edge.
_Source: [the worst frames lose to the page they are paired with](../../work/2026-11/1168_edge-offsets/journal.md#2026-11-28-the-worst-frames-lose-to-the-page-they-are-paired-with-not-to-edge-placement)._
So every vertex that reaches the fillers unclipped, of a SOD VM polygon or a ground leaf, sits on its offset truncated toward the centre; where the clippers (`0xC6AF`, and `0xBF82` for a ground leaf) put a crossing on a side of the view was not read.
The polygon walks and line routines read these words as pixel indices, and the flat filler fills a vertex's own row and column ([inclusive spans](#polygon-spans-include-both-ends)).

_Source: [the register projectors truncate toward the centre](../../work/2026-11/1027_projection-truncation/journal.md#2026-11-24-the-register-projectors-truncate-toward-the-centre)._

Traced live on Patch #3, BOMB's hero aircraft (`0x7F0E`) registers sit on that point exactly, computed in integers from each one's 16-bit `x, y, z`, the object's origin `work:0x8084..0x8088` (moved by `MOVECENTRE`, [the transform stack](sod-vm.md#transform-stack-and-subobject-articulation)) and the centre: registers 0 to 51, the ones it loads below its scratch registers, on each of 38 frames (`[Bounded Observation]`, one film and shape).
_Source: [every register of BOMB's hero projects by the integer gate](../../work/2026-12/1532_bomb-hero-projection/journal.md#2026-12-02-every-register-of-bombs-hero-projects-by-the-integer-gate)._

The renderer draws each vertex so: `playone_vertex` in `mode13h.wgsl` puts it at that pixel's centre and slides it along the pixel's ray to a plane through the vertex, the horizontal one for a world-mesh vertex and for a shape facet within about 26 degrees of horizontal, and the facet's own for a steeper facet, a world prop's polygon in a decal tie included (`SodVertex::decal_tie`).
Terrain in the world's base slice instead takes each fragment's depth from its patch's own plane, no farther than the ground plane's along the pixel's ray ([ADR 0059](../../docs/adr/0059-terrain-takes-its-depth-per-fragment-from-its-own-plane.md)).
The world draw's ground, base and decal lists, and under the film's camera the flat triangles of a game actor that reaches behind the eye, are cut at the eye plane and at the four side planes of [the clip volume](#the-clip-volume-has-no-near-plane) on their true segments before they are snapped, as that polygon clipper works in view coordinates before it projects; the ground-leaf clipper `0xBF82` was not read ([ADR 0063](../../docs/adr/0063-the-ground-is-cut-at-the-eye-plane-before-it-is-snapped.md)).
Where its pixels then differ from `PLAYONE`'s, the slide planes' scores and limits, and the forms ruled out are in [`truncated-vertices.md`](../parity/drawing/truncated-vertices.md).

## Ruled out

Each entry in full, with its scores, is in [the journal](../../work/2026-11/distill-sod-vm-lines-spans/journal.md#2026-11-28-the-ruled-out-entries-in-full), and five as the old `sod-vm-lines-spans.md` held them in [another](../../work/2026-12/distill-sod-vm-lines-spans/journal.md#2026-11-30-five-ruled-out-entries-as-the-note-held-them).

* **Conservative rasterization for the world mesh's slivers** ([inclusive spans](#polygon-spans-include-both-ends)): drawn that way the world lowered `CTRY` and `LOCATION`, and with the shapes too every film fell ([world-mesh slivers](../../work/2026-11/430_world-mesh-slivers/journal.md#2026-11-12-world-mesh-slivers-by-conservative-rasterization-and-by-a-line-list-outline)).
* **Outlining terrain and ocean at the lines' own depth** ([inclusive spans](#polygon-spans-include-both-ends)): their line-list outline lowered `LAND` and `BALLOON`, which props' outlines alone raised ([world-mesh slivers](../../work/2026-11/430_world-mesh-slivers/journal.md#2026-11-12-world-mesh-slivers-by-conservative-rasterization-and-by-a-line-list-outline)).
* **SOD lines as 0.03 m world ribbons** ([lines](sod-vm-lines.md#lines-moveto-zlineto-and-linecol)): they vanish far away and swell up close; one-pixel screen lines score higher on all seven reference films ([one-pixel screen lines scored](../../work/2026-11/415_screen-space-lines/journal.md#2026-11-11-one-pixel-screen-lines-scored-on-the-seven-reference-films)).
* **Missing placements as the cause of `INTRO`'s faint conifer field at tick 3301** ([inclusive spans](#polygon-spans-include-both-ends)): in a 60 × 60 crop the pines match the capture's in position, by eye ([what thins the INTRO conifer field](../../work/2026-11/426_intro-conifers/journal.md#2026-11-12-what-thins-the-intro-conifer-field)).
* **A near plane at a fixed depth in the polygon clipper** ([no near plane](#the-clip-volume-has-no-near-plane)): `0xC6AF` drops the depth bit and cuts only at the four side planes ([the polygon clipper read](../../work/2026-11/907_playone-near-plane/journal.md#2026-11-22-the-polygon-clipper-read-for-a-near-plane)).
* **A deep anchor's precision loss, as a cause of whole-pixel offsets** ([truncated projection](#projected-points-are-truncated-toward-the-centre), #1168): it moves a point by about 1/64 px at most ([the worst frames lose to the page](../../work/2026-11/1168_edge-offsets/journal.md#2026-11-28-the-worst-frames-lose-to-the-page-they-are-paired-with-not-to-edge-placement)).

## Open questions

* **Projected points** ([truncated projection](#projected-points-are-truncated-toward-the-centre)).
  Open: where the clippers `0xC6AF` and `0xBF82` put a vertex at an edge's crossing, and whether it is truncated too; the renderer's open questions about drawing vertices so are in [`truncated-vertices.md`](../parity/drawing/truncated-vertices.md#open-questions).

* **Polygon outlines** ([inclusive spans](#polygon-spans-include-both-ends)).
  Open: how `0xC9D4` rounds a row's ends, so whether the outline matches the inclusive spans pixel for pixel; whether terrain reaches `0x7571` beyond unpatched `CTRY` 280-293 ([`world-scene.md` § 2.2](world-scene.md#22-the-driver-slot-live)); and whether the world's line-list outline drops end pixels a line quad draws.
  On `location`'s stadium, #1027's truncation prototype lowers the index disagreement of the pixels beside the outlines but raises that of the outline pixels themselves ([`prop-shape-loss.md` § 2.5](../parity/drawing/prop-shape-loss.md#25-one-tick-phase-and-lines)), so these questions are what that rule leaves at a polygon's edge.
