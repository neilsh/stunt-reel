---
summary: "PLAYONE's painter against our depth buffer stage by stage: each divergence, the `[I5]` and ground-decal tie rules, and the parity look's actors painted in list order inside."
sidebar_label: "Render model: painter vs depth"
---
# Render Model: PLAYONE's Painter Against Our Depth Buffer

* **Scope**: stage by stage, what `PLAYONE.EXE` does to put a frame on screen, what our renderer does in its place, and where the two are known to differ.
  It routes to the notes that own each fact rather than restating them.
* **Sources**: the `playone-exe/` and `formats/` notes linked in each row, [`docs/SPEC.md`](../../../docs/SPEC.md) section 2.1, the ADRs named below, and the code paths cited.
* **Evidence tier**: each row carries the tier of the note it cites.
  A divergence marked *measured* has a dated score, in a journal entry or a row of the [parity log](../../../work/2026-10/parity-log/log.md); *unmeasured* means we know the mechanisms differ but have not scored the gap.

## 1. The two models

`PLAYONE` is a software painter.
1. Each frame it walks the scenery tree back to front, culling by distance and level of detail.
2. It runs each object's display list, which may itself sort subtrees back to front (`sorton`).
3. It fills every polygon into the Mode 13h framebuffer at a palette index, with no depth buffer.
   A later polygon covers an earlier one, whatever their depths.
4. The palette, built per frame from film variables, gives the colours.

Our renderer replaces the painting with a GPU depth buffer, by design: [`docs/SPEC.md`](../../../docs/SPEC.md) section 2.1 makes "CPU-side Painter's Algorithm / BSP polygon sorting" a non-goal.
- It builds the world once per film (`crates/stunt-core/src/world/mod.rs`) and draws a world ground pass (`Always`, depth write) that paints the flat ground in walk order ([ADR 0045](../../../docs/adr/0045-flat-ground-is-painted-in-walk-order.md)), a sky pass where the ground left the depth clear, a base pass (`Greater`), a depth-only draw of the decals pushed away from the eye ([ADR 0080](../../../docs/adr/0080-decals-write-a-pushed-back-depth-before-the-decal-pass.md)) and an `[I5]` decal pass (`GreaterEqual`, bias `2, 2.0` (constant 32 in the modern look), no depth write; `crates/stunt-render/src/pipeline/mod.rs`, [ADR 0046](../../../docs/adr/0046-coplanar-decals-are-drawn-in-an-ordered-pass.md)).
- Depth is reversed and infinite in `Depth24Plus` (`Depth32Float` in the modern look, which is never scored; [ADR 0082](../../../docs/adr/0082-the-modern-look-takes-32-bit-depth.md)): `near / w` (the near plane is 0.0125 m in modern perspective views, else 0.1 m by default, less on a frame a close actor lowers, [`truncated-vertices.md` § 2](truncated-vertices.md#2-the-slide-plane); the 0.1 m default is a sweep pick, not read from `PLAYONE`; [`attribution.md` § 2](../surveys/attribution.md#2-current-breakdown)), 1 at the near plane and 0 at infinity, with no far plane ([ADR 0054](../../../docs/adr/0054-depth-is-reversed-and-infinite.md); `renderer/mod.rs`, `camera/controller.rs`).
- Polygons are flat at their palette index through the `[I3]` 256 × 32 lookup, with no lighting (`shaders/mode13h.wgsl`).
- The exception is inside an actor's shape in the parity look: its triangles are painted in list order, each `OP_SORT` in facing order, against the depth drawn so far and writing none, then its depth is written ([ADR 0066](../../../docs/adr/0066-actor-shapes-are-painted-in-list-order-in-the-parity-look.md); `crates/stunt-render/src/paint.rs`).
  The Modern look paints placed actors' shapes the same way, their depth laid first and their colours repainted comparing `GreaterEqual` ([ADR 0085](../../../docs/adr/0085-the-modern-look-paints-actors-in-the-games-order.md)).
  Drawing true positions, the Modern look shows a hairline gap where a later coplanar piece's side runs along an edge and ends part-way, a corner on an edge that has none (`collage4-elbarto`'s presenter, skin through the hair).
  It adds that corner, the piece having two on the edge, to every polygon with the edge before painting the shape (`sod/seams.rs`); a Gouraud polygon on the edge takes the corner too, the added corner's shade and normal interpolated along the edge from its own corners, and its fan root is chosen to keep the diagonals it shaded along.
  A polygon whose fan has no unturned root, or a Gouraud polygon whose shading-preserving fan cannot be unturned, leaves its edges as they were (`[Bounded Observation]`, lavapipe).
  The world's copies of a shape, open models, a film's shapes that run `OP_TAP` and a shape needing more than 4096 added corners keep any such gap.
  _Source: [corners added part-way along an edge](../../../work/2026-12/3893_hairline-gaps/journal.md#2026-12-31-corners-added-where-a-pieces-side-ends-part-way-along-an-edge)._
  _Source: [Gouraud T-junction corners and the shading of split faces](../../../work/2027-01/3919_gouraud-seams/journal.md#2027-01-01-gouraud-t-junction-corners-and-the-shading-of-split-faces)._
- Under the film's camera the parity and Modern looks also paint actors over one another in the scenery walk's order, and the ground plane never hides one, a replaced model aside ([ADR 0081](../../../docs/adr/0081-actors-are-painted-over-each-other-in-the-scenery-walks-order.md), [ADR 0085](../../../docs/adr/0085-the-modern-look-paints-actors-in-the-games-order.md); `crates/stunt-core/src/world/actor_walk.rs`).

The two orders agree wherever the nearer surface is also painted later, which is most of the frame.
They differ in three ways:
* **Ties.**
  Two surfaces at the same depth: the painter takes the later one, a depth buffer takes whichever rounds nearer.
  Every rule in section 3 exists for this case.
* **Grain.**
  The painter decides per polygon or per object, the depth buffer per pixel.
  Objects that pass through each other, or a polygon the walk orders wrongly, come out differently.
  We reproduce the painter's errors between actors under the film's camera (ADR 0081), not between an actor and a prop.
* **Fixed-once work.**
  Some things `PLAYONE` decides per frame we decide once per film, when the world is built, whatever the camera does: which props are ground decals ([ADR 0035](../../../docs/adr/0035-ground-lying-props-are-terrain-decals.md)) and which prop triangles are flat ground ([ADR 0045](../../../docs/adr/0045-flat-ground-is-painted-in-walk-order.md)).
  Level of detail is per frame in both; what ours fixes once per film is which `SP_1NODE` nodes get both branches built, from the camera path, with the stand-in alone for the rest ([`lod.md`](../../playone-exe/lod.md) section 4.1), and the renderer gates each built branch per frame.

## 2. Stage by stage

| Stage | `PLAYONE` | Ours | Known divergence | Owner |
|---|---|---|---|---|
| Frame composition | One 3D scene per frame, then the credits text; no second view or inset | One scene per frame | None found | [`sod-vm.md`](../../playone-exe/sod-vm.md#per-frame-routine-and-scene-composition) |
| Palette and fades | Built per frame from vars 13-15, interpolated like the other film variables, sent to the DAC | The same variables into the `[I3]` lookup (`contracts/palette/mod.rs`) | The DAC shows entries 0-127 one frame and 128-255 two frames late (section 5.2); the scorer compensates for fades | [`palette-fade.md`](../../playone-exe/palette-fade.md), [`palette-and-shading.md`](../../formats/concepts/palette-and-shading.md) |
| Sky | Zenith and horizon colours from the palette build | A full-screen sky pass after the flat ground, where depth is still clear | Unmeasured | [`palette-fade.md`](../../playone-exe/palette-fade.md) section 3 |
| Visibility order | Back-to-front walk of the scenery tree, no depth buffer | Depth buffer; in the parity look an actor's shape is painted in list order inside, depth-tested against the world, and under the film's camera painted over other actors in the walk's order (ADRs 0066, 0081; the Modern look too, ADR 0085) | Ties, grain and fixed-once work (section 1); the actor painter measured (section 3, Near surfaces) | [`world-scene.md`](../../playone-exe/world-scene.md) section 1, [SPEC](../../../docs/SPEC.md) 2.1 |
| Level of detail | Per frame, an `SP_1NODE` distance gate on half the view-space depth, scaled by the lens and detail word | Per frame, the same gate (`LodBranch` groups); both branches built for nodes the camera path comes near | Measured and adopted | [`lod.md`](../../playone-exe/lod.md) section 4.1 |
| Projection | The lens variable zooms the view matrix | `lens_fov_degrees`, square 256 px projection | Measured and adopted | [`lod.md`](../../playone-exe/lod.md) sections 2.2, 4.3 |
| Ground | Type-14 leaves drawn flat at their stored colour through the raw gateway, no light | `MAP.BIN` patches drawn flat (`push_terrain`), patch 131 with its 8th anchor | We draw every active record; 20 active records have no leaf in the image (#175) | [`world-scene.md`](../../playone-exe/world-scene.md) section 2 |
| Ground tiles | Painted after the leaf under them, so they always cover it | Ground decals: a flat prop within 10 cm of the terrain is snapped onto it and drawn in the `[I5]` pass | Measured: CTRY 0.8645, INTRO 0.7973; see section 3 | [`world-scene-residuals.md`](../../playone-exe/world-scene-residuals.md) section 6, [ADR 0035](../../../docs/adr/0035-ground-lying-props-are-terrain-decals.md) |
| Sorting inside a shape | Polygons and spheres in list order; `sorton` runs its inline branch first while its facing flag is set, the other first while clear (`[Established]`, static) | `OP_SORT` emits both branches, inline first; a sphere is `0xCF39`'s screen disc ([`sod-vm-screen-shapes.md`](../../playone-exe/sod-vm-screen-shapes.md#op_sphere-the-screen-disc)). A shape whose places are at least a tenth spheres draws in list order: each polygon at its rank sphere's nearest depth, a step per place ([ADR 0056](../../../docs/adr/0056-sphere-shapes-are-drawn-in-list-order.md)); in the parity look, under a perspective camera, every actor shape is painted in list order with each `OP_SORT`'s branches in facing order ([ADR 0066](../../../docs/adr/0066-actor-shapes-are-painted-in-list-order-in-the-parity-look.md)); any other shape is ordered by the depth buffer | List order raises the share of `bomb`'s tree pixels in the capture's index from 0.59–0.69 to 0.85–0.91 on a CPU painter, and in the renderer `bomb` by 0.0028 SSIM on lavapipe (the repin) with no film or frame falling past the bars; `OP_SORT` branches in facing order fixed `intro`'s propeller in a prototype but lowered every film ([#1066](https://github.com/neilsh/stunt-reel/issues/1066)); inside the per-actor list-order painter, adopted, they raise every film, three by less than the 0.002 noise floor (measured, section 3, Near surfaces) | [`sod-vm-facing.md`](../../playone-exe/sod-vm-facing.md#facing-flags-op_rej-and-op_ifvis), [`prop-shape-loss.md`](prop-shape-loss.md) section 2.3 |
| Decals inside a shape | A coplanar polygon later in the stream covers the earlier one | `identify_coplanar_decals` flags it in place (`sod/decal.rs`); the `[I5]` pass draws decals in stream order with no depth write; in the parity look an actor's decals are painted at their list place, keeping the bias against other objects (ADR 0066) | Measured 2026-11-13, and for actors 2026-12-04 (section 3) | [SPEC](../../../docs/SPEC.md) `[I5]`, [ADR 0046](../../../docs/adr/0046-coplanar-decals-are-drawn-in-an-ordered-pass.md) |
| Flat shading (`SHADE*`) | `base + shade`, the shade from `N . L` with the world light from var 13, rotated into a rotated object's frame | Scenery, view-facing props and load-time meshes under the world light of the first slice's var 13; an actor under the current tick's var 13 (`FilmScene::frame_with`, #3706), turned to `R · L` unless view-facing and its shape decoded again when the light differs (`ShadeLight::for_actor`, `sod/light.rs`, #474) | Measured 2026-11-05: CTRY 0.8646 -> 0.8641, INTRO 0.7986 -> 0.8128, all of it on the aircraft; actor `R · L` since #474 (INTRO 0.8535 -> 0.8597) | [`light.md` § 1.2](../../playone-exe/light.md#12-who-hands-it-the-light), [`sod-vm.md`](../../playone-exe/sod-vm.md#polygon-colour-at-shade-time) |
| Gouraud polygons (`GVPOLY`, `GVPOLY16`) | A per-vertex ramp on the palette index, 8.8 fixed point, hard bands along screen-linear iso-lines | A per-frame shape's polygons (not an actor of our own shape, [`truncated-vertices.md` § 3](truncated-vertices.md#3-decal-ties-on-world-props)): each corner's 8.8 shade filled by `PLAYONE`'s edge walk (`sod/gouraud.rs`, `mode13h.wgsl` `walk_shade`); the world's (on the seven reference films, only `LOCATION`'s four placements hold any): each vertex's whole level over a triangle fan, interpolated in screen space and rounded per fragment ([ADR 0062](../../../docs/adr/0062-per-frame-gouraud-polygons-are-filled-by-playones-edge-walk.md)) | Fan measured 2026-11-05: CTRY 0.8641 -> 0.8642, INTRO 0.8128 -> 0.8166; the walk on aircraft removed 41% of the actor mismatches on ten frames and raised mean SSIM 0.9298 -> 0.9306 on lavapipe (#1465); on the world it moves no pixel of the seven films, whose static worlds hold Gouraud polygons only on `LOCATION` (#1640, Ruled out) | [`terrain-shade.md`](../../playone-exe/terrain-shade.md) sections 1, 6, 7, [`aircraft-shading.md`](../aircraft/aircraft-shading.md) section 2 |
| Raster blits (`OP_ANIMATE`) | A screen-space blit of an image resource, zero bytes transparent, in the painter's order | A camera-facing square of the frame in its actor's layer, drawn at its slot's place in the scenery walk: over the depth-tested world, under the props the walk draws after it (or after a later giant ground shadow, where there is one) and the actors the walk reaches after it (under another camera, the actors nearer than its slot) | `INTRO` +0.0013, `CTRY` +0.0001 when added (one run, one GPU); `CTRY`, `INTRO` and `BOMB` up when placed (one run, lavapipe) | [`sod-animate.md`](../../playone-exe/sod-animate.md) |
| Rasterisation | Software span filling in 320 × 200, its own clipping | GPU rasterisation at 320 × 200, 4:3 presentation | Edge and sub-pixel coverage differ; mask IoU 0.9897 CTRY, 0.9856 INTRO; on ten aircraft frames `PLAYONE`'s span rule drawn from our corners fixes 23% of the silhouette pixels that differ, and none of the eight span rules tested meets the bar of 60% fixed with a tenth as many broken; a walked polygon's fragments, outline quads' included, are clipped to `PLAYONE`'s span since #1664 ([`aircraft-shading.md` § 1](../aircraft/aircraft-shading.md#1-what-the-differing-pixels-are)) | [`attribution.md`](../surveys/attribution.md), [`method.md`](../measurement/method.md) |

## 3. Where we imitate the painter

The depth buffer gets one case visibly wrong: a later polygon that ties an earlier one.
Each place we imitate `PLAYONE`'s order is a rule that says which surface is "later":

* **Within a shape** (`[I5]`): a coplanar polygon later in the display list is a decal of the one under it, and a `MOVETO`/`ZLINETO` line later in it that lies on a decal is a decal too, since `PLAYONE` draws a line when it runs, with no depth test ([`sod-vm-lines.md`](../../playone-exe/sod-vm-lines.md#lines-moveto-zlineto-and-linecol)).
  A line on a facet that is no decal stays in the base pass: flagging it too drew lines over a near wall in `BOMB` that the capture does not show ([`world-scene-ground-pass.md`](../../playone-exe/world-scene-ground-pass.md) section 6.6).
  _Source: [2026-11-17: lines lying on an earlier facet are decals of it](../../../work/2026-11/448_zlineto-under-facet/journal.md#2026-11-17-lines-lying-on-an-earlier-facet-are-decals-of-it)._
* **Between a prop and the terrain** (ADR 0035): a flat prop lying within 10 cm of the terrain is a decal of it.
* **On the ground plane** (ADR 0045): the ocean, flat `MAP.BIN` patches and prop triangles within 0.1 m of `y = base_y`, put on it, are not depth-tested at all; they are painted first, in walk order, each over the last.
* **Between actors** (ADR 0081): under the film's camera they are painted in the scenery walk's order, partition node first and then depth, each over the last whatever their faces' depths; the world's depth still hides them, the ground plane's aside, and their own depths are written after all of them.
  An actor with a collision bucket takes a place at its object's leaf; its place among the object's polygons and the place of shadows inside each list are not modelled.
  On the seven community films #3350 names, every film's mean SSIM rises, and no reference frame falls by more than 0.005 (`[Bounded Observation]`, lavapipe).
  _Source: [actors painted in the walk's order](../../../work/2026-12/3411_actor-paint-order/journal.md#2026-12-24-actors-painted-in-the-walks-order)._
  The Modern look lays their depths first and paints their colours later (ADR 0085).
* **Between two placements in one plane** ([ADR 0082](../../../docs/adr/0082-the-modern-look-takes-32-bit-depth.md)): two back-to-back hangars, shape `0x0745`, put an inside and an outside wall in one plane, and the capture shows the inside wall, the one of the hangar on the visible side (LAND ticks 288, 298, 309, 397 and 408).
  `PLAYONE` parts the two at the `SP_ZPLANE` node `0x75C6` of its scenery tree, whose plane `z = 6846` is the shared wall, and walks the eye's side last, so the eye's hangar paints over the other ([`scene-walk-actors.md`](../../playone-exe/scene-walk-actors.md), handler `0x1EF6`; node found by replaying the tree).
  We take the face whose own placement lies on the side it looks towards: the modern look pushes the losing placement back, and the parity and diagnostic looks draw the winner first within one draw list, so a pair split by a placed sprite stays tied.
  The plan found that this agrees with the tree's split for the clear pairs of the seven films; on other worlds it is an inference.
  `[Bounded Observation]`.
  _Source: [the classic look settles the pair](../../../work/2026-12/3574_land-hangar-wall/journal.md#2026-12-25-the-classic-look-settles-the-pair) and [the plan's pair table](https://github.com/neilsh/stunt-reel/issues/3574)._

The first two draw the decal after its base with `GreaterEqual` (depth is reversed), a bias toward the viewer and no depth write.
A decal therefore wins any near-tie, not only the one against its own base, while still losing to anything clearly in front, as in the painter.
Writing no depth makes the decal pass an ordered one: a later decal covers an earlier one stacked on the same facet, as the painter does, since the only depth a decal writes lies behind it (Overhangs below); a decal's outline is drawn right after its fill, per fan in a shape and per slice in the world, for the same reason.
No decal is moved off its facet.
`[Supported Inference]`: the rule is the painter's of section 1, and the pass that follows it was scored on all seven reference films and adopted on the evidence track, BOMB's target frames rising most (+0.0190 SSIM).

_Source: [prototype A wins the comparison](../../../work/2026-11/489_ordered-decal-pass/comparison.md#2026-11-13-prototype-a-depth-bias-wins-the-comparison)._

Where a rule's net is wrong, we differ:
- **Wrong winner:** on `INTRO` tick 1086 a tile now covers a prop; whether `PLAYONE`'s order covers it too is not known (open question 3 of [`world-scene-residuals.md`](../../playone-exe/world-scene-residuals.md)).
- **Near surfaces:** the bias is in depth-buffer units, so a decal also beats any other surface within a few depth steps of it; two steps of `Depth24Plus` are about 1.2 m at 1 km by the arithmetic below, more at grazing angles, where the slope term grows (`[Hypothesis]`; one case is traced below).
  In one sweep under standard depth (`[Bounded Observation]`), the constant changed no score from −1 to −8, a slope of `-8` let decals through near surfaces (109 frames down by more than 0.005) and `-0.5` cost a target frame 0.016.
  One case is traced (`[Bounded Observation]`): on `INTRO` 2410 a black decal on the middle wing of the Fokker DR.1 triplane, shape `0x7F04` (list ordinal 10), shows as a dotted line through the nearer fuselage side, where the eye looks almost along the wing's plane; the painter covers it with the fuselage sides, which come later in the list.
  Dropping that polygon removes every dot, and so does a slope scale of 1.0, but that lower slope lowers index agreement on all five scored frames of `intro` 2380-2440, 2410 included (Ruled out below).
  _Source: [the dots are a wing decal](../../../work/2026-12/1689_decal-slope-leak/journal.md#2026-12-03-the-dots-are-a-wing-decal-let-through-by-the-slope-bias)._
  An exact tie through the plane clears those dots but hides a red decal on `traintnl` 705's top wing, seen almost edge-on, that the painter draws over a nearer face: the painter's list order decides both cases, in opposite directions, so none of the depth rules tried suits the parity look (Ruled out below; `[Bounded Observation]`, lavapipe; that list order decides both is `[Supported Inference]`).
  A painter of actor shapes, in the parity look since ADR 0066, decides both as the capture shows: each actor's triangles are drawn in list order, each `OP_SORT`'s branches in the order its facing flag picks, tested against what is drawn before it with no depth write, its decals keeping the `[I5]` bias against other objects; then its own depth is written.
  On the seven reference films it raises every film's mean SSIM, `balloon` most (+0.0051) and three by less than the 0.002 noise floor, drops no frame by more than 0.005, and draws 2410's fuselage, 705's decal and `TRAINTNL` 1189's underside panel (Overhangs below) as the capture shows them; with every `SORT` inline first, the target frames' index agreement falls instead, and with the decals unbiased, nine `bomb` frames fall where an actor's decal loses its tie with a road (`[Bounded Observation]`, two heuristic sweeps on lavapipe).
  The production form reproduces those film means to five places and costs +26.2% render loop on `intro` 2380-2440 on lavapipe.
  _Source: [a per-actor painter with facing-order `SORT`](../../../work/2026-12/1736_actor-painter/journal.md#2026-12-04-a-per-actor-painter-with-facing-order-sort)._
  _Source: [the production painter swept on every film](../../../work/2026-12/1751_actor-painter-adoption/journal.md#2026-12-04-the-production-painter-swept-on-every-film)._
- **Edge pixels between coplanar decals:** on `LOCATION`'s facades, pixels where coplanar bands and a roof edge meet changed owner (tick 3202, 343 pixels, −0.0152, the worst frame of the judge's list); in the two rows looked at, the capture matches the old render.
  The outlines of one world decal slice are drawn after all of its fills, while an earlier slice's outline now lies under every later slice; which of the two moves these pixels is not attributed. `[Bounded Observation]`.
- **Overhangs:** the decal pass writes no depth, so a decal that overhangs its base or has none would let whatever is drawn later behind it paint over that part.
  Two cases are traced (`[Bounded Observation]`): on `TRAINTNL` 1189 the biplane's underside centre panel, shape `0x7F04` (list ordinal 42), lies in the lower wing's plane between its halves, over no polygon, and the edge-on tail fin (ordinal 94), a later decal behind it, showed through it; on `ctry` 914 the barn, shape `0x0262`, had its far gable over its near one.
  In the Modern look smoke and the rotor blur showed through such decals too.
  So before each decal pass the decals' depth alone is drawn, ground shadows aside, pushed away from the eye by the bias ([ADR 0080](../../../docs/adr/0080-decals-write-a-pushed-back-depth-before-the-decal-pass.md)); in the parity look an actor's painted draw writes its own depth instead (ADR 0066).
  Flagging a decal only over an earlier coplanar polygon it shares area with is ruled out below.
  _Source: [the reference films with and without lone decals writing depth](../../../work/2026-12/1728_lone-decal-paint-through/journal.md#2026-12-24-the-reference-films-rendered-with-and-without-lone-decals-writing-depth)._
  _Source: [face 94 is the tail fin](../../../work/2026-12/1711_traintnl-sliver-face/journal.md#2026-12-03-face-94-is-the-tail-fin-behind-the-underside-painted-over-it-by-the-decal-pass)._
  _Source: [the depth draw before the decal pass](../../../work/2026-12/1728_lone-decal-paint-through/journal.md#2026-12-24-a-pushed-back-depth-draw-before-the-decal-pass)._

_Source: [decals in stream order, no depth write, hardware depth bias](../../../work/2026-11/489_ordered-decal-pass/depth-bias.md#2026-11-13-decals-in-stream-order-no-depth-write-hardware-depth-bias)._

Rejected ways to win the tie:
- Sinking the terrain by a constant: only right while the constant exceeds the depth step, which grows with the square of distance.
- A third pipeline with a slope bias on the terrain: 37 `INTRO` ticks lost.

Both are in [`world-scene-residuals.md`](../../playone-exe/world-scene-residuals.md) section 6.3.

**Precision.**
In the scored look, depth `0.1 m / w` (the near plane over `w`; less than 0.1 m on a frame a close actor lowers, [`truncated-vertices.md` § 2](truncated-vertices.md#2-the-slide-plane)) in `Depth24Plus` resolves about z² / (0.1 × 2²⁴): 5 cm at 300 m, 60 cm at 1 km, five times coarser than the 0.5 m near plane before it ([ADR 0054](../../../docs/adr/0054-depth-is-reversed-and-infinite.md)).
The decal rules do not depend on it, because they make the surfaces coplanar and let the bias decide; a fixed geometric offset would (ruled out below).
Renderer tests hold a snapped tile at 8 km.

## Ruled out

* **A painter's renderer of our own for the whole frame:** it would be the exact model, but [SPEC](../../../docs/SPEC.md) section 2.1 rules out CPU painting, and the ties it would fix are handled by the decal rules and, on the ground plane, by the GPU's draw order (ADR 0045), at a cost of a few ticks; a whole-frame order also lowered `ctry` ([`painter-order.md`](painter-order.md)). Inside one actor shape the parity look paints (ADR 0066).
* **A shape's decal only over an earlier coplanar polygon it shares area with**, tried as a convex clip with a 1 mm² floor (#1711): it takes `TRAINTNL` 1189's fin column off the underside, but `bomb` falls 0.0022 and 91 frames fall by more than 0.005; which decals those frames lose is not attributed (`[Bounded Observation]`, one heuristic sweep on lavapipe; [journal](../../../work/2026-12/1711_traintnl-sliver-face/journal.md#2026-12-03-a-decal-only-over-a-polygon-it-shares-area-with-swept)).
* **A constant terrain sink, a biased terrain pass:** section 3 and [`world-scene-residuals.md`](../../playone-exe/world-scene-residuals.md) section 6.3.
* **Moving decals off their facet** (`[I5]` before ADR 0046: 1 mm along the stored normal; PR #488: `k` mm per stacked level): the stored normal sinks clockwise ground decals; equal offsets tie stacked decals; per-level offsets do not separate past about 100 m, bury actor shadows and bake offsets into exports ([#489](https://github.com/neilsh/stunt-reel/issues/489)).
* **`PLAYONE`'s edge walk on the world's Gouraud polygons:** on the seven reference films it moves no pixel, so it can buy no score, and #1278's fan stays.
  Of the seven films' static worlds, only `LOCATION`'s holds Gouraud polygons, in four placements of two shapes (`0x03F7`, `0x057A`); in the other six no shape with a Gouraud polygon has a scenery placement, so the walk has nothing to act on.
  Drawn with the walk, and with each world Gouraud fragment painted one marker index, `LOCATION`'s 8,252 rendered capture ticks have the same palette index at every pixel as today's: one of those polygons enters the stream on nine frames and puts no pixel on screen.
  The walk would cost little there: un-welding added no world vertex on `LOCATION`, streaming only the walked corners would add at most 96 B a frame on nine frames (the prototype's corner per streamed vertex added 96 KB a frame on average), and the prototype's render time rose 2.3% on average, within the spread of two runs each.
  _Source: [the census and its controls](../../../work/2026-12/1640_gouraud-walk-on-world/journal.md#2026-12-02-the-census-the-world-walk-moves-no-pixel), [the cost](../../../work/2026-12/1640_gouraud-walk-on-world/journal.md#2026-12-02-the-cost-of-the-prototype)._
* **A smaller slope scale for the decal bias** (today 2.0): 1.5, 1.0 and 0.5 on all seven films, heuristic track, targeting `intro` 2380-2440, none adopts.
  Film means hold or fall except `location` (at most +0.0004), and at 1.0 every scored target frame falls in index agreement, 2410's included, though its dots go; no tested global slope separates the leak from the decal pixels the lower slope costs, which are not located.
  _Source: [sweep the decal slope scale](../../../work/2026-12/1689_decal-slope-leak/journal.md#2026-12-03-sweep-the-decal-slope-scale)._
* **A tie bounded in distance rather than in depth slope** (a bias clamp of `8e-6`, about 2 cm at 16 m; or no hardware bias and each decal vertex moved 0.1% or 0.3% of its distance toward the eye along its own ray): none adopts on the seven films, targeting `intro` 2380-2440 and `bomb` 2652-2740.
  By eye all three clear `intro` 2410's dots, but at 2399 the 0.3% offset lets the wing decal cover a run of pixels along the fuselage's top edge, where the fuselage lies within the offset (`[Bounded Observation]`, one frame).
  A projected-decal test, a tolerance too, was not run and is expected to fail at that seam the same way (`[Hypothesis]`); an exact tie through the plane, tried next, is ruled out below.
  _Source: [clamp and view-ray offset](../../../work/2026-12/1708_decal-tolerance/journal.md#2026-12-03-clamp-and-view-ray-offset-against-todays-slope-bias)._
* **Plane depth for decal ties** (each tie polygon writes its own plane's depth along its pixel's ray, a decal's `1e-5` nearer, with no bias): in the parity look it clears `intro`'s fuselage dots, but after #1716 `traintnl` 661 to 705 fall about 0.005 each where a red top-wing decal the painter draws over a nearer face is hidden (section 3, Near surfaces).
  In the modern look it changes at most 54 pixels a frame on the `intro` ticks sampled between 2100 and 2500 at 640 × 400, none seen side by side, since that look does not snap vertices and its bias shrinks with resolution; it costs two pipelines and early depth testing for shapes with ties, so it is kept in neither (`[Bounded Observation]`, lavapipe).
  _Source: [traintnl's top wing](../../../work/2026-12/1712_decal-plane-depth/journal.md#2026-12-03-after-1716-traintnls-top-wing-loses-its-red-decal), [not needed in the modern look](../../../work/2026-12/1712_decal-plane-depth/journal.md#2026-12-03-not-needed-in-the-modern-look-either)._
* **Actor shapes in list order, by ADR 0056's ranking** (every polygon of an actor at its shape's near-side depth plus a step per display-list place): none adopts on the seven films, heuristic track, targeting `intro` 2380-2440 and `traintnl` 661-705; every film falls, `balloon` most (0.0029 to 0.0111), and `intro`'s target frames by up to 0.028.
  `intro` 2410's dots go, but one depth per actor draws it over nearer objects (a pole, a balloon's basket), its unranked lines vanish behind its own fills, and polygons inside an `OP_SORT` (the cockpit, `[Hypothesis]`) take our VM's inline-first order, not `PLAYONE`'s (`[Bounded Observation]`, one sweep on lavapipe).
  _Source: [rank every polygon of an actor shape](../../../work/2026-12/1734_actor-list-order/journal.md#2026-12-03-rank-every-polygon-of-an-actor-shape)._
* **A stencil id per base, matched by its decals with no depth test** (prototype B): adopts too, with a worse worst target frame (−0.0071 against −0.0037) and twice the frames down by more than 0.005; [comparison](../../../work/2026-11/489_ordered-decal-pass/comparison.md#2026-11-13-prototype-a-depth-bias-wins-the-comparison).

## Open questions

1. **Painter errors in the films.**
   `CTRY` tick 871 is one: the walk draws the explosion, whose slot lies 22.5 m along the view axis, over the towers at 20.7 and 21.7 m, as the capture shows ([`scene-walk-actors.md`](../../playone-exe/scene-walk-actors.md) § 4); we copy that order for `OP_ANIMATE` sprites (item 4).
   No frame has been traced where the walk order puts a scenery object over a nearer one, or an actor over a nearer object; where one exists, the depth buffer draws that frame "better" than the capture.
2. **Actors in the walk.**
   How an actor's entry passes the scenery walk is traced statically: the partition planes split it, and at the leaf it reaches it is ordered against that leaf's object by depth ([`scene-walk-actors.md`](../../playone-exe/scene-walk-actors.md) § 2); we draw `OP_ANIMATE` sprites so (item 4), paint actors over each other in that order under the film's camera (ADR 0081) and keep them depth-tested against other objects.
   Whether an actor on the ground ties the terrain like a tile is not traced.
3. **Edge pixels between coplanar decals.**
   Attribute `LOCATION` 3202's edge pixels to the outline order inside or between world decal slices, then decide whether per-fan outlines in the world mesh (per-polygon draws, or the edge buffer split per fan) bring them to the capture or away from it.
4. **`OP_ANIMATE` draw order.**
   The blit takes its slot's place in the scenery walk against the world's props; against 3D actors it takes the same walk order under the film's camera (ADR 0081), and elsewhere is ordered by the slots' view depths, not by a plane where their entries part ([`scene-walk-actors.md`](../../playone-exe/scene-walk-actors.md) § 6; [`sod-animate.md`](../../playone-exe/sod-animate.md), Open questions).
5. **An object between an actor's polygons.**
   An object lying between an actor's earlier near polygon and its later far polygon is covered by the later one in the parity look, where the painter would cover it only if the walk drew it first; no frame showing it has been seen, and the stencil footprint that would keep it was not built (ADR 0066).
6. **Faces off the register tape.**
   An actor's `SORT` flag whose face the register tape does not model, `REJVEC` and `REJ2D` faces included, takes the float test at the eye; whether it ever picks another branch than `PLAYONE`'s is not measured.
7. **The painter's GPU cost.**
   The actor painter's cost is measured on lavapipe only; on a GPU it is unmeasured, by the owner's choice (ADR 0066).
