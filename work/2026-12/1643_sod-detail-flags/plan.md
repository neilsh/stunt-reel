# Plan: what sets the SOD `complex1..3` detail flags

Issue [#1643](https://github.com/neilsh/stunt-reel/issues/1643).
Done when [`sod.md`](../../../research/formats/sod.md) Q-SOD-05 records the opcode, the flag's writer and its value during playback, and any renderer change it implies is filed as its own issue.

## What the start of the work found

These first reads shaped the plan; the [journal](journal.md) holds them with their evidence.

* `SITools` has the `.SOD` sources that use `iftrue complex2` and `iftrue complex3` (`OBJECTS/Planes/SABRE.SOD`), but not the macro file that defines `iftrue` or the flag names (`\stunt\sodmacs.sod`, which the build template `MAKESH.ASM` includes), and no compiled copy of any source that uses them.
  So the issue's step 1, pairing a source with its compiled shape, cannot be done from the archive.
* The source's other `iftrue`/`iffalse` operands are `gouraudflag` and `shadowflag`, and `PLAYONE` keeps a Gouraud byte at `work:0x806B` and a shadow-mode byte at `work:0x806C`, right after the 1024-byte facing-flag table `work:0x7C68..0x8067` that `IFVIS` and `BVIS` index.
  Startup writes `0xFF` to the three bytes before them, `work:0x8068..0x806A`, and no instruction reads them by name.

## Steps

1. **Every runtime condition in the VM** (static, both builds).
   List each display-list handler that skips stream bytes on a condition (`add si, [es:si]` and the handlers that skip operands), and what it reads.
   If none reads a detail word other than through the facing-flag base, the only way a stream can test `work:0x8068..0x806A` is `IFVIS`/`BVIS`/`SORTON` with a flag operand `0x400..0x402`.
2. **Every writer of `work:0x8068..0x806C`** (static, both builds): `mise run re-tool -- disasm` over the whole image and a search of memory operands, in the unpatched image and the Patch #3 image the references ran.
3. **Their value during playback** (live): a `debug-x` plan on Patch #3 reference films that reads `work:0x8060..0x806F` at the bank writer's `ret` (`0x1DD4`, where `ES` is the work segment) at ticks spread over each film, and a watch on the five bytes from the dialog on.
4. **Census** of the stock and corpus shapes: the facing-flag operands `IFVIS`, `BVIS` and `SORTON` take on the census walk (with both `BVGT` arms), whether any lies at `0x400` or above, and a raw byte scan of every corpus file for `IFVIS`/`BVIS` with operands `0x400..0x404`.
5. **What `vm.rs` takes there**: an `IFVIS` on a flag its shape never set is ungated (`parse_visibility_condition`), so a stream testing `0x400..0x402` would draw its section, which matches `0xFF`.
6. **Record**: Q-SOD-05 in `sod.md`, the bytes in [`memory-map-vm.md`](../../../research/playone-exe/memory-map-vm.md), the facing-flag note [`sod-vm-facing.md`](../../../research/playone-exe/sod-vm-facing.md), and [`lod.md`](../../../research/playone-exe/lod.md) § 4's mention of the branches; a renderer issue only if step 3 or 4 finds a flag clear or a shape that tests one.

The reading that `iftrue complexN` assembles to an `IFVIS` on `0x400 + N − 1` stays `[Hypothesis]` unless a compiled shape that uses it turns up: the names and the byte order are the evidence, not the macro.
