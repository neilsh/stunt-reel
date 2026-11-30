---
summary: "Mesa's clipper can make the shade varying NaN; with the guard, local lavapipe scores within 0.002 of the GPU on all seven films. Eye-relative transforms, which take the eye's translation off each draw's matrix on the CPU, cut the per-tick difference by 46% to 84% on each film and shrink the four near-coplanar depth-tie residues to 17 pixels or fewer each; other ties remain. Reversed, infinite depth in `Depth24Plus` lowers it again on every film (LOCATION 62.0 to 29.8 pixels per tick); in `Depth32Float` it rose on five, and on all seven when re-measured after #904 and #922. Since #636 and #637 each same-layer index pair the GPU and the canonical lavapipe swap has at most 4 interior pixels on any tick of the seven films, so the decal bias stays for backend agreement (#638). Drawing LOCATION's castle green strip as a decal of its moat (#966) removed the strip-against-moat tie at LOCATION 3815 to 3830; the worst tick over 3812 to 3968 fell from 584 to 39 differing pixels. The screen-linear ratio `shade·w / w` makes the Gouraud polygons the clipper breaks draw the GPU's gradient (BALLOON 145 on `3a7afb76`: all 4,044 broken pixels match the GPU, 1,097 differing pixels in the frame become 7). Ubuntu 24.04's `mesa-vulkan-drivers` `25.2.8-0ubuntu0.24.04.5` drew the same index planes on an AMD Ryzen under WSL 2 as on a cloud container's Intel Xeon, on all 20,621 ticks of one tree; mesa-dist-win 25.2.8 differs from it by at most 33 pixels a tick. On `crates` `d897adcc` mesa-dist-win 26.2.6 differs from the canonical lavapipe on 118 to 1,407 ticks a film, by at most 359 pixels on a tick, and scores within 0.0000125 of it on every film at the seven decimals printed; most of the pixels 25.2.8 and 26.2.6 draw differently are single edge pixels. Render time is in its own note."
---
# Parity: Rendering on Lavapipe

* **Scope**: how Mesa's software Vulkan driver, lavapipe, renders our frames differently from a GPU, and what the renderer does about it; what still differs after the fix is in [`lavapipe-depth-ties.md`](lavapipe-depth-ties.md), the builds against each other in [`lavapipe-builds.md`](lavapipe-builds.md), and how long a lavapipe render takes is in [`lavapipe-render-time.md`](lavapipe-render-time.md).
  Cloud sessions ([ADR 0039](../../docs/adr/0039-cloud-sessions-fetch-pinned-game-archives.md)) and CI ([ADR 0006](../../docs/adr/0006-ci-renders-on-lavapipe.md)) both render on it.
  The findings name the Mesa build they come from; three builds were measured: Ubuntu's `mesa-vulkan-drivers` 25.2.8 (`llvmpipe (LLVM 20.1.2, 256 bits)`, cloud, and since § 6 local-windows under WSL), and mesa-dist-win 25.2.8 (`llvmpipe (LLVM 21.1.7, 256 bits)`) and 26.2.6 (`llvmpipe (LLVM 23.1.4, 256 bits)`) on the RTX 4070 laptop, set up by [`render-on-lavapipe.md`](../../docs/howto/render-on-lavapipe.md).
* **Sources**: Mesa source (`src/gallium/auxiliary/draw/draw_pipe_clip.c` at `mesa-25.2.8`, `mesa-26.2.6` and `main`; `src/gallium/drivers/llvmpipe/lp_context.c`), parity runs logged in [`log.md`](../../work/2026-10/parity-log/log.md) on 2026-11-07 and 2026-11-15, the #265 journal, #635's parity and residue runs of 2026-11-16, #637's of 2026-11-20, and #649's of 2026-11-24.
* **Evidence tier**: stated at the start of each section.

## 1. Near ground polygons drew palette index 0

`[Bounded Observation]`, 2026-11-07, on `9f04164`, Ubuntu's Mesa 25.2.8; fixed by a guard in `fragment_index`.
Rendered on lavapipe (a cloud session with no GPU; CI's adapter too, [ADR 0006](../../docs/adr/0006-ci-renders-on-lavapipe.md)), CTRY and INTRO scored 0.6446 and 0.6040 against the GPU rows' 0.8725 and 0.8273, with IoU identical.
The loss was in the props class: in 52 of 114 CTRY and 69 of 209 INTRO scored frames, large ground decals close to the eye (the field under the hero at CTRY 389-444, the sand at INTRO 1295-1506 and 2632-2786) drew palette index 0 over their whole area, while the same props far away drew their own index (CTRY 1257).
`fragment_index` in `mode13h.wgsl` rounds the `@interpolate(linear) shade` varying, and that varying arrived as NaN, which `u32(clamp(floor(NaN + 0.5), 0, 255))` turns into 0.
Ruled out at CTRY 422: the actor shadow draw (black with it off) and the decal depth bias (black with slope 0); also ruled out: crossing the near plane as the reason here (section 2).
`fragment_index` now falls back to the flat `palette_index` when `shade` is not finite (candidate (c), section 3; since #595 it first tries a `perspective` copy of `shade`, candidate (d), and since #635 the ratio `shade·w / w`, candidate (e)), and the GPU test `a_ground_polygon_under_a_low_eye_keeps_its_index` fails on lavapipe without it (25,866 of 51,840 ground pixels at index 0).
Capture, then lavapipe on `9f04164`, then with the guard on `72028d1`: [`ctry-422-lavapipe-nan-shade.png`](../../work/2026-11/lavapipe-nan-shade/images/ctry-422-lavapipe-nan-shade.png), [`intro-1495-lavapipe-nan-shade.png`](../../work/2026-11/lavapipe-nan-shade/images/intro-1495-lavapipe-nan-shade.png) ([`log.md`](../../work/2026-10/parity-log/log.md), 2026-11-07).

## 2. Mechanism: the clipper's screen-space weight is 0/0

`[Supported Inference]`: Mesa source read, its clipper replayed on the frame's own triangles, and a live NaN trap agree; no trap inside Mesa itself.
Mesa 25.2.8 (Ubuntu `25.2.8-0ubuntu0.24.04.4`) llvmpipe, under lavapipe, clips in software through the gallium `draw` module and turns the guard band off (`lp_context.c` line 339), so a triangle is clipped against x = w, x = -w, y = w, y = -w, then the half-z near plane, in that order (`draw_pipe_clip.c` `do_clip_tri`).
For each new vertex, `interp()` (`draw_pipe_clip.c` lines 183-209) interpolates perspective attributes with the 3D weight `t`, but `noperspective` ones with a screen-space weight `t_nopersp = (dst_x/dst_w - out_x/out_w) / (in_x/in_w - out_x/out_w)`.
It picks the axis by testing the clip-space x of the endpoints for inequality, then divides by their screen-space difference.
An edge that an earlier pass left lying on a side plane x = ±w has both endpoints at screen x ±1, so the divisor is 0.
If that edge reaches behind the eye, the opposite x plane cuts it at w = 0, x = 0, and `dst_x/dst_w` is 0/0.
Either way `t_nopersp` is not finite, and `LINTERP(t, a, a) = a + t * 0` is NaN even for an attribute that is the same at every vertex.
The near-plane pass then interpolates from that vertex, and the post-clip polygon is emitted as a fan from its first vertex, so every fan triangle carries a NaN vertex and the polygon's whole visible area reads NaN.
That is the case observed here, a large ground polygon under a low camera, but not the only one: the divisor is 0 for any edge whose endpoints share a screen x while their clip-space x differ, so the near plane alone can produce it, for example on the edge from (1, -1, -1, 2) to (2, 1, 1, 4) (screen x 0.5 at both ends and at the cut; review on #264).
The guard catches every non-finite `shade`, whichever edge produced it.
A GPU clips only near and far, with a guard band for x and y.
Evidence: (1) a temporary sentinel in `fragment_index` (NaN 250, infinity 251, out of range 252/253, more than 0.5 from `palette_index` 254) marked every layer-3 sample in rows 120-184 at CTRY 422 (10,134) and 400 (9,791) as NaN, and none at 1257.
(2) A float32 port of `do_clip_tri`/`interp` run on the 2,203 world-prop triangles within 1,500 m of the eye, with the tick's dumped `view_proj`: 184 need clipping and 62 of them cross the near plane, yet exactly one gives NaN.
That one is the index-196 triangle of the 128 m field tile under the eye (x 3200-3328, z 2432-2560).
Its first NaN comes where an edge on x = w (both endpoints at screen x 1.0) is cut by the opposite x plane at w = 0, and its clipped quad has 2 NaN vertices.
The other 61 near-crossing triangles stay finite, so the near-plane clip alone is not the cause in this frame.
Related upstream history: Mesa bug 98851 (2016, `noperspective` attributes wrongly interpolated after clipping) concerns the same `t_nopersp` code; no report of this zero divisor was found.

The same fault shows on both mesa-dist-win builds, and upstream has not changed the code (`[Bounded Observation]`, 2026-11-15, `crates` `52d84e6`).
With the guard removed, CTRY 400 draws 41,933 index-0 pixels on 25.2.8 and 41,934 on 26.2.6 (none on the GPU), and LOCATION 3994 44,580 and 44,427.
A sentinel build (non-finite `shade` 250, below -0.5 251, above 255.5 252) draws 250 on those pixels, all but the at most five per tick that differ from the GPU with the guard on too, and draws no 251 or 252, on either build, at CTRY 400 and 422 and LOCATION 3994, 4005, 4445 and 4467.
Which polygons it hits moves with the build: at CTRY 422 it draws index 0 on 43,117 pixels on 25.2.8 and 410 on 26.2.6, at LOCATION 4467 on 41,057 and 100.
`interp()` reads the same in `mesa-26.2.6` as in `mesa-25.2.8`; the one difference in `draw_pipe_clip.c` between the two tags is a `SWAP` macro in `do_clip_tri` (`8a1a4103`, 2025-07-23), which is also the file's last commit on `main` as read on 2026-11-15.
_Source: [Lavapipe beside the GPU on one crates tree](../../work/2026-11/265_lavapipe-parity/journal.md#2026-11-15-lavapipe-beside-the-gpu-on-one-crates-tree)._

A standalone Vulkan repro with no Stunt Reel code shows both mechanisms (`[Bounded Observation]`, 2026-11-16): a `noperspective` varying that is 1.0 at every vertex reads NaN on every covered pixel on mesa-dist-win 25.2.8 and 26.2.6 (1,077 pixels for an edge left on x = w and cut at w = 0, 442 for an edge of constant screen x that only the near plane cuts), and 1.0 on the RTX 4070; its upstream issue is drafted, not filed.
_Source: [the repro, its replay and the issue draft](../../work/2026-11/lavapipe-clip-nan/README.md)._ It reads the same on a Linux package, Ubuntu 26.04.1's `mesa-vulkan-drivers` 26.0.8-1ubuntu0.3 (`llvmpipe (LLVM 21.1.8, 256 bits)`) under WSL 2: 1,077 and 442 NaN pixels and no NaN in the control (`[Bounded Observation]`, 2026-11-16, `3a7afb76`). _Source: [the repro on Ubuntu 26.04's Mesa 26.0.8](../../work/2026-11/642_wsl-clip-nan/journal.md#2026-11-16-the-repro-on-ubuntu-2604s-mesa-2608-and-why-no-patched-mesa-build)._
The draft's suggested `interp()` change (choose the axis by the screen-space difference, and keep the 3D `t` when no axis gives a finite weight) stops it on this repro (`[Bounded Observation]`, 2026-11-18, `91ad1d3`): lavapipe built from `mesa-25.2.8` with LLVM 20.1.2 drew 1,077 and 442 NaN pixels unpatched, as Ubuntu 24.04's package did, and 1.0 on every covered pixel with the change; the repro's varying is the same at every vertex, so values of one that varies were not checked.
_Source: [stock and patched lavapipe builds](../../work/2026-11/702_mesa-interp-fix-build/journal.md#2026-11-18-stock-and-patched-lavapipe-builds-of-mesa-2528)._

## 3. The fix: a guard, then the screen-linear ratio

`[Bounded Observation]` on lavapipe (the guard on Ubuntu's Mesa 25.2.8, (d) and (e) on mesa-dist-win 25.2.8) and the RTX 4070, each step as dated in its source.
`vs_main` outputs `shade * w` and `w` beside `shade`, where `w` is the final `clip_position.w` after `widen_line`, both `@interpolate(perspective)`.
`fragment_index` rounds `@interpolate(linear) shade`; where that is not finite (exponent bits all set) it rounds `shade_w / w`, and falls back to the flat `palette_index` only when that ratio is not finite either.
It came in three steps, each adopted on top of the last: the guard to `palette_index` (candidate (c), 2026-11-07), a `perspective` copy of `shade` (candidate (d), #595), and the ratio in place of that copy (candidate (e), #635).
_Source: [Candidate fixes for the NaN shade](../../work/2026-11/distill-lavapipe/journal.md#2026-11-07-candidate-fixes-for-the-nan-shade), [A perspective copy of the shade](../../work/2026-11/distill-lavapipe/journal.md#2026-11-16-a-perspective-copy-of-the-shade), [The screen-linear ratio at BALLOON 145](../../work/2026-11/distill-lavapipe/journal.md#2026-11-16-the-screen-linear-ratio-at-balloon-145-before-and-after)._

* **What the guard did.**
  On `b0c90c2` and `9f04164` (identical renderer), lavapipe's `mean_ssim_scored` for CTRY / INTRO went from 0.6446 / 0.6040 to 0.8722 / 0.8281 and index agreement from 0.663 / 0.612 to 0.8893 / 0.8289, IoU 0.9897 / 0.9856 throughout.
  On lavapipe it drew a Gouraud polygon the clipper broke in its provoking vertex's index instead of its gradient (BALLOON 145, [`lavapipe-depth-ties.md`](lavapipe-depth-ties.md)).
  _Source: [Candidate fixes for the NaN shade](../../work/2026-11/distill-lavapipe/journal.md#2026-11-07-candidate-fixes-for-the-nan-shade)._
* **Why the ratio.**
  `interp()` gives a perspective attribute the 3D weight `t` (section 2), so a Gouraud polygon the clipper breaks keeps a gradient.
  The perspective-correct interpolation of `a·w` divided by that of `w` is the screen-space linear interpolation of `a`, the same screen-space-linear rule as the GPU's `linear` varying and PLAYONE's filler ([`terrain-shade.md`](../playone-exe/terrain-shade.md) section 6, which interpolates in 8.8 fixed point, not f32); (d)'s copy was the perspective interpolation of `a`, which differs from it wherever `w` varies across the polygon.
  It is exact at a vertex the clipper makes (`[Supported Inference]`, from the `interp()` reading of section 2, not measured at the vertex): `interp()` gives a perspective attribute the finite 3D weight `t`, so at a cut along an edge the two varyings are `(1-t)·a0·w0 + t·a1·w1` and `(1-t)·w0 + t·w1`, whose ratio is the screen-space lerp of `a` at that point, and `w` is positive after the near-plane clip.
  The ratio is computed in f32, so a pixel whose value sits on a `.5` rounding boundary can still round either way against the GPU's; all 4,044 of BALLOON 145's pixels round as the GPU's, which does not show that none sat on a boundary.
  _Source: [The screen-linear ratio at BALLOON 145](../../work/2026-11/distill-lavapipe/journal.md#2026-11-16-the-screen-linear-ratio-at-balloon-145-before-and-after)._
* **What it costs.**
  Shader-only.
  The guard leaves the RTX 4070's index planes byte-identical (section 4).
  With (d), and again with (e), the RTX 4070's `frames.zst`, `layers.zst` and `palettes.zst` are byte-identical to `origin/main`'s over every reference film's captured ticks, (e) last against `e6fb29ce`'s after #650's eye-relative transforms (21 of 21 files), because a GPU's `linear` varying is finite and the fallback is not read on the captured ticks.
  Lavapipe's `mean_ssim_scored` and `mean_iou_scored` are the same with and without (d), and with and without (e) (to the tables' seven decimals, `ba40ea63` against `3a7afb76`), on all seven films: BALLOON 145, where they act, is rendered but not scored.
  _Source: [A perspective copy of the shade](../../work/2026-11/distill-lavapipe/journal.md#2026-11-16-a-perspective-copy-of-the-shade), [The screen-linear ratio at BALLOON 145](../../work/2026-11/distill-lavapipe/journal.md#2026-11-16-the-screen-linear-ratio-at-balloon-145-before-and-after)._
* **Tests.**
  The GPU test `a_ground_polygon_under_a_low_eye_keeps_its_index` fails on lavapipe without the guard (section 1), and `a_gouraud_ground_polygon_under_a_low_eye_keeps_its_gradient` draws a single index on lavapipe without (d)'s fallback.
  Since #1064 the second allows one index, not zero, on lavapipe (`[Bounded Observation]`, 2026-11-26, `crates` `2c5a4012` up to the test's comment, mesa-dist-win 25.2.8 on Windows, an uncommitted instrumented copy of the test): with the vertex slide on, 3,167 of its 47,040 pixels round one index off the screen-linear model, and none with the slide disabled.
  The cause is not isolated (`[Hypothesis]`: the slide changes the front corners' depths and the clipper's fallback then bends the gradient); the slide-disabled run shows the difference needs the slide, not that the clipper makes it, and section 3's ratio is exact at a vertex the clipper makes, which the hypothesis does not fit and this note does not resolve.
  _Source: [A perspective copy of the shade](../../work/2026-11/distill-lavapipe/journal.md#2026-11-16-a-perspective-copy-of-the-shade), [One index of difference in the Gouraud ground test on lavapipe](../../work/2026-11/1103_gouraud-test-allowance/journal.md#2026-11-26-one-index-of-difference-in-the-gouraud-ground-test-on-lavapipe)._

## 4. Lavapipe beside the GPU on one `crates` tree

`[Bounded Observation]`, 2026-11-15, all seven reference films, `crates` tree `52d84e6` (the `--software-only` branch, whose index planes on the GPU match `origin/main`'s tree `e1f9af7` on every tick), RTX 4070 laptop and mesa-dist-win 25.2.8 on the same machine; the cloud rows are #455's `expected.lavapipe` in [`references.toml`](references.toml), on `e1f9af7`.

**The guard leaves the RTX 4070's index planes byte-identical (20,621 ticks).**
With the guard removed, the GPU renders every tick of all seven films with the same index plane (sha256 of each 64,000-byte plane: 0 of 20,621 ticks differ).
A sentinel build draws no non-finite, negative or over-255 `shade` on the GPU at the eleven ticks of section 2 and of [`lavapipe-depth-ties.md`](lavapipe-depth-ties.md).

**Lavapipe rows match the GPU rows on all seven films**, within the 0.002 adoption margin, which is a policy bound and not a noise model ([`evidence-limits.md`](evidence-limits.md) section 3).
`mean_ssim_scored`, local lavapipe minus GPU: CTRY +0.0000212, INTRO -0.0004507, LAND +0.0004120, BALLOON -0.0006492, TRAINTNL -0.0002315, BOMB +0.0000422, LOCATION +0.0000457.
IoU agrees to 0.00002 or better on every film.

**Local and cloud lavapipe agree within 0.00004 but not identically**, on two LLVM versions and two `crates` trees: local minus cloud, CTRY +0.0000068, INTRO +0.0000006, LAND +0.0000001, BALLOON -0.0000370, TRAINTNL -0.0000002, BOMB +0.0000030, LOCATION +0.0000082; IoU within 0.00001.
No SSIM is identical at the tables' seven decimals.
By #265's criterion (every film within the 0.002 margin), rows from mesa-dist-win 25.2.8 matched the GPU rows on these seven films on this tree, and the cloud's Ubuntu 25.2.8 rows agree with them; this is not shown for CI's lavapipe, 26.2.6 was first measured whole on a later tree (section 7), and a change to Gouraud polygons or to depth order can score differently on lavapipe ([`lavapipe-depth-ties.md`](lavapipe-depth-ties.md)).
That is a check on one tree; how far lavapipe and the GPU differ on later trees is the class agreement, which the agreement batch measures pixel by pixel and pins, with the same 0.002 bound on each film's SSIM gap ([ADR 0055](../../docs/adr/0055-fidelity-pins-on-lavapipe-and-agreement-is-measured-apart.md)).
Because the adapter names differ (LLVM 21.1.7 against 20.1.2), `mise run parity` reports a local run against those rows as `not comparable: other adapter`, so local renders are not drift-checked against them.
The owner decided on 2026-11-16 that local runs do not repin the `lavapipe` class: `mise run parity-repin -- --class lavapipe` here regenerates `expected/lavapipe.toml` from a local run and swaps every film's adapter to LLVM 21.1.7, after which cloud and CI runs read `not comparable: other adapter` and lose their drift check; section 7 measures how far builds differ pixel by pixel.
_Source: [Lavapipe beside the GPU on one crates tree](../../work/2026-11/265_lavapipe-parity/journal.md#2026-11-15-lavapipe-beside-the-gpu-on-one-crates-tree)._

## 5. What still differs

What still differs once the guard and the ratio are in is in [`lavapipe-depth-ties.md`](lavapipe-depth-ties.md): eye-relative transforms (#636), reversed, infinite depth (#637), the four residue ticks, the same-layer swaps under the decal bias (#638) and the vertex stage.
Near-cut outline lines, which lavapipe drew as wedges until the line lists were clipped to a band around the view (#922), are in [`lavapipe-line-clip.md`](lavapipe-line-clip.md).
The rise in differing pixels since vertices were drawn on pixel centres (#1099) is in [`lavapipe-pixel-centres.md`](lavapipe-pixel-centres.md).

## 6. One build on two machines

Ubuntu 24.04's `mesa-vulkan-drivers` `25.2.8-0ubuntu0.24.04.5` drew the same index plane on every one of the 20,621 ticks on an AMD Ryzen under WSL 2 as on a Claude cloud container's Intel Xeon; the measurement is in [`lavapipe-builds.md`](lavapipe-builds.md#one-build-on-two-machines).

## 7. Three lavapipe builds on one tree

How far mesa-dist-win 25.2.8 and 26.2.6 differ from the canonical lavapipe, and from the GPU, tick by tick on `crates` `d897adcc`, is in [`lavapipe-builds.md`](lavapipe-builds.md#three-lavapipe-builds-on-one-tree).

## Ruled out

* **The actor shadow draw** (CTRY 422): with it off, the ground stays black.
* **The decal depth bias** (CTRY 422): with slope 0, the ground stays black.
* **Crossing the near plane as the cause in this frame**: 61 of 62 near-crossing triangles at CTRY 422 stay finite (section 2), though an edge of constant screen x can produce the NaN at the near plane alone.
* **`shade` `@interpolate(perspective)` everywhere (candidate (a))**: on lavapipe it scores as the guard does on CTRY and INTRO, but on a GPU a Gouraud (`GVPOLY`) polygon's index becomes perspective-correct instead of screen-linear, which departs from PLAYONE's filler, and its lavapipe stores differ from the guard's; [journal](../../work/2026-11/distill-lavapipe/journal.md#2026-11-07-candidate-fixes-for-the-nan-shade).
* **A flat `palette_index` unless the polygon is Gouraud (candidate (b))**: it needs a `SodVertex` flag (a seam-contract change), and Gouraud polygons stay exposed on lavapipe; with the guard it is byte-identical to the guard alone on lavapipe on CTRY and INTRO; [journal](../../work/2026-11/distill-lavapipe/journal.md#2026-11-07-candidate-fixes-for-the-nan-shade).
* **A flat `palette_index` everywhere** (a diagnostic): it drops `GVPOLY` interpolation (CTRY / INTRO 0.8721 / 0.8231 on lavapipe); [journal](../../work/2026-11/distill-lavapipe/journal.md#2026-11-07-candidate-fixes-for-the-nan-shade).
* **A `perspective` copy of `shade` for the clipper's polygons (candidate (d))**: its gradient was one index off the GPU's screen-linear one on 1,090 of BALLOON 145's 4,044 broken pixels; the ratio (e) replaced it; [journal](../../work/2026-11/distill-lavapipe/journal.md#2026-11-16-a-perspective-copy-of-the-shade).
* **A renderer change, #249's adapter choice included, as the cause of the lavapipe loss**: guarding the one NaN value leaves lavapipe less than the 0.002 adoption margin from the GPU at the same renderer ([`evidence-limits.md`](evidence-limits.md) section 3), too little for a renderer change to hide a 0.23 loss behind.
* **A LOCATION fault the guard misses** (mesa-dist-win 25.2.8): a first local LOCATION run scored 0.6344817 because its binary was a guard-removed build reused with `--no-build`, and rendered again with the guard it scores 0.8292054 (index agreement 0.8405, as the GPU's); [journal](../../work/2026-11/distill-lavapipe/journal.md#2026-11-15-a-first-local-location-run-on-a-guard-removed-binary).
* **A finite out-of-range `shade` on lavapipe, at the ticks rendered**: the sentinel drew no `shade` below -0.5 or above 255.5 at CTRY 400 and 422, LOCATION 3994, 4005, 4445 and 4467, BALLOON 145, LAND 227, BOMB 1910 or LOCATION 2599 and 2859, on 25.2.8, nor at the first six on 26.2.6 ([`lavapipe-depth-ties.md`](lavapipe-depth-ties.md)); [journal](../../work/2026-11/265_lavapipe-parity/journal.md#2026-11-15-lavapipe-beside-the-gpu-on-one-crates-tree).

* **An upstream fix by Mesa 26.2.6**: its clipper still makes the NaN, and `interp()` is unchanged through `main` (section 2); [journal](../../work/2026-11/265_lavapipe-parity/journal.md#2026-11-15-lavapipe-beside-the-gpu-on-one-crates-tree).
* Also ruled out, in [`lavapipe-depth-ties.md`](lavapipe-depth-ties.md#ruled-out) (depth formats, the clipper as the sole cause of the depth residues, the decal bias constant, the shade at the residue ticks) and [`lavapipe-builds.md`](lavapipe-builds.md#ruled-out) (the NaN path at the build differences, unpacking the canonical lavapipe on Debian 12).

## Open questions

1. Whether replacing `@interpolate(linear) shade` everywhere with the ratio `shade·w / w` (so no render relies on Mesa's `noperspective` path) flips GPU pixels at `.5` rounding boundaries: #635 proposed counting the differing index-plane pixels against `main` over the seven films and did not run it (it was the issue's optional experiment; section 3 (e) adopts the ratio only where `shade` is not finite).
