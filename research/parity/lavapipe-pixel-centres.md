---
summary: "#1099's vertex placement on pixel centres raised GPU-against-lavapipe pixel disagreement up to 13-fold and buys 0.0016 to 0.0167 SSIM per film; a vertex bias up and left of the centre, x-major diagonals and an outline cull on the apex's own projection bring each film under its pin on one render per class, but a lavapipe sweep does not adopt them."
sidebar_label: "Lavapipe and pixel centres"
---
# Parity: Vertices on Pixel Centres and Class Agreement

* **Scope**: why the GPU and the canonical lavapipe draw more pixels differently since #1099 put every vertex on a pixel centre, what the placement is worth against the captures, and a placement the two classes agree on, measured for #1125; class agreement itself is [ADR 0055](../../docs/adr/0055-fidelity-pins-on-lavapipe-and-agreement-is-measured-apart.md), the placement's `PLAYONE` rule is [`sod-vm-lines-spans.md` section 8.14](../playone-exe/sod-vm-lines-spans.md#814-projected-points-are-truncated-toward-the-centre), and lavapipe's other differences are in [`lavapipe.md`](lavapipe.md).
* **Sources**: renders of the seven reference films on the RTX 4070 Laptop GPU and the canonical lavapipe under WSL 2, with probe switches: section 1 on `main` `459f46d2` over the 2026-11-26 agreement batch's tick sets, sections 2 to 4 on `main` `27fab8c5` over each render's own tick set, and section 4's sweep on `crates` `2ddca346`, scored against the reference captures.
* **Evidence tier**: stated at the start of each section.

## 1. The placement accounts for the rise

`[Bounded Observation]`, 2026-11-28, `crates` `2904ed01`, GPU driver 621.40, all seven films.
`playone_vertex` (`mode13h.wgsl`) moves each vertex to the centre of the pixel `PLAYONE`'s projector truncates it to, then along the ray through that centre to a plane through the vertex; `snap_edges`, #1197's copy for terrain, which landed after the batch's tree, moves only its x and y to that centre and keeps its depth.
With both returning the vertex's own projection, as before #1099, the mean differing index-plane pixels per tick fall to within 0.22 of the pin on six films, among them LAND 50.08 to 5.22 (pin 5.23), BALLOON 54.60 to 4.15 (4.12), INTRO 12.35 to 2.09 (2.25) and BOMB 20.89 to 8.43 (8.40); LOCATION, which had not risen, falls from 7.59 to 6.22 (8.60), and no film keeps a tick over 500 pixels.
`main` without the switch reproduces the batch's figures within 1.34 pixels a tick on a newer GPU driver, so the rise measured here is the batch's; each figure comes from one render per class, and the switch turns off #1099's placement and #1197's copy together.
The pixels are edge pixels: 99.8% of those at LAND 525 to 532 and on all of BALLOON have a 4-neighbour of another index on either class, and the scores agree: the batch's GPU-minus-lavapipe SSIM gaps are all inside the 0.002 bound.
_Source: [The rise is the pixel-centre vertex placement](../../work/2026-11/1125_class-agreement-regression/journal.md#2026-11-28-the-rise-is-the-pixel-centre-vertex-placement)._

## 2. The placement buys fidelity

`[Bounded Observation]`, 2026-11-28, `main` `27fab8c5`, both classes, one render per class, against the reference captures (each matching its `references.toml` pin).
Turning the placement off (#1099's and #1197's copy) lowers every film's SSIM and index agreement on the canonical lavapipe: CTRY 0.9477 to 0.9404, INTRO 0.9247 to 0.9080, LAND 0.9418 to 0.9322, BALLOON 0.9091 to 0.9075, TRAINTNL 0.9221 to 0.9168, BOMB 0.9216 to 0.9072 and LOCATION 0.9179 to 0.9017; mask IoU rises on CTRY, INTRO, LAND and LOCATION (LOCATION by 0.0014) and falls on the other three (BOMB by 0.0036).
The GPU's changes match lavapipe's within 0.0005 SSIM per film.
_Source: [The placement's fidelity on both classes](../../work/2026-11/1125_class-agreement-regression/journal.md#2026-11-28-the-placements-fidelity-on-both-classes)._

## 3. Where the two classes differ

`[Bounded Observation]`, 2026-11-28, `main` `27fab8c5`, all seven films, one render per class; mechanisms `[Hypothesis]` where marked.
Three probe switches together remove the disagreement the placement adds, each aimed at one cause:

* **Triangle edges through pixel centres.**
  `[Hypothesis]`: an edge between two placed vertices passes through pixel centres, and each rasterizer settles that tie its own way.
  `PLAYONE`'s flat filler fills both ends of every span and row ([`sod-vm-lines-spans.md` section 8.11](../playone-exe/sod-vm-lines-spans.md#811-polygon-spans-include-both-ends)), which the outlines stand in for here, and its edge walkers take the outer pixel of each row's run (section 8.12), so a pixel centre on an edge is a tie only for our sampling rasterizers; how far a wide polygon's fill matches `PLAYONE`'s was not compared (section 8.11).
  Drawing each vertex at `(0.5 - 4/256, 0.5 - 4/256)` in its pixel, up and left of the centre, takes CTRY from 8.89 to 4.31 pixels a tick, INTRO 12.35 to 4.38, BALLOON 54.59 to 19.95 and LOCATION 7.58 to 3.35, but LAND only from 50.11 to 32.58; it moves either class's own render by 58 to 134 pixels a tick.
* **Diagonal outlines.**
  `[Hypothesis]`: `widen_line` orients an outline quad by comparing `|dx|` and `|dy|` in floats, two placed endpoints on a 45-degree line make them nearly equal after rounding, and the classes round them differently.
  Taking a line within a quarter pixel of that as x-major, as `PLAYONE`'s line `0x7511` does for `|dx| >= |dy|` (section 8.10), moves the GPU's render 0.56 to 6.51 pixels a tick and, with the bias, takes TRAINTNL from 3.87 to 2.23 and LOCATION from 3.35 to 2.63, but raises LAND from 32.58 to 33.71 and BOMB from 14.48 to 14.76; on its own it raises LAND from 50.11 to 54.59.
* **The outline cull on placed points.**
  With the bias and x-major diagonals LAND, BALLOON and BOMB still differ by 33.71, 18.92 and 14.76 pixels a tick; collapsing every line quad (the outline quads of the shapes drawn per frame, and `ZLINETO`, two-sided and shadow lines with them) takes every film to 2.92 or below, while dropping the world's outline line list leaves those three within 1.4 of those figures.
  LAND's hot ticks (525 to 532) are dotted streaks in a tree's colours left of the tree, on both classes in different pixels, which the capture lacks.
  On the GPU at 529, the crop around them (rows 40 to 99, columns 200 to 319) holds 2,213 actor pixels on `main`, 1,985 with the placement off, and 1,948 when the outline's cull apex keeps its own projection (1,988 when the quad's endpoints do); a slide limit of 1.5 times the vertex's distance leaves 2,212 and one of 0.5 changes no pixel.
  With the apex's own projection on the whole film, LAND keeps no tick over 500 pixels.
  `[Hypothesis]`, not traced: `is_back_facing` on three placed points misjudges some polygons' facing, so outlines that should be culled draw.

`[Bounded Observation]`: a depth readout answers this note's former open question 2 at the ticks it read: of LAND 525 to 532's 3,799 pixels with an actor on one class only, 2,135 show the sky (nothing drawn) on the other and 1,660 differ in depth by more than 1e-3, so they are coverage; BALLOON's 136 prop-against-terrain pixels at 809 and 816 differ in depth by more than 1e-3 but 4, which are within it, while 392 of its 430 actor-against-actor pixels at 720, 809 and 816 tie in depth.
_Source: [A bias up and left of the pixel centre](../../work/2026-11/1125_class-agreement-regression/journal.md#2026-11-28-a-bias-up-and-left-of-the-pixel-centre-and-an-x-major-diagonal), [the outline cull on placed points](../../work/2026-11/1125_class-agreement-regression/journal.md#2026-11-28-the-rest-is-the-outline-cull-on-placed-points)._

## 4. A placement the classes agree on

`[Bounded Observation]`, 2026-11-28, `main` `27fab8c5`, all seven films, one render per class; a probe, not swept under the adoption rule.
The three changes together (the `(-4, -4)/256` bias, x-major diagonals and the cull apex's own projection; `DBG_SNAP=-4,-4 DBG_MAJOR=1 DBG_QUAD_OWN=apex` in the work folder's `switches/DBG_TIES.diff`) leave CTRY at 2.43 pixels a tick (pin 3.09), INTRO 1.01 (2.25), LAND 1.48 (5.23), BALLOON 3.49 (4.12), TRAINTNL 1.94 (3.84), BOMB 1.23 (8.40) and LOCATION 1.97 (8.60), with no tick over 500.
They move lavapipe's render by 66 (INTRO) to 154 (LAND) pixels a tick and change its SSIM by +0.0001 (CTRY), +0.0005 (INTRO), -0.0003 (LAND), +0.0006 (BALLOON), +0.0007 (TRAINTNL), +0.0011 (BOMB) and +0.0006 (LOCATION), mask IoU by -0.0001 to +0.0003.
Unplacing the whole line quad (`DBG_QUAD_OWN=1`) instead of the apex leaves LAND at 11.44 and BALLOON at 24.89 pixels a tick and changes lavapipe's SSIM by -0.0045 to -0.0155 per film; with the bias and x-major diagonals it leaves BALLOON at 4.57 against its 4.12 pin, a rise of 0.45 that raises no ADR 0055 flag (a mean flag needs a rise of 1.0 and over 25% of the pin), and changes SSIM by -0.0041 to -0.0152.
Neither #1125 nor ADR 0055 sets a bar for that SSIM change, so the call is the owner's.
_Source: [the outline cull on placed points](../../work/2026-11/1125_class-agreement-regression/journal.md#2026-11-28-the-rest-is-the-outline-cull-on-placed-points)._

`[Bounded Observation]`, 2026-11-29, `crates` `2ddca346`, all seven films, the canonical lavapipe under WSL 2 and the GPU on driver 621.40; swept under the adoption rule.
As renderer behaviour (#1241: `VERTEX_BIAS` in `playone_vertex` and `snap_edges`, the quarter-pixel x-major test in `widen_line`, the cull apex's own projection), each rule has a GPU test that fails without it on the GPU and passes on both classes.
The heuristic-track sweep (`DBG_TIES=0` restoring `main`'s three lines, `--target land:525-532`) gives `none adopts`: the films' SSIM changes match the probe's above, none reaching the +0.002 bar, and the capture holds one of LAND 525 to 532 (529, +0.0060 SSIM, its streaks gone), where the target branch needs three.
22 frames fall by more than 0.005, the worst -0.0095, at 15 of LAND's 17 frames from 12 to 188 and at 639, BOMB 3312 and 3455 to 3477 and LOCATION 3697 and 6458; at the three pictured, the extra mismatch is on terrain or prop pixels.
The placement moves lavapipe's render by 66.0 (INTRO) to 154.2 (LAND) pixels a tick, 719 at most (LAND 531).
It takes the GPU-minus-lavapipe SSIM gap from -0.00003 to +0.00043 per film to under 0.00001 either way on five films, +0.00001 on LAND and +0.00008 on BALLOON.
The branch reverts it under the adoption rule; the change is kept as the work folder's `switches/placement.diff`.
_Source: [the seven-film adoption sweep](../../work/2026-11/1241_tie-free-placement/journal.md#2026-11-29-the-seven-film-adoption-sweep), [the rules' tests](../../work/2026-11/1241_tie-free-placement/journal.md#2026-11-29-the-three-rules-as-renderer-behaviour-and-their-tests)._

## Ruled out

* **A GPU driver change or another renderer commit as the cause of the rise**: with the placement off (#1099's and #1197's copy), `main` on driver 621.40 is within 0.22 pixels a tick of the pin or below it on all seven films, on one render per class; [journal](../../work/2026-11/1125_class-agreement-regression/journal.md#2026-11-28-the-rise-is-the-pixel-centre-vertex-placement).
* **Grazing slides**: keeping a vertex's own projection when its slid point lies more than 4 times its distance from the eye moves LAND's and BALLOON's disagreement by 0.02 pixels a tick or less, alone or with the offset; [journal](../../work/2026-11/1125_class-agreement-regression/journal.md#2026-11-28-capping-grazing-slides-at-four-times-the-vertexs-distance). Limits at 1.5 times and at half the distance leave LAND 529's streaks; [journal](../../work/2026-11/1125_class-agreement-regression/journal.md#2026-11-28-the-rest-is-the-outline-cull-on-placed-points).
* **A vertex offset from the pixel centre alone as a fix**: `(5, 3)/256` leaves LAND and BALLOON at 6.5 and 4.8 times the pin, and seven up-and-left offsets from `1/256` to `16/256` leave LAND at 32.58 to 46.94 pixels a tick; [(5, 3)](../../work/2026-11/1125_class-agreement-regression/journal.md#2026-11-28-vertices-off-the-pixel-centre-by-5-3256-pixel), [up and left](../../work/2026-11/1125_class-agreement-regression/journal.md#2026-11-28-a-bias-up-and-left-of-the-pixel-centre-and-an-x-major-diagonal).
* **A depth tie as the cause of LAND's actor-on-one-class and BALLOON's prop-against-terrain pixels at the ticks read**: all but 4 of each set's pixels differ in depth by more than 1e-3 or show nothing drawn on one class (section 3); [journal](../../work/2026-11/1125_class-agreement-regression/journal.md#2026-11-28-the-rest-is-the-outline-cull-on-placed-points).
* **The world's outline line list as a source**: dropping it leaves LAND, BALLOON and BOMB within 1.4 pixels a tick of their figures under the bias with x-major diagonals; [journal](../../work/2026-11/1125_class-agreement-regression/journal.md#2026-11-28-the-rest-is-the-outline-cull-on-placed-points).

## Open questions

1. The owner's call under ADR 0055, between two options; turning the placement off is section 2's cost.
   (a) Land section 4's placement as a class-agreement change although its sweep does not adopt it: reapply it, repin `expected/lavapipe.toml`, and the next agreement batch measures it; its SSIM change of -0.0003 to +0.0011 per film stays inside the adoption rule's ±0.002 bars.
   (b) Keep the higher disagreement that `expected/agreement.toml` already pins and accepts (`crates` `3b485bd`, #1243); its `accepted` reason names #1241 as tracking a placement that brings every film under the old pin, so it is restated at the next batch that repins.
2. Why the outline cull on three placed points draws LAND's streaks, and whether the cull should test the polygon's own placed vertices.
3. Whether a larger up-and-left bias is a fidelity lever: `(-16, -16)/256` raised every film's lavapipe SSIM by 0.0001 to 0.0016 while moving each class's render 162 to 339 pixels a tick, on one render per class (section 3's first source).
4. Whether whole line quads on their own projections (`DBG_QUAD_OWN=1` with the bias and x-major diagonals) are worth their lavapipe SSIM change of -0.0041 to -0.0152 per film: they raise no agreement flag, and BALLOON is at 4.57 pixels a tick against its 4.12 pin (section 4).
   They were not swept; on those one-render figures every film would fail the adoption rule's film-mean guard (a fall of 0.002 or more), while the three rules with the cull apex (not whole quads) remove LAND 529's streaks and keep every film within +0.0011 and -0.0003 of `main` on the sweep.
