---
summary: "How PLAYONE draws an actor's ground shadow: the probe 0x240A's plane and box height, the flattened index-0 redraw under work:0x806C, the view slot's shadow, and the view cull as its altitude cutoff."
---

# `PLAYONE.EXE`: The Actor Ground Shadow

`[Established]` for the instruction sequences and the `work:0x806C` readers and writer listed here (disassembled, not run); `[Hypothesis]` for what they draw at run time (the shadow is the actor flattened onto the plane and filled in index 0: no live check, no render scored against the capture); live breaks and captures since are marked where they are given.
Static, read from `build/re/playone.img` (2026-11-05, [#99](https://github.com/neilsh/stunt-reel/issues/99)).
The scene walk that calls the shadow queue is part of the per-frame routine in [`sod-vm.md`](sod-vm.md#per-frame-routine-and-scene-composition); how our render compares is in [`hero-shadow.md`](../parity/aircraft/hero-shadow.md).

_Found 2026-11-05 for [#99](https://github.com/neilsh/stunt-reel/issues/99); see the [parity log](../../work/2026-10/parity-log/log.md)._

## 1. The scene walk queues a shadow

The scene walk `0x1DD5` loops over the film's slots (list at `state + 0x2E`, count at `state + 0x1E`) at `0x1E07..0x1E3A`.
The list holds slots 0 to 39 in index order (`0x374A..0x376B`), so only the slots below the count are walked.
The count is opcode `0x9B`'s byte, `max_obj` (`0x3DD0..0x3DD4`), and film reset sets it to 0 (`0x37BA`), all `[Established]` (static).
For each slot it skips unless the flag byte `[si+1]` has bit 1 (draw) and bit 0 (exists) and the shape word `[si+2]` is nonzero, queues the actor with `0x1A90` (not for the slot equal to `[0x22DE]`, the view camera's, `0x1E26`; that skip leaves the shadow test below, so a view slot with draw, exists and shadow set and a shape still queues its shadow, which the cull keeps or drops like any other: `[Bounded Observation]`, read live in § 6; 151 corpus films, none a reference film, view from such a slot by the #510 census, 160 by #478's), and when `[si+1]` bit 2 is set also calls `0x19FC` at `0x1E35`.
So a film switches an object off by re-creating its slot without bit 1, or by lowering `max_obj`, and our evaluator lists neither. _Source: [the walk's slot count and draw bit](../../work/2026-12/3409_switched-off-slots/journal.md#2026-12-24-the-walks-slot-count-and-draw-bit)._
Those three bits are `SIF_DRAW`, `SIF_EXISTS` and `SIF_SHADOW` ([`flm.md`](../formats/flm.md#32-object-type-flags-type_flags-u8)): the create handler `0x3CF2` stores the create's `type_flags` byte verbatim at slot `+1` (`0x3CFD`, `[Established]`, static).

| Image offset | Role |
|---|---|
| `0x19FC` | Shadow queue. Takes the height from slot `+0x20/+0x22` when `+0x22` is nonzero. Otherwise reads the plane through the pointer at slot `+0x1E` (`a`, `b`, `c` at `+0`, `+2`, `+4`; 32-bit `D` at `+6`) and solves `y = (D - a*x - c*z) / b` at the actor's x (`+4/+6`) and z (`+0xC/+0xE`); a null pointer gives y = 0 (`0x1A12`). Then it transforms that point, looks up the slot's own shape (`[si+2]`, `0x4C41`), culls (`0x1B0C`) and queues it at `0x1AD8`. |
| `0x1A90` | Actor queue: the same, at the actor's own y (`+8/+0xA`), with `or al, 0x80` at `0x1AD6`, which the shadow entry skips (its bit `0x80`: see the sort row). |
| `0x1B88..0x1BFF` | Entry sort. Branches on bit `0x80` of byte `+0xF` (`0x1B9F`, `0x1BA5`), a binary-tree insertion (children at `[node]` and `[node+2]`) walked right subtree, node, left subtree by `0x1BE6`. At a node with the bit clear (a shadow) every new entry goes left, drawn after it; at a node with the bit set (an actor) a new shadow goes right, drawn before it, and a new actor goes by depth (`0x1BAB..0x1BC7`, the larger depth value right, a tie left). Given that bit clear on a shadow entry, every shadow is drawn before every actor, whatever their depths. `[Established]` (disassembled, not run) for the sort and walk. The bit's value on a shadow entry is `[Supported Inference]`: `0x19FC` enters `0x1A90`'s tail at `0x1AD8`, past the `or al, 0x80`, so byte `+0xF` is `al` as `0x1B0C` leaves it (`mov al,[es:9]` at `0x1B6C`, byte 9 of the shape's segment header); what that byte holds is not traced, and a shape with bit 7 set there would sort as an actor. A larger depth value is farther: the cull `0x1B0C` rejects a depth word below minus half the scaled extent as behind the eye (`0x1B3C..0x1B3E`, [`scene-walk-actors.md` § 6](scene-walk-actors.md#6-intro-tick-1398)). |
| `0x1C00` | Draws one entry. Bit `0x80` set goes to `0x1CFB` (the actor, light as `R · L` on the non-stored-matrix path, see [`light.md` § 1.2](light.md#12-who-hands-it-the-light)). Clear goes to `0x1C0D`: builds the rotation matrix (`0x04E5`, `work:0x80D2`), halves it, replaces the Y row (second triple, `work:0x80D8..0x80DC`) with `-(a*row0 + c*row2) / b` (`idiv` by the plane's `b`; a null plane pointer zeroes it, `0x1C4B`), combines with the view matrix (`0x060A`), sets `work:0x806C = 0xFF`, calls `0x1D5F` (which runs the display list through `0x9100`) and clears the byte. |

The hero shape draws no shadow of its own: `CTRY.ALL` chunk `0x7F37` (7,604 bytes) has no `0x0171` (`OP_AIRBRUSH`) word at any even offset, so no airbrush op sits in it, reachable or not (`[Bounded Observation]`).

## 2. Shadow mode: `work:0x806C`

`work:0x806C` is read at least at `0x7FD2`, `0x7FFB`, `0x8015`, `0x8040`, `0x92B2`, `0x93C2`, `0x97B1`, `0x9896`, `0x995C`, `0x9A24`, `0x9EC5`, `0x9F29`, `0xA040`, `0xA05C` and `0xA9DC`.
Nonzero changes the VM as follows, reader by reader (handler = the opcode's nine-byte slot `imm16 + 0x8240`, [`sod-vm.md`](sod-vm.md#dispatch)).
The far gateways, which are not opcodes: the line gateway `0x7FD2` loads `DI = 0` instead of `work:0x41EA` before driver slot `[0x2244]`; `0x7FFB` returns without calling driver slot `[0x2248]`, so the one-pixel draws that call it draw nothing: the radius-0 branch of `OP_SPHERE` (`0x0FC`, `0x9E21`) and of opcode `0x2D9` (`0xA476`), and all of opcode `0x2D0` (`0xA3FC`); the flat-polygon gateways `0x8010` (test at `0x8015`) and `0x8040` load `CX = 0` instead of `work:0x41E8` before driver slot `[0x2246]`.
The polygon handlers take the flat branch (`call [0x8080]`, then `lcall 0:8010`) instead of the Gouraud filler: `GVPOLY` (`0x168`, `0x995C`) and `GVPOLY16` (`0x2BE`, `0x9A24`) then step over their shade words; opcodes `0x333` (handler `0x97AA`, test `0x97B1`) and `0x33C` (handler `0x988F`, test `0x9896`), which act only while `work:0x806B` is set (else `0x333` skips ten bytes and `0x33C` eight), go straight to the next opcode, with no shade words to step over.
These skip their work: the normal builders `0x15F` (`0x92B2`) and `0x132` (`0x93C2`), which skip `4 + 6·count` bytes and do not rewrite their opcode word to the `0x156` handler as a first normal run does; `OP_DISC` (`0x105`, handler `0x9EBF`, test `0x9EC5`), which draws no disc in the shadow (`OP_SPHERE`'s fill at `0x9DF3`, opcode `0x2D9`'s at `0xA448` and opcode `0x252`'s span table do not test the mode, so they still draw, in index 0); `OP_PERFDISK` (`0x10E`, `0xA040`); `OP_ANIMATE` (`0x1F8`, `0xA9DC`); and the sliced discs `OP_DISCSL` (`0x25B`, `0x9F29`) and `OP_PERFDISCSL` (`0x264`, `0xA05C`).
Outside shadow mode each sliced disc builds its plain op's span table (`0xD11D`; through `0xA08E` for the perforated disc) without filling it, stores its start at `work:0x423E + n` for a last operand `n` (the third for `OP_DISCSL`, the fourth for `OP_PERFDISCSL`) and moves the span arena pointer `work:0x1952` past it.
It stores 0 there instead in shadow mode, and when the build fails: for `OP_DISCSL` when the centre register's flag byte is set (`0x9F36`), `work:0x4218` is 0 (`0x9F5E`) or `0xD11D` finds the disc off screen, for `OP_PERFDISCSL` when `0xA08E` sets carry (centre depth below `0x80`, signed, the high-word tests at `0xA156`/`0xA1AB`, or off screen).
Of the ops at `0xA47F..0xA517`, `0x276` and `0x27F` push and pop `work:0x1952`, `0x288` fills one entry through `0:8040` and skips a zero entry (`0xA498`), so a stored 0 draws nothing, and `0x291`..`0x2AC` combine entries.
So in shadow mode every polygon is flat palette index 0, drawn from the actor's own shape flattened onto the ground plane.
[`memory-map-vm.md`](memory-map-vm.md) listed `0x806C` as an `OP_ANIMATE` gate only; that is one of its readers.
Its only writer found is `0x1CE7`/`0x1CF4`.

## 3. Where the plane and height come from

`[Established]`, static.
The only writer of slot `+0x1E` and `+0x20/+0x22` is the probe `0x240A`, which `0x1463` calls (`0x4A17` runs it on the snapshot `0x4888` before the frame draw `0x0EE9`) for each slot with `SIF_MOVES`, a shape, and `SIF_DRAW` or byte `+0` bit 3.
It zeroes `+0x1C`, `+0x1E` and `+0x22`, then walks the scenery tree through a second dispatch table, `DGROUP:0x584`.
At a ground leaf (`0x2631`) it counts edge crossings of the leaf polygon (anchor `x` and `z`) against the slot's integer `x` and `z` and on an odd count stores the leaf's plane address (leaf `+4`) at `+0x1E` (`0x26BE`); later leaves in walk order overwrite it, and a slot over no leaf keeps 0, a shadow on `y = 0`.
At an object node (`0x257A`) it walks the shape's collision boxes (header word `+0xA`; box words `+2/+4`, `+6/+8`, `+0xA/+0xC` are the `x`, `y` and `z` ranges, `0x3047`); a box with code 8 at `+0xE` stores the object's `y` plus the box's least `y`, its top in the `y`-down axes, at `+0x20/+0x22` (`0x2A5B..0x2A8F`), so the shadow lies on that box, still tilted by the `+0x1E` plane.
The box-top rule (`[Established]`, static): `DS:0x0A20` is the object's shape segment and `0x0A22` the slot's (`0x2753`), the slot's extent `0x0A36` is its header word `+4` shifted plus 1 (`0x284E..0x2867`), and `0x3047` misses a box when the previous and the current position both lie beyond one face of an axis, each face moved out by the extent.
A code-8 box that passes `0x3047` stores the height only if `0x2A5B..0x2A6A` lets it: the slot's previous `y` in the object's frame (`0x0A32 + 0x0A16`, `y` down) less the extent must not exceed the box's least `y`, else the handler returns with a carry (`0x2A29`) that ends the whole probe (`0x25D2..0x25D7`) with no height stored.
The stored value is the box's least `y` scaled to a 16.16 value plus the object's `y` (`0x2A6C..0x2A8F`), and `0x19FC` reads it only when its high word is nonzero (`0x19FD`), so a `y`-down top in `[0, 1)` m gives the plane's height.
A box coded 0, and a cube or plane with no nested list, end the probe with a carry when the slot's shape has no list of its own (`0x2A0C`, `0x2955`, `0x2B06`); a slot that has one walks the nested list through the `0x0A02`, `0x0A08` and `0x0A0E` tables instead, which no note reads yet.
A type-4 plane is overlapped (`0x3104` sets carry) when `n . p / 32768 - 2d`, from the current position alone, is below the extent (`0x3104`).
The probe's sphere and box walk span the slot's motion since the previous drawn frame (`+0x24..+0x2F`, copied by `0x1423`), and a carry from the box walk ends the probe (`0x25D2..0x25D7`), so both fields can depend on the frame before as well as the tick ([`film-load.md`](film-load.md) § 5); in `CTRY.FLM` they did not, holding one plane and no box at every probed frame of a live run (`[Bounded Observation]`, same section).
A slot without `SIF_MOVES` is never probed: its fields keep what they held, zero in the load image's records (`DS:0x2B2A`, 2 × 40 of `0x5A` bytes), since allocation clears only bytes `+0` and `+1`.
So its plane pointer is null, and its shadow level at `y = 0`, unless something left a plane or height in the record (§ 6).
`[Bounded Observation]`: `twars2-e3teaser` tick 8781 is black in the capture, and ours is too with such a slot's shadow level.

_Source: [giant shadows black out the scene](../../work/2026-12/3845_giant-shadows/journal.md#2026-12-28-giant-shadows-black-out-the-scene)._

## 4. Straight down

`[Established]`, static.
Row 1 of `R` yields a vertex's world `y` offset (`R` row-major on column vectors, draw matrix `0x80C0 · R`, [`memory-map-main.md`](memory-map-main.md) `0x8725`, `0x884A`), so `0x1C0D`'s replacement keeps each vertex's world `x` and `z` offset and puts it on the plane parallel to the leaf's through the shadow point: a projection along world `y`.

### 4.1 Half scale, except round shapes

`[Established]`, static.
`0x1C0D` shifts the rotation rows of `work:0x80D2` right by one (`0x1C22..0x1C3B`) and, before the draw, the three words of the view-space point it copies to `work:0x8084` (`0x1CDB..0x1CE6`).
A polygon's projection is unchanged by the two halvings.
The radius of `OP_SPHERE` and `OP_BLOCK` comes from the stream and is not halved, so against the halved distance their disc and square are twice as large in a shadow ([`sod-vm-screen-shapes.md`](sod-vm-screen-shapes.md#op_sphere-the-screen-disc)).
`[Bounded Observation]`: with the radius doubled and the shadow painted over flat ground, on all 92 scored ticks of `collage4-elbarto` from 4456 to 5472 at most 0.05% of the top 168 rows is black in the capture and not in ours.

_Source: [giant shadows black out the scene](../../work/2026-12/3845_giant-shadows/journal.md#2026-12-28-giant-shadows-black-out-the-scene)._

## 5. No altitude test in the draw path

`[Established]`, static.
Nothing from `0x1E2F` through `0x19FC`, the cull `0x1B0C`, `0x1C0D` and `0x1D5F` reads the actor's own `y` (`+8/+0xA`).
The display-list run inside `0x1D5F` (`0824:0EC0`, image `0x9100`) gets the shape, the slot's `+0x16` (`work:0x8124`) and, at `work:0x8084..0x8088`, the entry's view-space point, which for a shadow is the ground point; the slot pointer is gone by the far call (`0x1D81`).
Its entry compares only that point and the shape radius, to pick one of two polygon-routine sets (`0x914F`, `0x9167`) that both run the stream, its 12 relocated `DGROUP` loads reach the span arena, the pending-object heads `0x2346` and the tick `0x22B8`, and its `SS` reads go to the scenery segment (`SS = 0x2AAA` live, `DS = 0x1575`), so none reaches a slot record.
The probe's tree walk tests `y` only at cube nodes (`SP_1NODE`, `0x2547`) and object nodes (`0x257A`), and no ground leaf lies below a cube node: of the 878 cube nodes the probe reaches, none is above any of its 146 ground leaves, so the ground-leaf plane at slot `+0x1E` depends on the slot's `x` and `z` and not its height (`[Established]`, static, for the image's tree; the handlers are in the `0x0584` row of [`memory-map.md`](memory-map.md)).
A scratch replay of the ground part of that walk (sphere radius taken as 0), which matches every plane and null read live in `THE.FLM`, gives the same plane at a slot's height as at `y = 0` for each of 255,913 integer positions of shadowed drawn slots more than 20 m up in 372 corpus films.
The films' flag changes follow no one height (`[Bounded Observation]`): 827 re-creates in 129 corpus films change only `SIF_SHADOW` (435 set it, 392 clear it). 397 of them, in 55 films, have `SIF_DRAW` clear, so the walk skips them at `0x1E13`; of the 430 on drawn shapes, in 104 films, the 239 sets and the 191 clears have median stream `y` −4.30 and −4.72 and reach −8060 and −6034.

_Source: [the box-top rule](../../work/2026-11/727_placement-record/journal.md#2026-11-20-the-box-top-rule-read-statically-and-the-probe-over-the-reference-films); [the shadow plane writer, the view slot and the `0x806C` readers](../../work/2026-11/478_shadow-plane/journal.md#2026-11-14-the-shadow-plane-writer-the-view-slot-and-the-0x806c-readers-read-statically); the display-list run: [the shadow's cull, the display-list run and STUNT.EXE's shadow draw](../../work/2026-11/512_altitude-cutoff/journal.md#2026-11-16-the-shadows-cull-the-display-list-run-and-stuntexes-shadow-draw); the cube nodes: [raised ground and a high actor's shadow in view](../../work/2026-11/shadow-raised-ground/journal.md#2026-11-16-raised-ground-and-a-high-actors-shadow-in-view)._

## 6. The view slot's shadow

`[Bounded Observation]`, by breakpoint and capture; films, ticks and slots below.
The view slot's shadow point lies straight below the eye, at view depth about 0.
In the three slots read, the cull kept it for the two low eyes (0.15 m and 0.40 m, slot 0 of `BRETT.FLM` and `NEWFX.FLM`) and dropped it for the 3.3 m one (slot 2 of `TERMIN.FLM`); where the cut-over lies against the shape's radius was not sampled.
`BRETT.FLM` (`corpus/siarchive/Films/OldPLAY/Vault/`) ticks 633 to 648, view slot 0 (a car 0.15 m up, record `0x393A` = `[0x22DE]`): the point (0, 2472, 0) passes the cull and `0x1C0D` draws the shadow entry whose word `+4` is the slot record in each sampled frame; `NEWFX.FLM` (`NewPLAY/Vault/`) ticks 1831 to 1855, view slot 0 (0.40 m up), the same.
In the `BRETT.FLM` capture the shadow is a black band across the bottom of the view, 4,856 index-0 pixels in rows 150 to 184 on each of the 20 captured frames in the two spans where the stream's view slot casts it (from the slices starting at stream ticks 400 and 595 to the slices ending at 455 and 766; the captured frames in them fall at ticks 409 to 452 and 606 to 761), with no car drawn.
The breaks cover only the second span (armed from tick 600); the first rests on the capture and the stream census.
`TERMIN.FLM` (`OldPLAY/Vault/`) ticks 840 to 897, view slot 2 (a prop 3.3 m up, no `SIF_MOVES`): the point (0, 8446, −14 or −8) is outside the cull's `y` limit of 2348, so the shadow is not queued.
On `INTRO.FLM` the two view slots read live (slot 1 at ticks 2678 to 2766, slot 4 at 2801) have flag byte `0x19` and shape 0, so neither reaches the shadow queue ([`memory-map.md`](memory-map.md) § 1).
The `NEWFX.FLM` run also showed slot 8 (flags `0x17`, no `SIF_MOVES`, never probed) with `+0x1E` = `0x0320`, a level plane, left in its record by a writer not traced.
The view slot's eye sits inside its shape, and the shadow draw's `REJ` gates test the flattened faces ([`sod-vm-facing.md`](sod-vm-facing.md#facing-flags-op_rej-and-op_ifvis)), so its up-facing faces draw: the capture's band is the car's flattened footprint (`[Supported Inference]`), and a renderer that tests the faces unflattened draws none of it ([#840](https://github.com/neilsh/stunt-reel/issues/840)).

_Source: [the view slot's shadow, live](../../work/2026-11/510_view-slot-shadow/journal.md#2026-11-16-the-view-slots-shadow-live-and-a-reference-film-for-it)._

## 7. The altitude cutoff is the view cull

The handbook says an airborne prop's shadow "will only appear when it's close enough to the ground" (`SIManual.txt:5039-5066`).

### 7.1 Out of view: culled

`[Bounded Observation]`, by breakpoint; ticks and slots below.
In the frames sampled, every shadow kept its leaf's plane (the `0x1A18` branch, never the null `0x1A12`) with its actor 1.2 to 383.5 m up, and each one checked at the cull, its actor 10 to 383.5 m up, was rejected there: `0x1B0C` rejects it at `0x1A8A` and `0x19FC` returns at `0x1A8F` without queueing it; no shadow entry reached `0x1C0D`.
The cull takes the shadow's view-space point (`DX`, `BP`, `DI`) and the shape radius `r` (header `+4`, at the point's exponent) and rejects a point behind the eye (`0x1B3E`), or one whose `|x|` exceeds `(z + (r >> [0x229E])/2)·[0x22A0]/65536 + r·[0x229C]/65536` or whose `|y|` exceeds the same with `[0x22A2]` (`0x1B2C..0x1B67`; live: `0x22A0` = 40960, `0x22A2` = 23552, and `0x229C`, `0x229E` = 32767, 0 in `CTRY.FLM` and 32726, 3 in `FLIP.FLM`).
`CTRY.FLM` ticks 131 to 144, slot 0 about 10.5 m up: the ground point is below the frame (tick 131: view `y` 10032 at depth 9728 against a limit of 5600), while the actor is queued and drawn.
`FLIP.FLM` (`corpus/siarchive/Films/NewPLAY/Vault/`) ticks 150 to 156, slots 8 and 29 at 382 and 383.5 m: behind the eye (depth −262 to −283).
Ticks 1036 to 1043, slot 8 at 222 to 226 m: below the frame (tick 1036: `y` 884 at depth 1400, `r` = 15, so `(r >> 3) / 2` = 0 and the limit is 503 + 7 = 510).
Every plane read in those two films was level (`a = c = D = 0`).
The cutoff observed in these frames is geometric: the cull drops a shadow whose ground point is out of view, and in these frames the camera framing a high actor does not show the ground beneath it.
`STUNT.EXE` draws film shadows with the same code and sets the flag with no height compare ([`stunt-exe/shadow.md`](../stunt-exe/shadow.md)).
Apart from its distance-exponent test, the cull drops a shadow when the sphere of the actor's radius around its ground point is out of view, so a renderer that clips the shadow to the view would draw the same frames (`[Hypothesis]`, not scored).

_Source: [the shadow's cull, the display-list run and STUNT.EXE's shadow draw](../../work/2026-11/512_altitude-cutoff/journal.md#2026-11-16-the-shadows-cull-the-display-list-run-and-stuntexes-shadow-draw)._

### 7.2 In view: drawn and seen

`[Bounded Observation]`, by breakpoint and capture, one film.
`THE.FLM` (`corpus/siarchive/Films/MultiFLM/Unknown/`), slots 3 to 16, a formation over raised ground: at ticks 859 to 865, 129 to 230 m above it, each kept its leaf's plane (`0x1A18`, slot `+0x1E` = `0x6FF8`, leaf `0x6FF4`: `a = 30129`, `b = 25427`, `c = 738`, `D = −100565505`), and at ticks 859 and 862 all fourteen shadows passed the cull and were queued (`0x1AD8`, called from `0x1E35`).
At ticks 884 and 885, 181 to 270 m above that plane, all fourteen shadow entries (byte `+0xF` = 0) reached `0x1C0D` and set shadow mode (`0x1CE7`), their ground points in view at depth 8365 to 9058.
So in this film, at these heights, a high actor's shadow whose ground point is in view is not stopped by any height test before the display-list run.
The capture shows them: from tick 837 to 892, with the camera still on a hill's peak and no helicopter of the formation in the view, a thin index-0 mark lies on the slope and slides down it (23 pixels at columns 135 to 137, rows 135 to 145 at tick 837; 37 at columns 134 to 137, rows 155 to 170 at tick 881; 37 at rows 169 to 184, the view's bottom row, at tick 892), where the entries' view points read at ticks 884 and 885 project (columns 132 to 138, rows 159 to 171, by the cull's screen slopes about the centre 160, 92).
A copy of `PLAYONE.EXE` whose scene walk never calls `0x19FC` (the `je` at `0x1E33` made a `jmp`) draws those frames with no index-0 pixel in the view, and its pages differ from the unmodified program's at ticks 837, 859, 870, 881 and 892 in exactly the mark's pixels.
That control removes every slot's shadow, so it shows the mark is shadow but cannot tell slots 3 to 16 from the other shadowed, drawn slots in the stream, 0 (0.3 m up) and 34 (stream `y` −100), whose shadows were not placed; the mark is given to slots 3 to 16 by position: between ticks 881 and 892 it spans about rows 159 to 174 at tick 884 (interpolated), columns 134 to 137, against the projected 159 to 171 and 132 to 138.
The mark covers 23 to 41 pixels in the three captures of these ticks; whether its end after tick 892 is the cull was not read.
So in the films and heights observed, the view cull is the whole of the handbook's "close enough to the ground" (`[Bounded Observation]`): the shadows of slots 3 to 16 are drawn and seen when the ground point is in view (`THE.FLM`, seen from tick 837 to 892, with their actors' 181 to 270 m above the plane read by breakpoint at ticks 884 and 885 and 129 to 230 m at 859 to 865), and culled when it is out of view (`CTRY.FLM`, `FLIP.FLM`, to 383.5 m); above those heights it is unverified.
The probe's null plane was hit in the same film where the walk's `x` and `z` splits find no leaf (slot 8 at tick 919, inside leaf `0x6FF4`'s polygon about 425 m up; slot 34 at tick 1031), and the replay gives null there at `y = 0` too: a gap between the tree's splits and the leaf polygon, not an altitude effect.

_Source: [raised ground and a high actor's shadow in view](../../work/2026-11/shadow-raised-ground/journal.md#2026-11-16-raised-ground-and-a-high-actors-shadow-in-view); the capture and its control: [THE.FLM's high shadows in the captured pixels](../../work/2026-11/628_high-actor-shadow-pixels/journal.md#2026-11-20-theflms-high-shadows-in-the-captured-pixels)._

## 8. What a wide shadow covers

`[Bounded Observation]`, by capture; films and ticks below.
The shadow entry goes down the scenery tree by its ground point (§ 1), so a shadow wide enough to hold scenery both nearer and farther than that point covers what the walk draws before it, a nearer building included, and lies under what the walk draws after it, a farther hill included.
`laborday-ld2-fnl` tick 4601: the capture's bottom rows are black where low buildings nearer than the shadow stand, and drawing the shadow at its walk place blacks them out too.
`collage4-elbarto`: a bridge at tick 4500 and a peak at tick 5372, both farther than the point, show over the shadow.
`laborday-arbor1` ticks 6700, 7293 and 7602: a hill's foot is under the shadow at the first and over it at the other two, and the ground order's walk puts 0, 36 and 36 of the world's 158 ground areas after the shadow.
`THEM2.FLM` ticks 21099, 22599 and 23199: `OP_ANIMATE` sprites that our walk places before a giant shadow show in the capture, uncovered; which list their entries reach was not read, so whether the walk or our port of it orders them so is open.

_Source: [giant shadows at their place in the walk](../../work/2026-12/3888_giant-shadow-order/journal.md#2026-12-31-giant-shadows-at-their-place-in-the-walk)._

## Ruled out

* **Shadow geometry or an `OP_AIRBRUSH` op in the hero shape** (§ 1).
  `CTRY.ALL` chunk `0x7F37` has no `0x0171` word; the engine draws the shadow from the slot flag ([#99](https://github.com/neilsh/stunt-reel/issues/99)).
* **An altitude test in the shadow draw's setup** (§ 5).
  No instruction from `0x1E2F` to `0x1D5F`'s setup reads the actor's `y`, though the probe `0x240A` does (§ 3) ([the #478 static read](../../work/2026-11/478_shadow-plane/journal.md#2026-11-14-the-shadow-plane-writer-the-view-slot-and-the-0x806c-readers-read-statically)).
* **A `y` compare in the display-list run inside `0x1D5F`** (`0824:0EC0`, § 5).
  The VM is handed the ground point in view space, not the slot, and its `DGROUP` loads reach no slot record ([the #512 read](../../work/2026-11/512_altitude-cutoff/journal.md#2026-11-16-the-shadows-cull-the-display-list-run-and-stuntexes-shadow-draw)).
* **The probe dropping a high actor's plane, over level ground to 383.5 m and raised ground to 270 m** (§ 7).
  `CTRY.FLM` slot 0 and `FLIP.FLM` slots 8 and 29 kept their level leaf plane at 1.2 to 383.5 m ([the #512 breaks](../../work/2026-11/512_altitude-cutoff/journal.md#2026-11-16-the-shadows-cull-the-display-list-run-and-stuntexes-shadow-draw)); `THE.FLM` slots 3 to 16 kept a raised leaf's plane at 129 to 270 m; and no ground leaf lies below a cube node, the one ground-walk node that reads `y`, so the earlier reading that a slot above a cube's range falls to the `y = 0` plane does not hold for ground leaves ([raised ground and a high actor's shadow in view](../../work/2026-11/shadow-raised-ground/journal.md#2026-11-16-raised-ground-and-a-high-actors-shadow-in-view)).
* **A height cutoff on a shadow whose ground point is in view, at 181 to 270 m** (§ 7.2; one film, `[Bounded Observation]`).
  `THE.FLM` ticks 884 and 885: fourteen shadows of actors 181 to 270 m up reached the shadow draw `0x1C0D` ([raised ground and a high actor's shadow in view](../../work/2026-11/shadow-raised-ground/journal.md#2026-11-16-raised-ground-and-a-high-actors-shadow-in-view)), and the capture shows them as index-0 pixels from tick 837 to 892, which a copy of the program without the shadow call does not draw ([THE.FLM's high shadows in the captured pixels](../../work/2026-11/628_high-actor-shadow-pixels/journal.md#2026-11-20-theflms-high-shadows-in-the-captured-pixels)).
* **A height compare in `STUNT.EXE`'s shadow draw or shadow-flag writers** ([`stunt-exe/shadow.md`](../stunt-exe/shadow.md), [the #512 read](../../work/2026-11/512_altitude-cutoff/journal.md#2026-11-16-the-shadows-cull-the-display-list-run-and-stuntexes-shadow-draw)).

## Open questions

* **A shadow in view above about 270 m, or in a second film** (§ 7.2, [#628](https://github.com/neilsh/stunt-reel/issues/628)).
  Whether the cull is what ends `THE.FLM`'s mark after tick 892 would take a break at `0x1A8F` there.
* **The plane in the record of a slot without `SIF_MOVES`** (§ 6, [#510](https://github.com/neilsh/stunt-reel/issues/510)).
  `NEWFX.FLM` slot 8 held `+0x1E` = `0x0320`, which its shadow then uses, left by a writer not traced.
  `ufoact2-part01d` slots 9 and 10 do not move, and the capture's shadows are not the level ones at `y = 0` that we draw: tick 6227 shows none, tick 6458 a narrower one.
  Their records were not read live.
  _Source: [giant shadows black out the scene](../../work/2026-12/3845_giant-shadows/journal.md#2026-12-28-giant-shadows-black-out-the-scene)._
* **The shadow entry's sort bit** (§ 1).
  Byte 9 of the shape's segment header, which `0x1B0C` returns and the shadow entry keeps at `+0xF`, is untraced; a shape with bit 7 set there would sort its shadow as an actor.
* **The probe's nested collision lists** (§ 3; the `0x2A5B` test is read there, and the box codes 1 to 7 in [`scene-walk-actors.md`](scene-walk-actors.md)).
  A slot whose shape has its own collision list walks the `0x0A02`, `0x0A08` and `0x0A0E` tables, which no note reads yet.
