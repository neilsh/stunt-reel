# Journal: `.SET` event record fields from `STUNT.EXE`'s rule formatter

## 2026-12-02: the rule formatter in STUNT.EXE and a TYPESET check

**Question**: which bytes of a 67-byte event record feed each `\N` specifier of the rule templates at image `0x19532`–`0x1971e`, per condition and action ([#1608](https://github.com/neilsh/stunt-reel/issues/1608)).

**Method**: static disassembly on commit `edea12b`.
`corpus/stuntisl/NEV_001/STUNT.EXE` (the unmodified copy) was unpacked with `python python/scripts/unlzexe.py` to `build/re/stunt.img` (248,460 bytes) and with `--mz` to `build/re/stunt_mz.exe`.
`mise run re-tool -- xref build/re/stunt_mz.exe --string 'never'` and `--string 'do nothing'` found the template tables' users at DS `0x1486` (DGROUP at image `0x14860`); `mise run re-tool -- disasm <start> <end> --image build/re/stunt_mz.exe` read `0xC0A0`–`0xC300`, `0xCAC0`–`0xCD80`, `0xD2F4`–`0xD440`, `0xC7B0`–`0xC7F8` and `0x89DC`–`0x8AE1`.
Tables were read from the image at DGROUP offsets with a short Python reader.
A corpus count used the 36 sets under `corpus/stuntisl/SETS/` (675 event records).
Then [`typeset_events.py`](typeset_events.py) printed 28 edited copies of `DUCK.SET` with the retail `TYPESET.EXE` (MD5 `40a0c481…`) in one silent DOSBox-X 2026.10.01 session, after `mise run dosbox-x-build`.

**Result**:

*The rule printer.*
`0xC1FE`–`0xC244` prints the record at `ES:BX` (`0xCACB` sets `BX = 2 + 67 × index`): the IF clause at `+0` from the table at DS `0x4CD4`, `add bx,5`, two AND clauses 3 bytes apart from DS `0x4D1F`, then eight THEN slots 7 bytes apart from DS `0x4DD9`.
So the record is a 5-byte IF clause, two 3-byte AND clauses and eight 7-byte THEN slots, the split [`set.ksy`](../../../research/formats/auxiliary/set.ksy) already had.
`0xCADE` takes the clause's type byte in `AL` and skips that many NUL-terminated strings, so the type byte is the template's index in its table; an index past a table's end reads on into the next table.
The editor's menu-order tables cover IF `0`–`4` (DS `0x38C6`), AND `0`–`8` (DS `0x3923`) and THEN `0`–`16` (DS `0x39CC`), read as `xlat` at `0xC15D`–`0xC1BE` on the type bytes at record `+0`, `+5`, `+8` and `+0x0B` + 7k.

*Specifiers.*
`\N<letter>` adds the digit `N` to the clause's base (`0xCBAE`–`0xCBB7`), so `N` is a byte offset from the clause's type byte:

| Letter | Reads | Prints |
|---|---|---|
| `b` | signed byte | decimal (`0x89E6`) |
| `w` | signed word | decimal |
| `p` | word | `word × 2` as hundredths: 50 Hz ticks as seconds; `shl` makes 32,767 ticks (655.34 s) the largest that prints right |
| `t` | word | `(word + 0x8000) × 1440 / 65536` minutes as `HH:MM` (`0xD2F4`, `0xD31C`) |
| `m` | word | `word × 5454 / 65536` (`0xD3CE`), the same scale as `change speed` |
| `v` | byte | the `change` property name, from DS `0x4F12` |
| `o`, `O` | signed byte | `o`: −1 `1st object`, −2 `2nd object`; `O`: −1 `any object`, −2 `any weapon`; else the prop's shape name and `(slot + 1)` |
| `x` | property at `+2`, 32-bit value at `+3`–`+6` | per property, below |
| `r` | word at `+3` | finish result, from DS `0x39DD`: `success`, `general failure`, `too high`, `too low`, `off to the right`, `off to the left`, `too far away`, `too close`, `too early`, `too late`, `missed mark`, `hospital`, `crash OK` (0–12) |
| `s` | word at `+3`, bytes `+5`, `+6` | sound name, `' on chan ` + bit 4 of `+5` + 1, `, vol=` + bits 2–3 of `+5` + 1, `, and loop` if bit 7 of `+5`; `, pilot only` if bit 1 of `+6`, else `, tape only` if bit 0 |

`\x` (`0xCAFC`–`0xCB2B`) loads `AX = [+3]` and `DX = [+5]`: property 0 prints a shape name, 16 (zoom) prints `(AX × 100 + 0x1000) / 0x2000` hundredths (`0xD40A`), 18 (method) prints a name from DS `0x383B` (`Face`, `Free`, `Seek`, `Spot`, `Follow`, `Attach`, empty, `Pilot CP`, `Pilot no CP`, `Left side`, `Right side`, `Rear`, `Bomb`, `Spotter`, codes 0–13), and the rest call the converter at DS `0x5036` + 2 × property and print `DX:AX` as a signed 32-bit number (`0x8A06`).
The converters: WE and SN positions `(value / 65536 + 10000) × 10` over all 32 bits (`0xD348`), altitude the same negated without the offset (`0xD33F`); roll and heading pitch `AX × 360 / 65536` (`0xD3B1`), pitch the same folded to ±180 (`0xD3A0`), yaw and heading yaw negated first (`0xD3AF`); roll, pitch and heading pitch anims `AX × 18000 / 65536` (`0xD3E6`), yaw and heading yaw anims negated first (`0xD3E4`); speed × 5454 / 65536, acceleration × 17045 / 65536 (`0xD3D8`), distance × 1280 / 65536 (`0xD3C4`); watch obj and method obj `AX + 1` (`0xC7CA`); visibility, collideability and auto zoom 1 when the low byte is nonzero (`0xC7B0`).
The position and altitude converters use `DX`, and watch obj and method obj (`0xC7CA`, `inc ax`) leave it as loaded, so those print `+5`–`+6` too; the others return `CWD`, so `+5`–`+6` are unread for them.
The zoom input parser at `0xD3FF` is the inverse, `hundredths × 0x2000 / 100`.

*The IF clause's other bytes.*
`0xC1C1`–`0xC1CA` loads the `One shot` check box (widget at DS `0x483C`, label DS `0x3788`) from bit 7 of IF `+3`, and its callback `0xC25D` writes back `0x80` or `0` into the whole byte.
No reader of IF `+4` was found in the printer or the editor code read.

*The loader.*
`0xCCEE`–`0xCD5E` reads the 84-byte header to DS `0xC79C`, then takes header `0x52` as THEN slots per record (0 read as 4), so the record on disk is `11 + 7 × slots` bytes, and header `0x53` as the event count (0 read as 16); each record is read into a 67-byte (`0x43`) stride.

*Corpus.*
Over the 675 records of the 36 retail sets, IF types are 0 (20), 1 (444), 2 (29), 3 (149) and 4 (33); every nonzero type-3 or type-4 operand sits at `+1`–`+2` (6 type-3 records hold 0 there) (`DUCK.SET` event 1: `d0 07`, 2,000 ticks, 40 s), IF `+4` is 0 in all 675, and IF `+3` is `0x80` in 7 and `0x01` in 4, all others 0.
Header `0x52` is 8 in all 36.
Of 445 `change` slots, 51 change shape, 8 WE, 4 altitude and 28 SN position; all 40 position or altitude changes and 63 of the other 405 have nonzero `+5`–`+6`, and no slot of any other action but `play` has.
The 225 `play` slots set no bit of `+5` outside 2–4 and 7, and none of `+6` above bit 1.
Finish results 0–12 all occur.

*TYPESET.*
Each variant edits `DUCK.SET`'s first record; THEN edits go in slot index 2.

| Variant | TYPESET prints |
|---|---|
| none | `Event#1 One Shot`, `If 40 seconds have elapsed` |
| IF `+3` = `0x80` | `Event#1` without `One Shot` |
| IF `+3` = `0x01`; IF `+4` = `0x01` | unchanged |
| IF `+1`–`+2` = 256 | `If 5.1 seconds have elapsed` |
| AND `07 00 40` | `plane's speed < 1364 mph` |
| AND `03 05 00` | `event #5 has happened` |
| `change` zoom `0x4000` | `2.5` |
| `change` roll, pitch, heading pitch anim `0x4000` | `4500` each |
| `change` yaw anim `0x4000` | `-4500` |
| `change` WE `0xFC4D8000`; `0x00008000` | `90535`; `100005` |
| `change` altitude `0xFC4D8000` | `9465` |
| `change` roll `0x4000` with `+5`–`+6` = `12 34` | `90` |
| `change` method 7 | `general failure` |
| `change` watch obj 5; method obj 5 | `6`; `6` |
| `change` visibility 2 | `1` |
| `change` distance, speed `0x4000` | `320`; `1364` |
| `play` `03 00 9c 02` | `on chan 2, vol= 4, and loop, pilot only` |
| `finish` 12 | `crash OK` |
| `set time` 0; `0x8000` | `12:00`; `00:00` |
| `explode` −1; −2 | `1st Object`; `2nd Object` |

Every row matches the `STUNT.EXE` reading except two: TYPESET prints zoom `0x4000` as 2.5 where `STUNT.EXE`'s converter gives 2 (200 hundredths), and method 7 as `general failure`, a finish result name, where `STUNT.EXE` names it `Pilot CP`.
TYPESET also prints `5.1` where `STUNT.EXE`'s `p` gives `5.12`.

**Verdict**: adopted.
The record's split stands; the IF clause's time and count move from `+3` to `+1`, `+3` bit 7 is the One Shot switch (set means not one shot), header `0x52` is the THEN slot count, the `change` value is 32 bits at `+3`–`+6`, and the sound bytes are bitfields.
The earlier flip reading that put the IF time at `+3` is withdrawn: on `DUCK.SET` a write to `+3` or `+4` changes no printed time.

**Lives in**: [`set-events.md`](../../../research/formats/auxiliary/set-events.md) § 1 and § 3, [`set.ksy`](../../../research/formats/auxiliary/set.ksy), [`set.md`](../../../research/formats/auxiliary/set.md) § 2.1 and § 4, [`sets.md`](../../../research/stunt-exe/sets.md) § 3 and § 4.
