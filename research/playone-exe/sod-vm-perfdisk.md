---
summary: "The SOD VM's `OP_PERFDISK` disc: the instruction read, the pixels `0xD11D` fills, the sliced ops and the skips, the renderer's disc, the lens squeeze and the disc's pixels."
sidebar_label: "SOD VM PERFDISK disc"
---

# `PLAYONE.EXE`: SOD VM `OP_PERFDISK` Disc

Part of the SOD VM notes: [`sod-vm.md`](sod-vm.md#the-sod-vm-notes) lists them and states the binary and method.
The other model-frame generators are in [`sod-vm-generators.md`](sod-vm-generators.md#model-frame-the-other-generators).

## `OP_PERFDISK` and the Disc

**`OP_PERFDISK` read** (2026-11-12, [#392](https://github.com/neilsh/stunt-reel/issues/392); `[Established]` for the instruction sequences, static, from the unpacked image with `mise run re-tool -- disasm`; nothing observed live).
The entry `0xA040` reads `centre_reg, radius, axis_reg` at `0xA08E`.
It skips in shadow mode and when the centre's view depth is below `0x80` (signed).
It scales the radius as `(radius · work:0x8070) >> 16`, the normal's depth difference by `work:0x8108` shifted by `work:0x810C + 1`, and normalises the radius and centre to one shift (`0x9FD9`) and the normal to another (`0x9FAB`).
It forms products of the normal's components in 32-bit arithmetic and calls `0x0D11D` with a screen centre, two extents and two offsets (`si`, `di`) that shear the mirrored half.
`0xD11D` clips against `work:0x41C4`/`0x41C6`, returns carry set off screen, and builds a table of row spans with a stepped 32-bit decision variable (`0xD440`, `0xD4AF`), not a closed form; the flat filler `0x8010` fills them.

**The pixels `0xD11D` fills** ([#898](https://github.com/neilsh/stunt-reel/issues/898); `[Established]` for the instruction sequences, static, from the unpatched image with `mise run re-tool -- disasm`; nothing observed live).
`0xA08E` calls it (`0xA2B7`) with the centre pixel `x` in `AX` and `y` in `BX`, the vertical half-extent `H` in `DX`, the centre row's half-width `A` in `CX`, and a 16.16 shear in `SI:DI`.
`x` and `y` are `idiv` quotients plus the projection centre `work:0x41C8`/`0x41CA` (160, 92; `0xA235..0xA25E`), so each is the offset truncated toward that centre; `H` (`0xA27B`) and `A` (`0xA2A6`) are `idiv` quotients made positive, so truncated.
The table's row bounds are `y − H` and `y + H − 1` (`0xD1D3..0xD1EF`).
`0xD440` writes the centre row and the `H − 1` rows below it, each from `x + shear − w` to `x + shear + w` with `w` starting at `A` and stepped down by the decision variable, and `0xD249..0xD274` copies them, from the centre row down, to the rows from `y − 1` up, mirrored through the centre.
So a disc fills `2H` rows, symmetric about the boundary above row `y`, and its centre row `2A + 1` pixels, symmetric about pixel `x`'s centre, as the sun disc `0xCF39` does in rows.
The captures fit it where unoccluded: `INTRO` `0x7F04`'s hub is 19 × 18 at tick 1101 and 9 × 8 at 1244 and its tyre 27 × 26 at 1101, `BOMB`'s wheel 61 × 60 at tick 2058 (`[Bounded Observation]`: those discs, read off their flat colours).
_Source: [the disc's rows read out of `0xD11D`](../../work/2026-11/898_perfdisk-row-height/journal.md#2026-11-22-the-discs-rows-read-out-of-0xd11d-and-three-candidates-read-at-the-wheel-rows)._
`0xA05C`, the entry of `OP_PERFDISCSL` (`0x264`), runs the same builder `0xA08E` but stores the span table's start at `work:0x423E + n` for its fourth operand `n` instead of filling ([shadow mode](actor-shadow.md#2-shadow-mode-work0x806c)).
No branch tests the sign of a normal component.

**Perforation and the skips** (2026-11-17, [#479](https://github.com/neilsh/stunt-reel/issues/479); `[Established]` for the instruction sequences, static, the unpatched image read with `mise run re-tool -- disasm`; nothing observed live).

* **`OP_PERFDISK` never perforates.**
  `0xA040` calls `0xA08E` once and the flat gateway `0:8010` once, and reads or writes no span slot, so it fills one solid disc.
  A hole could only come from the sliced ops: a sliced builder such as `OP_PERFDISCSL` puts a span table in a slot, `0x291`, `0x29A`, `0x2A3` and `0x2AC` (`INTSL`, `SUBSL`, `ADDSL`, `DUPSL` by the opcode table; handlers `0xA4A6`, `0xA4C7`, `0xA4E0`, `0xA4FF`, which pass slots to `0xBCE0`, `0xBDC7`, `0xBDA5` and `0xBE7D`, not read) combine slots, and `0x288` (`0xA48F`) fills one through `0:8040`.
* **No model uses a sliced op** (`[Bounded Observation]`, 2,428 unique models: the data root's `corpus/` and the seven reference films' archives).
  No `trace_sod` walk steps on any of the 15 sliced opcodes (`0x240`..`0x2AC`, `0x345`, `0x3BA`, in [`sod-opcodes.md`](../formats/sod-opcodes.md)'s numbering).
  `sod-opcodes.md` numbers the patched build, and Patch #3 re-encoded no shape ([`patch3.md` § 4.1](patch3.md#41-the-patched-build-has-one-dispatch-slot-fewer), [#480](https://github.com/neilsh/stunt-reel/issues/480)), so the 15 are the sliced opcodes as the patched build numbers them.
  On the unpatched image `0x345` and `0x3BA` dispatch to `0xB13E` and `0xB0E9`, which fill flat (`call 0xB170; jb; call 0:8010`, and `call 0xCF39; call 0:8010`); the sliced handlers there, which store `[bx + 0x423E]`, are `0x34E` (`0xB14C`) and `0x3C3` (`0xB109`), nine above ([`patch3.md` § 4.1](patch3.md#41-the-patched-build-has-one-dispatch-slot-fewer)).
  Every `0x0264` word at an even offset lies inside an instruction a walk decodes.
  The 42 other sliced-opcode words that lie outside every decoded instruction all lie past the last word their shape's walk reaches.
  Only one of their 19 shapes has `BVGT`s (`PLANES.RES` `CESSNA 172`), and each of its three branches lands on an instruction the walk decodes.
  So no shape in this corpus draws a perforated disc.
  `vm.rs` has no handler for the sliced ops, and its census would list a shape that stopped on one.
* **The centre-depth skip.**
  `0xA08E` returns with carry, so nothing is filled, when the centre's view depth `z + work:0x8088` is below `0x80`, signed (`cmp bp,80h; jl` at `0xA09A`, so a negative depth is dropped too).
* **The eye-plane skip** (`0xA156`).
  With the radius `r`, the centre `(x, y, z)` and the normal `n` each shifted to a common scale, the builder forms `D = hi(z²) · hi(|n|²) − hi(nx² + ny²) · hi(r²)` (`0xA10A..0xA152`, `hi` the high word of a 32-bit product).
  It exits with carry through `0xA2BC` unless `D`'s high word is above 0, and that word is the divisor at `0xA235`, `0xA25A` and `0xA27B`.
  `[Supported Inference]` from the algebra: with exact products `D > 0` says the rim's least view depth, `z − r · √(nx² + ny²) / |n|`, is above 0, so a disc any part of which reaches the eye plane is dropped whole, where a clipper would draw the part in front.
  A zero normal (axis register equal to the centre register) gives `D = 0` and is dropped.
  `CTRY.ALL` shape `0x064A` has two such discs, and `vm.rs` drops them too, since `disc_polygons` returns nothing for a normal shorter than `1e-6`.
* **The second skip** (`0xA1AB`).
  It exits when the high word of a second 32-bit term (`work:0x4228`, built at `0xA185..0xA1A7` from the centre, `r²` and the normal) is 0.
  That word is the divisor at `0xA1FC` and `0xA2A6`, so the test at least guards those divisions; what the term measures was not worked out.

_Source: [sliced discs and the disc skips read](../../work/2026-11/479_perfdisk-sliced-streamer/journal.md#2026-11-17-sliced-discs-the-type-6-registers-and-the-disc-skips-read-statically)._

**How the renderer draws the disc** ([#392](https://github.com/neilsh/stunt-reel/issues/392), [#425](https://github.com/neilsh/stunt-reel/issues/425), [#690](https://github.com/neilsh/stunt-reel/issues/690)).
`vm.rs` draws it as a 64-gon of `radius` in register units, in the plane perpendicular to the raw register difference `regs[centre] − regs[axis]`, one face for each side, in the current colour; [the renderer's disc pixels](#the-renderers-disc-pixels) gives its outline (none) and its pixels.
`OP_SPHERE` shifts the radius product by 8 and divides by depth, while this handler shifts by 16 (`0xA0A2..0xA0A6`: `imul [0x8070]`, high word) and leaves the perspective to the conic it builds, so the two shifts do not by themselves say the disc is 256 times smaller; the width checks below (two `BOMB` ticks and four `INTRO` ticks) agree with the register-unit radius to about 2 px.
On `BOMB`'s wheel, from a render whose camera matches the capture's to 2 px, a 16-gon of that radius was 4 to 6 % narrow at tick 2058 (rows 172 and 184), and a 64-gon 1 to 2 px under the capture there and at tick 2070 (`[Bounded Observation]`: two ticks, one shape, widths read off the disc's flat colour, before [#898](https://github.com/neilsh/stunt-reel/issues/898)).
_Source: [the disc's scale against `BOMB`](../../work/2026-11/distill-sod-vm-generators/journal.md#2026-11-12-the-discs-scale-against-a-same-camera-bomb-capture)._
On a second upright shape, `INTRO.ALL` `0x7F04`'s triplane wheels (a tyre `OP_PERFDISK` of radius `0x0580` in colour `0x06` under a hub of radius `0x0400` in `0x15` or `0x17` on the `IFVIS` branches those frames draw, a lone disc of radius `0x0580` in `0x03` on the others; the normal along the axle), the widest rows were within 2 px of the capture's at 17.76° (ticks 1244, 2553) and 42.67° (1101, 2399), ours never the narrower (`[Bounded Observation]`, four ticks on the GPU, before [#898](https://github.com/neilsh/stunt-reel/issues/898)).
_Source: [`INTRO`'s triplane wheels](../../work/2026-11/distill-sod-vm-generators/journal.md#2026-11-20-intros-triplane-wheels-at-a-third-lens-and-the-squeezes-bound)._
The `work:0x8108` rescale of the normal's depth difference (`0xA0DB..0xA0E8`) is `dz · 0x8108 · 2^(0x810C+1) >> 16`; with the view matrix's two screen rows scaled by `0x8108` in Q15 and the depth row shifted right by `0x810C` ([`memory-map-vm.md`](memory-map-vm.md)), that makes the normal's three components share one scale, which `vm.rs` already has because it keeps the normal in the model frame, so no rescale is added (`[Supported Inference]`: read from the two sites, not verified live).
The centre's depth is not rescaled: that is the lens squeeze below.
Of the skips, `vm.rs` reproduces the zero normal, and the renderer skips `FLAG_DISC` vertices during actor shadow draws (`model.layer.y != 0`, reproducing `0xA045`), adopted evidence-backed on the seven reference films.
The centre-depth (`0xA09A`) and eye-plane (`0xA156`) skips, tested on a renderer before [#898](https://github.com/neilsh/stunt-reel/issues/898) by collapsing filled-disc triangles only (`!FLAG_LINE && FLAG_DISC`, the `outline.rs` rim quads left drawn) under switches verified by positive controls, moved zero frames on the seven reference films.
The centre-depth skip is not reproduced (see Ruled out); the eye-plane skip has been since [#3820](https://github.com/neilsh/stunt-reel/issues/3820) ([below](#the-renderers-disc-pixels)).
The centre-depth switch mapped actor `0x31CF`'s shift `s` from `hi = floor(max |coord|)` in metres via 16.16 fixed point, matching the magnitude up to 1 for negative fractional coordinates.
_Source: [the skips scored](../../work/2026-11/distill-sod-vm-generators/journal.md#2026-11-20-the-shadow-mode-skip-adopted-and-the-other-skips-scored); [OP_PERFDISK shadow-mode skip](../../work/2026-11/690_perfdisk-skips/journal.md#2026-11-20-op_perfdisk-shadow-mode-skip-0xa045)._

**The lens squeeze** ([#754](https://github.com/neilsh/stunt-reel/issues/754); `[Established]` for the instruction sequences, static, from the unpatched image with `mise run re-tool -- disasm`; `[Supported Inference]` that the outline is the projection of the circle its inputs describe; `[Bounded Observation]` for the fit, two `LOCATION` ticks on lavapipe).
The builder takes its inputs in two scales.
The centre (`0xA092..0xA0C6`) is the register plus the object origin: `x` and `y` in the screen rows' units (rows 0 and 1 of the view matrix, times `work:0x8108` in Q15) and `z` in the depth row's (shifted right by `work:0x810C`).
The radius, `(radius · work:0x8070) >> 16` with `0x8070 = 0x8108 >> work:0x806F` (`0x911A..0x9121`), is in the `x` and `y` units, and so is the normal once `0xA0D3..0xA0E8` rescales its depth difference.
So only the centre's depth is the true depth over the zoom (`0x8108 / 0x8000 · 2^0x810C`, [`lod.md` § 2.2](lod.md#22-how-the-lens-scales-the-projection)).
With the projector's `256 · x / z` (`0x9CF1`, [facing flags](sod-vm-facing.md#facing-flags-op_rej-and-op_ifvis)), the outline is then the true disc's with every point's depth offset from the centre multiplied by the zoom: shallower than the true disc under a wide lens, deeper under a telephoto, and unchanged to 1 part in 32,768 at the default lens, whose zoom is `0x7FFF / 0x8000`.
The renderer draws it so: a rim vertex carries the vector to its disc's centre (`VERTEX_FLAG_DISC`), and the vertex shader scales its clip-space depth offset from the centre (clip `z` and `w`, which alone hold depth on the symmetric projection) by `tan(42.67° / 2) / tan(fov / 2)`.
At `LOCATION` ticks 6062 and 6161, where the lens draws at 50.95° against the default 42.67° (a zoom of 0.820), the unsqueezed ground disc (`LOCATION.ALL` shape `0x07C6`, one `OP_PERFDISK` of radius `0x2400` in colour `0x4A`, its normal along y, lying flat at a glancing angle) agreed at the far rim but reached 1 to 15 px further at the sides and 15 rows nearer the camera; squeezed, on that renderer before [#898](https://github.com/neilsh/stunt-reel/issues/898), its near rim came within 2 rows of the capture's, its far rim within 1 and its free ends within 3 px, on lavapipe and the GPU alike (`[Bounded Observation]`, two ticks, one shape); [the renderer's disc pixels](#the-renderers-disc-pixels) gives today's rows.
Adopted, evidence-backed: `LOCATION` rose, the films at the default lens (`CTRY`, `BALLOON`, `BOMB`) changed no frame, and the others moved by less than 0.00003.
_Source: [the ground disc read](../../work/2026-11/distill-sod-vm-generators/journal.md#2026-11-18-a-location-ground-disc-read-on-lavapipe-and-the-gpu); [the disc squeezed along depth](../../work/2026-11/distill-sod-vm-generators/journal.md#2026-11-18-the-disc-squeezed-along-depth-by-the-lens-zoom)._
The squeeze and the normal's depth rescale are verified live only at 50.95°.
`INTRO`'s nearly face-on wheels barely feel the squeeze, so they test neither it nor the rescale: forcing the squeeze to 1 changes 3 px of tick 1244 at 17.76°, against 3,487 px at `LOCATION` tick 6062.
At the other lenses tested (`LAND` 11.16°, `TRAINTNL` 14.84°, `INTRO` 8.28°, `LOCATION` 22.10°) the switch moved 0 to 31 px of a frame on the ticks tested, and in the five films searched (`CTRY`, `LAND`, `INTRO`, `LOCATION`, `TRAINTNL`) no large squeeze-sensitive disc was found at a lens other than 42.67° and 50.95° (at most 356 px of disc in a frame; `LAND`'s 11.16° ticks at most 101 px, tick 540's jet wheels 5 to 10 px across; at `TRAINTNL`'s 14.84° ticks 232, 243 and 254 our train is not where the capture's is).
Scoring the seven reference films' captured ticks with the squeeze off and on ([#899](https://github.com/neilsh/stunt-reel/issues/899); `[Bounded Observation]`, lavapipe, tree `191fa1a`, before [#898](https://github.com/neilsh/stunt-reel/issues/898), so it bounds that renderer, not today's) changed none of `CTRY`'s 121, `BALLOON`'s 108 or `BOMB`'s 339 ticks, and outside `LOCATION`'s ticks 5953 to 6161 none moved by more than 0.00117 SSIM.
_Source: [`INTRO`'s triplane wheels and the squeeze's bound](../../work/2026-11/distill-sod-vm-generators/journal.md#2026-11-20-intros-triplane-wheels-at-a-third-lens-and-the-squeezes-bound); [the squeeze switch over seven films](../../work/2026-11/899_perfdisk-lens-closeout/journal.md#2026-11-22-the-squeeze-switch-over-seven-films-and-the-disc-outline)._

### The renderer's disc pixels

([#898](https://github.com/neilsh/stunt-reel/issues/898); `[Supported Inference]` that the rule below is `0xD11D`'s, from the static read above; `[Bounded Observation]` for the rows: six `INTRO` discs at four ticks, `BOMB`'s wheel at two and `LOCATION`'s ground disc at two, on the GPU.)
On our symmetric projection a disc's projected centre lies half a pixel below the top of row `92 + oy` for a centre `oy` pixels below the projection centre.
Against `0xD11D`, the 16-gon drawn there before [#898](https://github.com/neilsh/stunt-reel/issues/898), with the one-pixel outline every filled polygon gets ([`sod-vm-spans.md`](sod-vm-spans.md#polygon-spans-include-both-ends)), added a row from the outline, `2 · frac(r)` rows and columns from the untruncated radius `r`, and the centre's truncation: `INTRO`'s wheels drew 1 to 3 rows taller, and `BOMB`'s wheel 62 × 62 against the capture's 61 × 60.
_Source: [the disc's pixels before and after #898](../../work/2026-11/distill-sod-vm-generators/journal.md#2026-11-22-the-discs-pixels-before-and-after-898)._
Now a disc's triangles take no outline (`outline.rs` `outlines`), and the vertex shader (`snap_disc`) moves the disc's centre to `PLAYONE`'s (the pixel `sky.rs`'s `to_pixel` puts a point on), `x` to the centre of pixel `160 + trunc(ox)` and `y` to the top of row `floor(rows / 2) + trunc(oy)`, and pulls each rim vertex's vertical offset in by half a pixel, scaled by its distance from the centre, which is the vertical half-extent at the top and bottom of the rim.
Sampled at pixel centres, a disc of radius `r` pixels then covers rows `y − trunc(r)` to `y + trunc(r) − 1` and, at its centre row, `x − trunc(r)` to `x + trunc(r)`: `0xD11D`'s bounds when its `H` and `A` equal `r`.
Without the outline the 16-gon's chords, up to about 2.5 px inside the circle on `LOCATION`'s ground disc, lost that disc's free ends beside the stones, so the disc is a 64-gon.
At the ticks read, every `INTRO` disc's rows are within a row of the capture's (the hubs at 1101, 2399 and 1244 and the 17.76° tyre exactly); `BOMB`'s wheel is 61 × 60 and 59 × 58 like the capture's, one row lower as before; `LOCATION`'s near rim is row 151 at both ticks as in the capture and its free ends lie within a pixel of the capture's on the rows no stone covers, while the two ends at 6161 that sit beside a stone lost their one-pixel sliver and the far rim gained a row above the capture's at both ticks (that row 9 px wide at 6062, 1 px at 6161).
Adopted, evidence-backed: on the GPU every reference film's SSIM rose or held and one frame fell by more than 0.005 (`location` 6117, −0.0083), and lavapipe gave the same verdict on the same frame.
_Source: [the scores](../../work/2026-11/distill-sod-vm-generators/journal.md#2026-11-22-the-discs-pixels-before-and-after-898)._
_Source: [the disc's rows read out of `0xD11D`](../../work/2026-11/898_perfdisk-row-height/journal.md#2026-11-22-the-discs-rows-read-out-of-0xd11d-and-three-candidates-read-at-the-wheel-rows)._

**The eye-plane skip** ([#3820](https://github.com/neilsh/stunt-reel/issues/3820); `[Bounded Observation]`, one community film, lavapipe and DOSBox-X).
In the film camera's perspective the vertex shader (`reaches_eye_plane`) collapses a disc whose least rim depth, lens squeeze included, is at or behind the eye, as `0xA156` does, in every look; the free camera keeps the part in front.
The plane's normal reaches it in `SodVertex::smooth_normal`, since a rim vertex's `normal` points at the centre.
It is the rule in real arithmetic: the high-word truncation of `D` is not modelled.
`windstrm-twiste2`'s cloud actor `0x3F0F` is the case, its centre behind the eye: in each watched frame 22 of its discs enter `0xA08E`, 17 leave at the centre-depth cut, 1 at `0xA156` and 4 reach the fill.
The one test covers both exits there, since a disc centred behind the eye with any part in front reaches the eye plane.
Our clipper drew the parts in front, over the trees and smoke painted before them; over 83 sampled ticks the mean share of pixels within 8 of the capture rose from 0.906 to 0.961, none worse by more than 0.001, and no reference film's score moves.
_Source: [the cloud disc PLAYONE drops](../../work/2026-12/3820_classic-paint-order/journal.md#2026-12-31-the-grey-surface-is-a-cloud-disc-playone-drops)._

## Ruled out

The entries' full text, switches and positive controls included, is in [the journal](../../work/2026-11/distill-sod-vm-generators/journal.md#2026-11-22-the-ruled-out-entries-in-full).

* **`0xD11D`'s stepped ellipse or the disc's placement as the cause of `LOCATION`'s 15-row near rim**: the lens squeeze alone brings it within 2 rows of the capture's ([the disc squeezed](../../work/2026-11/754_perfdisk-lens-squeeze/journal.md#2026-11-18-the-disc-squeezed-along-depth-by-the-lens-zoom)).
* **Dropping the disc's outline alone, for `INTRO`'s tall wheels** ([#898](https://github.com/neilsh/stunt-reel/issues/898)): it takes a row off the top of each hub, not the bottom, so the hubs stay 1 to 2 rows taller than the capture's ([the disc's rows](../../work/2026-11/898_perfdisk-row-height/journal.md#2026-11-22-the-discs-rows-read-out-of-0xd11d-and-three-candidates-read-at-the-wheel-rows)).
* **Moving the disc up half a pixel, or onto `PLAYONE`'s centre pixel, without the truncated half-extent** ([#898](https://github.com/neilsh/stunt-reel/issues/898)): the hubs stay 1 to 2 rows tall, and as 16-gons both lose `LOCATION`'s ground-disc ends; the centre pixel alone dropped 7 `LOCATION` frames by more than 0.005 ([the disc's rows](../../work/2026-11/898_perfdisk-row-height/journal.md#2026-11-22-the-discs-rows-read-out-of-0xd11d-and-three-candidates-read-at-the-wheel-rows)).
* **`OP_PERFDISK`'s centre-depth skip (`< 0x80` signed, `0xA09A`) for filled-disc triangles** ([#690](https://github.com/neilsh/stunt-reel/issues/690)): on a renderer before #898, with the `outline.rs` rim quads left drawn, 0 frames of the seven reference films moved ([the centre-depth sweep](../../work/2026-11/690_perfdisk-skips/journal.md#2026-11-20-op_perfdisk-centre-depth-skip-below-0x80-signed-0xa09a)).
* **An actor disc's one-pixel outline left outside the lens squeeze** ([#899](https://github.com/neilsh/stunt-reel/issues/899)): a disc has had no outline since [#898](https://github.com/neilsh/stunt-reel/issues/898) (`outline.rs` `outlines`, test `a_disc_is_not_outlined`; [the outline read](../../work/2026-11/899_perfdisk-lens-closeout/journal.md#2026-11-22-the-squeeze-switch-over-seven-films-and-the-disc-outline)).

## Open questions

* **The disc** ([#272](https://github.com/neilsh/stunt-reel/issues/272)).
  The disc's radius, rows and lens squeeze are checked against captures.
  _Source: [the questions closed](../../work/2026-11/distill-sod-vm-generators/journal.md#2026-11-22-the-open-questions-as-they-stood)._
  Open: whether `0xD11D`'s stepped spans below the centre row match the 64-gon's, which the rows read so far do not separate from the radius; whether the squeeze and the normal's depth rescale hold at a lens other than 50.95°, on today's renderer; whether actor `0x31CF` rounding changes any frame under `0xA09A`, and whether that skip moves a frame of today's outline-free discs; what `0xA1AB`'s term measures; and whether the archives outside this data root (the full `siarchive`) hold a sliced op.
