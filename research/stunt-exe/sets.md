---
summary: "`STUNT.EXE` evidence on `.SET`: neither `MAKEONE` nor `PLAYONE` names it, its display templates give the IF/AND/THEN vocabulary with operand widths; also the crack stub and TYPESET as dump oracle."
sidebar_label: "Set engine & event vocabulary"
---
# STUNT.EXE: The Set Engine and Its Event Vocabulary

**Scope:** what the authoring executable does with `.SET` files, read from its unpacked image.
Byte layouts stay in [`formats/auxiliary/set.md`](../formats/auxiliary/set.md); this note records the code-side evidence that governs them.

## 1. Which builds the corpus holds

| File | Size | Unpacks to |
|---|---|---|
| `corpus/siarchive/Films/OldPLAY/STUNT.EXE` | 137,240 | `stunt.img` 248,460 |
| `corpus/stuntisl/STUNT.EXE` | 138,318 | `stunt.img`, the same image behind a crack's entry stub (section 5) |
| `corpus/siarchive/Films/OldPLAY/MAKEONE.EXE` | 103,247 | `makeone.img` 201,884 |
| `corpus/siarchive/Films/OldPLAY/PLAYONE.EXE` | 102,703 | `playone.img` 200,524 |
| `corpus/siarchive/Films/MultiFLM/*/PLAYONE.EXE` | 97,790 | not yet unpacked |
| `corpus/stisldem/PLAYONE.EXE` | 102,703 | same build as `corpus/stuntisl/` |

Two distinct `PLAYONE` builds circulate (97,790 and 102,703 bytes).
`corpus/stuntisl/PLAYONE.EXE` is the 102,703 one, so every `[MEM-*]` offset in [`playone-exe/`](../playone-exe/) describes that build and must be re-checked before being applied to the 97,790 one.

Unpack with `python python/scripts/unlzexe.py <exe> build/re/<name>.img`.

## 2. STUNT.EXE alone reads and writes `.SET`

String evidence in the unpacked image (offsets are into `stunt.img`):

| Offset | String |
|---|---|
| `0x182f9` | `SETS\*.SET` |
| `0x18304` | `SETS\TEMP.SET` |
| `0x18312` | `SETS\TEMP.$$$` |
| `0x18002` | `LOAD SET` |
| `0x1800b` | `SAVE SET` |
| `0x17f75` | `Save set before doing this?` |
| `0x1804a` | `Prop 1 needs to be placed` / `before the stunt can be flown.` |

Neither sibling executable carries a `.SET` string.
`makeone.img` and `playone.img` each reference only `VAULT\*.TKE`, `VAULT\*.FLM`, `VAULT\SPOOL.$$$` and `VAULT\*.*`.
So `.SET` is written and read by `STUNT.EXE` alone: the film linker and the player reach a set through the `.ALL` archive, never by opening the file.
`[Established]` for the string evidence; the `.ALL` path is `[Hypothesis]`.

The `Prop 1 needs to be placed` string is independent support for prop slot 1 being the flown aircraft rather than a placed prop, which is what the size law in [`set-events.md` § 1](../formats/auxiliary/set-events.md#1-file-layout-the-event-table-at-0x54) forced.

## 3. The event vocabulary, from the display templates

The editor renders each rule through printf-like templates, so the specifier type after each argument index gives the operand's width.
`\\1O` = first argument, object index; `\\1b` = byte; `\\1w` = word; `\\3t` = time.

**IF** (`0x19532`–`0x1956c`): `\\1O hits \\2O`, `\\1O crashes`, `\\1p seconds have elapsed`, `Weapon Count = \\1w`, `nothing`.

**AND** (`0x19587`–`0x19621`): `it's before \\1p seconds`, `it's after \\1p seconds`, `event #\\1w has happened`, `event #\\1w hasn't happened`, `flag #\\1b = \\2b`, `flag #\\1b` + ` \\2b` (an operator is filled between them), `plane's speed < \\1m mph`, `plane's speed > \\1m mph`.

**THEN** (`0x19639`–`0x1971e`): `do nothing`, `award $\\3w`, `play '` + `' on chan ` + `, vol=`, `cut to \\1o`, `set time to \\3t`, `finish - \\r`, `change \\1o's \\2v to \\x`, `wait \\3p seconds`, `start recording`, `stop recording`, `stop \\1o`, `kill \\1o`, `explode \\1o`, `fade to \\3w%`, `set flag #\\2b to \\3b`, `modify flag #\\2b by \\3b`, `stop recording if autoediting`.

**The `change` property list** (`0x19772` onward) gives the `\\2v` domain: shape, WE position, altitude, SN position, roll, pitch, roll anim, pitch anim, yaw anim, heading pitch, heading yaw, heading pitch anim, heading yaw anim, speed, acceleration, zoom, watch obj, method, method obj, visibility, collideability, autozoom.

This is the authoritative operator list for [`set-events.md` § 2](../formats/auxiliary/set-events.md#2-event-operators).
It matches the handbook's wording and adds the operand widths.

## 4. What this buys the event-table work

The templates are fed from the record, so the code that formats a rule is the code that reads its fields.
Finding the formatter and reading how it loads each `\\N` argument converts the current inferred field map into a direct one.
That is the next step, and it needs a disassembler rather than byte diffing; [`playone-exe/static-tooling.md`](../playone-exe/static-tooling.md) records which ones were evaluated.

## 5. The retail install and TYPESET.EXE

`corpus/stuntisl/` is a full install of the retail game as a 1992 cracked release, and it settles two things.

**Its STUNT.EXE is the OldPLAY build with a crack's patch stub appended** (`[Established]`, byte comparison 2026-11-06, stub read by hand 2026-11-07).
The 138,318-byte file is the 137,240-byte one with three header words changed (page count, IP and CS), zero padding to file offset `0x21A00`, and 590 bytes of code there that take the entry point.
Both unpack to the same 248,460-byte image, so a `STUNT.EXE` address holds in either copy.
`unlzexe.py` finds the LZEXE loader by its code, so it unpacks this copy and reports the stub.
`NEV_001/STUNT.EXE` in the same install is the unmodified file, and `MAKEONE.EXE` and `PLAYONE.EXE` are identical to OldPLAY's.

The stub is a one-shot memory patcher; it writes no file:

1. At entry it copies its first `0x1A2` bytes to the top of memory, saves and lowers the BIOS memory size at `0:0413`, points INT 21h (vector `0:0084`) at the copy, and far-returns to the original entry `2152:000E`, kept at stub offset `0x0C`.
2. Its INT 21h handler passes every call through until the first close-file call (AH=`3Eh`, the function byte at stub offset `0x09`), by which time LZEXE has unpacked the program.
3. On that call it scans the program from its load segment for a 21-byte pattern under a wildcard mask (pattern at stub offset `0x12`, mask at `0x3C`).
   In the unpacked image the pattern matches once, at image offset `0x6163`: `mov si,…; call …; jb …; cmp ax,[2D4E]; je +9`.
4. It writes `90 90 90 90 90 90 EB` at match + 6, which removes the `jb` and the `cmp` and turns the `je` into a `jmp`, so the failure branch never runs.
5. It restores INT 21h and `0:0413` and chains to DOS, leaving nothing hooked.

The install's `CRACK.EXE` (1,134 bytes) carries the strings `Stunt Island Loader done by The Terminator on the 92/10/30` and `Look for other [FLT] Releases`, so the stub is that group's crack.
The patched branch is presumably the copy-protection check; that rests on the release, not on reading the check, since the strings it loads were not resolved (`[Supported Inference]`).

**It holds `TYPESET.EXE`, the tool that produced every printed set dump.**
The install ships the wrapper: `SETINFO.BAT` is `TYPESET %1.SET > %1.TXT` and `PRINTSET.BAT` is `TYPESET %1.SET > PRN:`.
Four of the 22 `.TXT` files in `Misc/Sets/` (`BOMBING`, `DRIVING`, `FIND&HIT` and `REALISM`) hold its output, six set dumps inside tutorial prose; the rest print no set.
The dumps' wording ("Event#1 One Shot", "If … And … Then …") is that program's, not the handbook's.

_Source: [printed set dumps against the prop bytes](../../work/2026-11/483_set-prop-slots/journal.md#2026-11-20-printed-set-dumps-against-the-prop-bytes)._

TYPESET is LZEXE-packed (28,411 to 39,786 bytes, `build/re/typeset.img`) and is a Microsoft C program.
Its string table carries the same operator templates as `STUNT.EXE` plus one `STUNT.EXE` builds at run time: `flag #\1b <> \2b`, the not-equal qualifier.
It also lists `yaw`, `auto zoom` and `distance` in the `change` property set.

The install's own `SETS/` directory holds 36 `.SET` files — the retail levels, including `CTRY.SET`, the set behind `CTRY.FLM` — which are additional layout samples the community archive does not duplicate.

## 6. Running the retail utilities

The install ships DOS programs, so the printer itself is a usable oracle.

```
dosbox-x -silent -conf tools/dosbox/dosbox-utils.conf -c "typeset base.set > out.txt" -c "exit"
```

[`dosbox-utils.conf`](../../tools/dosbox/dosbox-utils.conf) mounts `build/utils` as `C:` and deliberately starts no MCP server, because the debugger port belongs to whichever MCP server session is running ([ADR 0021](../../docs/adr/0021-capture-chooses-its-control-port.md)).
Copy `TYPESET.EXE` and the set under test into `build/utils` first.
Verified: `TYPESET` on `BOMBING.SET` reproduces the same field list as `BOMBING.TXT`, so the oracle matches the shipped dumps.

That makes a byte-to-field map mechanical: flip one byte, dump again, and diff the two outputs, ignoring the `File Name` and `Printed at` lines.
`mise run typeset-flip` does this for a set's prop records, printing every variant in one DOSBox-X session; [`set.md` § 3.1](../formats/auxiliary/set.md#31-prop-record-table-exact-64-byte-stride-0x40) holds what it named.

- **With `-silent` the launch returns once the guest has exited**, so its wall-clock time is the run's.
  On DOSBox-X 2026.10.01 one dump under `dosbox-utils.conf` took about 1 s, and one `mise run typeset-flip` session, under the script's own conf (`cycles = max`, `core = dynamic`, `memsize = 16`), printed 682 dumps in about 7 s, its host directory ending at 1,367 files; both times are whole seconds the journal records, not a kept log.
- **Without `-silent`, DOSBox-X detaches from the console.**
  A launch that is merely redirected returns in milliseconds while the guest is still starting, so a caller must run it in the foreground through a pipe or poll for the output file, and timings taken from a redirect are meaningless.
  Earlier runs this way were slow: a ten-variant batch written against a 675-entry host directory did not finish inside 300 s, and one launch did not produce its dump within 60 s; their DOSBox-X build and conf are not recorded.
- **Why the sweep is now fast is not isolated.**
  No run without `-silent` was repeated under the same build and conf, so `-silent` is the likely cause, not a measured one.

_Source: [TYPESET byte flips on four BOMBING.SET prop records](../../work/2026-11/835_set-prop-fields/journal.md#2026-11-24-typeset-byte-flips-on-four-bombingset-prop-records)._

## Ruled out

- *A second `STUNT.EXE` build in `corpus/stuntisl/`*: the extra 1,078 bytes are a stub and padding, and the unpacked images are identical (section 5).
- *The stub as a DOS file infector*: it issues no DOS call of its own, unhooks INT 21h after one patch, and no other executable in the data root (`corpus/`, `builds/`, `stage/`) carries its handler code; only the three copies of this `STUNT.EXE` do (section 5).
- *PLAYONE or MAKEONE reading `.SET`*: neither image contains the string, and both reference only the `VAULT` trio.
- *A fixed field map for the event record*: the same template set is rendered from records whose index marker sits at different offsets, so the record is a union keyed by rule shape.

## Open questions

1. **The event formatter.**
   Locate the code that references the templates at `0x19532`–`0x1971e` and read the record fields feeding each specifier.
   This is the shortest path to a complete field map.
2. ~~**Which `PLAYONE` build the `[MEM-*]` offsets describe.**~~ Answered: the retail build.
   [`../playone-exe/patch3.md`](../playone-exe/patch3.md) maps the capture offsets on the Patch #3 build; the remaining rows are [#78](https://github.com/neilsh/stunt-reel/issues/78).
3. **`SETS\TEMP.SET` and `SETS\TEMP.$$$.`** The editor writes through temporary files; whether output is atomic, and whether `TEMP.$$$` is a spool like `SPOOL.$$$`, is unestablished.
