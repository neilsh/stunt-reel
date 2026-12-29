---
summary: "The SOD display-list VM: self-patching dispatch slots, the vertex and vector registers, the transform stack, control flow, `SHADE` colour, and the per-frame routine that enters it."
sidebar_label: "SOD display-list VM"
---

# `PLAYONE.EXE`: SOD Display-List VM

* **Binary**: `PLAYONE.EXE` (LZEXE 0.91; unpacked EXE 201,548 bytes, i.e. the 200,524-byte load image plus its 1,024-byte MZ header)
* **Method**: DOSBox-X `MEMDUMPBIN` of the unpacked image after the LOAD FILM dialog settles; Capstone 16-bit disassembly
* **Scope**: dispatch, the state the opcodes act on, polygon colour, and where the VM is entered; [the SOD VM notes](#the-sod-vm-notes) below list the other subjects.
* **Anchor**: `# [MEM-SOD-VM]`

Runtime segments in the captured session: `CS = 0x0F17`, `DS = 0x1575` for the main data segment, and a fixed display-list work segment at `0x1DF8` holding both the anchor table and the 1024-entry vertex register arena.
The memory image was dumped starting at segment `0x0D51`.

---

## Dispatch

The VM does not compare opcodes one by one.
A dispatch table at `CS:0x1316` contains a 3-byte near jump at every opcode value multiple of 9.
The TAP entry sits at `CS:0x1316 + 0x022E = CS:0x1544` and jumps to `CS:0x3E58`.

In the unpatched image the table is a run of 108 nine-byte slots at load-image offset `0x8240` (Patch #3 has 107, `[Supported Inference]`: [`patch3.md` § 4.1](patch3.md#41-the-patched-build-has-one-dispatch-slot-fewer)), which is paragraph `0x824` (runtime `0x1048` in the `CTRY.FLM` session).
The 6 bytes before each jump aren't padding: they're `26 C7 44 FE imm16`, `mov word es:[si-2], imm16`, and for every slot `imm16 + 0x8240` equals the jump target.
The VM runs with `CS` = paragraph `0x824`, so an opcode word is the offset of its slot.
The first time a slot runs, it overwrites the opcode word in the stream with its handler's IP, so later passes jump straight to the handler.
No separate translation pass exists.
In these coordinates the `GVPOLY` handler `0x995C` (op `0x0168`) is `0x171C`, `0x9A24` (op `0x02BE`) is `0x17E4`, and the `SHADES` handler `0x9481` (op `0x0156`) is `0x1241`.
The `CS:0x1316` addresses above use the session's `CS = 0x0F17` alias for the same code.
`[Established]`, from a byte scan of the unpacked image ([`world-scene.md` § 4](world-scene.md#4-the-dispatch-slots-patch-the-stream-themselves)).

A 2026 community report, from an AI-assisted reading of a disassembly, says the game generates machine code at load time to draw shapes ([*Vibe-exploring Stunt Island*](https://marnetto.net/2026/04/26/vibe-exploring-si)).
`PLAYONE.EXE` generates none: what changes at run time is the bytecode stream, whose opcode words the slots overwrite with handler offsets as described above.
The report most likely describes this self-patching.
`[Bounded Observation]`; `STUNT.EXE` is unchecked.

```mermaid
flowchart LR
    BC["SOD bytecode<br/>ES:SI"] --> OP["lodsw opcode"]
    OP --> JMP["jmp CS:0x1316 + opcode"]
    JMP --> TAP["TAP handler<br/>CS:0x3E58"]
    TAP --> REGS["vertex arena<br/>DS:0x4450 + reg_off"]
    TAP --> NEXT["lodsw next opcode"]
```

The slot for opcode `0x022E` was observed as `E9 rel16` at `CS:0x1544`.
`[Established]` _Source: [108 dispatch slots is the unpatched count](../../work/2026-11/472_research-contradictions/journal.md#2026-11-13-108-dispatch-slots-is-the-unpatched-count)._

## Execution Model

The VM is a stack-based, register-oriented geometry engine.
Opcode semantics and operand widths are in [`formats/sod-opcodes.md`](../formats/sod-opcodes.md); this section holds the state the opcodes act on.
Dispatch is [above](#dispatch).
Each claim carries its tier.

### Vertex Register Bank

`[Established]` for the 12-byte stride, the 1024-entry arena at `DS:0x4450` and the `x/y/z` words ([register side effects](sod-vm-tap.md#register-side-effects) step 4).
`[Supported Inference]` for the index mask.

- The VM keeps 1024 vertex registers (`regs[0..1023]`).
  In `PLAYONE.EXE` each is 12 bytes: three signed 16-bit coordinate words plus projection and flag words at `+6`, `+8` and `+0xA` ([anchor records](sod-vm-tap.md#anchor-record-layout)).
- Bytecode operands address a register by **byte offset** (a multiple of 12).
  The reconstruction decodes `reg_index = (reg_off / 12) & 1023`; the mask keeps a bad operand inside the bank.
- The reconstruction stores each register as three floating-point metres `[x, y, z]`, scaled by the header scale table ([`sod.md`](../formats/sod.md) section 2); the original holds raw 16-bit units.
- Whether `PLAYONE.EXE` paged the bank or kept it in the work segment is Q-SOD-06 in [`sod.md`](../formats/sod.md).
  The captured session holds it in the work segment `0x1DF8`.

### Vector Accumulator

`[Supported Inference]` — operand semantics from `SOD.H`, FreeFlight and the assembler macros; handlers other than `TAP` are not traced, except `INTV`'s rounding, below.

The VM keeps one 3D accumulator, `cur_vert = [x, y, z]`, which the vector opcodes read and write:

- `OP_CLRV` zeroes it; `OP_GETV reg` loads `regs[reg]`; `OP_PUTV reg` stores it into `regs[reg]`.
- `OP_ADDV reg` and `OP_SUBV reg` add or subtract `regs[reg]`; `OP_NEGV` negates; `OP_INTV reg` sets it to the midpoint of `cur_vert` and `regs[reg]`, floored (below).
- `OP_SHLV n` and `OP_SHRV n` multiply or divide by `2^n`.
- `OP_BLOKADD` and `OP_BLOKNEG` apply the accumulator or a negation across a register range.

The CTRY hill example in [hill fins](sod-vm-tap.md#hill-fins) uses this pattern: `GETV 511; SHLV 1; PUTV 510`.

`[Bounded Observation]`, live on Patch #3, one shape: the registers hold integers in view space, and `OP_INTV` floors the midpoint, `floor((cur_vert + regs[reg]) / 2)` per component.
On `LOCATION`'s railway track `0x06D1` (scale index 9), whose 80 registers are an `OP_IPG` cube's corners and 52 `INTV`, 36 `ADDV` and 2 `NEGV` from them, an integer replay so gives all 3,360 register words of 42 draws (film ticks 4400 to 4423); the registers are in 1/256 m, half the shape's unit, as is the object's origin `0x8084..0x8088`.
On that shape they move the projected points a mean 0.45 rows up and 0.34 columns left of the exact ones; the depth floor alone moves a point away from the screen centre, and a floored midpoint that `NEGV` then negates rounds the other way, so the net direction depends on the shape ([`prop-shape-loss.md` § 6](../parity/drawing/prop-shape-loss.md#6-the-railway-tracks-points-are-playones-floored-midpoints)).
The reconstruction takes exact midpoints in model space and draws each polygon vertex moved by its expected floors instead: the decoder counts, per vertex, a quarter register unit for each `INTV` (an odd sum half the time), carried through the later vector ops, `(1 − 2^−s) / 2` per `SHRV s`, and half a unit for the floored object origin (`SodVertex::floor_bias`), and the renderer moves the vertex that many units left, up and nearer in view space, a unit being `2^(s − 15)` m for `0x31CF`'s shift `s` of the object's eye-relative position (the origin words' `2^(s − 16)` m, [`sod-vm-spans.md`](sod-vm-spans.md#the-clip-volume-has-no-near-plane), halved by the loaders' rotation, [facing flags](sod-vm-facing.md#facing-flags-op_rej-and-op_ifvis)).
That raised every reference film on lavapipe (mean SSIM 0.9575 to 0.9585).
A close actor of a coarse shape is drawn on the registers themselves instead ([`scene-walk-actors.md` § 7](scene-walk-actors.md#7-the-unit-a-close-actor-is-drawn-in)).
For an actor of a game shape, `s` in the parity look's floor step is at least `16 − scale_index`, so the unit is never finer than the shape's own ([`scene-walk-actors.md` § 7](scene-walk-actors.md#7-the-unit-a-close-actor-is-drawn-in)); world props are not held to it.
_Source: [each shape drawn with its own expected floors](../../work/2026-12/1587_rounded-midpoints/journal.md#2026-12-02-each-shape-drawn-with-its-own-expected-floors)._
_Source: [the railway track's points are `PLAYONE`'s floored midpoints](../../work/2026-12/1564_railway-row/journal.md#2026-12-02-the-railway-tracks-points-are-playones-floored-midpoints)._

`OP_SHRV` is an arithmetic shift, floored like `INTV` (`[Bounded Observation]`, live on Patch #3, one shape).
On `BALLOON`'s paraglider `0x7F08` under the 5.4× lens, an integer replay of its 485 vector ops (`GETV`, `PUTV`, `ADDV`, `SUBV`, `NEGV`, `SHLV`, `SHRV`, `INTV`) from the traced cube corners gives all 154 registers they write on six draws (film ticks 760 to 783), and the unrounded replay is up to 12.4 register units off.
Mean floors cannot stand in for that where a sign depends on them: the floors turn the canopy's right end wall toward the eye, and `REJ` passes it ([`balloon-mask-iou.md`](../parity/film-scenes/balloon-mask-iou.md#the-straight-down-canopys-stripes-and-grey-edge)), so an actor's `REJ` gates are decided on the program replayed in integers per draw ([facing flags](sod-vm-facing.md#facing-flags-op_rej-and-op_ifvis)).
_Source: [the canopy's vector program sets the walls' facing flag](../../work/2026-12/1703_canopy-rej-integer/journal.md#2026-12-03-the-canopys-vector-program-sets-the-walls-facing-flag)._

The vertex loaders floor too (`[Established]`, static): `OP_VECTORS` (`0x9C51`) and the `OP_IPG` cube (`0xB275`) keep the high word of the exact 32-bit `M · v` and shift it right arithmetically by `work:0x806F` (`sar` at `0x9C7C`, `0xB2E7`), and the quads (`0xB41E`, `0xB4B5`) floor each product's high word apart before summing or differencing them; the cube and quads store half their corners as the other half's negations (`neg` at `0xB2EA`, `0xB447`, `0xB4DE`), so those corners round up.
`OP_TAP` (`0xAD88`) floors its cached point and subtracts the floored origin, about 0 units off on average.
On `BOMB`'s scenery draws of film ticks 200 to 300 an integer replay by this rule gives every one of the 14,276 cube and quad corner registers traced, and with the vector ops reproduces 2,536 of the 2,581 draws (`[Bounded Observation]`, Patch #3; no `OP_VECTORS` register was traced).
So the decoder counts half a unit for each `VECTORS` point and computed corner and minus half for each negated one (`LOADED_FLOOR`; the quads' `2^−s / 2` by corner is left out, since `0x806F` is the view's), which raised the mean SSIM from 0.9586 to 0.9589 (`balloon` -0.0003) but left the props' column lean ([`prop-shape-loss.md` § Ruled out](../parity/drawing/prop-shape-loss.md#ruled-out)).
`[Supported Inference]` for the expected counts and the unit; spheres, discs, dots and lines and the shadow draw's floors are left out.
A zoomed lens lengthens the unit per axis: `0x12DC` multiplies the view matrix's two screen rows by the lens mantissa `zoom / 2^c` and shifts its depth row right by the lens shift `c` ([`lod.md` § 2.2](lod.md#22-how-the-lens-scales-the-projection)), so a register holds depth in `2^(s − 15 + c)` m and the screen axes in `2^(s − 15 + c) / zoom` m.
`[Bounded Observation]`, live on Patch #3: on `BALLOON`'s straight-down 5.4× lens (rows 22115, 22116, 4095; `c` 3) the balloon `0x412D` 63.9 m below the eye has `s` 7 (`work:0x806E` holds `16 − s`, 9) and registers in 31.25 mm of depth and 5.79 mm across the screen, while `BOMB`'s hero under the default lens has full-scale rows and `2^(s − 15)` m.
The renderer scales its floor step by `2^c / zoom` across the screen and `2^c` along depth, which puts 63 of the balloon's 77 traced corners on `PLAYONE`'s pixel against 57, and raised `balloon` (0.9502 to 0.9514 on lavapipe) and `intro` (0.9599 to 0.9606).
_Source: [PLAYONE's register unit grows with the lens zoom](../../work/2026-12/1682_balloon-ring-shift/journal.md#2026-12-03-playones-register-unit-grows-with-the-lens-zoom), [floors in the lens's register unit, on the evidence track](../../work/2026-12/1682_balloon-ring-shift/journal.md#2026-12-03-floors-in-the-lenss-register-unit-on-the-evidence-track)._
_Source: [how the vertex loaders round](../../work/2026-12/1639_loader-floors/journal.md#2026-12-02-how-the-vertex-loaders-round), [the loaders' rule reproduces 98% of BOMB's traced scenery draws](../../work/2026-12/1639_loader-floors/journal.md#2026-12-02-the-loaders-rule-reproduces-98-of-bombs-traced-scenery-draws), [each vertex drawn with its loader's floor](../../work/2026-12/1639_loader-floors/journal.md#2026-12-02-each-vertex-drawn-with-its-loaders-floor)._

### Transform Stack and Subobject Articulation

`[Supported Inference]` — from the assembler macro sources (`SABRE.SOD`, `CURTISS.SOD`) and FreeFlight's `siobj.cpp`; the handlers are not disassembled.

Moving parts (propellers, landing gear, rudders) are subobjects drawn under a hierarchical stack, so they stay attached to the body:

1. `OP_PUSHCENTRE` (`0x007E`) pushes the current rotation origin onto the centre stack.
2. `OP_PUSHRELMAT` (`0x01E6`) pushes the current 3x3 local orientation matrix.
3. `OP_MOVECENTRE reg` (`0x0090`) translates the origin to `regs[reg]`, for example a landing-gear hinge.
4. `OP_ROTX` (`0x02E2`), `OP_ROTY` (`0x01DD`) and `OP_ROTZ` (`0x02EB`) rotate about one axis by a 16-bit BAM angle driven by an animation variable (`undercarriage1`, `rudder`).
   The si-tools reading of the operand differs ([`sod-opcodes.md`](../formats/sod-opcodes.md) section 3).
5. `OP_GOSUB target` (`0x01A7`) evaluates the articulated subobject geometry (for example `sabre_uc`).
6. `OP_POPRELMAT` (`0x01EF`) restores the parent matrix.
7. `OP_POPCENTRE` (`0x0087`) restores the parent rotation centre.

Traced live on Patch #3, a register loaded under `MOVECENTRE reg` projects from the object's origin plus `regs[reg]`: BOMB's hero propeller, registers 42 to 51 under `MOVECENTRE 0x00F0`, lands on its screen words on 38 of 38 frames with register 20 added and on none without it (`[Bounded Observation]`, one film and shape).
_Source: [every register of BOMB's hero projects by the integer gate](../../work/2026-12/1532_bomb-hero-projection/journal.md#2026-12-02-every-register-of-bombs-hero-projects-by-the-integer-gate)._

### Control Flow

`[Supported Inference]`

`OP_GOTO` jumps and `OP_GOSUB` calls by a relative word offset; `OP_RETURN` (`OP_END`) ends the list or returns from a subroutine.
`OP_SORTON` and the conditional branches `OP_IFVIS`/`OP_BVIS`, `OP_BVLT`, `OP_BVGT` and `OP_BZLT` choose which subtree runs; the visibility and BSP behaviour is in [`sod-opcodes.md`](../formats/sod-opcodes.md) section 2.5.
The branch targets are relative, so a walk that mis-sizes one operand desynchronises (see [`sod-opcode-coverage.md`](../formats/sod-opcode-coverage.md) section 4).

### Polygon Colour at `SHADE` Time

`[Established]` for the `SHADE*` level law, static, read in #1498 (below); `[Supported Inference]` for the light, measured below.
Polygon colour is a running word at `[0x41E8]` that `OP_COLOR` and the four shade opcodes all write.
`SHADE1` (`0x0144`), `SHADE2` (`0x014D`), `SHADE16` (`0x02B5`) and `SHADE216` (`0x02C7`) take `norm, base` (handlers at image `0xA526`, `0xA519`, `0xA550`, `0xA55D`, shared tail `0xA52F`): they load `s = word[0x7468 + norm]`, the per-normal shade that `SHADES` (`0x9481`) wrote as `-clamp(N.L >> 16)`, halve it (twice for the 16-level forms; the `2` forms negate it first), and store `base + max(0, (s >> 8) + adj)`, with `adj = -2` when `base == 0x10` (`0xA531..0xA53F`: `sub ah, 10h; neg ah; cmc; sbb ah, ah; shl ah, 1`, `[Established]`, static).
The `GVPOLY` and `GVPOLY16` loops have no such term: between the shift and the clamp they add only `G` (`0x99EB`, `0x9ABB`), so a Gouraud vertex on the `0x10` ramp is two steps above a `SHADE*` colour from the same shade word (`[Established]`, static).
_Source: [the Gouraud routes add no base-0x10 adjustment](../../work/2026-12/1498_vertex-level-offsets/journal.md#2026-12-01-the-gouraud-routes-add-no-base-0x10-adjustment)._
`base` is a ramp start: in the `INTRO.FLM` palette `0x10` is red 16..29, `0x30` grey 48..53, `0x40` brown 64..79, the ramps the capture's triplane uses.
FreeFlight discards the operands and paints with the last `OP_COLOR`.
The light vector `L` is passed in registers to the display-list entry `0x9100` by its caller: scenery gets the world light `DS:0x49EC..0x49F0` unchanged, a rotated object that light turned by its rotation and the view and doubled (caller `0x1CFB`; [`light.md` § 1.2](light.md#12-who-hands-it-the-light)).
`GVPOLY`/`GVPOLY16` give each vertex its own index, which the filler interpolates (below).
Their word after the register list is `(ramp_base << 8) | count` (`0x3004` in `CTRY.FLM`'s `0x7F37`, `0x1004` on the triplane), not a normal register, and `count` shade offsets into the `SHADES` words follow, one per vertex.
`[Established]`, static, for the Gouraud route: `0x9A24` calls the edge builder `0xC9D4` (`0x9A7E`), which reads `count` and then `count` register offsets, and only then reads this word (`es lodsw; mov cx, ax` at `0x9A98`: `CH` is the ramp base, `CL` the loop count) and the shade offsets (`0x9AB0`); `0x995C` does the same at `0x99AF`/`0x99C9`.
The flat routes take their base as `es:[si+1]` after `call [0x8080]`, which is `0xC9D4` or the clipping variant `0xC50E`; `0xC50E` also leaves `SI` on that word (`[Established]`, static): it reads `count` into `work:0x41AC` (`0xC523`), and each register `es lodsw` (`0xC556`, `0xC589`) is paired with one `dec word [0x41AC]` (`0xC561`, `0xC57F`, `0xC59C`), so it reads exactly `count` register offsets; `0xC60C`/`0xC656` push and pop `SI` around their own use of it, `0xC6AF` and `0xC88E` push and pop it, `0xC65A` does not touch it, and the shared tail `0xCA5E` leaves it alone on its reject exits (`0xCAB3`, `0xCACF`) and on the accept path pushes it at `0xCAD7` (and `0xCADA`) and pops both before each `ret` (`0xCB95`/`0xCC4F`, `0xCDAD`/`0xCF1F`).
The Gouraud loop counts its shade offsets with `dec cl` over the ramp word's whole low byte (`0x99FF`, `0x9ACF`); only the skip tail masks it with `and ax, 0Fh` (`0x9970`, `0x9A38`).
_Source: [the clipping edge builder and the Gouraud loop count](../../work/2026-11/472_research-contradictions/journal.md#2026-11-14-the-clipping-edge-builder-and-the-gouraud-loop-count)._ The live probe `ground-objects` broke at the handlers' entry, where `ES:SI` is on `count`, so the base `0x00` it logged ([`world-scene.md` § 4.1](world-scene.md#41-the-gouraud-records-ops-0x0168-0x02be)) is `count`'s high byte, not the ramp. _Source: [GVPOLY16 reads its ramp after the registers](../../work/2026-11/472_research-contradictions/journal.md#2026-11-14-gvpoly16-shifts-its-shade-by-two-and-reads-its-ramp-after-the-registers)._ A flat paint of each such polygon at `base` plus the mean of its vertices' levels moved grey-ramp pixels toward the capture's without raising SSIM. _Source: [GVPOLY polygons painted flat, and the triplane before the ramp word](../../work/2026-11/distill-sod-vm/journal.md#2026-11-01-gvpoly-polygons-painted-flat-and-the-triplane-before-the-ramp-word)._

**The light** (2026-11-05, [#221](https://github.com/neilsh/stunt-reel/issues/221)).
`SHADES` dots `L` with the shape's raw normal words, and an unrotated object is handed the world light as stored, so `L` is in the raw model frame and needs no game-to-`[I1]` axis mapping: the decoder keeps the normals in that frame too.
The mapping is derived, not chosen by score.
The decoded model frame is +Y up ([`coordinates-and-units.md` § 1.2](../formats/concepts/coordinates-and-units.md#12-right-handed-metric-basis-i1)), so `(99, 32766, -17)` points up, and `s = -(N . L)` leaves an upward face at its ramp base and lifts a downward one.
The old stand-in `SHADE_LIGHT = (0, -32767, 0)` had the opposite sign.
Both films set film variable 13 to `0x2D` at tick 0 (`mise run flm-events`), so both get `(99, 32766, -17)`; [`ShadeLight::world`](../../crates/stunt-core/src/sod/light.rs) computes the light from any value as `0x196C` does ([`light.md` § 1.2](light.md#12-who-hands-it-the-light)).
Measured with `DBG_SHADE_LIGHT`, every shape under one light: the world light scored 0.8641 / 0.8128 (`CTRY` / `INTRO`) against the stand-in's 0.8646 / 0.7986, and its negation `(-99, -32766, 17)` and the 180-degree-about-Z form `(-99, -32766, -17)` both scored as the stand-in, so the 99 and 17 move no shade across a ramp step and only the sign of y matters.
The world light for scenery with the stand-in for actors scored as the stand-in exactly, so no scenery shade that reaches the screen moves and the whole gain is on the aircraft.
_Source: [the SHADE light swept with DBG_SHADE_LIGHT](../../work/2026-11/distill-sod-vm/journal.md#2026-11-05-the-shade-light-swept-with-dbg_shade_light)._
Scenery is decoded under the world light; an actor's shape is decoded again under its own light, `R · L` ([`light.md` § 1.3](light.md#13-a-rotated-actor-is-lit-by-r--l)), whenever that light differs from the world light, which it does even at rest ([§ 1.3](light.md#13-a-rotated-actor-is-lit-by-r--l)), or its bank changes ([#474](https://github.com/neilsh/stunt-reel/issues/474)).

**Interpolation.**
The `GVPOLY` handlers write `(index << 8) | fraction` per vertex and the filler `0x75DB` steps it down the polygon's edges and across each span ([`terrain-shade.md`](terrain-shade.md) sections 5-6).
The decoder keeps that 8.8 value per corner in `SodModelIr::gouraud` (`vm.rs` `shade_value`, the fraction the low byte of `s >> 1`, `s` halved first for `GVPOLY16`, and 0 for a negative level), and each vertex's palette index is its high byte.
Beside it the decoder keeps the `SHADES` normal each corner's shade word was lit by, turned into the model frame as its vertex is (`GouraudPolygon::normals`); only the modern look reads it, for an actor's highlight, the polygon's sky fill and, under a chosen sun, its sunlight.
Only that look reads the colour ramp too, under any sun, which a `POLYZ` fill in a `SHADE*` colour and a `GVPOLY*` polygon of three corners or more keep (`SodVertex::ramp`), so the parity path is unchanged.
The renderer fills a per-frame shape's Gouraud polygons by that walk and the world's by a triangle fan interpolated in screen space and rounded per fragment ([ADR 0062](../../docs/adr/0062-per-frame-gouraud-polygons-are-filled-by-playones-edge-walk.md), [`aircraft-shading.md` § 2](../parity/aircraft/aircraft-shading.md#2-the-edge-walk-and-the-vertex-fraction)).

Before the ramp word was read, `INTRO.FLM` tick 1009 drew the triplane in the wrong colours where the capture has a red fuselage and dark red wings (capture above, ours below): [`intro-1009-gvpoly-running-colour.png`](../../work/2026-11/aircraft-render/images/intro-1009-gvpoly-running-colour.png).

_Found 2026-11-01 by the aircraft render round 2; see the [parity log](../../work/2026-10/parity-log/log.md)._

## Per-Frame Routine and Scene Composition

`[Supported Inference]`, static.
The per-frame routine at `0x0EE9` (entered from `0x4A35` with `BX = 0x4888`, the snapshot copy of the film state made at `0x39B0`) builds the sun vector (`0x196C`), sets the view matrix (`0x11FC`), makes one 3D scene draw through `0x824:0x0A05`, then draws the credits string at `+0xFE` with `0x58BD`.
There is no second view or window pass, so a scene the evaluator does not place has no extra layer to supply it.

`DS:0x2275`, which selects `0x824:0x07DC` with `AX = 0xE8`, `CX = 0xD0`, is a video-mode flag set next to an `int 10h` mode change (`0x6E1B`, `0x737B`), not a window compositor.
The window in the `COL3-2.FLM` reference is therefore part of the one scene, not a composited inset.

_Found 2026-10-22 at `ff274e7`; see the [parity log](../../work/2026-10/parity-log/log.md)._

**The credits text.**
`[Established]`, static, and pixel-exact on the `INTRO.FLM` title cards of two captures ([`pfont.md` § 3.2](../formats/auxiliary/pfont.md#32-drawing-the-credits)).
After the scene, `0x0F7B` skips the text when its first byte at `state + 0xFE` is negative, measures each line with `0x58D0` (the sum of `PFONT.BIN` widths at `DS:0x4F02`), centres it in the clip rectangle at `DS:0x2294..0x229A` as `left + ((right - left - width) >> 1)`, puts line 1 at `top + ((bottom - top - 28) >> 1)` and line 2 twenty rows lower (skipped when empty), and calls `0x58BD` with colour `0xFF`.
`0x58BD` draws the string through the text driver slot `[0x225A]` twice: at `x + 1` in colour 0, then at `x` in the given colour, so the shadow lies under the ink.
The font layout and the whole rule are in [`pfont.md`](../formats/auxiliary/pfont.md); the renderer draws it over offscreen pages ([`credits.rs`](../../crates/stunt-core/src/credits.rs)).

_Found 2026-11-01 for [#75](https://github.com/neilsh/stunt-reel/issues/75); see the [parity log](../../work/2026-10/parity-log/log.md)._

The scene walk `0x1DD5`, which queues each drawn actor and, for a slot with `SIF_SHADOW`, its ground shadow, and the shadow draw itself are in [`actor-shadow.md`](actor-shadow.md).

## The SOD VM Notes

| Note | Holds |
|---|---|
| [`sod-vm.md`](sod-vm.md) | Dispatch, the execution model (registers, accumulator, transform stack, control flow), `SHADE` colour, and the per-frame routine that enters the VM |
| [`sod-vm-tap.md`](sod-vm-tap.md) | `OP_TAP`: operand encoding, anchor records, register side effects, hill fins, `HUGETAP` and the Rust mapping |
| [`sod-vm-generators.md`](sod-vm-generators.md) | The model frame: cube corners, `OP_VECTORS`, the `OP_IPG` quads and the generator table, and view-facing type-8 shapes |
| [`sod-vm-screen-shapes.md`](sod-vm-screen-shapes.md) | `OP_SPHERE`'s screen disc and `OP_BLOCK`'s screen square |
| [`sod-vm-perfdisk.md`](sod-vm-perfdisk.md) | The `OP_PERFDISK` disc |
| [`sod-vm-facing.md`](sod-vm-facing.md) | The facing flags and gates (`OP_REJ`, `OP_IFVIS`, `BZLT`) and the back-face span test |
| [`sod-vm-lines.md`](sod-vm-lines.md) | Two-vertex polygons, `ZLINETO` lines and `DOT` points |
| [`sod-vm-spans.md`](sod-vm-spans.md) | Inclusive polygon spans and outlines, the clipper with no near plane, and truncated projected points |

## Old Section Numbers

Until 2026-12 these notes ran one section numbering across six files, which dated records still cite.
Each old number is now at:

| Old section | Now at |
|---|---|
| 1 | [Dispatch](#dispatch) |
| 2 to 7 | [`sod-vm-tap.md`](sod-vm-tap.md): [TAP operand encoding](sod-vm-tap.md#tap-operand-encoding), [anchor records](sod-vm-tap.md#anchor-record-layout), [register side effects](sod-vm-tap.md#register-side-effects), [hill fins](sod-vm-tap.md#hill-fins), [HUGETAP](sod-vm-tap.md#hugetap), [Rust mapping](sod-vm-tap.md#rust-mapping) |
| 8, 8.1 to 8.5 | [Execution model](#execution-model) to [polygon colour at `SHADE` time](#polygon-colour-at-shade-time) |
| 8.6 | [`sod-vm-facing.md`](sod-vm-facing.md#facing-flags-op_rej-and-op_ifvis) |
| 8.7, 8.8 | [`sod-vm-generators.md`](sod-vm-generators.md); `OP_SPHERE` and `OP_BLOCK` in [`sod-vm-screen-shapes.md`](sod-vm-screen-shapes.md) |
| 8.8.1 | [`sod-vm-perfdisk.md`](sod-vm-perfdisk.md#op_perfdisk-and-the-disc) |
| 8.9, 8.10 | [`sod-vm-lines.md`](sod-vm-lines.md) |
| 8.11, 8.13, 8.14 | [`sod-vm-spans.md`](sod-vm-spans.md) |
| 8.12 | [`sod-vm-facing.md`](sod-vm-facing.md#back-faces-the-span-test) |
| 9 | [Per-frame routine and scene composition](#per-frame-routine-and-scene-composition); 9.1 in [`actor-shadow.md`](actor-shadow.md) |
| 10 | The Open questions of `sod-vm.md`, `-generators`, `-perfdisk`, `-facing`, `-lines` and `-spans`; `OP_TAP`'s open items close [Rust mapping](sod-vm-tap.md#rust-mapping) |

## Open questions

* **Who sets `SodVertex::flags` bit 1 (two-sided).**
  The field is documented as bit 1 in [`SodVertex`](../../crates/stunt-core/src/contracts/shape/mod.rs), but nothing is known to write it: the decal path sets bit 0, and no handler or SOD stream field is known to carry bit 1.
  The renderer now culls back faces on a clockwise winding, so a facet the player draws two-sided would be dropped.
  The only frame identified as affected is `CTRY.FLM` tick 832, worth about 0.0003 of the film mean, so this is a correctness question about a contract field rather than a parity lever.

* **The `SHADE` light vector and the `GVPOLY16` colour path** ([`SHADE` colour](#polygon-colour-at-shade-time)).
  Closed: the callers that hand `0x9100` its light are the three call sites of [`light.md` § 1.2](light.md#12-who-hands-it-the-light), and the renderer shades scenery with the world light ([#221](https://github.com/neilsh/stunt-reel/issues/221)) and an actor with `R · L` ([#474](https://github.com/neilsh/stunt-reel/issues/474)); `GVPOLY16` reads its ramp from the word after its registers ([`SHADE` colour](#polygon-colour-at-shade-time)).
  Closed: the vertex fraction and the edge walk, drawn on per-frame shapes since [#1465](https://github.com/neilsh/stunt-reel/issues/1465) ([`aircraft-shading.md`](../parity/aircraft/aircraft-shading.md) section 2).
  Closed: the base-`0x10` adjustment is the `SHADE*` tail's alone; `vm.rs` no longer applies it to `GVPOLY`/`GVPOLY16` vertices ([`SHADE` colour](#polygon-colour-at-shade-time), [#1498](https://github.com/neilsh/stunt-reel/issues/1498)).
  Open: the light for a film-variable-13 value other than `0x2D`.
  It and the other shade rules decide the colour of the aircraft parts a full `SORTON` walk would reach ([`hero-aircraft-placement.md`](../parity/aircraft/hero-aircraft-placement.md) section 1).
