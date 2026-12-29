---
summary: "The SOD VM's `OP_SPHERE` screen disc and `OP_BLOCK` screen square: the handlers read, how the renderer draws each, and the scores that adopted them."
sidebar_label: "SOD VM sphere & block"
---

# `PLAYONE.EXE`: SOD VM Screen Discs and Squares

Part of the SOD VM notes: [`sod-vm.md`](sod-vm.md#the-sod-vm-notes) lists them and states the binary and method.

## `OP_SPHERE`: the screen disc

([#1166](https://github.com/neilsh/stunt-reel/issues/1166); `[Established]` for the instruction sequence, static, from the unpatched image with `mise run re-tool -- disasm 0x9DB5 0x9E2A`; nothing observed live.)
The handler reads `reg, radius` and runs the next opcode when the register's flag byte `+0x0A` is nonzero.
That byte is the clip outcode ([`sod-animate.md`](sod-animate.md) § 1, "The register flag"): bit 0 for a depth `z + work:0x8088` at most 0, bits 1 to 4 for `|x'| ≥ z'` or `|y'| ≥ z'`, which under the zoomed view matrix is 256 raster pixels off the projection centre ([`lod.md` § 2.2](lod.md#22-how-the-lens-scales-the-projection)); the handler has no other depth test.
Only the clipping projector `0x9D3A` sets that byte; the other, `0x9CF1`, which `0x9100` selects for an object that passes its bounding test, stores 0, so on that path the handler makes no x or y test.
It multiplies the radius word by `work:0x8070` with a signed `imul`, shifts the 32-bit product right by 8 with three byte moves and `cbw`, and divides by `z + work:0x8088` with an unsigned `div`, so the screen radius is truncated, `r = floor(radius · 0x8070 / (256 · (z + 0x8088)))` for a positive radius.
With `0x8070 = 0x8108 >> work:0x806F` ([`memory-map-vm.md`](memory-map-vm.md)), the scale and lens shifts cancel, as for [`OP_PERFDISK`](sod-vm-perfdisk.md#op_perfdisk-and-the-disc), and `r` is `trunc(256 · zoom · R / z)` for a sphere of `R` metres at depth `z` metres.
For `r ≥ 1` it passes the register's projected point (words `+6`, `+8`, truncated toward the projection centre by `0x9CF1` or `0x9D3A`, [`sod-vm-spans.md`](sod-vm-spans.md#projected-points-are-truncated-toward-the-centre)) and `r` to `0xCF39`, rows `cy − r` to `cy + r − 1` and row `i` from the centre spanning `round(sqrt(r² − i²))` either side ([`memory-map-raster.md`](memory-map-raster.md)), and on no carry fills them with `0x8010`.
`0x8010` fills in index 0 in shadow mode (`work:0x806C`) and the handler does not test it, so a shadow draws the disc, twice as large as the object's ([`actor-shadow.md` § 4.1](actor-shadow.md#41-half-scale-except-round-shapes)); for `r = 0` it plots the point with `0x7FFB` when it lies within the viewport `0x41C0..0x41C6`, and `0x7FFB` draws nothing in shadow mode ([`actor-shadow.md`](actor-shadow.md#2-shadow-mode-work0x806c)).

The renderer draws it so.
`vm.rs` emits one polygon per sphere, a regular tetrahedron of corners `centre + R · (±1, ±1, ±1)` flagged `VERTEX_FLAG_SPHERE` (`VERTEX_FLAG_DISC` with `VERTEX_FLAG_LINE_SIDE`), each corner's `normal` the vector to the centre, so its corners bound the sphere's box for culling and for a list-ranked shape's rank sphere.
The vertex shader (`sphere_corner`) moves each corner to a corner of a screen square about the centre's truncated pixel, one pixel past the disc, at the radius above with the focal length of the projection's x row, and collapses the square for a centre at or behind the eye or 256 or more pixels off centre in perspective (on every projector path, where `PLAYONE` makes the 256-pixel test only on the clipping path; a wide viewer page raises the horizontal limit, [`truncated-vertices.md` § 5](../parity/drawing/truncated-vertices.md#5-the-viewer-looks-on-unsnapped-vertices)), and in shadow mode at `r = 0`, the parity look doubling a shadow's radius; the fragment stage keeps `0xCF39`'s pixels, or the centre pixel at `r = 0`, and discards the rest (`outside_sphere`).
A list-ranked shape's sphere takes its rank sphere's depth as before; an unranked one takes the depth of its point nearest the eye, outside shadow and orthographic draws, which take its centre's.
A GPU test checks the pixels against `0xCF39` computed on the CPU at `r` = 0, 1, 7, 23 and 60, from three headings and as a world prop, checks that the sphere draws at 253 px off centre and not at 265 in the Mode 13h and modern looks, and draws at 271 on a wide modern page, and, in a shadow, compares the index-0 pixels with the disc of twice the radius, the modern look's height with the true one, and finds none at 0 (`crates/stunt-render/tests/gpu/sphere.rs`).
At `LOCATION` tick 1717 (`[Bounded Observation]`, one tick, mesa-dist-win's lavapipe) the crowns' same-index regions match the capture's on all four sides in two of the six read and on three in two more, where the icosahedron's were up to 11 px narrower or wider and 23 rows off; index mismatch outside the readout mask (the overlay mask and HUD timer) fell from 18.2 % to 2.1 %.
_Source: [`0x9DB5` read and the crowns at 1717](../../work/2026-11/1166_sphere-disc/journal.md#2026-11-30-0x9db5-read-and-the-crowns-at-location-1717)._
Against the icosahedron, the disc raised SSIM over the crown ticks of `LOCATION` and `BOMB` by 0.0672 and film SSIM in six of the seven reference films, with no frame down more than 0.005, and adopted on the evidence track.
_Source: [the sphere disc swept](../../work/2026-11/1166_sphere-disc/journal.md#2026-11-30-the-sphere-disc-swept-over-the-seven-films)._

Before [#1166](https://github.com/neilsh/stunt-reel/issues/1166) the sphere was an icosahedron at 0.92 of the radius; [#479](https://github.com/neilsh/stunt-reel/issues/479) found its faces wound so only the far half drew, and that at tick 1717 the capture draws each crown as a filled disc.
_Source: [the sphere winding scored](../../work/2026-11/479_perfdisk-sliced-streamer/journal.md#2026-11-17-the-sphere-winding-scored-and-seen-beside-the-capture)._

## `OP_BLOCK`: the screen square

([#1425](https://github.com/neilsh/stunt-reel/issues/1425); `[Established]` for the instruction sequence, static, from the unpatched image with `mise run re-tool -- disasm 0xA405 0xA490` and `disasm 0xBECE 0xBF23`; nothing observed live.)
`0xA405` is [`OP_SPHERE`'s handler](#op_sphere-the-screen-disc) with a rectangle for the circle: the same flag-byte skip, the same signed `imul` of `size` by `work:0x8070`, `>> 8` and unsigned `div` by `z + work:0x8088`, so `h` is truncated, and the same `0x7FFB` point within the view at `h = 0`; `vm.rs` reads `size` unsigned, and whether any model holds one of `0x8000` or more is not checked.
For `h ≥ 1` it hands `0xBECE` the corners `(sx − h, sy − h)` and `(sx + h, sy + h)` in `AX`, `BX`, `CX`, `DX`.
`0xBECE` clamps each to its side of the view, writes the header `x0, x1, y0, y1` and a zero word at `[work:0x1952]`, returns carry when the clamped `y1` is less than `y0`, and otherwise writes `y1 − y0 + 1` rows of the one span `x0, x1` from `[work:0x1952] + 0x0A`, which `0x8010` fills inclusive ([`sod-vm-spans.md`](sod-vm-spans.md#polygon-spans-include-both-ends)).
So the square is columns `sx − h..sx + h` by rows `sy − h..sy + h`, `2h + 1` of each, where `0xCF39`'s disc has `2r` rows.
Neither routine reads the shadow mode, so a shadow draws the square in index 0 at `h ≥ 1` and nothing at `h = 0`, and twice as large as the object's, as for the disc.
`0xBECE` makes no carry test on `x`, so a square wholly beside the view writes rows whose left word exceeds the right, which the flat filler `0x7571` behind `0x8010` skips ([`sod-vm-spans.md`](sod-vm-spans.md#polygon-spans-include-both-ends)): it draws nothing.
_Source: [`0xA405` and `0xBECE` read](../../work/2026-12/1425_block-square/journal.md#2026-12-01-0xa405-and-0xbece-read)._

The renderer draws it on the sphere's path.
`vm.rs` emits the sphere's tetrahedron over `size` flagged `VERTEX_FLAG_BLOCK` (`VERTEX_FLAG_SPHERE` with `VERTEX_FLAG_LINE_END`, `0x70`), which every sphere-corner test also takes, and `sphere: false`, so a block counts as no sphere towards a shape's list-order test ([ADR 0056](../../docs/adr/0056-sphere-shapes-are-drawn-in-list-order.md)) and takes no decal match.
`sphere_corner` places the corners as for a sphere with `h` for `r`, and `outside_sphere` keeps the pixels with `max(|dx|, |dy|) ≤ h` about the centre pixel; glTF export writes a cube of half-side `size`, having no screen.
A GPU test checks the pixels against the square at `h` = 0, 1, 7, 23 and 60, from three headings, as a world prop and beside a sphere, checks that the block draws at 253 px off centre and not at 265 in the Mode 13h and modern looks, and checks a shadow's index-0 pixels equal the square at twice the half-side at its own depth (`h` = 74 about pixel (160, 92)) with the block clear of it, and nothing at 13 km (`crates/stunt-render/tests/gpu/block.rs`).
Of the reference films' `.ALL` archives, `bomb` holds 5 models stepping on 181 `BLOCK`s, `location` 10 on 207, `land` 4 on 71, `intro` 2 on 20, `traintnl` 1 on 2, and `ctry` and `balloon` none (`[Bounded Observation]`, `trace_sod` over each archive's unique `0x000C`-magic entries; `.RES` archives not walked).
_Source: [which models and films hold an `OP_BLOCK`](../../work/2026-12/1425_block-square/journal.md#2026-12-01-which-models-and-films-hold-an-op_block)._
Against the cube, the square raised SSIM over `bomb`'s far-town ticks by 0.0118 and `bomb`'s film SSIM from 0.9299 to 0.9327, left `ctry` and `balloon` bit-identical, and lowered no frame by more than 0.005, adopted on the evidence track.
_Source: [the block square swept](../../work/2026-12/1425_block-square/journal.md#2026-12-01-the-block-square-swept-over-the-seven-films)._

## Ruled out

The entries' full text, switches and positive controls included, is in [the journal](../../work/2026-11/distill-sod-vm-generators/journal.md#2026-11-22-the-ruled-out-entries-in-full).

* **`OP_BLOCK` as a cube of half-side `size`** ([#1032](https://github.com/neilsh/stunt-reel/issues/1032)): it matches the square only face on; `0xA405`'s screen square raised `bomb`'s far-town ticks by 0.0118 SSIM over it ([the block square swept](../../work/2026-12/1425_block-square/journal.md#2026-12-01-the-block-square-swept-over-the-seven-films)).
* **`OP_SPHERE` faces wound counter-clockwise from outside**, the winding before #272: only each sphere's far half draws, and near tree crowns draw hollow ([the sphere winding scored](../../work/2026-11/479_perfdisk-sliced-streamer/journal.md#2026-11-17-the-sphere-winding-scored-and-seen-beside-the-capture)).
