---
summary: "`STUNT.EXE` evidence on `.SET`: only it names the file; its rule printer and in-flight rule engine give the event and prop fields; also the crack stub and TYPESET as dump oracle."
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

The editor renders each rule through printf-like templates: the digit after `\\` is the operand's byte offset from its clause's type byte, and the letter its type and width (section 4).
`\\1O` = object at `+1`; `\\1b` = byte; `\\1w` = word; `\\3t` = time of day at `+3`.

**IF** (`0x19534`–`0x1956c`): `never`, `\\1O hits \\2O`, `\\1O crashes`, `\\1p seconds have elapsed`, `Weapon Count = \\1w`.

**AND** (`0x1957f`–`0x19621`): `nothing`, `it's before \\1p seconds`, `it's after \\1p seconds`, `event #\\1w has happened`, `event #\\1w hasn't happened`, `flag #\\1b = \\2b`, `flag #\\1b \x1e \\2b` (byte `0x1E` between the operands, where `TYPESET` prints `<>`), `plane's speed < \\1m mph`, `plane's speed > \\1m mph`.

**THEN** (`0x19639`–`0x1971e`): `do nothing`, `award $\\3w`, `play '\\s` (expanded with `' on chan `, `, vol=`, `, and loop`, `, pilot only` and `, tape only`), `cut to \\1o`, `set time to \\3t`, `finish - \\r`, `change \\1o's \\2v to \\x`, `wait \\3p seconds`, `start recording`, `stop recording`, `stop \\1o`, `kill \\1o`, `explode \\1o`, `fade to \\3w%`, `set flag #\\2b to \\3b`, `modify flag #\\2b by \\3b`, `stop recording if autoediting`.

**The `change` property list** (`0x19772` onward) gives the `\\2v` domain: shape, WE position, altitude, SN position, roll, pitch, yaw, roll anim, pitch anim, yaw anim, heading pitch, heading yaw, heading pitch anim, heading yaw anim, speed, acceleration, zoom, watch obj, method, method obj, visibility, collideability, auto zoom, distance, in property-code order 0–23.

This is the authoritative operator list for [`set-events.md` § 2](../formats/auxiliary/set-events.md#2-event-operators).
It matches the handbook's wording and adds the operand widths.

## 4. The rule formatter

The code that prints a rule is the code that reads its fields, and it sits in the event editor (image offsets into `stunt.img`; DGROUP is image paragraph `0x1486`, so DS `off` is image `0x14860 + off`).
`[Established]`, read with `mise run re-tool -- disasm` on the `--mz` image and checked against `TYPESET`.

| Image offset | What it does |
|---|---|
| `0xCACB` | Points `ES:BX` at event `[DS:0xC828]`: `BX = 2 + 67 × index` in the events segment |
| `0xC1FE`–`0xC244` | Prints a rule: the IF clause from the table at DS `0x4CD4`, the AND clauses at `+5` and `+8` from DS `0x4D1F`, the THEN slots at `+0x0B` + 7k from DS `0x4DD9` |
| `0xCADE` | The template printer: skips `AL` strings to pick the template, then expands each `\\N<letter>` from the clause's byte `+N` |
| `0xC15D`–`0xC1BE` | Maps each type byte to its menu row through the tables at DS `0x38C6` (IF, 5 rows), `0x3923` (AND, 9) and `0x39CC` (THEN, 17) |
| `0xC1C1`, `0xC25D` | Load and store the `One shot` check box (DS `0x483C`) from bit 7 of IF `+3` |
| `0xD2F4`–`0xD40A` | Value converters: time of day, positions, angles, anims, speed, acceleration, distance, zoom; `0xC7B0`–`0xC7CA` the switches and object numbers |
| DS `0x5036` | The `change` property's converter table, 24 words; shape and method, printed specially, hold 0, and zoom's entry is skipped |
| `0xCCEE`–`0xCD5E` | The loader: header to DS `0xC79C`, header `0x52` as THEN slots per record (0 read as 4), `0x53` as the event count (0 read as 16) |
| `0xD303`, `0xE09D`–`0xE0F3` | The time-of-day dialog: encodes `h × 60 + m` into header `0x2E` and decodes it with `0xD2F4`, the hour and minute arrows wrapping at 24 and 60 |
| `0xDFD2`–`0xE1DD` | The stunt-settings dialog: header `0x27` to `0x35` to and from its controls; header `0x30` is the `Camera` list (DS `0x4620`, rows at DS `0x385E`), the initial view |
| `0x3859`–`0x38B8` | The flight start: header `0x30` turns the cockpit off (1), starts the spotter view (6) or sets the look direction (2 to 5); header `0x2E` to DS `0xB730` |

The field map these give, per condition and action, is in [`set-events.md` § 1](../formats/auxiliary/set-events.md#1-file-layout-the-event-table-at-0x54).

_Source: [the rule formatter in STUNT.EXE and a TYPESET check](../../work/2026-12/1608_set-event-fields/journal.md#2026-12-02-the-rule-formatter-in-stuntexe-and-a-typeset-check)._
_Source: the last three rows, [time of day, initial view, tuning bytes and the shadow and explode bits](../../work/2026-12/1798_set-remaining-fields/journal.md#2026-12-05-time-of-day-initial-view-tuning-bytes-and-the-shadow-and-explode-bits)._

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
`mise run sets:flip-bytes` does this for a set's prop records, or with `--header` its header bytes, printing every variant in one DOSBox-X session; [`set-props.md` § 1](../formats/auxiliary/set-props.md#1-prop-record-table-exact-64-byte-stride-0x40) and [`set.md` § 2.4](../formats/auxiliary/set.md#24-time-of-day-and-the-unread-header-bytes) hold what it named.

- **With `-silent` the launch returns once the guest has exited**, so its wall-clock time is the run's.
  On DOSBox-X 2026.10.01 one dump under `dosbox-utils.conf` took about 1 s, and one `mise run sets:flip-bytes` session, under the script's own conf (`cycles = max`, `core = dynamic`, `memsize = 16`), printed 682 dumps in about 7 s, its host directory ending at 1,367 files; both times are whole seconds the journal records, not a kept log.
- **Without `-silent`, DOSBox-X detaches from the console.**
  A launch that is merely redirected returns in milliseconds while the guest is still starting, so a caller must run it in the foreground through a pipe or poll for the output file, and timings taken from a redirect are meaningless.
  Earlier runs this way were slow: a ten-variant batch written against a 675-entry host directory did not finish inside 300 s, and one launch did not produce its dump within 60 s; their DOSBox-X build and conf are not recorded.
- **Why the sweep is now fast is not isolated.**
  No run without `-silent` was repeated under the same build and conf, so `-silent` is the likely cause, not a measured one.

_Source: [TYPESET byte flips on four BOMBING.SET prop records](../../work/2026-11/835_set-prop-fields/journal.md#2026-11-24-typeset-byte-flips-on-four-bombingset-prop-records)._

## 7. The rule engine

The rules fire in `STUNT.EXE` itself while flying, from the same events block the editor prints (handle DS `0xC830`, count DS `0xC7EF`), and a placed prop becomes one of 40 actors whose fields the `change` action writes.
`[Established]`, read with `mise run re-tool -- disasm` on the `--mz` image; what each field means for a set is in [`set-events.md` § 1](../formats/auxiliary/set-events.md#1-file-layout-the-event-table-at-0x54) and [`set-props.md` § 1](../formats/auxiliary/set-props.md#1-prop-record-table-exact-64-byte-stride-0x40).

| Image offset | What it does |
|---|---|
| `0x45E4`, `0x464E` | Flight start (calls `0x3791`, which resets the actors at `0x37C6`, then `0x5330`) and the per-tick step (calls `0x5360`) |
| `0x5330` | Clears the 16 flags (DS `0x2CF8`), the weapon count (DS `0x2CB4`) and every IF `+3` bit but bit 7 |
| `0x5360` | Per tick: ages IF `+3` bit 2 into bit 3, runs paused rules (`0x5D79`), counts seconds-elapsed rules down in place |
| `0x53AB`, `0x53E7`, `0x5415` | Fire crash, weapon count and hits rules, called from the crash (`0x7BB5`, `0xAE1D`), launch (`0x5AB8`) and collision (`0x6C89`) code |
| `0x5D23` | Fires a rule: the AND tests through DS `0x2C72`, the run-state bits of IF `+3`, a one-shot rule's IF type set to 0, then the THEN slots through DS `0x2C84` |
| `0x5E98` | `change`: the property through DS `0x5006` to an actor offset, one word written, two for the positions and altitude |
| `0x5FCD` | A THEN target: the slot's actor from DS `0xB6C6`, or the colliding pair at DS `0x2CF6`–`0x2CF7` |
| `0x8D17` | Lays out the 40 actors 90 bytes apart |
| `0xCD61` | Loads each prop record: `+0x02`–`+0x19` to actor `0x00`–`0x17`, `+0x1A`–`+0x3F` to actor `0x36`–`0x5B`, then rebuilds actor `0x01` (`0xDBA8`) |
| `0x5512` | Per-tick mover: anims and acceleration, then the method's handler through DS `0x2CA6` (six entries, Face to Attach) |

_Source: [the rule engine and the prop loader in STUNT.EXE](../../work/2026-12/1618_set-rule-engine/journal.md#2026-12-02-the-rule-engine-and-the-prop-loader-in-stuntexe)._

### 7.1 The prop method handlers

Each tick an actor whose `+0x00` bit 7 is clear and whose handler word `+0x30` is the mover at `0x5512` (bit 7 set diverts to `0x942A`) has the mover step a prop's actor (90 bytes, actor `0x36`–`0x5B` = record `+0x1A`–`+0x3F`), which then jumps through DS `0x2CA6` on the method word (actor `0x4C`, record `+0x30`) with no range check.
`dt` below is DS `0x922A`, written at `0x6942` as the difference of two actor words and at `0x8CE6` as the difference of two global words (DS `0x9206`, `0x920C`).
In flight the mover's `dt` is a small count: in a SEEK4 flight with no breakpoints, after `9206` reset to 0 at the flight's start, 54 polls 0.3 s apart read `922A` as 0 or 1 while `9206` rose at 47.8 per wall second and `920C` stayed 0, so the `0x8CE6` writer, which would leave `920C` at the previous `9206`, did not run after the reset, and a `dt` of 0 or 1 fits a count of timer ticks per frame `[Bounded Observation]`.
With the probes armed `dt` reached 20; that breakpoints lengthen the frames is likely but not measured.
Which two events the `0x6942` writer's actor words bracket is unread.
Angles are 16-bit BAM, positions the 32-bit X, Y, Z at actor `0x04`, `0x08`, `0x0C` (record `+0x06`–`+0x11`), and every rate step is an unsigned `mul` by `dt` keeping the low word, skipped when the rate is 0.
`[Established]` for the reads and writes and their order, read with `mise run re-tool -- disasm` on the unpacked unpatched build.

**Before every handler**, in this order: roll `0x10 += 0x3E·dt`, heading pitch `0x44 += 0x48·dt`, heading yaw `0x46 += 0x4A·dt`, then speed or distance `0x3A += (0x4E·dt) >> 4` (arithmetic shift).
So acceleration acts on `0x3A` for every method, and the heading anims animate the offset angles of Spot, Follow and Attach as well.

| DS | Method | Entry | Reads, then writes, per tick |
|---|---|---|---|
| `0x2CA6` | Face | `0x5556` | The tail (`0x5655`), then the step (`0x578E`) along the prop's own pitch `0x12` and yaw `0x14` |
| `0x2CA8` | Free | `0x556E` | The step along heading `0x44`/`0x46`, then the tail |
| `0x2CAA` | Seek | `0x5562` | Aims at the method object (`0x570F(0x38)`), writing its pitch and yaw to `0x44`/`0x46`, then Free's body; the heading anims are overwritten |
| `0x2CAC` | Spot | `0x557C` | `0x580F` (`0x580F`–`0x589D`: optional live input; sets roll `0x10` to `r >> 1` when `−0x4000 < r ≤ 0x4000`, else `(0x8000 − r) >> 1`, from the object's roll `r`; takes yaw = object yaw + `0x46` and pitch = `0x44` + half the object's pitch, adding `0x8000` to the yaw when that pitch is below `0x4000` or at or above `0xC000`; places itself at distance `0x3A` against that direction (the direction is negated)), then the tail |
| `0x2CAE` | Follow | `0x5584` | Distance 0 copies the object's position and orientation (9 words); otherwise copies its orientation and places itself at distance `0x3A` against the object's pitch plus `0x44` and yaw plus `0x46` (negated direction) |
| `0x2CB0` | Attach | `0x55D0` | Distance 0 as Follow; otherwise copies its orientation and places itself at the negated offset direction `0x44`/`0x46` rotated by the object's roll, pitch and yaw matrix (`0x04E5`, `0x06B0`) at distance `0x3A` |

`0x2CB2` and `0x2CB4` hold 0 in the image; `0x2CB4` is the weapon count (section 7), so in the image a method word of 6 or 7 reads a table word that is 0 or the weapon count.

- **The tail (`0x5655`)**: if `0x00` bit 2 (autozoom) is set it runs `0x568C`, which sets the camera zoom from the distance to the watch object, floored at `0x2000` on one path and capped at zoom `0x3C`.
  Then, if bit 1 (watch) is set, it aims pitch `0x12` and yaw `0x14` at the watch object `0x36`; otherwise it steps them by `0x40·dt` and `0x42·dt`.
- **The step (`0x578E`)**: nothing when `0x3A` is 0; else `S = (dt·32)·0x3A` as a signed 32-bit product.
  In flight the high word of that product matched `DX` at `0x579D` in 600 of 600 hits of the four Seek speeds, and of the four speeds `0x7FFF` alone crossed the threshold, in 73 of its 150 hits, at observed `dt` of 12 to 18 `[Bounded Observation]`.
  By the code the fast path needs `dt` of at least 9 at speed `0x7FFF`, 32 at `0x2000`, 128 at `0x0800` and 1024 at `0x0100` (where `dt·32` reaches the sign bit, `0x8000`, which `imul` reads as −0x8000, so `h` is −0x80 and also takes it), so at the `dt` of 0 or 1 seen with no probes armed no speed takes it.
  While its high word `h` satisfies `−0x80 < h < 0x80`, it moves each axis by `(dir·(S >> 8)) >> 8` along the angles it was given; otherwise it moves `dir·(S >> 16)` along pitch `0x12` and yaw `0x14` instead, so a fast Free or Seek prop travels along the tail's orientation of the previous tick.
- **Placement (`0x589E`)**: object position plus `(dir·0x3A) >> 8` on each axis, with Y set to 0 when the result is not negative, so Y is clamped to ≤ 0.
  In flight a Follow prop at distance `0x2000` (16.0) with offset pitch `0x4000` reached Y = +12.5, 16 above its object's −3.5 in Y, and was stored at 0; with offset pitch `0xC000` it reached −19.5 and kept it.
  So with the object level, offset pitch `0x4000` places the prop toward +Y and `0xC000` toward −Y, and the clamp holds a placed prop at Y ≤ 0 `[Bounded Observation]`; that fits [`set-props.md` § 1](../formats/auxiliary/set-props.md#1-prop-record-table-exact-64-byte-stride-0x40)'s up-is-negative `coord_y_fixed`, whose sign no flight shows, so that row keeps its tier.
- **Attach and Follow with a turned object**: with offset pitch 0, offset yaw `0x4000` and distance 16.0, against an object at yaw `0x4000`, an Attach prop's target was 16.0 along Z from the object both with the object level and pitched `0x2000`, and (0, 11.31, 11.31) with the object rolled `0x2000`; a Follow prop's target with the object pitched `0x2000` was also (0, 11.31, 11.31) `[Bounded Observation]`.
  Each of the four copied the object's roll, pitch and yaw.
  The handlers account for all four: an offset at yaw `0x4000` lies on the object's pitch axis, so Attach's rotation by the object's matrix leaves it under pitch and turns it 45° under roll (16 × sin 45° = 11.31), while Follow adds the object's pitch to the offset pitch and turns it 45°; the handler reading is `[Established]` above, and its fit to these flights `[Bounded Observation]`.
  Both rotated targets had Y +7.8 and were stored at Y 0.
- **Spot's input**: while DS `0x91D5` is nonzero, `0x67AA` reads two input deltas; mode bit 0 adds to the distance (floored at 0), bit 1 zooms (`0x58EC`), and neither adds them, ×8, to the offset angles.
- Follow and Attach skip the tail, so the watch and autozoom bits and the pitch and yaw anims do nothing on them; Spot, Follow and Attach overwrite the roll anim's work.

_Source: [the six prop method handlers in STUNT.EXE](../../work/2026-12/1803_prop-method-handlers/journal.md#2026-12-05-the-six-prop-method-handlers-in-stuntexe)._
_Source: [flying the method handlers in STUNT.EXE](../../work/2026-12/1830_method-flight-tests/journal.md#2026-12-05-flying-the-method-handlers-in-stuntexe)._

## Ruled out

- *A second `STUNT.EXE` build in `corpus/stuntisl/`*: the extra 1,078 bytes are a stub and padding, and the unpacked images are identical (section 5).
- *The stub as a DOS file infector*: it issues no DOS call of its own, unhooks INT 21h after one patch, and no other executable in the data root (`corpus/`, `builds/`, `stage/`) carries its handler code; only the three copies of this `STUNT.EXE` do (section 5).
- *PLAYONE or MAKEONE reading `.SET`*: neither image contains the string, and both reference only the `VAULT` trio.
- *The event record as a union with no fixed split*: the clauses sit at fixed offsets, and only the operands within a clause overlap by condition or action (section 4).
- *A Follow prop ignoring its object's pitch*: with offset pitch 0 and the object pitched `0x2000`, the prop's target was 11.31 off in Y, the offset turned 45° `[Bounded Observation]` ([flights](../../work/2026-12/1830_method-flight-tests/journal.md#2026-12-05-flying-the-method-handlers-in-stuntexe)).

## Open questions

1. **`SETS\TEMP.SET` and `SETS\TEMP.$$$.`** The editor writes through temporary files; whether output is atomic, and whether `TEMP.$$$` is a spool like `SPOOL.$$$`, is unestablished.
2. **The method fields in flight.**
   `TYPESET` flips of Seek, Follow and Attach props match section 7.1's field reading, except that a Seek prop's dump hides the roll anim and the Watch-off pitch and yaw anims its handler runs.
   _Source: [the flips](../../work/2026-12/1803_prop-method-handlers/journal.md#2026-12-05-typeset-byte-flips-on-seek-follow-and-attach-props)._
   Flights of Seek, Follow and Attach props (section 7.1) measured `dt` in flight, showed speed `0x7FFF` alone of four taking the fast path, at the `dt` of 12 to 18 seen with probes armed, showed which offset pitch the clamp catches, and placed Attach and Follow props for one offset.
   Still open: whether Attach turns an offset off the object's pitch axis with its pitch, whether Follow ignores the object's roll, and whether a fast Seek prop moves along the previous tick's orientation; none was flown.
3. **How the editor restores the rules after a flight.**
   The engine counts seconds-elapsed and `wait` times down in the records and sets a one-shot rule's IF type to 0 (section 7), and only the run-state bits are cleared at the next flight start; whether the editor reloads the set (perhaps from `TEMP.SET`) was not read.
