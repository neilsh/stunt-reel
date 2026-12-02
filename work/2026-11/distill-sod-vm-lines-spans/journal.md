# Journal: distilling `sod-vm-lines-spans.md`

The superseded measurements and closed history of [`sod-vm-lines-spans.md`](../../../research/playone-exe/sod-vm-lines-spans.md) as of commit `17b1d60`, moved here verbatim when the note was distilled to current truth.
Only relative link paths changed.

## 2026-11-24: the first projector-rounding prototype scored

`[Bounded Observation]` for the measurement, on the GPU over every reference film.
Drawing each vertex at that pixel raised all seven films by 0.005 to 0.011 SSIM when each vertex slid to the pixel along the horizontal world plane through it, so that the ground and the ocean stayed coplanar, and a vertex whose ray missed that plane kept its own projection.

From [with an unsnapped fallback](../1027_projection-truncation/journal.md#2026-11-24-the-projector-rounding-with-an-unsnapped-fallback).

**Lives in** [`sod-vm-lines-spans.md`](../../../research/playone-exe/sod-vm-lines-spans.md) § 8.14, which states the shipped rule and its score.

## 2026-11-27: the slide planes tried for raised terrain

Sliding steep terrain in its own plane keeps the hill but draws a mountain on `land` 551 that the capture lacks: records 46 and 50, 7 to 10 km off, behind record 2, a nearer face that covers the frame above the horizon in the capture and on `main`.
They slope at 25 and 24 degrees, under the threshold, so their feet, 3 m below the eye, slide in the horizontal plane; the pixel they truncate to lies toward the centre row, below the horizon, so the slide pulls them to about 3.4 km, in front of record 2 once it slides in its own plane.
So a horizontal slide misplaces a far foot either way, pushed back or pulled in, and no distance cut reaches records 46 and 50 (section 6.4 of [`world-scene-residuals.md`](../../../research/playone-exe/world-scene-residuals.md) holds its scenery cut, which ground leaves do not reach; [`world-scene.md`](../../../research/playone-exe/world-scene.md) section 2).
Sliding every raised patch in its own plane keeps the hill and `land` 551 but draws ocean along the foot of far raised terrain, where the ocean takes the face's pixels at its foot (`[Hypothesis]`: the foot's own-plane depth lies beyond the ocean's, which slides horizontally with the ground) (Ruled out).
Sliding a raised patch's ground-plane corners horizontally while that changes their distance from the eye by at most 5% or 20% (own plane otherwise) removes the strip where it holds and keeps the hill, but gains about what that slide does and leaves a row of ocean at a far foot on `land` 199 (Ruled out).
The same depth per fragment without the clamp loses the strip as the plain raised slide does (`land` and `balloon` match it).

From [#1197's journal](../1197_ctry-hill-flicker/journal.md): its entries of 2026-11-27 and 2026-11-28.

**Lives in** [`sod-vm-lines-spans.md`](../../../research/playone-exe/sod-vm-lines-spans.md) § 8.14, the terrain limit, and Ruled out.

## 2026-11-28: the ruled-out entries in full

The entries as they stood on 2026-11-28, from rounds of 2026-11-11 to 2026-11-28; each cites the work-folder entry it came from.

* **Conservative rasterization for the world mesh's slivers** (section 8.11).
  It likely over-covers, taking every pixel a triangle touches (inferred): with the world drawn that way `CTRY` fell 0.006 and `LOCATION` 0.0023 (`INTRO` and `BOMB` rose), and every film fell with the per-frame shapes drawn that way too ([world-mesh slivers](../430_world-mesh-slivers/journal.md#2026-11-12-world-mesh-slivers-by-conservative-rasterization-and-by-a-line-list-outline)).

* **Outlining the world's terrain and ocean** (section 8.11).
  With the line-list outline, adding them moved `LAND` and `BALLOON` below the base without world outlines (−0.0008 and −0.0013), where props alone raised both; `LOCATION` and `INTRO` still rose ([world-mesh slivers](../430_world-mesh-slivers/journal.md#2026-11-12-world-mesh-slivers-by-conservative-rasterization-and-by-a-line-list-outline)).

* **SOD lines as 0.03 m world ribbons** (section 8.10).
  They vanish far away and swell up close; one-pixel screen lines score higher on all seven reference films ([one-pixel screen lines scored](../415_screen-space-lines/journal.md#2026-11-11-one-pixel-screen-lines-scored-on-the-seven-reference-films)).

* **Missing placements as the cause of `INTRO`'s faint conifer field at tick 3301** (section 8.11).
  In a 60 × 60 crop of that tick the pines match the capture's in position, judged by eye at 8×; the slivers explain part of the gap (the crop's tree pixels go from 815 to 1,188 of the capture's 1,471).
  Tick 3290, whose camera sits a few pixels off the capture's, was not compared ([what thins the INTRO conifer field](../426_intro-conifers/journal.md#2026-11-12-what-thins-the-intro-conifer-field)).

* **A per-polygon facing test in `PLAYONE`** (section 8.12).
  None of `0x9B78`, `0x995C`, `0x9A24`, `0xC9D4` with its rejection exit `0xC9CB`, `0xC50E` with `0xC6AF`, `0xC65A` and `0xC88E`, `0xCA5D`, `0x8010`, `0x7571` or `0x75DB` computes a normal or a signed area; the authored facing flags `REJ`, `REJVEC` and `REJ2D` (section 8.6) gate sections, and the scenery walker's ground-leaf test `CS:0x23BF` gates a ground leaf, not a shape polygon ([the span builder read](../850_playone-back-face-cull/journal.md#2026-11-20-the-polygon-span-builder-read-for-a-facing-test)).

* **A near plane at a fixed depth in the polygon clipper** (section 8.13).
  `0xC6AF` discards the outcode's depth bit and cuts only at the four side planes; no instruction in `0xC50E..0xC9D4` compares a depth with a positive constant ([the polygon clipper read](../907_playone-near-plane/journal.md#2026-11-22-the-polygon-clipper-read-for-a-near-plane)).

* **Drawing truncated vertices at their own view depth** (section 8.14).
  It breaks the tie between coplanar meshes: the ocean, painted on the ground plane first, wins six rows of `balloon` 540's grass, which fell 0.0528 SSIM, past the target bound ([projector rounding on the evidence track](../1027_projection-truncation/journal.md#2026-11-24-playones-projector-rounding-on-the-evidence-track)).
  Keeping that depth only where a vertex's ray misses its horizontal plane still drew the grass of `bomb`'s opening shot as ocean (22 frames, mask IoU −0.328 each) ([with coplanar ground kept coplanar](../1027_projection-truncation/journal.md#2026-11-24-the-projector-rounding-with-coplanar-ground-kept-coplanar)).

* **Drawing truncated vertices slid within their own facet's plane** (section 8.14).
  It keeps a decal on a facet tilted about the vertical, which the horizontal-plane form loses near the eye (`draw_order::a_decal_wins_over_its_base_near_and_far`), but lowers `balloon` by 0.0043 while the other six films rise, so it did not adopt; the river, a flat prop snapped onto sloped terrain, was the suspect, not tested alone ([the shipped projector rounding](../1027_projection-truncation/journal.md#2026-11-24-the-shipped-projector-rounding-against-main)).
  Re-measured on `main` it lowered `balloon` by 0.0043 again ([the world mesh slides horizontally](../1064_projector-vertex-truncation/journal.md#2026-11-25-the-world-mesh-slides-in-the-horizontal-plane-shapes-in-their-facets)).

* **Drawing truncated vertices slid horizontally for the world mesh and within their facet's plane for every shape** (section 8.14).
  The river's plane explained part of that fall: `balloon` still fell 0.0024, past the 0.002 the evidence track allows, while the other six films rose by 0.0055 to 0.0132 ([the world mesh slides horizontally](../1064_projector-vertex-truncation/journal.md#2026-11-25-the-world-mesh-slides-in-the-horizontal-plane-shapes-in-their-facets)).

* **Drawing truncated vertices slid horizontally for every facet within 26 degrees of horizontal, in the world mesh and in shapes alike, with no rule for the world mesh as a whole** (section 8.14, variant `3`).
  It adopted in its own sweep (`balloon` −0.0007, inside the 0.002 the evidence track allows), but the shipped form, which also slides every world-mesh facet horizontally, scored a mean of 0.9158 against its 0.9153 (+0.0005, inside the ±0.002 noise floor) and `balloon` +0.0009, and was the committed shader.
  Per film (GPU, SSIM; `main` in brackets): `ctry` 0.9452 (0.9385), `intro` 0.9066 (0.8937), `land` 0.9314 (0.9248), `balloon` 0.9052 (0.9059), `traintnl` 0.9171 (0.9107), `bomb` 0.9073 (0.8957), `location` 0.8945 (0.8863); the mean 0.9153 against `main`'s 0.9079 ([facets near horizontal](../1064_projector-vertex-truncation/journal.md#2026-11-25-facets-near-horizontal-slide-horizontally)).

* **Drawing truncated vertices slid horizontally for every facet within 60 degrees of horizontal, without the world-mesh rule** (section 8.14, variant `4`).
  It scored a mean of 0.9166 against the shipped form's 0.9158 (+0.0008) and 0.9153 for `3` (+0.0013), both inside the ±0.002 noise floor, and `balloon` +0.0048 against `main` (+0.0039 against the shipped form), but `bomb` 0.9066 against 0.9085 shipped and 0.9073 for `3`, and `ctry` and `bomb` below `3`.
  Per film (GPU, SSIM): `ctry` 0.9447, `intro` 0.9069, `land` 0.9349, `balloon` 0.9107, `traintnl` 0.9173, `bomb` 0.9066, `location` 0.8952; it was not combined with the world-mesh rule, so it is an open threshold question (section 10), not a ruled-out one ([facets near horizontal](../1064_projector-vertex-truncation/journal.md#2026-11-25-facets-near-horizontal-slide-horizontally)).

* **The projection centre alone** (section 8.14).
  Moving the axis half a column right, to the centre of column 160, lowered six films (`intro` by 0.0056) ([projector rounding on the evidence track](../1027_projection-truncation/journal.md#2026-11-24-playones-projector-rounding-on-the-evidence-track)).

* **Every steep facet of a world prop sliding in its own plane** (section 8.14).
  It brings back `land` 617's hangar band (`land` +0.0033 on lavapipe) but lowers `location` by 0.0022, past the 0.002 guard, and `bomb` by 0.0012; on `location` 2059 the pixels it loses lie along prop edges, the town lots' the most, fitting a steep facet's foot no longer lying in the horizontal plane its ground-level neighbours slid in ([a world prop's steep facet slides in its own plane](../1100_land-617-hangar-decal/journal.md#2026-11-26-a-world-props-steep-facet-slides-in-its-own-plane)).

* **A world prop's decal and every earlier facet coplanar with it sliding in their plane** (section 8.14).
  It adopts by the rule (`land` +0.0029, `location` +0.0003 on lavapipe) but lowers `bomb` by 0.0008, `traintnl` by 0.0003 and `intro` by 0.00002: on `bomb`'s opening shot shape 1651 loses a row of pixels where one of its decals only touches its wall along an edge and meets a flat polygon at its foot, which fits the decal's foot no longer lying in that polygon's horizontal plane ([only a decal's plane slides in its own plane](../1100_land-617-hangar-decal/journal.md#2026-11-26-only-a-decals-plane-slides-in-its-own-plane)).

* **Every steep facet of a decorated world prop sliding in its own plane** (section 8.14).
  A decorated prop being one whose shape holds a filled decal, or one where such a decal overlaps a coplanar earlier polygon: either brings back `land` 617's band (`land` +0.0033 and +0.0028 on lavapipe) and raises `traintnl`, but lowers `bomb` by 0.0016 and `location` by 0.0016 or 0.0013, `intro` by 0.0001 and `balloon` by 0.000005; `location`'s worst frames are a run of its stadium, not traced to pixels ([every steep facet of a decorated world prop](../1127_land-617-decal-fix/journal.md#2026-11-26-every-steep-facet-of-a-decorated-world-prop-slides-in-its-own-plane)).

* **A world prop's steep decal pulled toward the eye in the decal pass** (section 8.14).
  The base keeps the horizontal slide; the decal slides in its plane and moves toward the eye along its ray by a margin for the depth a horizontal slide one row off could move its base.
  At one or two times that margin it lowers `ctry`, `traintnl` and `bomb` (`ctry` 848: a decal shows through the slope in front of it) ([the decal pass pulls](../1127_land-617-decal-fix/journal.md#2026-11-26-the-decal-pass-pulls-a-world-props-steep-decal-toward-the-eye)); at a quarter of it, or capped at 2% of the distance, `traintnl` still falls by 0.0006 or 0.0007 and `bomb` by 0.0007 or 0.0001, while `land` rises by 0.0030 or 0.0032 ([a smaller margin](../1127_land-617-decal-fix/journal.md#2026-11-26-a-smaller-decal-pass-margin)).

* **Bounding or clamping the world-mesh slide** (section 8.14, #1197).
  Keeping a vertex's own projection when its slide would change its distance by more than 30%, 10% or 3% keeps `CTRY`'s hill on the ticks checked (at 30% not on every tick) but none adopts: at 10% five films rise by 0.0005 to 0.0020 and `traintnl` falls by 0.0001, short of the heuristic bar; giving that vertex the snapped pixel at its own depth costs `balloon` 0.0057 and `bomb`'s mask IoU 0.021; clamping the slid distance to within 1% to 10% costs `balloon` 0.0044 to 0.0052, the ocean showing through the far edge of its ground.
  A far surface lying in the horizontal plane needs the whole slide; only a vertex slid in a plane it does not lie along goes wrong ([bound](../1197_ctry-hill-flicker/journal.md#2026-11-27-the-hills-foot-slides-kilometres-along-a-grazing-ray), [snapped or clamped](../1197_ctry-hill-flicker/journal.md#2026-11-27-a-bounded-slide-that-keeps-the-snapped-pixel-or-clamps), [clamped, misses untouched](../1197_ctry-hill-flicker/journal.md#2026-11-27-a-clamped-slide-misses-untouched)).

* **Steep terrain sliding in its own plane** (section 8.14, #1197).
  A raised patch steeper than about 26 degrees sliding in its own plane, as a shape facet does, keeps the hill on every captured tick of the window (`ctry` +0.0010) but lowers `land` by 0.0033 and `balloon` by 0.0017: on `land` 551 it draws records 46 and 50, which a nearer face covers in the capture, because their gentler facets still slide horizontally and come forward ([steep terrain](../1197_ctry-hill-flicker/journal.md#2026-11-27-steep-terrain-slides-in-its-own-facets-plane)).

* **A far-terrain rule for `land` 551** (section 8.14, #1206).
  `SP_GLEAF` (`0x23BF`) calls no distance cut, records 46 and 50 face the eye and stand under no gate, and the capture's pixels there are record 2's colour: a nearer face hides them ([`land` 551](../1197_ctry-hill-flicker/journal.md#2026-11-27-land-551s-mountain-is-hidden-by-a-nearer-face-not-left-out)).

* **Every raised terrain patch sliding in its own plane** (section 8.14, #1197).
  It keeps the hill (`ctry` +0.0016) and draws `land` 551 as the capture does, but shows ocean along the foot of far raised terrain and lowers `balloon` by 0.0018 and `land` by 0.0012, so it does not adopt ([every raised patch](../1197_ctry-hill-flicker/journal.md#2026-11-27-every-raised-terrain-patch-slides-in-its-own-plane)).

* **A mixed slide for raised terrain** (section 8.14, #1197).
  A raised patch slid in its own plane, except its ground-plane corners, which slid horizontally while that changes their distance by at most 5% or 20%: `ctry` +0.0016, `intro` +0.0016 to +0.0018, `location` +0.0001 to +0.0005, `land` −0.0012 to −0.0009, `balloon` −0.0010 to −0.00001; the hill holds and `balloon` 1156 scores as `main` at 20%, but `land` 199 keeps a row of ocean at a far foot, and the gain misses the bar, so it does not adopt ([a mixed slide](../1197_ctry-hill-flicker/journal.md#2026-11-28-a-mixed-slide-raised-patches-in-their-plane-except-on-the-ground)).

* **Truncation toward the centre left undrawn, as the cause of the worst lavapipe frames' edge offsets** (section 8.14, #1168).
  On `land` 540, `bomb` 2971 and `intro` 1343, at each one's best page, no world-layer class of 100 or more mismatched pixels lies toward the centre on both sides of it on either axis; where a class's counts separate, they lie one way on both sides (`bomb` 2971's props a column left: 1,098 against 279 left of the centre, 1,091 against 226 right).
  `location` 2003 and 2080 cannot test it, since their props' sign in x follows the page: on 2003 they lie a column away from the centre on both sides at their best page, +1 (322 against 190 left of it, 251 against 164 right), and toward it on both at +2 (491 against 238, 434 against 177); on 2080 the right side goes from slightly away (312 against 240 at +1) to clearly toward (531 against 273 at +2) and the left from clearly away (301 against 161) to near even (339 toward against 267), so the sign follows the page on the right more than on the left ([the worst frames lose to the page they are paired with](../1168_edge-offsets/journal.md#2026-11-28-the-worst-frames-lose-to-the-page-they-are-paired-with-not-to-edge-placement)).

* **A deep anchor's precision loss, as a cause of whole-pixel offsets** (section 8.14, #1168).
  It moves a point by about 1/64 px at most (section 8.14) ([the worst frames lose to the page they are paired with](../1168_edge-offsets/journal.md#2026-11-28-the-worst-frames-lose-to-the-page-they-are-paired-with-not-to-edge-placement)).

* **Non-planar 4+ vertex polygon triangulation, not adopted (`DBG_NONPLANAR_QUAD=1,2`, section 8.12, #1278).**
  On canonical lavapipe (`--track heuristic --target location:7085-7097`, [`nonplanar-quad.toml`](../1278_nonplanar-quads/sweeps/nonplanar-quad.toml)), fanning `195` non-planar stock shapes (`> 1%` off first-3 plane) from vertex `1` raises `location:7097` (+0.0298 to `0.9426`, `location:7085` unchanged at `0.9529`), but misses adoption (`mean 0.9264` vs baseline `0.9264`, target has `2` scored frames below the `3`-frame bar, `intro:1387` `-0.0144` and `intro:2619` `-0.0072` from an `idx = 109` diagonal actor streak seen on `llvmpipe` on two frames and absent on RTX 4070, whose `MODEL_7F19.SOD` `poly 12` outline mechanism is `[Hypothesis]`), and dropping them (`2`) lowers `mean` to `0.9243` (`land` `0.9418 -> 0.9343`, `188` frames down `> 0.005`, worst `-0.1178`) ([round 1 sweep](../1278_nonplanar-quads/journal.md#2026-11-28-round-1-triangulation-sweep-on-non-planar-polygons)).

**Lives in** [`sod-vm-lines-spans.md`](../../../research/playone-exe/sod-vm-lines-spans.md) Ruled out, one line per entry.

## 2026-11-28: the owner stops non-planar polygons at per-frame shapes

* **Non-planar 4+ vertex polygons** (section 8.12, #1278), decided: no per-vertex polygon index.
  The owner decided on 2026-11-28 to stop at per-frame shapes and not add a per-vertex polygon index, so the world path keeps the vertex-0 fan and `1167` keeps its `location` `7097` wedge; `616` polygons across `195` stock shapes (`61` in reference `.ALL`s) deviate more than `1%` off their first-three plane ([`prop-shape-loss.md` § 2.3](../../../research/parity/drawing/prop-shape-loss.md#23-in-shape-cover-order-canyon-camera-pairing-and-crossed-quad-triangulation)), and Round 1's vertex-1 fan was not adopted.
  The question was: add a per-vertex polygon index (a storage buffer of polygon corners on the world stream and its shared meshes and on per-frame shapes, changing `SodVertex` and the `[I2]` flat-arena layout) so a fragment test fills each non-planar polygon by the row test of § 8.12, or apply that test only to per-frame shapes?
  Declined, the index: `SodVertex` (`size_of` 32, gated by `G03`) would have grown in the `SharedMesh`es (once per shape mesh, not per placement), in the baked remainder (ground-split, snapped and `OP_TAP` placements) and in each frame's streamed vertices (up to about `4.61` MiB a frame today, ADR 0060), so the corner buffer would have to reach the streamed draw; it also needed a render-time measurement on lavapipe and an outline (§ 8.11) that followed the same test; it would have covered `1167`, since rock `1167` is a `SCENERY.scn` `SP_LEAF` prop whose quad `0x0204` sits in an `IFVIS` (`FacesEye`) section, so on `main` (`assemble.rs` `build_world` is `Bake::Shared` since #1291, and the world streams per frame since #1093) `mesh.rs` `push_gated_props` makes it a `WORLD_GATED` node that `Sharing::share` likely turns into an empty-window node over a shape-local `SharedMesh` (likely, not dumped: it needs no per-placement `OP_TAP` decode, no ground snap and no triangle on the ground plane).
  Chosen, per-frame shapes only: the world path (the baked remainder and the un-baked props' shared meshes) keeps the vertex-0 fan that `tessellate.rs` gives both, so `1167` keeps its wedge at `location` `7097` unless a tessellation fan change is adopted separately; which avoids the `SodVertex` change.
  The evidence for a tessellation route: Round 1 applied the vertex-1 fan in `tessellate.rs` to all `195` shapes and lifted `location:7097` by `+0.0298` SSIM (`0.9128` to `0.9426`) but did not adopt (`winner: none adopts (best DBG_NONPLANAR_QUAD=1: film means short of +0.002 each or +0.004 on one; target branch needs 3 scored target frames, has 2)`), with `intro:1387` (`-0.0144`) and `intro:2619` (`-0.0072`) the guard-frame cost; it was measured at `bbab7d2a`, before #1291, with every prop baked, and since the fan is set before the bake no change is expected under `Bake::Shared`, but it was not re-measured; the winding test's own effect on `7097` is untested.
  Still open: whether a tessellation fan change (a separate decision) or a live trace of what `PLAYONE` draws for the quad would change this.
  _Source: [the owner stops Round 2 at per-frame shapes](../1278_nonplanar-quads/journal.md#2026-11-28-the-owner-stops-round-2-at-per-frame-shapes)._

**Lives in** [`sod-vm-lines-spans.md`](../../../research/playone-exe/sod-vm-lines-spans.md) § 10, *Non-planar 4+ vertex polygons*.
