---
summary: "`PLANES.RES` items `0x7F39`..`0x7F6F` are per-aircraft cockpit scripts: `STUNT.EXE` runs item `m + 0x37` for the plane `m` at `[0xB6C6]`; each opens with a 46-byte flight block."
sidebar_label: "Cockpit scripts"
---

# STUNT.EXE: The Per-Aircraft Cockpit Scripts in PLANES.RES

**Scope:** what the 55 non-model items of `PLANES.RES` hold and which code reads them.
Offsets are into the unpacked unpatched `STUNT.EXE` image (`mise run re-tool -- disasm <start> <end> --image <data root>/builds/unpatched/STUNT.EXE`; `DGROUP` is paragraph `0x1486`).
The `RES` container is in [`formats/res.md`](../formats/res.md).

## 1. Item `m + 0x37` belongs to model `m`

`[Established]` for the reader, by disassembly; `[Supported Inference]` for the content agreement below.

`PLANES.RES` holds 55 models, items `0x7F02`..`0x7F38`, and 55 more items, `0x7F39`..`0x7F6F`, none of which is a shape (none starts with `0x000C`).
At `0x380E` the code takes the shape id of the actor at `[0xB6C6]`, whose shape the plane picker sets (`0x36F6`..`0x3700`); when the archive byte's high nibble is `7` it calls `0x4C15`, which counts the strings of the archive's name table (item 1) and returns the count less one, and adds that to the item byte before starting the result as a script (`0x10CB`).
`PLANES.RES` has 56 strings (the title and 55 names), so model `m` runs script `m + 0x37`; any other actor runs script `0x0111`.
The content agrees: byte-identical tables go with variants of one aircraft (P51D Mustang and Military P51, F16C Falcon and Silver Falcon, Red Hawk and Hawk, Boeing 747 and both shuttles, the four Jennies), save one pair (Curtis June Bug and Pterodactyl), and the five 74-byte scripts, which hold no drawing opcode, go with the Hang Glider, Curtis June Bug, Paraglider, Duck and Pterodactyl.
`0x7F4B` is the `Messer. BF109G`'s (`0x7F14`).
The patch3 `STUNT.EXE` holds the same reader at `0x393A`, and its `PLANES.RES` is the unpatched one byte for byte.
_Source: [The PLANES.RES tables are per-aircraft cockpit scripts that STUNT.EXE runs](../../work/2026-12/1614_planes-res-tables/journal.md#2026-12-02-the-planesres-tables-are-per-aircraft-cockpit-scripts-that-stuntexe-runs)._

## 2. The script VM

`[Established]` for the dispatch and the handlers named; the other opcodes' operands are not read.

| Offset | Role |
|---|---|
| `0x0D53` | RES loader: id in `AX`, item at `ES:0002` |
| `0x10C5`, `0x10CB` | start script `AX`: pointer `[0x059A] = 2`, id `[0x059C]` |
| `0x1127` | fetch an opcode word and jump through `DS:0x0542` (28 entries, opcodes `0x00`..`0x36`) |
| `0x1474` | opcode `0x22`: copy 23 words to `DS:0x33F4`, then reload the actor's model (`0xAE50`) |
| `0x380E` | per-aircraft reader (section 1) |
| `0x4C15` | count the name table's strings, less one |

Every cockpit script opens with opcode `0x22`, so its first 48 bytes are the opcode and a 46-byte block of flight parameters, read by the flight code (among others, `0xA979` reads `[0x33F4]` and `[0x33F8]`).
The block's last word (`[0x3420]`) is the plane's engine sound id, `0xC302`-`0xC307` in the 55 scripts, which the flight cues ([`sound-triggers.md` § 2](../formats/audio/sound-triggers.md#2-the-trigger-table)).
The rest is instrument drawing: opcode `0x00` draws resource `id` at `x, y`, `0x08` jumps on a flag mask, `0x0E` waits, `0x1C` loads a resource, and `0x32` and `0x34` print a number as digits (`[0x33EC]` less the actor's `[+0x08]`, and the actor's `[+0x3A]`).
`0x7F4B`'s ids name `FASTSPR.RES` sprites (`0x1F15`..`0x1F3D`) at screen positions; a glider's 74-byte script waits (`0x0E`) right after its block.
The same VM runs `STUNT.EXE`'s own screen scripts (`0x8101`..`0x8106`).
_Source: [The PLANES.RES tables are per-aircraft cockpit scripts that STUNT.EXE runs](../../work/2026-12/1614_planes-res-tables/journal.md#2026-12-02-the-planesres-tables-are-per-aircraft-cockpit-scripts-that-stuntexe-runs)._

## 3. No sign that PLAYONE runs them

`[Bounded Observation]`: none of the 13 `.ALL` files in the data root holds an id in `0x7F39`..`0x7F6F`, though `SUPERSET.ALL`, not among those 13, holds `0x7F4B` ([`sod-opcode-coverage.md`](../formats/sod-opcode-coverage.md)).
The VM's dispatch bytes at `0x1127` (`es lodsw; mov bx,ax; jmp [bx+imm16]`) do not occur in `PLAYONE.EXE` or `MAKEONE.EXE`; the VM could be coded otherwise there, so this does not rule it out.
_Source: [The PLANES.RES tables are per-aircraft cockpit scripts that STUNT.EXE runs](../../work/2026-12/1614_planes-res-tables/journal.md#2026-12-02-the-planesres-tables-are-per-aircraft-cockpit-scripts-that-stuntexe-runs)._

## Ruled out

* A shape in `0x7F39`..`0x7F6F`: none starts with `0x000C` ([journal](../../work/2026-12/1614_planes-res-tables/journal.md#2026-12-02-the-planesres-tables-are-per-aircraft-cockpit-scripts-that-stuntexe-runs)).
* A literal `+0x37` in the reader: the offset is the name-table count, computed at run time (same entry).

## Open questions

1. What the other 22 words of opcode `0x22`'s block mean (speeds, limits, the panel image), and which flight code reads each.
2. The operand widths of the other 27 opcodes, enough to walk every script to its end and write a `.ksy`.
3. Whether `PLAYONE.EXE` draws a cockpit panel at all, for a film shot from the pilot's camera.
