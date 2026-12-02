---
summary: "Scenery tiles tie the terrain plane and are drawn as ground decals, later patches overlay earlier ones, and `PLAYONE`'s `0x1B28` distance cut, which the renderer applies per frame."
---
# `PLAYONE.EXE`: Ground Renderer Residuals

Part of [`world-scene.md`](world-scene.md): the static tree, ground leaves and scenery placement, sections 1-5, stay there.

## 6. What the renderer gets wrong, and the change it licenses

`[Bounded Observation]`, `build/parity` renders, 2026-11-04.
_Source: [2026-11-04: what the renderer drew over the airfield](../../work/2026-11/distill-world-scene/journal.md#2026-11-04-what-the-renderer-drew-over-the-airfield-and-the-terrain-drop)._

Before the change, our render emitted `195` on most pixels it drew as terrain (71% `CTRY`, 54% `INTRO`) where the capture shows the tiles' colours (`196`, `194`, `193`, `163` on `CTRY`; `163`, `193`, `195`, `91` on `INTRO`); the worst frames were close-ups filled by one tile (`CTRY` tick 356, capture 196; `INTRO` tick 1517, capture 91).
Rendering without terrain (`DBG_NO_TERRAIN=1`) put our own tiles on those pixels with the capture's colours, so the tiles were placed and decoded; the depth test hid them under `MAP.BIN` polygons in the same plane.

The rule from sections 2 and 3: the walk paints a tile after the ground leaf it lies on, so that leaf never covers it (whether a later leaf can is open question 1).
The change it licenses lets a prop lying on the terrain win over it, while the terrain still occludes what is behind it (open question 1).
It raised `CTRY` from 0.8298 to 0.8645 and `INTRO` from 0.7745 to 0.7973 SSIM, as a 5 cm terrain drop (`DBG_TERRAIN_DROP`, not adopted) had predicted.
_Source: [2026-11-04: candidates and the ground-decal prototype](../../work/2026-11/distill-world-scene/journal.md#2026-11-04-candidates-and-the-ground-decal-prototype)._

### 6.1 How far the tiles sit from the terrain

`[Bounded Observation]`, answering [#176](https://github.com/neilsh/stunt-reel/issues/176), over `CTRY.ALL`, `INTRO.ALL` and the `FreeFlight` `SIDATA`: each vertex of every placed flat shape set against the `MAP.BIN` triangle over its `x, z`; offset = tile `y` minus terrain `y`.
_Source: [2026-11-04: how far the tiles sit from the terrain](../../work/2026-11/distill-world-scene/journal.md#2026-11-04-how-far-the-tiles-sit-from-the-terrain)._

* **The 16 known tiles** (`SCENERY2.RES` #144-159, ids `0x0391..0x03A0`, 41 instances in each film) lie on the terrain plane: median offset `0.000` for every shape, none above it, the lowest `-0.008` (`0x0391`, one instance).
  The tile geometry sits at local `y = 0` (`0.03125` for four quads) and its placement `y` is the terrain anchor height.
* **So the hiding was a depth tie, not a gap.**
  A tile quad and the fan triangles of its patch are different triangulations of one plane whose interpolated depths differ by rounding, so each pixel goes to one or the other, and `Less` or `LessEqual` makes no difference.
  The earlier reading that the tiles sit a little below the terrain is withdrawn (Ruled out).
* **Other flat props on the ground**, within 3.2 cm: the `0x03BE..0x03C3` markings (colour 174, 256 m), `0x0370`, `0x02AA` (over terrain at 8 of its 37 vertices), `0x06D5` (46 instances, colour 14), the 751 m `0x064A` (`-0.032` to `-0.030`), and `INTRO` shapes `0x05CB..0x05D7` (colour 205, 16-30 m, 416 instances).
* **Flat props that hover.**
  `INTRO` shapes `0x0790..0x07B4` (12 shapes, colour 177, 128-640 m) sit about `+2.0` m above the ground (a few vertices `+0.2` to `+1.5`, one at `-1.5`), so a ground-lying rule must leave them in the base pass.
* **Not over any terrain.**
  The four colour-193 quads `0x04A9..0x04AC` (SCENERY3 entries 168-171, 128-256 m, `y = 75.03`) have no `MAP.BIN` triangle under any vertex in either film.

### 6.2 A rule for ground-lying props

A prop is a ground decal when its shape is flat (all vertices within 5 cm of one height), at least one vertex has terrain below it, and every vertex that does is within 10 cm of it.
On the two films it picks the 16 known tiles and nothing that stands up.
It also picks, as the same kind of object, the markings and patches listed in 6.1 (`0x02AA`, `0x0370`, `0x03BE..0x03C3`, `0x064A`, `0x06D5`, and on `INTRO` `0x05CB..0x05D7`).
The gap between the groups is wide: the largest offset of anything it picks is 3.2 cm, the smallest of anything it rejects is 22 cm.
`ground_decal_vertices` in `crates/stunt-core/src/world/terrain.rs` implements it.

The rule does not pick `SCENERY3.RES` #1, 2, 5 and 6 (`0x0402`, `0x0403`, `0x0406`, `0x0407`), and should not.
They are not tiles but vertical fins standing in the hills.
`OP_TAP` loads each anchor less the shape's origin, and our decode first got this wrong ([`sod-vm-tap.md`](sod-vm-tap.md#register-side-effects), [hill fins](sod-vm-tap.md#hill-fins)).
_Source: [2026-11-11: what the 14 TAP shapes are](../../work/2026-11/254_tap-anchors/journal.md#2026-11-11-what-the-14-tap-shapes-are)._

In `CTRY`'s airfield shot no fin showed through the hill patches in front of it, in the capture or in ours, at the captured ticks checked before #1064.
Our walk places all seven fins `0x0402`–`0x0408` there and the gate keeps them, but at ticks 287, 298 and 309 drawing them changed no pixel of our render before #1064's truncated vertices (2026-11-11).
Since then the shape plane credits the fins with 48 to 68 pixels a frame at 309, 320, 331 and 342, mostly in the hill's greens, which the capture shows there too but matches our index on only 6% to 28% of the pixels, so the capture's colours still cannot decide them (`[Bounded Observation]`, lavapipe, 2026-12-01, [`truncated-vertices.md` § 5](../parity/drawing/truncated-vertices.md#5-the-viewer-looks-on-unsnapped-vertices)).
At tick 287 `0x0408` projects into the hills at the frame's right edge, and there, by eye, the capture shows the same hill faces and ridges as ours, as it does in the same crop at tick 309.
A fin shares the hill patches' colour range, so one drawn over a patch of its own shade would not show in either picture. `[Bounded Observation]`, three ticks of one shot.
_Source: [2026-11-11: do the CTRY hill fins show through the hills](../../work/2026-11/403_intro-cam1-lod/journal.md#2026-11-11-do-the-ctry-hill-fins-show-through-the-hills), [2026-12-01: the captures at the fin and wall ticks](../../work/2026-12/1489_hill-fins-wall-order/journal.md#2026-12-01-the-captures-at-the-fin-and-wall-ticks)._

### 6.3 Candidates

`[Bounded Observation]`, both films, `mean_ssim_scored` (`CTRY` / `INTRO`).
_Source: [2026-11-04: candidates and the ground-decal prototype](../../work/2026-11/distill-world-scene/journal.md#2026-11-04-candidates-and-the-ground-decal-prototype)._

* **Ground decals (adopted)**: 0.8645 / 0.7973 from 0.8298 / 0.7745; IoU unchanged, index agreement 0.587 to 0.884 / 0.663 to 0.812.
  No `CTRY` tick loses more than 0.002 (worst 510, -0.0011); on `INTRO` tick 1086 loses 0.0056 and 1317 0.0027 (open question 3).
* **Terrain sunk 0.02 to 0.10 m**: 0.8649 / 0.7968 to 0.7971 (0.05 m: within 0.0004 / 0.0002 of the decals), but it moves every polygon and its tie depends on the depth step, which grows with distance.
  No `CTRY` tick lost more than 0.001; 6 `INTRO` ticks lost more than 0.002, worst 1086 (-0.006); ticks far from the camera were not checked.
* **A third pipeline drawing terrain with slope-scale bias 0.25**: 0.8640 / 0.7943, losing 37 `INTRO` ticks (ticks 2918-2973 down to -0.04); any constant bias term hurt.

### 6.4 The ground-decal pass

`[Bounded Observation]` for the measured and tested behaviour.
`build_world_ir` snaps each ground decal onto the terrain at its `x, z` and puts every mesh of it in the `WORLD_DECAL` batch, which `[I5]` draws after the base pass with `GreaterEqual` and a bias toward the viewer ([ADR 0035](../../docs/adr/0035-ground-lying-props-are-terrain-decals.md)); its triangles on the ground plane `y = base_y` go to the ground pass instead ([section 6.6](world-scene-ground-pass.md#66-ocean-coloured-tile-polygons-over-land), [ADR 0045](../../docs/adr/0045-flat-ground-is-painted-in-walk-order.md)).
It moves no terrain, so it does not touch a mountain leaf.
_Source: [2026-11-04: candidates and the ground-decal prototype](../../work/2026-11/distill-world-scene/journal.md#2026-11-04-candidates-and-the-ground-decal-prototype)._

**The sub-pixel cull drops nothing drawn on the references** (`[Bounded Observation]`, the seven reference films and 13 corpus films, lavapipe).
`build_world` drops a placement whose bounding radius never covers half a pixel along the camera path (`reaches_a_pixel`, `MIN_PROP_PIXELS`), before `build_world_ir` sees it, ground decal or not.
It drops no placement of `ctry`, `intro`, `land`, `balloon`, `traintnl` or `bomb`; of `location` it drops 190, all inside the raster on some scored tick and 34 behind gates that hold there, but every one a shape that decodes to no vertices (`0x0797`, `0x03F4`, `0x0729`, `0x0451`, `0x0453`).
Without it, `INTRO.FLM`'s world is the same 819,169 vertices, and of the 13 corpus films only `BALLOON` played with `SUPERSET.ALL` gains geometry: 258 vertices in 35 placements.
The props `build_world` leaves out are those `place_props`' walk does not reach (the `SP_1NODE` reach) and repeats; the props loss is not far props this cull removes.
_Source: [how many placements the sub-pixel cull drops](../../work/2026-11/777_far-prop-cull/journal.md#2026-11-18-how-many-placements-the-sub-pixel-cull-drops)._

**`PLAYONE` culls far scenery by distance against its scale** (`[Established]` for the instructions, static; `[Supported Inference]` for the distance in metres, which takes the walk position as 16.16 metres from the eye, and for the pixel bound).
`SP_LEAF` (`0x220B`) and the `SP_1NODE` stand-in (`0x2152`) normalise the object's eye-relative position at `0x31CF` and skip the object when the cull `0x1B0C` sets carry (`0x226A`, `0x21A0`).
Besides an object behind the eye and one outside the radius-widened frustum, `0x1B0C` drops one the whole metres of whose largest absolute eye-relative coordinate reach `2^(22 + [0x229E] - k)`, `k` its `scale_index` (`0x1B28`, an unsigned `ja` on `k + s - 16 > [0x229E] + 7`, `s` one more than the bit length of those metres from the table at `0x323A`).
`[0x229E]` is 0 at the default lens 8192 ([`lod.md`](lod.md) section 2.2), so the cut falls there at `2^(22 - k)` metres.
It never divides the radius word `R` by the depth, but a shape's radius is under `2^(16 - k)` metres, so at the default lens the cut comes where the shape spans at most about `R / 2^14` pixels in radius: at most 1.36 pixels for every shape of six reference archives and up to 2.44 in `location`'s, twice the figures the #777 scan gave with `[0x229E]` taken as 1.
So `PLAYONE` drops far props whole by a test of distance against scale, not of size: it can drop a shape a pixel or two across that our half-pixel cull keeps, and keeps a small one far below half a pixel that ours drops.
Our perspective has no far plane ([ADR 0054](../../docs/adr/0054-depth-is-reversed-and-infinite.md)), so the projection clips no scenery by distance; the cut falls within 25 km for `scale_index` 8 and above at `[0x229E]` 0, and 9 and above at 1 ([`memory-map-main.md`](memory-map-main.md) `CS:0x1B0C`, `CS:0x31CF`).
_Source: [whether PLAYONE culls a whole scenery object by screen size](../../work/2026-11/777_far-prop-cull/journal.md#2026-11-18-whether-playone-culls-a-whole-scenery-object-by-screen-size); [how many drawn placements lie past their 0x1B28 cut](../../work/2026-11/811_scale-index-cut/journal.md#2026-11-20-how-many-drawn-placements-lie-past-their-0x1b28-cut)._

**The renderer drops the same far props per frame** (`[Bounded Observation]` for the count and the score, the seven reference films rendered on the RTX 4070).
`build_world` gives each placement that some camera eye puts past its cut at `[0x229E]` 0 a `VisibilityCondition::ScaleReach` gate (`Placement::reach`), which `CameraTransform::scale_reach_keeps` tests per frame with the frame camera's own `[0x229E]`: the renderer for baked props, `FilmScene::frame` for view-facing ones.
Before the gate, the placements drawn past their cut on a scored tick numbered 12,750 on `intro`, 48 on `land` and 46,987 on `location`, and none on `ctry`, `balloon`, `traintnl` or `bomb`.
Of those, the ones in front of the eye and inside the frame's half-diagonal widened by their radius (a superset of the frame) numbered 0 on `intro` and `land` and 14 on `location`: `SP_1NODE` stand-ins of `scale_index` 14, 300 to 470 m away against a cut of 256 m, on 9 scored ticks.
The count takes the walk position as 16.16 metres from the eye, as the distance above does.
Dropping them changes three `location` frames, each to a higher score, and no frame of the other six films; the evidence-track sweep adopts it, though `location`'s rise is under the 0.002 policy bound that attributes a score.
_Source: [how many drawn placements lie past their 0x1B28 cut](../../work/2026-11/811_scale-index-cut/journal.md#2026-11-20-how-many-drawn-placements-lie-past-their-0x1b28-cut); [applying the 0x1B28 cut per frame](../../work/2026-11/811_scale-index-cut/journal.md#2026-11-20-applying-the-0x1b28-cut-per-frame)._

The renderer tests (`crates/stunt-render/tests/gpu/renderer.rs`) draw flat terrain with a tile built by hand at terrain height, as the snap would place it (they do not call `build_world_ir`).
The tile shows over the terrain 80 m away, keeps at least 90% of the pixels it shows alone at 1, 1.5, 2, 4 and 8 km at a grazing angle of 5.7 degrees, and a wall of terrain in front of it hides it completely.
`Depth24Plus` is enough for tiles snapped this way, and the same tests pass with depth reversed ([ADR 0054](../../docs/adr/0054-depth-is-reversed-and-infinite.md)).
Reversing depth in `Depth32Float` was measured and rejected for another reason: the GPU and lavapipe disagreed on more pixels (same ADR).

### 6.5 A later leaf lies over an earlier one on the same plane

`[Bounded Observation]`, `INTRO` ticks 3279 and 3301 (capture and render, compared by eye) and one static tree walk of the unpatched image; the painter order is `[Supported Inference]`, since the runtime order was not observed.
_Source: [2026-11-12: INTRO's lake](../../work/2026-11/428_intro-lake/journal.md#2026-11-12-intros-lake-under-the-camera)._

At `INTRO` tick 3301 the capture's bottom-left corner (pixels 0-40 x 140-180) is all index 205, and ours was 195 there.
The camera hangs 51 m over `MAP.BIN` records 126 and 127 (colour 205, about 100 m across, flat at height 0), which lie in the plane of record 7, the colour-195 quad 4 km across.
Dropping record 7 (`DBG_SKIP`, not committed) draws the lake in ours, so the patches were built and projected: they lost the depth tie to record 7, which our terrain draws first (`Less`, standard depth).
Switching the whole base pass to `LessEqual` changed no pixel, consistent with the two triangulations rounding their depths differently.

In a depth-first walk of the tree, record 7 is the leaf at `0x00DA` and records 127 and 126 are the leaves at `0x0274` and `0x028E`, later in the same list.
If `PLAYONE` visits the list in that order (not shown at run time), it paints them over record 7, as the capture's pixels show.
A throwaway script found 31 of the 34 `MAP.BIN` colour-205 records, and the colour-231 records 84 and 85, lying inside record 7's fan in its plane; it did not check which of them our parse draws, nor how they relate to section 2's 28 colour-205 leaves.

* **The change.**
  `terrain_overlays` (`crates/stunt-core/src/world/terrain.rs`) marks a patch whose corners all lie inside the fan of an earlier patch (in `MAP.BIN` order) of another colour, within 10 cm of its plane, and `build_world_ir` draws it in the decal batch (`[I5]`), which wins the tie against base geometry.
  Overlays tie with one another under one bias and are unresolved, and an overlay can now also beat a coplanar prop in the base pass; neither was checked.
  An overlay flat on the ground plane is now painted in `MAP.BIN` order in the ground pass instead ([section 6.6](world-scene-ground-pass.md#66-ocean-coloured-tile-polygons-over-land)).
* **Not shown.**
  `MAP.BIN`'s order was checked against the tree's for record 7 against 126 and 127 only.
  The rule fires on other films (index agreement rises on `BALLOON` by 0.001, `INTRO` 0.005, `LOCATION` 0.007), and no capture of theirs was compared pixel by pixel.

### 6.6 Ocean-coloured tile polygons over land

Moved to [`world-scene-ground-pass.md` section 6.6](world-scene-ground-pass.md#66-ocean-coloured-tile-polygons-over-land): the walk-order ground pass, `SP_2NODE`'s order and the line-on-a-decal rule.

### 6.7 `TRAINTNL` tick 12 draws the two-rail stand-in `0x06CE`

Moved to [`world-scene-ground-pass.md` section 6.7](world-scene-ground-pass.md#67-traintnl-tick-12-draws-the-two-rail-stand-in-0x06ce).

### 6.8 `LOCATION`'s infield and the plaza under it

Moved to [`world-scene-ground-pass.md` section 6.8](world-scene-ground-pass.md#68-locations-infield-and-the-plaza-under-it): a prop face within 10 cm of the ground plane is ground.

### 6.9 `LOCATION`'s castle moat and the green strip on it

Moved to [`world-scene-ground-pass.md` section 6.9](world-scene-ground-pass.md#69-locations-castle-moat-and-the-green-strip-on-it): a flat prop lying on an earlier flat prop is a decal of it.

## Ruled out

* **The tiles sit below the terrain** (section 6.1): they are on its plane to a millimetre; the 5 cm drop removes a depth tie.
  The earlier reading came from the `LessEqual` probe.
* **Sinking the terrain, or a biased third terrain pass** (section 6.3): they score 0.8649 / 0.7971 and 0.8640 / 0.7943, but the first moves every polygon and the second loses 37 `INTRO` ticks; the ground-decal pass matches the first without moving terrain, and its tie holds in the renderer tests to 8 km.
* **`SCENERY3.RES` #1, 2, 5, 6 as airfield tiles** (sections 3, 6.2): they are `OP_TAP` hill fins, vertical triangles from a hill's foot to its ridge (`0x0402` 155 m, `0x0403` 196 m, `0x0406` 155 m, `0x0407` 196 m), once the anchors are loaded less the shape's origin as `PLAYONE` loads them.
  They share the tiles' colours only because the hill patches use the same range.
  _Source: [2026-11-11: what the 14 TAP shapes are](../../work/2026-11/254_tap-anchors/journal.md#2026-11-11-what-the-14-tap-shapes-are)._
* **Tiles missing from our world** (section 6): `CTRY.ALL` carries them and `SCENERY.scn` places them; removing the terrain shows them.
* **Lowering or removing the sub-pixel prop cull** (section 6.4): with no size test the seven references score the same to four decimals and no frame moves by more than 0.005, since the cull drops nothing they draw.
  _Source: [removing the size test from the cull](../../work/2026-11/777_far-prop-cull/journal.md#2026-11-18-removing-the-size-test-from-the-cull)._
* **`[0x229E]` as 1 at the default lens** (section 6.4): `CameraTransform::lod_lens_words` gives 0 there, as [`lod.md`](lod.md) section 2.2 reads it, so the #777 reading put the cut at twice its distance and its pixel bound at half its size.
  _Source: [how many drawn placements lie past their 0x1B28 cut](../../work/2026-11/811_scale-index-cut/journal.md#2026-11-20-how-many-drawn-placements-lie-past-their-0x1b28-cut)._

## Open questions

1. **Leaves drawn after props** ([#176](https://github.com/neilsh/stunt-reel/issues/176)).
   The walk is back to front, so a mountain leaf in front of a prop is drawn after it and covers it.
   The renderer keeps that with its depth test: only flat props within 10 cm of the ground leave the base pass (section 6.2), the decal pass still loses to nearer terrain (tested), and the ground pass is drawn before any raised terrain, which then wins by depth.
   What is open is whether `PLAYONE` ever draws a leaf *after* a tile lying on it, which would hide the tile again; the order of the airfield leaves in the tree, read from the image, would say.
   The tie was not a gap (section 6.1): the tiles are on the plane to a millimetre.
2. **Hill fins in other shots.**
   The `OP_TAP` fins (`0x0202`–`0x0208`, `0x0402`–`0x0408`) stand in hills ([`sod-vm-tap.md`](sod-vm-tap.md#hill-fins)).
   In `CTRY`'s airfield shot none shows through the hill patches at the ticks checked (287, 298 and 309 in ours, 287 and 309 in the capture; section 6.2).
   `INTRO`'s walk places `0x0402`–`0x0404` too; no other shot has been compared with a capture.
   _Source: [2026-11-11: do the CTRY hill fins show through the hills](../../work/2026-11/403_intro-cam1-lod/journal.md#2026-11-11-do-the-ctry-hill-fins-show-through-the-hills)._
3. **`INTRO` ticks 1086 (-0.0056) and 1317 (-0.0027)** lose with the prototype: the props loss rises where a tile now covers pixels that a base prop won.
   The prop was not identified; `mise run frame -- --film intro --ticks 1086` would show it.
