---
summary: "Our walk-order `WORLD_GROUND` pass and flat-prop decal rule, the tree painting flat sea-level patches before hills, and the later-painted Ground polygon owning a border's row."
sidebar_label: "Ground pass residuals"
---
# `PLAYONE.EXE`: The Ground Pass and Flat-Ground Painting Order

Part of [`world-scene-residuals.md`](world-scene-residuals.md), which holds sections 6 to 6.5 (tile depth, ground-lying props, the decal pass, patch overlays).
These sections keep their numbers so that `section 6.x` references resolve.

## 6. The ground pass and the cases it settles

### 6.6 Ocean-coloured tile polygons over land

`[Bounded Observation]`, `LOCATION` tick 2124 (capture and render; the pixels counted per index and layer) and the `LOCATION` and `BOMB` scores of one candidate (two films), then seven-film `mise run parity` runs for the adopted ground pass; the intra-shape bytecode order and `SP_2NODE` walk are `[Established]`.
_Source: [2026-11-12: which prop paints the ocean under LOCATION's houses](../../work/2026-11/435_location-ground/journal.md#2026-11-12-which-prop-paints-the-ocean-under-locations-houses)._ _Source: [2026-11-13: SP_2NODE order, decal forward order, coplanar y=0 painter pass, and TRAINTNL rails](../../work/2026-11/435_location-ground/journal.md#2026-11-13-sp_2node-order-decal-forward-order-coplanar-y0-painter-pass-and-traintnl-rails)._

At `LOCATION` tick 2124 the eye hangs 11 m over `MAP.BIN` records 17, 18 and 22 (colour 195, flat at height 0), and the capture shows their dark green under the houses.
Ours showed ocean blue: the terrain was built as base geometry, and 32,241 of the 185 x 320 pixels were index 208 on the *prop* layer.
The ocean-coloured props at the eye include the town-block tiles `0x03E4` to `0x03E6` and the stand-in `0x03E9` of `LOCATION.ALL` (the pixels were not attributed per tile).
`0x03E4`, read in full, opens behind one `IFVIS` with `COLOR 0x00D0` (208) over its whole square (`0x00E0`), then paints smaller `COLOR 0x00C3` (195) polygons (`0x00F6`) and a trailing `COLOR 0x00D0` inlet (`0x012C`); `0x03E5`, `0x03E6` and `0x03E9` similarly emit `COLOR 0x00D0` then `COLOR 0x00C3`, and all lie flat at height 0 on the ground.

* **Adopted partial fix (forward `decal_meshes` in `collect_visible_meshes`).**
  `base_pipeline` uses `CompareFunction::Less` (first writer wins an exact tie, requiring LIFO order so later nodes draw first), whereas `decal_pipeline` uses `CompareFunction::LessEqual` (last writer wins an exact tie); under reversed depth (ADR 0054) they are `Greater` and `GreaterEqual`, with the same tie rules.
  Walking `decal_meshes` in LIFO order (`mesh.rs`) inverted `0x03E4..0x03E9`'s `208 -> 195 -> 208` stream so the initial `208` base square painted last over `195`.
  Walking `decal_meshes` forward (`VisibleWalk::walk(true, ...)` in `crates/stunt-render/src/mesh.rs`) while keeping `base_meshes` LIFO restores `PLAYONE`'s intra-shape decal order (`195` over `208`, keeping `0x03E4`'s `0x012C` inlet last).
* **`SP_2NODE` (`0x1EC0`) does not reverse on eye side.**
  `[Established]` At `0x1EC0..0x1EEE`, `SP_2NODE` saves `DS:0x49F4/0x49F8/0x49FC`, dispatches its first child `[bp+2]` via `DS:0x0554`, restores those coordinates, and tail-calls `[bp+4]` with no eye-side check or child swap.
* **Coplanar `y = 0` gaps at `LOCATION` ticks 2124 and 4665 before the ground pass.**
  On the ground plane the ground pass below takes items (1) to (3) off `decal_pipeline`; at tick 2124 the roads and lawns of (1) and (2) now draw, and tick 4665 lies in a `LOCATION` run (4027 to 5193) that falls by 0.005 to 0.008 with the pass and was not examined; item (4) is [#448](https://github.com/neilsh/stunt-reel/issues/448).
  Under `decal_pipeline` (`constant: -2, slope_scale: -2.0`), coplanar `y = 0` props misordered: (1) `0x06D5` (palette `14` grey roads) ties `0x03E4`'s biased `195`/`208` on `±1 ULP` depth rounding; (2) `0x068F`'s first slice (`0x01EA IFVIS 0000`, `0x01F0 COLOR 0x00C5` lawn `197`) and `0x037C`'s initial slices (`0x025A COLOR 0x00A2`, `0x026A COLOR 0x0032`) have `is_decal = false` at `y = 0` and lose to `MAP.BIN` record 18 and biased decals; (3) CW upward `OP_POLYZ`/`OP_GVPOLY` faces produce `[0, -1, 0]` normals (`compute_polygon_normal` in `crates/stunt-core/src/sod/vm.rs`), so `displace_decal_polygon` (`sod/decal.rs`) shifted ungrounded decals `-0.001` m downward (`y = -0.0010` in `0x03E4` and `0x037C`; since [ADR 0046](../../docs/adr/0046-coplanar-decals-are-drawn-in-an-ordered-pass.md) no decal is moved); and (4) `build_sod_model_ir` (`sod/tessellate.rs`) grouped `0x037C`'s `LINECOL 0x0032` `MOVETO`/`ZLINETO` lines (`0x028A`), which were no decals, into `SOD_BASE` ahead of `SOD_DECAL` (`0x027A COLOR 0x00A9`) despite appearing after `0x027A` in bytecode; item (4) outlived the ground pass and is fixed by the line rule below.
* **Adopted: flat ground painted in walk order ([ADR 0045](../../docs/adr/0045-flat-ground-is-painted-in-walk-order.md)).**
  The ocean, the `MAP.BIN` patches flat at `y = base_y` and every prop triangle on that plane (decals included; since [ADR 0046](../../docs/adr/0046-coplanar-decals-are-drawn-in-an-ordered-pass.md) they carry no `[I5]` lift) are `WORLD_GROUND` nodes, drawn first in a forward walk with `CompareFunction::Always` and depth write; raised terrain and the rest of each prop keep the base and decal passes.
  In the 2026-11-13 prototype (`line_lies_on_facet` included), `model_draw_ground_slice` drew a prop mesh's outline after all of its triangles, so on `TRAINTNL` tick 12 the `132` ties' boundary edges (`outline.rs`) could cover the 1-pixel `40` `ZLINETO` rail drawn after them (`(cap, head, p3)` diff pixels: `(40,11,132)=165`, `(132,11,132)=67`, `(11,11,132)=62`); the capture shows two `40` rails in rows 155 to 184, where the gate draws `0x06CE`, whose two `LINECOL` lines are the two rails (section 6.7).
  The adopted pass splits each prop mesh's flat triangles into runs of fill and line triangles, one node per run, each run's outline drawn right after it; no score separates this from one node per mesh, since with the decal lift handled correctly the adopted code scores within 0.0001, on every film, of the [#446 triage](https://github.com/neilsh/stunt-reel/issues/446)'s re-measurement of the issue's diff without `line_lies_on_facet` (one node per mesh).
  All seven films pass the evidence-backed guards and six rise; `TRAINTNL` falls by 0.0005, and in its distant opening shot ticks 12, 34, 100, 111 and 133 fall by 0.011 to 0.014 (no other tick in 12 to 133 by more than 0.0141).
  At tick 12 our gate draws the same stand-in as `PLAYONE` (`0x06CE` in rows 155 to 184, section 6.7), and `0x06CE` and `0x06CF` decode with the bed and the `LINECOL 0x0028` rails in `SOD_BASE` and the `132` tie in `SOD_DECAL` (`export-gltf` of each), so the tie, in the later mesh, painted over the rails although the bytecode draws them last, until the line rule below.
  Before this pass ours held no index-40 pixel in rows 100 to 184 (missing rails, not single ones), and with it the render shows a solid tie-coloured band there.
  At `LOCATION` tick 2124 the snapped `0x06D5` roads and `0x068F` lawns now draw where the capture shows them (SSIM 0.6185 to 0.6641).
  _Source: [2026-11-13: A WORLD_GROUND painter pass whose outlines stay off line runs](../../work/2026-11/446_world-ground-pass/journal.md#2026-11-13-a-world_ground-painter-pass-whose-outlines-stay-off-line-runs)._ _Source: [2026-11-13: Snapped decals lost their lift twice and missed the ground pass](../../work/2026-11/446_world-ground-pass/journal.md#2026-11-13-snapped-decals-lost-their-lift-twice-and-missed-the-ground-pass)._
* **Adopted: a line on a decal is a decal ([#448](https://github.com/neilsh/stunt-reel/issues/448)).**
  `PLAYONE` draws a `ZLINETO` segment when it runs, with no depth test ([`sod-vm-lines.md`](sod-vm-lines.md#lines-moveto-zlineto-and-linecol)), so a line after the decal it lies on covers it.
  `identify_coplanar_decals` (`sod/decal.rs`) now flags a `MOVETO`/`ZLINETO` segment as a decal when both its ends lie within 0.1 mm of an earlier decal's plane and their bounds meet, and the ordered decal pass and the ground pass draw it after that decal in stream order.
  At `LOCATION` tick 4665, after the ground pass had landed, `0x037C`'s yard lines were still missing: the line's classification, not the ground pass, buried them.
  With the rule they draw (SSIM 0.7977 to 0.8094), as do `TRAINTNL`'s rails on their `132` ties (tick 12: 0.8210 to 0.8348).
  All seven films pass the evidence-backed guards on lavapipe and on the GPU; `TRAINTNL` rises by 0.0030 and `BOMB` falls by 0.0003 on both.
  `[Bounded Observation]`: two films' target frames and seven films' scores, on lavapipe and the GPU.
  _Source: [2026-11-17: lines lying on an earlier facet are decals of it](../../work/2026-11/448_zlineto-under-facet/journal.md#2026-11-17-lines-lying-on-an-earlier-facet-are-decals-of-it)._ _Source: [2026-11-20: the line rule adopts on the GPU](../../work/2026-11/448_zlineto-under-facet/journal.md#2026-11-20-the-line-rule-adopts-on-the-gpu)._
* **Earlier candidate, not adopted.**
  Dropping, from a ground-snapped prop, each triangle whose three vertices are palette 208 and lie over a terrain triangle draws the capture's green at tick 2124.
  Scores: `BOMB` 0.8202 to 0.8216, `LOCATION` 0.8144 to 0.8151, the other five films unchanged to four decimals; on `LOCATION`, 33 of 745 frames change, 27 closer, none falling by more than 0.005 and 20 rising by more than 0.005.
  It meets neither adoption track (no gain of 0.004, no cited `PLAYONE` rule; [`loop-rules.md`](../../.agents/skills/improving-render-parity/loop-rules.md)), so the code is not in the tree.

### 6.7 `TRAINTNL` tick 12 draws the two-rail stand-in `0x06CE`

`[Bounded Observation]`, one capture frame and our render of it.
The threshold and the lens words are `[Established]`.
That `CX` is depth / 8 is `[Supported Inference]` ([`lod.md`](lod.md) sections 1.1 and 2.2).
So are the depths, which come from our film evaluator's camera.
No breakpoint was run.
_Source: [2026-11-13: which track stand-in TRAINTNL draws at tick 12](../../work/2026-11/452_traintnl-rails/journal.md#2026-11-13-which-track-stand-in-traintnl-draws-at-tick-12)._

The track's `SP_1NODE` chain, at unpatched tree offsets (image `0x22860` + offset; Patch #3 holds the same nodes from image `0x2B1BA`), is `0xAA8A` (`0x06D0`, `ext` 296, `splitdist` 250), `0xAAAC` (`0x06CF`, 56, 50), `0xAACE` (`0x06CE`, 16, 10) and `0xAAEC` (`0x06CD`, 10, 5) above the leaf `0x06D1`.
View camera 7's lens 24576 gives `0x229E = 2` and `0x22A4 = 0xBFFD`.
So the gate at `0x2121` compares depth / 8 with 44 at `0xAAAC` and 9 at `0xAACE`.
In the capture's rows 155 to 184, the `0x06CE` pieces lie 121 to 153 m deep (`CX` 15 to 19), under an `0xAAAC` node 161 m deep (`CX` 20).
So `PLAYONE` descends past `0x06CF` and draws `0x06CE`, whose two `LINECOL 0x0028` lines are the two rails.
`0x06CF` is drawn only from the node 447 m deep outward.
The last `0x06CE` pieces before it end about 399 m deep, at about row 79.
The capture shows that switch.
The track's bed is colour 11 from row 79 down and `0x06CF`'s colour 12 in rows 73 to 78.
Bed 11 rules out `0x06CF`; it does not tell `0x06CE` from the finer `0x06CD` and `0x06D1`, which the depths rule out.
Our render on `main` before the ground pass (`ba11061e`) picks the same stand-ins, with the same switch row, but holds no index-40 pixel in rows 100 to 184.
Its rails are missing, not single, which fits the tie-over-rail grouping that [#448](https://github.com/neilsh/stunt-reel/issues/448) fixed (section 6.6), so no level-of-detail change follows.

### 6.8 `LOCATION`'s infield and the plaza under it

`[Established]` for the heights in our world IR, read from the code and `export-gltf --shape`; `[Bounded Observation]` that this was the tie of [#651](https://github.com/neilsh/stunt-reel/issues/651) at `LOCATION` 2586 to 2872 (the eye 30 m up, 86 m from the stadium, at 2586).
_Source: [2026-11-18: the infield, the plaza under it and the order PLAYONE paints them](../../work/2026-11/701_location-infield/journal.md#2026-11-18-the-infield-the-plaza-under-it-and-the-order-playone-paints-them)._

`PLAYONE` paints `MAP.BIN` record 1, the plaza `0x064A` (14) and the stadium `0x0265`'s infield (169) in that order, which no eye test changes ([`world-scene.md`](world-scene.md) section 3.1).
In the source the plaza lies 31.25 mm below height 0 and the infield 7.8125 mm below it.
Our IR moves only the plaza: it is flat, within 0.1 m of record 1, so `ground_decal_vertices` snaps it to `y = 0` and it joins the `WORLD_GROUND` pass (`Always`, depth write).
`0x0265` is not flat (it rises to 9.5 m), so its infield keeps `y = -0.0078125`.
While the ground pass took only prop triangles within 1e-4 m of the plane (`GROUND_PLANE_TOLERANCE`), the infield stayed a base polygon that had to pass `Less` (standard depth) against the plaza 7.8125 mm above it, and an exact depth test drew the plaza, as both backends did after #636 at the ticks it measured (2586, 2599, 2840, 2859, 2862).
Before #636 the tie flipped (`[Supported Inference]`: a 7.8125 mm offset seen from about 85 m (near plane 0.5 m) is a depth gap of at most `0.5 / 85² × 0.0078125 = 5.4e-7`, while #595 read 3.2e-6 and 2.9e-6, of opposite sign, near depth 0.994; so the f32 vertex-stage error that #636 removed flipped it, not depth precision).

**Adopted: a prop face near the ground plane is ground.**
The ground pass now takes every prop triangle whose three corners lie within 0.1 m (`GROUND_LIE_TOLERANCE`, the snap's tolerance) of `y = base_y` and puts its corners on the plane (`lies_on_ground_plane`, `crates/stunt-core/src/world/terrain.rs`), so the infield is painted after the plaza in placement order.
Our walk keeps the tree's order of the two: on `LOCATION` the plaza is placement 13821 and the stadium 13899, after its stand-ins `0x026B` (13891) and `0x026A` (13892).
`[Bounded Observation]`, seven reference films on the RTX 4070: `LOCATION` rises by 0.0039, `LAND` by 0.0022 and `BOMB` by 0.0005, all 27 scored frames from 2586 to 2872 rise (2586 from 0.7711 to 0.8537), and no frame of any film falls by more than 0.005.
The rule also takes the `OP_DOT` points lying on the ground (then octahedra 3 cm in radius, since [#1681](https://github.com/neilsh/stunt-reel/issues/1681) one-pixel points, [`sod-vm-lines.md`](sod-vm-lines.md#dots-dot)), now flattened onto the plane, `LAND`'s colour-218 faces of `0x073B` and `0x073C`, their corners from 4.6 cm below it to 1.4 cm above, and line runs 1 to 7.8 mm below it on `BOMB` and `LOCATION`.
At `LAND` 221 the runway now shows where the baseline drew grass; which of those faces it is was not traced.
_Source: [2026-11-20: a non-flat prop's faces near the ground plane in the ground pass](../../work/2026-11/651_infield-ground-pass/journal.md#2026-11-20-a-non-flat-props-faces-near-the-ground-plane-in-the-ground-pass)._

A depth rule could not have fixed it: in our IR the plaza is the nearer surface, under any depth format.
The decal pass could not either: it holds faces coplanar with an earlier face of their own shape's stream ([ADR 0046](../../docs/adr/0046-coplanar-decals-are-drawn-in-an-ordered-pass.md)), and the infield is the first face of `0x0265`, 23.4375 mm above the plaza in the source.

### 6.9 `LOCATION`'s castle moat and the green strip on it

`[Established]` for the shapes, their heights in our IR and the tree order, read from the code, `sod-trace`, `export-gltf --shape` and a walk of the unpatched image's tree; `[Bounded Observation]` that this was the tie of [#966](https://github.com/neilsh/stunt-reel/issues/966) at `LOCATION` 3812 to 3968, on the RTX 4070 and the canonical lavapipe.
_Source: [2026-11-22: The castle's moat, its green bank and the order PLAYONE paints them](../../work/2026-11/966_moat-walk-order/journal.md#2026-11-22-the-castles-moat-its-green-bank-and-the-order-playone-paints-them)._

The castle stands 75 m up, off the terrain's height.
Its moat quad `0x04AC` (one flat `COLOR 0x00C1` quad, 128 × 132 m) and its green strip `0x0539` (eleven flat `COLOR 0x0088` polygons, a 16 × 100 m bank with a curved edge) decode to the same height and lie in one plane, the strip wholly inside the quad in plan.
`PLAYONE` paints the quad, then the strip, from any eye: the two leaves part at `SP_2NODE` `0x80B2`, the quad's `SP_LEAF` `0x80C2` its `ptr` and the strip's `0x813A` in its `next` chain (through `SP_1NODE` `0x80D0` and `0x80DA`), and `SP_2NODE` (`0x1EC0`) visits `ptr`, then `next`, with no eye test (section 6.6).
Our placement order keeps that order.
Neither prop was a ground decal (no terrain within 10 cm of 75 m under them, [section 6.2](world-scene-residuals.md#62-a-rule-for-ground-lying-props)), and both sit behind `SP_1NODE` gates, so each was a gated base node with depth write: the exact tie went to the depth compare, which the GPU broke into one-row stripes of water across the strip while lavapipe drew it whole, as the capture does.
The ground pass could not take it: it holds faces on `y = base_y` and draws before raised geometry with `Always`, so a plateau 75 m up in it would lose its occlusion.

**Adopted: a flat prop lying on an earlier flat prop is a decal of it.**
A placement whose shape is flat (every vertex within 5 cm of one height) and that is not a ground decal is a decal of the first earlier flat placement whose plan box contains its own and on whose triangles every one of its vertices lies, within 10 cm (`prop_overlay_vertices`, `crates/stunt-core/src/world/terrain.rs`); its vertices take that triangle's height, and it is routed as a ground decal is, so the decal pass draws the strip after the quad ([ADR 0035](../../docs/adr/0035-ground-lying-props-are-terrain-decals.md)).
The rule is the prop counterpart of [section 6.5](world-scene-residuals.md#65-a-later-leaf-lies-over-an-earlier-one-on-the-same-plane)'s patch overlays.
On `LOCATION` it picks 20 placements, the strip `0x0539` and `0x0538` among them.
`[Bounded Observation]`, seven reference films on both classes: the backends' mean disagreement on `LOCATION` falls from 8.59 to 6.31 pixels a tick, and on 3812 to 3968 from 132.08 to 12.64 (the largest 584 at 3824 to 39), with no tick over 500; no pixel of the other six films moves on either class.
On the GPU 14 `LOCATION` frames rise and none falls (3862 by 0.0090); lavapipe, which drew the strip already, moves by at most 0.0009.
The difference [`lavapipe-depth-ties.md`](../parity/lavapipe/lavapipe-depth-ties.md) names at `LOCATION` 3815 (index 193 against 136) was this tie: on `main` 325 of its 335 differing pixels are that pair, and with the rule none are.
_Source: [2026-11-22: A flat prop lying on an earlier flat prop is a decal of it](../../work/2026-11/966_moat-walk-order/journal.md#2026-11-22-a-flat-prop-lying-on-an-earlier-flat-prop-is-a-decal-of-it)._

### 6.10 Flat sea-level patches first, then hills and props in walk order

`[Established]` for the tree's shape, read from the unpatched image, whose tree the Patch #3 image holds word for word at image `0x20730`, and so for the sea-level patches coming first; `[Hypothesis]` for the order at `intro` 1090 and 2366 (one eye), a static replay of the walk from the frame's eye with no breakpoint run, which takes an `SP_1NODE` as far past twice its `splitdist`.
The walk's handlers were read in the unpatched build only; in Patch #3 the leaf handler sits at `0x24D2` and differs only in its `DS` offsets and call target, and the plane and slope handlers were not compared.
_Source: [2026-12-02: the tree paints flat patches first and the shore's tiles after the hill](../../work/2026-12/1602_shore-hill-paint-order/journal.md#2026-12-02-the-tree-paints-flat-patches-first-and-the-shores-tiles-after-the-hill)._

The root `SP_2NODE` (`0x0000`) splits the Ground in two.
Its `ptr` subtree (`0x0006`) holds only `SP_GLEAF` and `SP_GROUND` nodes, and their 56 polygons are every Ground polygon flat at height 0.
Its `next` subtree (`0x0622`) holds the other 102, 13 flat but raised and 89 sloped, with every `SP_LEAF` and every plane and slope.
`SP_2NODE` visits `ptr` first with no eye test (section 6.6), so `PLAYONE` paints every flat sea-level patch before any hill or prop, from any eye, as our ground pass paints them before hills and props (its order among the 56, `MAP.BIN`'s, was not compared with the tree's; [ADR 0045](../../docs/adr/0045-flat-ground-is-painted-in-walk-order.md)).
The 13 raised flat polygons are painted in walk order with the hills.
Hills and props then interleave in the walk's own order, which at a plane or slope visits the far side first and the eye's side last.

* **`land` 266.**
  Under the hills' feet lies a flat patch (`MAP.BIN` 25, 28 or 1), painted before the hills (26, 3, 2) by the root split, so a hill's foot over it is `PLAYONE`'s order.
* **`intro` 1090 and 2366.**
  Under the feet of hills `MAP.BIN` 46 and 5, between them and the eye, lie the flat `SCENERY2` tiles `0x0395`, `0x0398`, `0x039B`, `0x039F` and `0x03A0`.
  They part from hill 5 at `SP_VSLOPE` `0x75E8` and from hill 46 at `SP_HSLOPE` `0x062C`, on the side the eye is on, so `PLAYONE` paints them after the hills.
  `[Hypothesis]` that the capture's flat row under the hill's last row is these tiles' top row, drawn by their outline in ours (#1592's outline-alone split).

Our renderer holds a hill's foot line in front of all flat ground ([`terrain-loss.md` § 4](../parity/drawing/terrain-loss.md#4-land-166-375-terrain-polygons-a-row-narrower-than-playones-spans)): `PLAYONE`'s order for a patch, the reverse for a prop painted after the hill.
Dropping the hold over every flat prop was not adopted (#1603: no film down, the gain under the heuristic bars); a form that follows the walk's order per prop was not tried.

### 6.11 The later of two Ground polygons owns their shared row

`[Established]` for the handlers, read in the unpatched build (`mise run re-tool -- disasm 0x2360 0x2410`); `[Bounded Observation]` for the census of borders (one tree) and for `balloon` 1090's border pixels.
_Source: [2026-12-02: the walk's order at terrain borders, and terrain lines that follow it](../../work/2026-12/1633_terrain-border-walk-order/journal.md#2026-12-02-the-walks-order-at-terrain-borders-and-terrain-lines-that-follow-it)._

`PLAYONE` fills each Ground polygon when the walk reaches it, with no depth test and spans that include both ends ([`sod-vm-spans.md`](sod-vm-spans.md#polygon-spans-include-both-ends)), so where two polygons share an edge the one painted later owns the shared row.
The handlers fix that order:

* **`SP_GLEAF` (`0x23BF`)** tests its facing (`0x23C5..0x23EC`), draws its polygon through `lcall 0824:3CE3` (`0x23F6`), then jumps to its `next` (`0x23FC..0x2406`): a chain paints in chain order, and a polygon facing away is not drawn at all.
* **`SP_GROUND` (`0x2360`)** draws nothing when its bounds test fails (`0x238A..0x239A`); otherwise it draws its coarse polygon through the leaf code (`0x23BC`: `add bp, 0x0C`, so the polygon continues at the node's `next`), or calls its finer chain (`0x23A1..0x23A8`) and then continues at `next` (`0x23AD..0x23B7`), never both (`0x239C`).
* With `SP_2NODE`'s `ptr` before `next` (section 6.6) and a plane's or slope's far side first, two polygons are painted in the order of the node where their tree paths part, or in chain order when one path holds the other.

Of the 214 pairs of Ground polygons that share an edge and can be drawn together (21 more pair an `SP_GROUND`'s coarse polygon with one of its own finer patches), 62 part at a plane or slope, so their order turns with the eye (59 between two sloped polygons, 3 with a raised flat one), and 152 have one order from every eye: 22 pairs of a sea-level patch and a hill, parting at an `SP_2NODE` (the patch first), and 130 along one chain or across an `SP_GROUND` (42 of them between two sloped polygons).
`[Bounded Observation]`, `balloon` 1090 (lavapipe, `b7c2039` with the line rule below off): of the 397 terrain pixels our render gets wrong where the capture shows the neighbouring patch's index, the neighbour is the later-painted patch at all 397, and at 86 of them the neighbour is a hill and ours the flat sea-level patch below its foot.

**Our renderer follows the order** (adopted, evidence-backed on the offsets above): `GroundOrder` (`crates/stunt-core/src/world/ground_order.rs`) ranks each `MAP.BIN` area by this walk from each frame's eye, leaving a polygon that faces away unranked, and a terrain line whose patch ranks after the patch across its edge takes its plane's depth pulled 5% nearer, so it wins the shared row; every other terrain line keeps [`terrain-loss.md` § 4](../parity/drawing/terrain-loss.md#4-land-166-375-terrain-polygons-a-row-narrower-than-playones-spans)'s push.
`[Bounded Observation]`, lavapipe, every reference film rises (mean 0.9586 to 0.9596, `balloon` +0.0025, `location` +0.0011) and no frame falls by more than 0.005; the same rule with the order reversed lowers every film.
The gains at `ctry`, `traintnl` and `bomb` (+0.0003 to +0.0004) lie inside the sweep's ±0.002 noise floor.

## Ruled out

* **`SP_2NODE` BSP order reversal on eye side** (section 6.6): `0x1EC0..0x1EEE` unconditionally visits `[bp+2]` then `[bp+4]`, never swapping on eye position.
  _Source: [2026-11-13: SP_2NODE order, decal forward order, coplanar y=0 painter pass, and TRAINTNL rails](../../work/2026-11/435_location-ground/journal.md#2026-11-13-sp_2node-order-decal-forward-order-coplanar-y0-painter-pass-and-traintnl-rails)._
* **One flat-ground node per prop mesh, its outline drawn after all of it** (section 6.6): the outline of `TRAINTNL`'s ties covers the rails drawn after them; not ruled out by score: one node per run scored 0.0005 higher on `TRAINTNL`, but that sweep ran with a bug that kept snapped decals out of the ground pass, and with it fixed the two differ by at most 0.0001 at four decimals ([#446 triage](https://github.com/neilsh/stunt-reel/issues/446) figures); the run split stays as a mechanism.
  _Source: [2026-11-13: A WORLD_GROUND painter pass whose outlines stay off line runs](../../work/2026-11/446_world-ground-pass/journal.md#2026-11-13-a-world_ground-painter-pass-whose-outlines-stay-off-line-runs)._
* **A `BZLT` or extra detail gate hiding `TRAINTNL` `132` ties inside `0x06CD..0x06CF`** (section 6.6): none of `0x06CD..0x06D0` carries `BZLT` or a sub-shape distance branch; only the `SP_1NODE` chain gates them.
  _Source: [2026-11-13: SP_2NODE order, decal forward order, coplanar y=0 painter pass, and TRAINTNL rails](../../work/2026-11/435_location-ground/journal.md#2026-11-13-sp_2node-order-decal-forward-order-coplanar-y0-painter-pass-and-traintnl-rails)._
* **`0x06CF`'s single rail in `TRAINTNL` tick 12's rows 155 to 184, in `PLAYONE` or in ours** (section 6.7): the gate descends past `0x06CF` there (its node 161 m deep, `CX` 20, at most its threshold 44) and keeps `0x06CE` (`CX` 15 to 19, above its threshold 9), the capture's bed there is colour 11, not `0x06CF`'s 12, and ours before the ground pass shows no rail there, not one.
  _Source: [2026-11-13: which track stand-in TRAINTNL draws at tick 12](../../work/2026-11/452_traintnl-rails/journal.md#2026-11-13-which-track-stand-in-traintnl-draws-at-tick-12)._
* **A line on any earlier facet as a decal** (section 6.6): it draws `0x037C`'s lines and `TRAINTNL`'s rails as the adopted rule does and adopts on the same branch, but at `BOMB` 2652 to 2740 it draws red line segments over a near white wall that the capture does not show (worst 2675, −0.0107); the adopted rule flags a line only on a decal.
  _Source: [2026-11-17: lines lying on an earlier facet are decals of it](../../work/2026-11/448_zlineto-under-facet/journal.md#2026-11-17-lines-lying-on-an-earlier-facet-are-decals-of-it)._
* **`ZLINETO` decals as the cause of `INTRO` tick 848's loss** (section 6.6): with either rule tick 848 scores 0.7411, as on `main`; the issue's 0.7509 to 0.7409 came from a renderer that still lifted decals off their facet, and the capture's road sits lower than ours under every variant.
  _Source: [2026-11-17: lines lying on an earlier facet are decals of it](../../work/2026-11/448_zlineto-under-facet/journal.md#2026-11-17-lines-lying-on-an-earlier-facet-are-decals-of-it)._
* **`LOCATION`'s infield in the ground's plane, so a tie any depth format keeps** (section 6.8): it lies 7.8125 mm below the snapped plaza in our IR, so an exact depth test hides it; the flips were the f32 vertex-stage error #636 removed (`[Supported Inference]`: a depth gap of at most 5.4e-7 against #595's 3e-6).
  _Source: [2026-11-18: the infield, the plaza under it and the order PLAYONE paints them](../../work/2026-11/701_location-infield/journal.md#2026-11-18-the-infield-the-plaza-under-it-and-the-order-playone-paints-them)._
* **A depth rule or the decal pass as #651's fix** (section 6.8): the first draws the plaza, the nearer surface in our IR; the second takes a face coplanar with an earlier face of its own shape, and the infield is `0x0265`'s first.
  _Source: [2026-11-18: the infield, the plaza under it and the order PLAYONE paints them](../../work/2026-11/701_location-infield/journal.md#2026-11-18-the-infield-the-plaza-under-it-and-the-order-playone-paints-them)._
* **The ground pass, or `Depth32Float`, as #966's fix** (section 6.9): the ground pass holds faces on `y = base_y` and draws before raised geometry with `Always`, so the castle's plateau 75 m up would lose its occlusion; `Depth32Float` on the fixed tree still makes the backends disagree 2.6 to 11 times more than `Depth24Plus` on every film.
  _Source: [2026-11-22: Depth32Float again, on the fixed tree](../../work/2026-11/966_moat-walk-order/journal.md#2026-11-22-depth32float-again-on-the-fixed-tree)._

## Open questions

1. **`INTRO` tick 936's sand** (section 6.6, [ADR 0045](../../docs/adr/0045-flat-ground-is-painted-in-walk-order.md)).
   The order of flat sea-level patches and props is settled: every such patch comes first (section 6.10); raised flat patches against props were not read.
   `INTRO` tick 936 falls by 0.015 with the pass, where sand covers more of the capture's green; whether that sand is a patch or a prop, and what is painted over it, was not read.
   _Source: [2026-11-13: A WORLD_GROUND painter pass whose outlines stay off line runs](../../work/2026-11/446_world-ground-pass/journal.md#2026-11-13-a-world_ground-painter-pass-whose-outlines-stay-off-line-runs)._
2. **`BOMB`'s near white wall at ticks 2652 to 2740.**
   On `main` a grey roof outline shows over it where the capture shows bare wall, and flagging every line on a facet as a decal adds red segments there (Ruled out).
   Which shapes the wall and the outline belong to, and why the wall does not hide them, was not traced.
   _Source: [2026-11-17: lines lying on an earlier facet are decals of it](../../work/2026-11/448_zlineto-under-facet/journal.md#2026-11-17-lines-lying-on-an-earlier-facet-are-decals-of-it)._
3. **What the ground pass's 0.1 m rule moves beyond the infield** (section 6.8).
   At `LAND` 221 it draws the runway the capture shows; which shape's faces make that runway, and what costs `LOCATION` 3268 its 0.0044 at the foot of a tower, were not traced.
   _Source: [2026-11-20: a non-flat prop's faces near the ground plane in the ground pass](../../work/2026-11/651_infield-ground-pass/journal.md#2026-11-20-a-non-flat-props-faces-near-the-ground-plane-in-the-ground-pass)._
4. **What else the flat-prop decal rule picks, and where walk order is eye-dependent** (section 6.9).
   On `LOCATION` it picks 20 placements; only the castle's were traced, and no pixel of another film moved.
   It takes the earlier placement in our order as the one painted first, which holds where the two leaves part at an `SP_2NODE`; where they part at an `SP_XPLANE` or `SP_ZPLANE` the order depends on the eye, and the rule does not follow it.
   _Source: [2026-11-22: A flat prop lying on an earlier flat prop is a decal of it](../../work/2026-11/966_moat-walk-order/journal.md#2026-11-22-a-flat-prop-lying-on-an-earlier-flat-prop-is-a-decal-of-it)._
