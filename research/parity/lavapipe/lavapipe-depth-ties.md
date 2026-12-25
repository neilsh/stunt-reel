---
summary: "After the NaN fix, eye-relative transforms (#636) and reversed `Depth24Plus` depth (#637) cut lavapipe-GPU pixel differences on every film; residue ticks fall to 17 pixels or fewer."
sidebar_label: "Lavapipe depth ties"
---
# Parity: Where Lavapipe and the GPU Still Differ

* **Scope**: the pixels lavapipe and the GPU still draw differently once the NaN guard and the screen-linear ratio are in, and what moved them: eye-relative transforms (#636), reversed, infinite depth (#637), the decal bias (#638) and the vertex stage; split from [`lavapipe.md`](lavapipe.md), which holds the clipper mechanism and the adopted fix.
  Candidates (a) to (e) and the guard are those of [`lavapipe.md`](lavapipe.md) section 3, and the clipper mechanism is [`lavapipe.md`](lavapipe.md) section 2.
  Near-cut outline lines (#922) are in [`lavapipe-line-clip.md`](lavapipe-line-clip.md), the rise since vertices were drawn on pixel centres (#1099) in [`lavapipe-pixel-centres.md`](lavapipe-pixel-centres.md), and the lavapipe builds against each other in [`lavapipe-builds.md`](lavapipe-builds.md).
* **Sources**: parity and residue runs of 2026-11-15 to 2026-11-24 named in each finding, on mesa-dist-win 25.2.8 and the canonical Ubuntu lavapipe (Ubuntu `mesa-vulkan-drivers` 25.2.8, `llvmpipe (LLVM 20.1.2, 256 bits)`) against the RTX 4070 laptop.
* **Evidence tier**: stated at the start of each finding.

`[Bounded Observation]`, 2026-11-16, mesa-dist-win 25.2.8 against the RTX 4070, on `origin/main` `3a7afb76` with (d) but not (e).
With eye-relative transforms (#636), lavapipe differs from the GPU by 12.31 to 62.85 index-plane pixels per tick on average over each film, against 22.64 to 147.44 on the same tree without them (table below); (e) and #636 together were not measured on lavapipe.
_Source: [Eye-relative transforms on both backends](../../../work/2026-11/636_eye-relative-transforms/journal.md#2026-11-16-eye-relative-transforms-on-both-backends)._

**Reversed, infinite depth (#637).**
`[Bounded Observation]`, 2026-11-20, mesa-dist-win 25.2.8 against the RTX 4070, on `main` `5fbfe844` before and that tree plus the change after; re-measured on `main` `b028f7d3` (#690) with the same figures to one decimal.
Depth was then `0.5 m / w` (`0.1 m / w` since [#904](https://github.com/neilsh/stunt-reel/issues/904), not re-measured here), reversed, in `Depth24Plus` ([ADR 0054](../../../docs/adr/0054-depth-is-reversed-and-infinite.md)): clip z is the constant near distance, so no rounded projection term reaches it.
Mean index-plane pixels differing per tick, GPU against lavapipe, over every tick of each film, with the same projection in `Depth32Float` beside it:

| Film | Before | `Depth32Float` | After (`Depth24Plus`) |
|---|---|---|---|
| CTRY | 12.2 | 12.0 | 6.3 |
| INTRO | 12.8 | 12.1 | 8.9 |
| LAND | 35.7 | 46.5 | 26.2 |
| BALLOON | 19.9 | 44.6 | 8.9 |
| TRAINTNL | 20.7 | 30.9 | 5.2 |
| BOMB | 14.7 | 26.6 | 11.6 |
| LOCATION | 62.0 | 92.7 | 29.8 |

The largest ties left move less: LOCATION 3815 3,131 to 1,490 pixels and 3830 2,603 to 2,470; LAND 415 1,867 to 1,858 and 416 2,096 to 2,075, so the change barely moves LAND's terrain-against-prop tie; 145 of the 152 pixels #904 left at LAND 416 (on mesa-dist-win) went with the outline clip band, so those 145 were outline lines reaching outside it, not a tie, and the other 7 are not attributed ([`lavapipe-line-clip.md`](lavapipe-line-clip.md) section 2).
At LOCATION 3815, 3824, 3828 and 3830 on `main` `b9441a06`, nearly all of the pixels the canonical lavapipe and the RTX 4070 drew differently (325 of 335, 572 of 584, 490 of 513, 560 of 575) were the castle's green strip (index 136) on one against its moat (193) on the other: two flat props 75 m up, in one plane, whose order the depth compare settled.
Since #966 the strip is drawn as a decal of the moat, as `PLAYONE` paints it; those ticks differ by 11, 12, 23 and 15 pixels, none of them that pair, and LOCATION 3812 to 3968 by 12.64 a tick against 132.08, its worst tick 39 against 584 ([`world-scene-ground-pass.md`](../../playone-exe/world-scene-ground-pass.md) section 6.9).
_Source: [A flat prop lying on an earlier flat prop is a decal of it](../../../work/2026-11/966_moat-walk-order/journal.md#2026-11-22-a-flat-prop-lying-on-an-earlier-flat-prop-is-a-decal-of-it)._
In `Depth32Float`, on the four films tallied (BALLOON, BOMB, LAND, TRAINTNL), most of the extra pixels were lavapipe's own plane moving, between polygons of one layer (on BALLOON the balloon's actor layer, 14.8 to 40.1 pixels per tick), and at 13 sampled ticks no decal bias constant from 0 to 1,024 or slope from 2 to 8 changed that by more than 7 pixels a tick.
`[Supported Inference]`: rounding the interpolated depth to a 24-bit step absorbs the small differences between the two rasterizers' depth interpolation that f32 keeps, so coplanar ties resolve by the compare function alike on both.
GPU parity moves inside every guard (no film down by 0.002, no frame by 0.005).
`[Bounded Observation]`, 2026-11-22, the canonical lavapipe (Ubuntu `mesa-vulkan-drivers` 25.2.8 under WSL 2) against the RTX 4070, on `main` `44a3bf31` (0.1 m near plane, outline clip band) and that tree with `Depth32Float`: the mean per tick rose on every film, CTRY 3.09 to 9.55, INTRO 2.22 to 5.73, LAND 5.23 to 27.36, BALLOON 4.12 to 46.23, TRAINTNL 3.66 to 29.16, BOMB 8.40 to 27.62, LOCATION 8.59 to 80.23, and LOCATION's ticks over 500 pixels from 3 to 156.
_Source: [Depth32Float again](../../../work/2026-11/637_reversed-z/journal.md#2026-11-22-depth32float-again-after-the-01-m-near-plane-and-the-outline-clip-band); [Reversed depth in Depth24Plus over every tick](../../../work/2026-11/637_reversed-z/journal.md#2026-11-20-reversed-depth-in-depth24plus-over-every-tick-both-backends); [on main after #690](../../../work/2026-11/637_reversed-z/journal.md#2026-11-20-the-committed-code-on-main-after-690-both-backends); [in Depth32Float](../../../work/2026-11/637_reversed-z/journal.md#2026-11-20-reversed-depth-in-depth32float-over-every-tick-both-backends); [bias or format at 13 ticks](../../../work/2026-11/637_reversed-z/journal.md#2026-11-20-bias-or-format-at-13-ticks)._

**Eye-relative transforms (#636).**
`[Bounded Observation]`, 2026-11-16, mesa-dist-win 25.2.8 against the RTX 4070, on `origin/main` `3a7afb76` before and that tree plus the change after.
Each draw's matrix is now `translate(-eye) * model`, rounded to f32 once on the CPU, and the camera uniform carries the view's rotation and projection only (`camera/controller.rs` `eye_relative_matrix`), so the only world-scale arithmetic left in the vertex stage is a world vertex's `position - eye`, which its identity rotation rounds once in any evaluation order.
Mean index-plane pixels differing per tick, GPU against lavapipe, over every tick of each film:

| Film | Ticks | Before | After |
|---|---|---|---|
| CTRY | 1,320 | 22.64 | 12.31 |
| INTRO | 3,807 | 29.33 | 14.19 |
| LAND | 1,123 | 119.24 | 42.43 |
| BALLOON | 1,179 | 40.97 | 18.58 |
| TRAINTNL | 1,222 | 62.46 | 21.22 |
| BOMB | 3,719 | 98.61 | 15.81 |
| LOCATION | 8,251 | 147.44 | 62.85 |

The four near-coplanar ties below go (all differing pixels per tick, before and after): LAND 227 3,290 to 17, BOMB 1910 583 to 1, LOCATION 2599 5,638 to 14 and 2859 5,736 to 5.
The before column's BALLOON figure is lower than the 43.5 measured on `52d84e6`, presumably because #595's perspective copy came between the two trees (not measured); the other six match `52d84e6`'s.
The largest per-tick differences left are not those ties: LOCATION 3815 (3,130 pixels, 3,088 of them index 193 on the GPU against 136 on lavapipe, both in the prop layer; before, 2,701, the same two indices the other way round), LAND 415 (2,084, 1,854 of them the GPU's terrain at 195 against lavapipe's prop at 13, the same pair on as many pixels as before) and BALLOON 145 (1,091, the Gouraud polygon one index off, candidate (d); candidate (e) was measured on `3a7afb76`, before this change, and the two together were not measured on lavapipe).

The change moves the GPU's own render: where the stadium's infield (a world prop, index 169) lies over the plaza prop `0x064A` (index 14) at LOCATION 2586 to 2872, the GPU before drew the infield over most of the stadium with the ground breaking through on its far side, and now draws the ground over nearly all of it at the ticks #636 measured (2586, 2599, 2840, 2859, 2862), as lavapipe did before at 2586, 2840 and 2859 (at 2599 the GPU drew the ground before too, and lavapipe the infield); the capture shows the whole infield, as PLAYONE paints it.
The plaza, snapped onto the ground plane, is drawn by the ground pipeline, which writes depth, and the infield, a base polygon 7.8125 mm below it in our world IR, must pass `Less` (standard depth) against it, so an exact depth test draws the plaza ([`world-scene-ground-pass.md`](../../playone-exe/world-scene-ground-pass.md) section 6.8; #651).
Since 2026-11-20 the ground pass takes the infield too and paints it over the plaza, as the capture shows (measured on the GPU; same section).
The infield won before #636 by the f32 vertex-stage error, not by depth precision (`[Supported Inference]`: a 7.8125 mm offset seen from about 85 m (near plane 0.5 m) is a depth gap of at most `0.5 / 85² × 0.0078125 = 5.4e-7`, while #595 read 3.2e-6 and 2.9e-6, of opposite sign, near depth 0.994; so the f32 vertex-stage error that #636 removed flipped it, not depth precision).
Those frames fall by up to 0.053 in SSIM, and LOCATION's mean by 0.0005 (scores in the journal entry).
Of the 24 frames on the seven films that fall by more than 0.005, 14 are this tie, 3 the LOCATION 3815 prop tie, 3 a prop against the terrain at LOCATION 5710 to 5809, on which the two backends now differ by 1 to 5 pixels, and 4 are small scattered changes (LOCATION 3719 and 4236, BOMB 2113 and 3433) not attributed further.
_Source: [Eye-relative transforms on both backends](../../../work/2026-11/636_eye-relative-transforms/journal.md#2026-11-16-eye-relative-transforms-on-both-backends)._

* **A Gouraud polygon the clipper breaks** (BALLOON 145; `[Bounded Observation]`, 2026-11-16, `3a7afb76`, with (e) on `ba40ea63`): a local sentinel build marks 4,044 clipper-broken pixels of a Gouraud (`GVPOLY`) polygon on lavapipe, where the GPU draws a 169-171 gradient (170 on 3,784, 169 on 147, 171 on 113).
  The guard alone drew a flat 168; (d) drew 1,090 of the 4,044 one index below the GPU; (e) draws all 4,044 as the GPU does, and the frame's differing pixels fall from 1,097 to 7.
  Before against after (e), the lavapipe stores (`mise run parity-residue`) differ only on BALLOON: 1,090 pixels at tick 145, all inside the 4,044, and 2 at tick 143 (lavapipe's 49 becomes the GPU's 50, not traced to a broken polygon); BALLOON's mean falls from 41.0 to 40.0, and `mise run judge --track evidence` moves no scored frame on either backend.
  _Source: [The screen-linear ratio at BALLOON 145](../../../work/2026-11/distill-lavapipe/journal.md#2026-11-16-the-screen-linear-ratio-at-balloon-145-before-and-after)._
* **A near-coplanar polygon won the depth test** before #636, which cuts each to 17 pixels or fewer (LAND 227, BOMB 1910, LOCATION 2599 and 2859; `[Bounded Observation]`, 2026-11-16, `03356d6e` with an uncommitted diagnostic writing each fragment's pipeline, provoking `vertex_index` and depth).
  The two backends drew different polygons there: at each residue pixel where both were read alone (all but 16 of LAND's 3,222), the GPU put the polygon it shows in front by 6e-8 to 4.5e-4, and lavapipe put it level or behind.
  Three are ground against a world prop, where the ground pipeline compares `Always` and writes depth, so the prop's `Less` test (standard depth) decides; at BOMB 1910 an actor's decal fails `LessEqual` against its own base polygon on lavapipe.
  The clipper broke the ground polygons at LAND 227 and LOCATION 2859 (inferred from the NaN, by [`lavapipe.md`](lavapipe.md) section 2's mechanism: `shade` reads non-finite on 2,686 of LAND's 3,222 pixels and on LOCATION 2859's ground), and LAND 227's is flat in effect, so it is not a Gouraud polygon drawn flat.
  _Source: [Which polygon each backend draws](../../../work/2026-11/distill-lavapipe/journal.md#2026-11-16-which-polygon-each-backend-draws-at-the-four-residue-ticks)._
* **Same-layer swaps have at most 4 interior pixels per pair** since #636 and #637 (`[Bounded Observation]`, 2026-11-24, `main` `56f26269`, the RTX 4070 against the canonical lavapipe): BOMB 1910 draws identical index planes on both, and over all 20,621 ticks of the seven films, of 67,645 (tick, index pair) entries the two backends swap within one layer, two have interior pixels (all four neighbours in the same pair): LOCATION 3947 (4 of 17) and 3836 (2 of 19).
  Before #636, against mesa-dist-win 25.2.8 (a different lavapipe build), BOMB 1910's decal was a 506-pixel patch on lavapipe (`03356d6e`).
  A decal draws in its base's layer (its shape's draw, or the prop layer for #966's flat prop on a flat prop), and #638 keeps the `[I5]` bias (`constant: 2, slope_scale: 2.0`) for backend agreement on the tested films.
  The two LOCATION swaps were not attributed to geometry.
  This comparison cannot detect a loss shared by both backends or measure the interior of a strip too thin to have any.
  _Source: [BOMB 1910 and every film after #636 and #637](../../../work/2026-11/638_decal-depth-bias/journal.md#2026-11-24-bomb-1910-and-every-film-after-636-and-637-both-backends)._

The vertex stage already differed (`[Supported Inference]`, on `03356d6e`, before #636 changed the transform): by its provoking vertex's clip-space z bits, z differs in 133 of 306 polygons both backends draw at LAND 227 (by up to 2,048 ulp), 89 of 313 at BOMB 1910 (16,384 ulp) and 67 of 231 at LOCATION 2859 (128 ulp), and polygons whose pixels stay off the viewport's edge differ in depth too (a median of 986 D24 units at LAND 227, 67 to 74 at LOCATION), so clipping is not the only source of the depth differences.
The samples are small (7 to 16 polygons reaching the edge per tick), and at BOMB 1910 the polygons reaching the edge differ more (median 1,034 over 10, against 33 over 2 off it); whether the clipper adds to a broken polygon's depth error is not separated, and why the two compilers round the transform differently is not shown.
Both backends take `X8_D24_UNORM_PACK32` for `Depth24Plus`.
_Source: [The vertex stage at the four residue ticks](../../../work/2026-11/distill-lavapipe/journal.md#2026-11-16-the-vertex-stage-at-the-four-residue-ticks)._

* **The hero's shadow at CTRY 422 is solid** (`[Bounded Observation]`, 2026-11-15, `crates` `52d84e6`) on the GPU, 25.2.8 and 26.2.6 alike (1,342, 1,343 and 1,346 index-0 pixels in actor layer 16; the lavapipe frames differ from the GPU's by 25 and 23 pixels in all).
  The patches of the 2026-11-07 picture on `72028d1` do not recur on this tree; which of the 53 `crates/` commits since removed them is not bisected (#495, the ordered decal pass with depth bias, is one candidate).
  _Source: [Lavapipe beside the GPU on one crates tree](../../../work/2026-11/265_lavapipe-parity/journal.md#2026-11-15-lavapipe-beside-the-gpu-on-one-crates-tree)._

A near-zero but finite divisor would give a Gouraud polygon a wrong but finite weight that the guard cannot catch; the sentinel found no `shade` below -0.5 or above 255.5 on lavapipe at any tick rendered, and no case is known.
_Source: [Lavapipe beside the GPU on one crates tree](../../../work/2026-11/265_lavapipe-parity/journal.md#2026-11-15-lavapipe-beside-the-gpu-on-one-crates-tree)._

## Ruled out

* **The GPU polygon's shade at BOMB 1910 and LOCATION 2599 and 2859**: all-flat polygons still differ there (above); [journal](../../../work/2026-11/265_lavapipe-parity/journal.md#2026-11-15-lavapipe-beside-the-gpu-on-one-crates-tree).
* **LAND 227 as a Gouraud polygon drawn flat**: lavapipe draws a flat ground polygon over the GPU's prop there (above); [journal](../../../work/2026-11/595_lavapipe-residues/journal.md#2026-11-16-which-polygon-each-backend-draws-at-the-four-residue-ticks).
* **A different depth format on the two backends**: both take `X8_D24_UNORM_PACK32` for `Depth24Plus` (above); [journal](../../../work/2026-11/595_lavapipe-residues/journal.md#2026-11-16-which-polygon-each-backend-draws-at-the-four-residue-ticks).
* **The clipper as the sole cause of the depth residues** (mesa-dist-win 25.2.8): polygons the side planes do not clip differ in depth too, and provoking vertices differ out of the vertex stage (above); [journal](../../../work/2026-11/595_lavapipe-residues/journal.md#2026-11-16-which-polygon-each-backend-draws-at-the-four-residue-ticks).
* **Reversed, infinite depth in `Depth32Float`** (#637's proposal; mesa-dist-win 25.2.8): it raised the GPU-lavapipe residue on five of seven films, and the decal bias did not explain it; re-measured on the canonical lavapipe after #904 and #922, it raised it on all seven (above); [journal](../../../work/2026-11/637_reversed-z/journal.md#2026-11-20-reversed-depth-in-depth32float-over-every-tick-both-backends).
* **A decal bias constant of 4096 in place of 2** (#638's cheap option; `main` `56f26269`, both backends): it raised the GPU-lavapipe mean per tick on every film (LAND 5.22 to 73.37, LOCATION 6.29 to 66.37); constants between were not run over whole films, and `[Supported Inference]` the cause is that in reversed, infinite depth a fixed number of steps spans more eye distance the farther the polygon; [journal](../../../work/2026-11/638_decal-depth-bias/journal.md#2026-11-24-bomb-1910-and-every-film-after-636-and-637-both-backends).

## Open questions

1. Narrowed by #636 (this note): taking the eye's translation out of the f32 transform removes the ties at the four residue ticks (17 pixels or fewer left at each) and cuts the per-tick difference by 46% to 84%, so the cancellation drove them; the mechanism inside each compiler is not shown.
   Still open: which compiler step rounds the transform differently (fused multiply-adds in one compiler and not the other is one candidate), and whether the ties that remain (LAND 415; 145 of LAND 416's 152 remaining pixels went with the outline clip band and its last 7 are not attributed, [`lavapipe-line-clip.md`](lavapipe-line-clip.md)) are polygons in one plane: reversed depth (#637, this note) removed under 6% of LAND 415's and 416's differing pixels (1,867 to 1,858, 2,096 to 2,075), but against `main` it changed the projection (clip z the constant `near`), the compare directions, the bias sign and where the 24-bit depth steps fall in distance together, in the same `Depth24Plus` format, so it does not show how much of each tie the projection's rounding makes; the stadium's infield at LOCATION 2586 to 2872 was neither: it lay 7.8125 mm below the plaza it tied, and the ground pass now paints it in walk order ([`world-scene-ground-pass.md`](../../playone-exe/world-scene-ground-pass.md) section 6.8).
2. Whether a broken polygon's depth moves more than the vertex-stage difference explains (LOCATION 2859, this note).
   Not filed upstream either: a report to Mesa would cite `t_nopersp`'s zero divisor ([`lavapipe.md`](lavapipe.md) section 2).
