---
summary: "Terrain loss on TRAINTNL, LAND and BALLOON lies at edges; the 12-bit angle lookup cuts it; at a border between patches, the one PLAYONE paints later wins the row."
sidebar_label: "Terrain loss on three films"
---

# Terrain Loss on `traintnl`, `land` and `balloon`

Terrain is about a third of the loss on three films: 34.7% of `traintnl`'s `1 - SSIM`, 35.4% of `land`'s and 33.0% of `balloon`'s (the `[<film>.loss]` tables of [`expected/lavapipe.toml`](../expected/lavapipe.toml) at `crates` `51c262b`).
This note says where that loss lies and what puts it there.
How the class is measured is [`attribution.md` § 1](../surveys/attribution.md#1-method-loss-by-render-layer); the projection rules it tests against are [`truncated-vertices.md`](truncated-vertices.md).

## 1. The loss is at edges, not in the ground's shade

`[Bounded Observation]`, lavapipe, `main` at `87f76b8`, the 97, 112 and 107 scored frames of the three films.
Each SSIM window's terrain share, grouped by what the whole window holds (first match wins):

| Window holds | `land` | `traintnl` | `balloon` |
|---|---|---|---|
| a props pixel (scenery or a ground decal) | **43%** | **48%** | 18% |
| an actor pixel | 15% | 25% | **43%** |
| a terrain edge between ramps (patch edge) | 21% | 22% | 21% |
| a terrain edge within one ramp (shade step) | 11% | 2% | 12% |
| sky | 9% | 2% | 5% |
| ocean | 2% | 0% | 1% |
| no edge at all | 0% | 0% | 0% |

* **Flat ground costs almost nothing.**
  Windows without an edge hold 0.00001 to 0.00003 of the 0.019 to 0.028 terrain loss, and the terrain pixels more than 2 px from an edge or another class take the capture's palette index on all but a rounding 0% of pixels.
  Split by pixel instead of by window, those flat pixels carry 44% to 48% of the class, because a window's loss is shared among all its pixels; the window split says what the loss comes from.
  The ground's colour and shade inside a patch match `PLAYONE`'s ([`terrain-shade.md`](../../playone-exe/terrain-shade.md)); the class's loss is where it borders something else.
* **Props and actors, not terrain, draw most of those edges.**
  On `land` and `traintnl` nearly half sits in windows holding a props pixel (on `land` 606 the runway decals), and on `balloon` 43% in windows holding the balloon or its ropes.
  The split is by what our render draws and says where the loss is, not what is wrong (attribution.md § 1): these windows' terrain loss may come from the prop or actor edge, the terrain edge beside it, or both.
* **Truncation toward the centre is rarely the clear signature.**
  Frames whose terrain edges move toward the centre on both sides, the edge probe's signature for it ([`probes.md` § 12](../measurement/probes.md#12-edge-offsets-edges)), hold 3.8% of `land`'s terrain loss, 0.9% of `balloon`'s and none of `traintnl`'s.
  Frames whose capture edges sit a row above ours on one or both sides hold 41% (`land`), 34% (`traintnl`) and 23% (`balloon`), and a row below 8%, 12% and 1%; the rest is mixed.
  These are buckets of a heuristic on the probe's neighbour counts, and a one-sided bucket can hold truncation below the centre ([`truncated-vertices.md` § 1](truncated-vertices.md#1-where-our-pixels-and-playones-differ)), so the 3.8% is not a bound on it.
* **No single page shift fits.**
  The best one-pixel shift of our page, chosen per frame, removes 10%, 11% and 5% of the terrain loss; of the 108 frames one helps, 107 want ours moved up or left, never right, and each of the four one-pixel shifts applied to a whole film scores worse than none.

_Source: [what lies under the terrain loss](../../../work/2026-12/1551_terrain-loss-split/journal.md#2026-12-02-what-lies-under-the-terrain-loss)._

## 2. Where it lies by frame run

`[Bounded Observation]`, as § 1; runs are stretches whose leading window kind and level hold, read off the per-frame table, not shots from the film.
Runs holding at least 10% of a film's terrain loss:

| Film | Ticks | Share | What borders the ground there |
|---|---|---|---|
| `land` | 12-155 | 20% | the runway decals, patch and shade edges |
| `land` | 166-375 | **36%** | the hills' and the ground's borders, the jet, props (§ 4; 38% on `83e580e`) |
| `land` | 518-617 | 20% | the runway decals and the jet, a row low (§ 3) |
| `land` | 771-1071 | 11% | decals and patch edges |
| `traintnl` | 12-199 | 29% | the track and scenery, patch edges |
| `traintnl` | 210-276 | 13% | the train and its track, 10 px off at 243 before the per-word camera blend of [#1556](https://github.com/neilsh/stunt-reel/issues/1556) |
| `traintnl` | 287-617 | 27% | scenery and the track |
| `traintnl` | 628-716 | 14% | the train |
| `traintnl` | 727-1002 | 10% | patch edges, the track, the train |
| `balloon` | 265-452 | **36%** | the balloon's ropes |
| `balloon` | 463-595 | 15% | patch edges, props |
| `balloon` | 804-1178 | **42%** | the balloon, patch edges, props (§ 5; 45% on `0a58eec`) |

`traintnl` 1013-1101 and `balloon` 12-254 hold no terrain.

_Source: [what lies under the terrain loss](../../../work/2026-12/1551_terrain-loss-split/journal.md#2026-12-02-what-lies-under-the-terrain-loss)._

## 3. `PLAYONE`'s 12-bit angle lookup cuts the terrain loss

`PLAYONE` builds the view's and each actor's rotation from the angle words with their low 4 bits dropped ([#1553](https://github.com/neilsh/stunt-reel/issues/1553)); our rotations used all 16 bits before #1553, so each of our angles was up to 15 BAM (0.08 degrees) larger than `PLAYONE`'s, never smaller.
`[Bounded Observation]`, lavapipe, `87f76b8`, a switch clearing the low 4 bits of every angle word before it becomes radians:

* It raises every film: mean SSIM 0.9313 to 0.9448 over the seven, from `land` +0.0044 to `bomb` +0.0242 (`balloon` +0.0110, `traintnl` +0.0161); 101 frames fall by more than 0.005, the worst `land` 562 (−0.1205).
* It cuts the terrain loss by 8.7% on `land` (0.01942 to 0.01773), 15.1% on `traintnl` and 17.6% on `balloon`, most on the runs a row off: `land` 518-617 −27% (540 SSIM 0.806 to 0.906, 606 0.862 to 0.947), `balloon` 265-452 −25% (298 0.868 to 0.917, the ropes landing on the capture's) and `traintnl` 287-617 −23%.
* So `land` 540 and 606's runway and hill, a row off and best paired at the current tick in #1551's retime survey, are mostly this lookup: 606's index mismatch falls from 7.2% to 2.1% of the page.
* It leaves `land` 166-375 and `traintnl` 210-276 within 2% of where they were, and at `87f76b8` raised `land` 628-760 (+11%) and 771-1071 (+8%).

Of the levers measured on these films (it and the one-pixel page shift), it is the larger; [#1553](https://github.com/neilsh/stunt-reel/issues/1553) adopted it at each slice keyframe, for the view and the actors ([`coordinates-and-units.md` § 3.4](../../formats/concepts/coordinates-and-units.md#34-rotation-conventions--unit-quaternions-seam-2)).

_Source: [the 12-bit angle lookup removes the row-low run](../../../work/2026-12/1551_terrain-loss-split/journal.md#2026-12-02-the-12-bit-angle-lookup-removes-the-row-low-run)._

`[Bounded Observation]`, 2026-12-02, lavapipe, `main` at `4bc0a7a`, `land`: that rise no longer holds.
With the view's words blended one by one before the lookup ([#1556](https://github.com/neilsh/stunt-reel/issues/1556)) and the terrain lines of § 4 and § 5, the lookup against all 16 bits lowers every `land` run's terrain loss: 628-760 by 13%, 771-1071 by 32%, 518-617 by 59%, and the film's by 31% (SSIM 0.9504 to 0.9637).
The view carries 30.9 of the 31.1 points; the actors' lookup moves the film's terrain loss by 0.9%, and 628-760 and 771-1071 not at all.
Which of those changes removed the rise was not separated.
In those two runs, frames 749, 771 and 859 still lose terrain under the lookup (SSIM −0.012, −0.005 and −0.002), and 320 does on 166-375; they were not probed.
Floor scores best of the view lookups tried (film SSIM only): the view's words rounded to nearest lower `land` to 0.9488, and a one-step (16-unit) view offset after the lookup to between 0.9222 (pitch −16) and 0.9591 (roll −16) (Ruled out).
_Source: [on `main` the lookup lowers every LAND run](../../../work/2026-12/1642_angle-lookup-land-loss/journal.md#2026-12-02-on-main-the-lookup-lowers-every-land-run)._

`[Bounded Observation]`, 2026-12-02, canonical lavapipe: `traintnl` 243's train and track were the camera's fast turn, which our look-at blend missed; with the view's words blended one by one and then masked ([#1556](https://github.com/neilsh/stunt-reel/issues/1556)), 243 goes from 0.7339 to 0.9480 and `land` 562, which the keyframe mask had dropped, from 0.7966 to 0.9358.
_Source: [the view's words blended per word, then through the 12-bit lookup](../../../work/2026-12/1556_camera-per-word/journal.md#2026-12-02-the-views-words-blended-per-word-then-through-the-12-bit-lookup)._

## 4. `land` 166-375: terrain polygons a row narrower than `PLAYONE`'s spans

`[Bounded Observation]`, lavapipe, `main` at `83e580e` (#1553 merged), the run's 20 scored frames, where it holds 38.4% of `land`'s terrain loss; the mechanism, `PLAYONE`'s inclusive spans, is `[Hypothesis]`: it fits the three edges' directions on this run, a line outline at the vertex shader's depth did not raise the score, and one at the patch's plane depth raises every film (below).
Pasting the capture's pixels into ours one mask at a time removes this share of the run's terrain loss:

| Pasted from the capture | Share removed |
|---|---|
| a row either side of the flat ground's top edge (the hills' feet and the shore) | **26%** |
| a row either side of the skyline | 12% |
| both edges together | **37%** |
| within 2 px of the jet | 21% |
| within 2 px of a prop and not of the jet (runway decals, hangar) | 21% |
| everywhere else | 20% |

* **Down the runway (166-221) it is the jet and the decals**; from 255 on, with hills and shore behind the jet, the ground's top edge alone takes 14% to 62% of a frame's (320: 62%, 343: 50%).
* **The capture's terrain covers about a row more at each border.**
  Its skyline lies a row or two above ours in 46% of the run's columns (same row 53%); under a hill its ground starts a row or more below ours in 73% (the hill's foot reaching lower; same row 27%); under the ocean, a row or more above in 50% (same row 47%, below 4%).
  A page or camera offset would move all three one way, and truncation toward the centre ([`truncated-vertices.md` § 1](truncated-vertices.md#1-where-our-pixels-and-playones-differ)) would move each down, since all lie above row 92 (our ground's top edge at median rows 30 to 76 over the run, the skyline above it), which fits only the hills' feet.
  `PLAYONE`'s flat filler fills every polygon's top and bottom rows and both ends of every span ([`sod-vm-spans.md`](../../playone-exe/sod-vm-spans.md#polygon-spans-include-both-ends)), which predicts all three; our terrain and ocean triangles cover only the pixel centres inside them and, unlike props and actors, drew no outline in its stead until the change below.
* **#1553's 12-bit lookup does not move it**: with the angle words' 16 bits restored the run's terrain loss is 1.6% higher, the three edges' offsets within 10 points of these, and the two edges' share 34%.
* **A line-list outline is the wrong form of the rule for terrain.**
  Outlining terrain triangles as props are puts the skyline on the capture's row in 83% of columns and the shore in 75%, but the hills' feet move further off (82%), the facets' shared edges draw as lines inside each hill, the run's terrain loss rises 9%, and `ctry`, `bomb` and `balloon` fall by 0.0017 to 0.0025 (Ruled out).

_Source: [the run's terrain loss is at the borders of terrain polygons](../../../work/2026-12/1560_land-166-375-terrain-loss/journal.md#2026-12-02-the-runs-terrain-loss-is-at-the-borders-of-terrain-polygons-the-jet-and-the-props)._

**The renderer outlines terrain with lines that take their patch's depth** (adopted, evidence-backed on `0x7571`, which filled the Ground's polygons on unpatched `CTRY` ticks 280-293, `[Bounded Observation]`: [`world-scene.md` § 2.2](../../playone-exe/world-scene.md#22-the-driver-slot-live); `LAND` and the Patch #3 build were not traced).
Terrain patches join the world's line-list outline (`outlines_in_world`, `scene_renderer.rs`), and in the parity look a terrain line's fragment writes the depth of its patch's plane along the pixel's ray (`fs_edge`, `mode13h.wgsl`), as `fs_terrain` does for the fill ([ADR 0059](../../../docs/adr/0059-terrain-takes-its-depth-per-fragment-from-its-own-plane.md)), pushed 25% farther and then held no farther than 0.1% in front of the ground plane.
So a line widens its patch only over the sky, the flat ground under a hill's foot and whatever lies at least 25% farther along the ray, not over the neighbouring patch across a ridge, where its plane runs just in front.
Each `MAP.BIN` area is one patch with vertices of its own, so the outline is the area's polygon border, not its fan's diagonals.
The viewer looks drop terrain lines.
`[Bounded Observation]`, lavapipe, `main` at `fad9ca3`: every reference film rises (mean 0.9534 to 0.9562, `location` +0.0049, `intro` +0.0038), the terrain class's loss falls on every film (the `[<film>.loss]` tables of [`expected/lavapipe.toml`](../expected/lavapipe.toml)), and the run's frames rise by +0.0068.
In the sweep on `79d8ca0`, pushes of 1% to 25% gave film means within 0.0004 of each other, and no push (lines at their plane's depth) put 25 frames down more than 0.005 rather than 15 or 16.
_Source: [terrain outlines that take their patch's depth](../../../work/2026-12/1578_terrain-borders/journal.md#2026-12-02-terrain-outlines-that-take-their-patchs-depth)._
_Source: [the adopted change measured on `main` after #1573](../../../work/2026-12/1578_terrain-borders/journal.md#2026-12-02-the-adopted-change-measured-on-main-after-1573)._

* **What it leaves.**
  Along `intro`'s shore (1090, −0.0105, and four more frames) a hill's foot line, held in front of the ground plane, covers the flat ground's top row, which the capture draws below the hill's last row: at 1090 a flat prop's outline (green 193, sand 89, read in two columns), and at 2366 a flat prop's outline too by the outline-alone split; on `land` 266 the same hold puts the foot over a flat `MAP.BIN` patch, as the capture does.
  `PLAYONE` paints every flat sea-level patch before any hill or prop, so the foot over the patch on `land` 266 is its order; along `intro`'s shore at 1090 and 2366 its walk paints the flat `SCENERY2` tiles after the hills beside them, since they lie on the eye's side of the slopes that part them ([`world-scene-ground-pass.md` section 6.10](../../playone-exe/world-scene-ground-pass.md#610-flat-sea-level-patches-first-then-hills-and-props-in-walk-order); `[Established]` for the patches, `[Hypothesis]` for the tiles: a static replay of the walk from the frame's eye).
  So the hold is right over a patch and wrong over a flat prop painted after the hill.
  Dropping the hold over every flat prop's pixels (a stencil mark, lavapipe, `c49c342`) gains too little to adopt on the heuristic track: `intro` +0.0009, no film down, no frame down more than 0.005, the target frames +0.0010 in index pooled (+0.0023 on `intro`'s five) (Ruled out); a form that keeps the hold over a prop on the far side of the hill's split, as the tree orders it, was not tried.
  _Source: [no hold over a flat prop's pixels](../../../work/2026-12/1603_prop-hold/journal.md#2026-12-02-no-hold-over-a-flat-props-pixels)._
  _Source: [which ground a hill's foot line may cover](../../../work/2026-12/1592_intro-shore-row/journal.md#2026-12-02-which-ground-a-hills-foot-line-may-cover)._
  _Source: [the tree paints flat patches first and the shore's tiles after the hill](../../../work/2026-12/1602_shore-hill-paint-order/journal.md#2026-12-02-the-tree-paints-flat-patches-first-and-the-shores-tiles-after-the-hill)._

## 5. `balloon` 804-1178: terrain borders a row short on one side

`[Bounded Observation]`, lavapipe, `main` at `0a58eec`, the run's 35 scored frames, where it holds 45.4% of `balloon`'s terrain loss; the mechanism, the later-painted polygon owning the shared row, is read from `PLAYONE`'s handlers ([`world-scene-ground-pass.md` § 6.11](../../playone-exe/world-scene-ground-pass.md#611-the-later-of-two-ground-polygons-owns-their-shared-row)) and fits the edges' directions in the upper half of the page, where nearly all of them lie; the camera rides above the balloon, looking over its crown at the parachutist and the hills beyond.
Pasting the capture's pixels into ours one mask at a time removes this share of the run's terrain loss:

| Pasted from the capture | Share removed |
|---|---|
| on an edge between terrain polygons, of different ramps or of one | **53%** |
| within 2 px of an actor's fill (the balloon, the parachutist's body) | 24% |
| within 2 px of thin actor parts (ropes, parachute lines) | 8% |
| within 2 px of a prop, not an actor | 12% |
| a row either side of the skyline | 2% |

* **The edges are a row short on one side, the side the later-painted polygon would own.**
  Where terrain meets the frame's flat ground index, the region above reaches a row lower in the capture at 88% of our mismatched edge pixels; where two hills or two facets of one range meet, the lower one on the page (the nearer at 1090, from the picture) reaches a row higher at 74% (different ramps) and 98% (one ramp), in both upper quadrants, which hold all but 729 of the 7,994 pixels (the flat-ground lower left is mixed).
  A page or camera offset, which would move every edge one way, does not fit the upper half; truncation toward the centre, which would flip at the centre row, is barely tested there; the later polygon owning the shared row is what `PLAYONE`'s inclusive spans ([`sod-vm-spans.md`](../../playone-exe/sod-vm-spans.md#polygon-spans-include-both-ends)) and its paint order ([`world-scene-ground-pass.md` § 6.10](../../playone-exe/world-scene-ground-pass.md#610-flat-sea-level-patches-first-then-hills-and-props-in-walk-order)) would give; the region above the ground's edge is a hill's foot, not a farther flat patch (below).
* **Two other pushes of the terrain line do not move it.**
  With `TERRAIN_EDGE_FARTHER` at 0 or −1%, so a line can win over the patch across a ridge, the run's terrain loss falls 3.0% and 4.8%, the facet edges keep their direction, and `balloon` falls by 0.00005 and 0.00002 (Ruled out): at 1090 the capture's hill starts a row above ours with either push (#1611 read this as the row lying outside the pixels the line covers, a reading the side rule below makes doubtful).
* **The patch below the edge winning the row raises every film, short of the bars.**
  `[Hypothesis]`, from the planes' geometry, not measured: at a ridge each patch's plane runs in front of the other past the shared edge, so with a push of 0 or −1% either patch's line can win the edge's pixel, not only the patch's below it, which would fit #1611's pushes leaving the facet edges' direction as it was; the rule below, which reaches the capture's row in most of the columns it samples, makes #1611's reading (the row lies outside the pixels the line covers) doubtful.
  `[Bounded Observation]`, lavapipe, `main` at `7910b71`: a terrain line whose patch lies below a shallow edge on the page (told from the line's first end, since a world outline keeps its triangle's winding) taking its plane's depth pulled 5% nearer, every other line unchanged, raises every film (+0.0003 `traintnl` to +0.0017 `balloon`, mean 0.9586 to 0.9595) and the run's target index +0.0016; with no film at +0.002 and the target under +0.010 it fails the heuristic bars (Ruled out).
  At 1090 it puts the region below the uppermost border on the capture's row in 8 of 12 sampled columns where `main` has it a row low; it cannot move a border where the upper patch reaches lower, and on `location` 4995-5149, the eye a few metres up looking along the hills, it puts 13 frames down 0.005 to 0.0105.
  `[Hypothesis]`: the page side matches the patch `PLAYONE`'s walk paints later when the eye looks down on the hills and not when it looks along them.
  _Source: [a terrain line wins its border row when its patch lies below the edge](../../../work/2026-12/1613_terrain-line-side/journal.md#2026-12-02-a-terrain-line-wins-its-border-row-when-its-patch-lies-below-the-edge)._
* **The patch the walk paints later wins the row** (adopted, evidence-backed: [`world-scene-ground-pass.md` § 6.11](../../playone-exe/world-scene-ground-pass.md#611-the-later-of-two-ground-polygons-owns-their-shared-row)).
  At 1090, at every mismatched border pixel where the capture shows a neighbouring patch's index, that neighbour is the patch the walk paints later (397 of 397), and where ours is the flat sea-level patch that neighbour is a hill's foot, not a farther flat patch (86 of 86).
  A terrain line whose patch the walk from the frame's eye paints after the patch across its edge takes its plane's depth pulled 5% nearer.
  `[Bounded Observation]`, lavapipe, `b7c2039`: every film rises (+0.0003 `traintnl` and `ctry` to +0.0025 `balloon`, mean 0.9586 to 0.9596; the smallest gains lie inside the sweep's ±0.002 noise floor), no frame falls by more than 0.005 (`location` 4995-5149, which the page side put down to −0.0105, rises), the run's target index +0.0018; at 1090 the wrong pixels where the capture shows the later patch fall from 397 to 193, and 10 now show ours a row too far.
  A pull of 0.5% gains less (mean 0.9593), and the order reversed lowers every film (mean 0.9576, 65 frames down more than 0.005).
  `[Hypothesis]`, not measured: what it leaves may be steep edges where the capture's span reaches past our one-pixel line, and edges whose neighbour shares only part of them, which the rule does not pair.
  _Source: [the walk's order at terrain borders, and terrain lines that follow it](../../../work/2026-12/1633_terrain-border-walk-order/journal.md#2026-12-02-the-walks-order-at-terrain-borders-and-terrain-lines-that-follow-it)._
* **Pixels within 2 px of an actor** (the balloon, the parachutist and the parachute lines) carry a third; the actor's outline is [`framing-and-actors.md`](framing-and-actors.md)'s.

_Source: [what lies under balloon 804-1178's terrain loss](../../../work/2026-12/1611_balloon-804-1178-terrain-loss/journal.md#2026-12-02-what-lies-under-balloon-804-1178s-terrain-loss)._

## Ruled out

* Flat ground shade as a share of the terrain loss: windows without an edge hold at most 0.00003 of it ([entry](../../../work/2026-12/1551_terrain-loss-split/journal.md#2026-12-02-what-lies-under-the-terrain-loss)).
* Truncation toward the centre as the main edge offset: its clear two-sided signature holds at most 3.8% of a film's terrain loss ([entry](../../../work/2026-12/1551_terrain-loss-split/journal.md#2026-12-02-what-lies-under-the-terrain-loss)).
* A constant one-pixel page offset over a film: each of the four film-wide shifts scores worse than none ([entry](../../../work/2026-12/1551_terrain-loss-split/journal.md#2026-12-02-what-lies-under-the-terrain-loss)).
* A terrain line without the hold in front of the ground plane, for `intro`'s shore (2026-12-02, `66b4174`): every film falls, `balloon` −0.0044, 187 frames down more than 0.005 ([entry](../../../work/2026-12/1592_intro-shore-row/journal.md#2026-12-02-which-ground-a-hills-foot-line-may-cover)).
* Flat props drawn in front of a held terrain line, fill and outline or the outline alone (2026-12-02, `66b4174`): `intro` +0.0003 and +0.0006 and the shore's target frames +0.0075 and +0.0082, but `bomb` −0.0009 and −0.0007 and the mean down; neither meets the heuristic bars ([entry](../../../work/2026-12/1592_intro-shore-row/journal.md#2026-12-02-a-flat-props-outline-over-a-hills-foot-line)).
* No hold over any flat prop's pixels, every flat prop treated as painted after the hill beside it (2026-12-02, `c49c342`): `intro` +0.0009, `ctry` +0.0004, no film down and no frame down more than 0.005, but the heuristic bars unmet (target index +0.0010, `bomb` 2730-2795 unchanged) ([entry](../../../work/2026-12/1603_prop-hold/journal.md#2026-12-02-no-hold-over-a-flat-props-pixels)).
* A terrain line pushed 0 or −1% rather than 25% beyond its plane, so the nearer facet's line wins across a ridge, for `balloon` 804-1178 (2026-12-02, `0a58eec`): the run's terrain loss −3.0% and −4.8%, `balloon` −0.00005 and −0.00002, the facet edges still a row short; no sweep ([entry](../../../work/2026-12/1611_balloon-804-1178-terrain-loss/journal.md#2026-12-02-what-lies-under-balloon-804-1178s-terrain-loss)).
* Terrain (and ocean) triangles outlined in the world's line list at the lines' own depth, as props are, for `PLAYONE`'s inclusive spans (2026-12-02, `83e580e`): mean SSIM 0.9449 to 0.9443, `ctry` −0.0025, `bomb` −0.0024, `balloon` −0.0017, `land` 166-375 −0.0006, 191 frames down more than 0.005 ([entry](../../../work/2026-12/1560_land-166-375-terrain-loss/journal.md#2026-12-02-the-runs-terrain-loss-is-at-the-borders-of-terrain-polygons-the-jet-and-the-props)); #430 rejected the same on 2026-11-12.
* A constant view-angle offset of one table step (±16 raw units on roll, pitch or yaw) after the 12-bit lookup, or the view's words rounded to nearest, for `land` 628-760 and 771-1071 (2026-12-02, `4bc0a7a`): `land`'s SSIM 0.9637 falls to 0.9222-0.9591 under the offsets and 0.9488 rounding ([entry](../../../work/2026-12/1642_angle-lookup-land-loss/journal.md#2026-12-02-on-main-the-lookup-lowers-every-land-run)).
* A terrain line that wins its border row when its patch lies below a shallow edge on the page, pulled 5% or 0.5% nearer, for `balloon` 804-1178 (2026-12-02, `7910b71`): at 5% every film up (+0.0003 to +0.0017, mean +0.0009), target index +0.0016, `location` 4995-5149 down up to 0.0105 (0.5%: +0.0014, down up to 0.0072); the heuristic bars unmet ([entry](../../../work/2026-12/1613_terrain-line-side/journal.md#2026-12-02-a-terrain-line-wins-its-border-row-when-its-patch-lies-below-the-edge)).

## Open questions

1. Which of #1556, #1578 and #1633 removed the lookup's rise on `land` 628-760 and 771-1071, and why 749, 771, 859 and 320 still lose terrain under it (§ 3).
2. What gives `balloon` 1090's remaining 193 border pixels to the later patch in the capture but not in ours: a steep edge's span end past our one-pixel line, or a neighbour sharing only part of the edge (§ 5).
