# Journal

## 2026-12-02: the SITools macro sources against their compiled BINs

- **Question**: do the operand orders and meanings in [`sod-opcodes.md`](../../../research/formats/sod-opcodes.md) and `vm.rs` match what Stunt Island's own shape assembler emitted?
- **Method**: on `main` at `0a2e256`, in a cloud session with the `corpus-sitools` archive (#1660).
  The 17 `.SOD` macro sources under `SITools/OBJECTS/Planes/` (and `TESS/`) that have a `.BIN` beside them were read against their BINs word by word; `stuntreel sod-trace` walked each BIN, wrapped one shape per chunk in a scratch `.ALL`.
  Each BIN was searched for verbatim in `corpus/stuntisl/RES/GAME.RES` (Python `bytes.find`).
  The macro definition file (`objdef`, `vec`, `cmd`, …) is not in SITools, only `COLOURS.INC`.
- **Result**:
  - *Which pairs are shipped bytes.* `BULLET.BIN` (48 bytes) sits once in `GAME.RES` at byte 76, `EXP1`..`EXP8.BIN` (58 bytes each) at 8,012 to 8,418, 58 apart, and `SMOKE.BIN` (288 bytes) at 8,476: 10 of the 17 BINs are shipped shapes.
    `TESTTEXT`, `CURTISS`, `HANGLIDE` and the four `TESS` BINs are not in `GAME.RES`.
  - *`CURTISS` and `HANGLIDE` are not assemblies of their sources.* `objdef curtiss,80*128,…` gives `0x2800`, the BIN's second word is `0x32F9`; its register numbers and constants differ from the source's, and the BIN walks 48 `SHADE16` against the source's 2 `shade16` lines, and the source's 8 runtime `ifvis … ifnot` blocks have no counterpart in the BIN (its walk runs no `GOTO` and no `BVIS`). They were set aside.
  - *Header.* `objdef name,a,b,s[,of_flat]` compiles to `0x000C, a, b, (flags << 8) | s, 0`: `bullet,6000,0,13` gives `000C 1770 0000 000D 0000`, `explosion,16384,16384,12,of_flat` gives `… 010C …`, so `of_flat` is `header_flags` bit 0.
    The four `TESS` BINs open `000E 4000 4000 000C 0000 0000` and their first opcode (`VECTORS`) is at byte 12, not 10.
  - *`cmd <…>`* emits one opcode and one operand word per item, registers as byte offsets (`cmd <clrv,putv 0>` gives `0000 0012 0000`; `cmd <getv 7,intv 4,putv 1>` gives `0009 0054 001B 0030 0012 000C`).
  - *`vectors r` … `vec x,y,z` … `thatsall`* gives `0075 n r*12` then the `n` triples as written: in `SMOKE` `vectors 1` with ten `vec` lines gives `0075 000A 000C`, and `vec 0,-200,0` gives `0000 FF38 0000`. The macro's argument is the first register; `thatsall` supplies the count.
  - *`perspec s,n`* gives `0099 n s`: `perspec 0,2` (`BULLET`) gives `0099 0002 0000`, `perspec 0,11` (`SMOKE`) `0099 000B 0000`, `perspec 0,258` (`CTESS`) `0099 0102 0000`. The count is the first operand word. `DECODE.C:466-469` reads `w` then `w1` and prints `PERSPEC w1,w`, the same order; `vm.rs` reads both words and uses neither.
  - *`animate r,w,var,<ids>`* gives `01F8 r*12 w/2 var n ids…`: `EXP1`'s `animate 0,16384,animatevar,<12 ids>` gives `01F8 0000 2000 0016 000C 1F01..1F0C`, and `SMOKE`'s `animate 1,900,smokevar,<4>` gives `01F8 000C 01C2 0010 0004 …`. So `animatevar` is bank word `0x16` and `smokevar` is `0x10`, and the stored size word is half the macro's.
  - *`ipg cuboid,dx,dy,dz,r`* gives `0063 0000 dx dy dz r*12` (`TESTTEXT`: `0063 0000 2328 2328 2328 0000`); *`rej3d f` / `face a,b,c` / `thatsall`* gives `01B9 f count a*12 b*12 c*12` (`TESTTEXT`: `01B9 0000 0001 0054 0030 0000`).
  - *`linecol`, `moveto`, `zlineto`, `return`* (`BULLET`): `00B4 c`, `00A2 r*12`, `00BD r*12`, `0195`, one word each.
  - *`vpolyz f,c,<pts>`* (`CTESS`) gives `IFVIS f size`, `COLOR c`, `POLYZ n pts*12`; the walk decodes `CTESS` and `GTESS` to `RETURN` once their extra header word is dropped.
  - *`ifvis f` … `ifnot` … `ifend`* (`TESTTEXT`) gives `017A f size`, the first branch, then `019E rel`, a `GOTO` over the second: `size` (`0x2C`) runs from the size word to just past the `GOTO`, and the `GOTO`'s target is its operand's address plus `rel` (`0x22`), where the `RETURN` sits. `SOD.H:66` names `0x017A` `bhid` and `0x0183` `bvis`.
  - *`texture <regs>,<uv>,id`* (`TESTTEXT`) gives `0333 n regs*12 n (u<<8, v<<8)×n id`, 3n + 3 operand words (18 for its `n = 5`); `TTESS`'s `texture3 <3 regs>` inside `ifvis` gives `02BE 0003` and three registers, no shade words.
- **Verdict**: the opcode table's `PERS` row has its operands reversed (fixed in the note; `vm.rs` ignores both words, so nothing decodes differently).
  `VECTORS`, `IPG`, `REJ3D`, `ANIMATE`, `LINECOL`, `MOVETO`, `ZLINETO`, `RETURN`, `GOTO`'s base and the `IFVIS` size agree with the note and `vm.rs`.
  `TESTTEXT`'s `TEXTURE` layout and `TTESS`'s `texture3` are not the shipped encodings (next entry), so neither changes the decoder.
- **Lives in**: [`sod-opcodes.md` § 2.7](../../../research/formats/sod-opcodes.md#27-the-shape-assemblers-macros), [`sod.md` § 2.1](../../../research/formats/sod.md#21-10-byte-header-binary-layout--fmt-sod-header).

## 2026-12-02: the TESS header word and the shipped TEXTURE handler

- **Question**: are the `TESS` header and `TESTTEXT`'s `TEXTURE` the shipped engine's formats?
- **Method**: `mise run re-tool -- disasm` over the unpatched image at `0x1D6D..0x1D93`, `0x21D3..0x220A`, `0x2324..0x235F`, `0x9100..0x9183` and `0x97AA..0x9830`; `mise run re-tool -- vm-handler 0x0333`.
- **Result**:
  - All three object draws load `SI` from `[es:2]` (`0x1D81`, `0x21E2`, `0x2337`) and far-call `0824:0EC0`, image `0x9100`, which ends `es lodsw; call ax` (`0x9161`, `0x9179`): the first header word is where execution starts in the cached segment, which holds the file at offset 2, since `[es:4]` and `[es:8]` read `bounding_size` and `scale_index` ([`sod-vm-generators.md`](../../../research/playone-exe/sod-vm-generators.md#model-frame-the-other-generators) already reads `0x21E2`).
    `0x000C` starts the walk at file byte 10; a `TESS` BIN's `0x000E` would start it at byte 12, where its first opcode is.
  - `0x0333`'s handler `0x97AA` skips ten bytes when `work:0x806B` is clear (`add si,0Ah` at `0x97CC`) and otherwise builds a four-corner polygon with fixed corner coordinates `0` and `0x1F00` (`0x97FA..0x9824`), as [`actor-shadow.md`](../../../research/playone-exe/actor-shadow.md) records. `TESTTEXT`'s first `TEXTURE` takes 36 bytes of operands.
- **Verdict**: the `TESS` header is consistent with the entry-pointer reading, so its `0x000E` is not a corrupt magic; `vm.rs` still rejects such a file, and no shipped shape has one (follow-up in Open questions).
  `TESTTEXT`'s `TEXTURE` is a different encoding from the shipped handler's, so `OP_SPECS` gets no width for `0x0333` from it.
  `texture3` assembling to `0x02BE`, the shipped `GVPOLY16` slot, with no shade words, says the `TESS` sources were built against a different opcode table; they are not evidence for the shipped numbering.
- **Lives in**: [`sod.md` § 2.1](../../../research/formats/sod.md#21-10-byte-header-binary-layout--fmt-sod-header), [`sod-opcodes.md` § 2.7](../../../research/formats/sod-opcodes.md#27-the-shape-assemblers-macros).

## 2026-12-02: the else branch the decoder dropped

- **Question**: does `vm.rs` decode the second branch of `ifvis … ifnot … ifend`?
- **Method**: a synthetic stream (`test_goto_ending_an_ifvis_section_opens_its_else_branch` in `vm_tests.rs`): `REJ` sets a `+Z` flag, `IFVIS` gates `{COLOR; POLYZ A; GOTO +16}`, then `{COLOR; POLYZ B}`, `RETURN`.
  A scratch scan of every `IFVIS`/`BVIS` the walk reaches, in `SUPERSET.ALL` (2,516 shapes) and in the 388 loose SITools BINs beginning `0x000C`, for a section whose last word pair is `019E` and a forward offset; then `sod-trace` over all 2,516 shapes with the old and the new build, compared byte for byte.
- **Result**: before the change the test fails with 0 indices under the opposite gate (expected 3): the walk follows the `GOTO` out of the gated section, past the else branch, so `B` is never decoded.
  `PLAYONE` reaches those bytes only by skipping the section when its flag is clear (`0x9BD7`, the `IFVIS` handler `0x9BCC`'s skip), so they draw under the opposite gate.
  The scan finds two candidates, `0x7F07` (and its loose copy `CURTISSH.BIN`) at `0x346C`, where the `019E` is a `GVPOLY16` shade word, not an opcode, and `TESTTEXT.BIN`, whose walk stops at `TEXTURE` first: no shipped shape and no other SITools BIN uses the pattern.
  The traces of all 2,516 `SUPERSET.ALL` shapes (673,799 lines) are identical before and after the change.
- **Verdict**: adopted: a forward `GOTO` that ends a facing-gated section now opens its skipped bytes as a section under the opposite gate. No stock shape changes, so no film render changes and the adoption rule has nothing to score; a community shape built with `ifnot` gains its else branch.
- **Lives in**: [`sod-opcodes.md` § 2.5](../../../research/formats/sod-opcodes.md#25-bsp-sorting--two-sided-visibility-logic--fmt-sod-ifvis), `vm.rs` `goto`.
