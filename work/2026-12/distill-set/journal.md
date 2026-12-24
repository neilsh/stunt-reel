# Journal: distilling `set.md`

Superseded results, method narrative and answered backlog items of [`set.md`](../../../research/formats/auxiliary/set.md) as of commit `b12f99e`, moved here verbatim when the note was distilled.
Only relative link paths changed; a section number in the moved text names the note as it stood at `b12f99e` (`git show b12f99e:research/formats/auxiliary/set.md`).

## 2026-10-18: the 80-byte prop stride corrected to 64

From § 3.1 as it stood at `b12f99e`; the block entered the note with its first version on 2026-10-18 (`51e2b112`):

> **Historical Stride Correction:** Early community analysis notes (Neil Halelamien, 2004) asserted that "Every prop takes (16*5=80 bytes)".
> Empirical analysis of record deltas ($0xD6 - 0x97 + 1 = 0x40 = 64\text{ bytes}$) disproves this typo: each record is strictly **64 bytes (0x40)**, perfectly aligning with four 16-byte paragraph blocks in real-mode x86 memory.

**Lives in** [`set.md`](../../../research/formats/auxiliary/set.md) Ruled out.

## 2026-11-20: the prop record field map closed (`[BK-SET-04]`)

From § 4 as it stood at `b12f99e`; the closing evidence is the [2026-11-20 entry](../../2026-11/483_set-prop-slots/journal.md#2026-11-20-prop-slot-rules-and-columns-on-all-129-sets) of `483_set-prop-slots`:

| Item ID | Topic | Description | Evidentiary Tier |
| :--- | :--- | :--- | :--- |
| `[BK-SET-04]` | Prop Record Field Map | Closed: the leading word is the 0-based prop slot, stored for occupied slots and always for slot 1, and the trailing word copies the next slot's flags, on all 129 sets and 2,032 records; the printed dumps name most other fields, and every byte is named or marked unknown with a count (§ 3.1). The unknown bytes are `[BK-SET-02]`. | `[Supported Inference]` |

**Lives in** [`set.md` § 3.1](../../../research/formats/auxiliary/set.md#31-prop-record-table-exact-64-byte-stride-0x40).

## 2026-11-24: how the TYPESET byte flips were run

From § 3.1 as it stood at `b12f99e`; the full method and counts are in the [2026-11-24 entry](../../2026-11/835_set-prop-fields/journal.md#2026-11-24-typeset-byte-flips-on-four-bombingset-prop-records) of `835_set-prop-fields`:

The dumps print every Anim value, Acceleration and Distance Anim as 0 in the 7 sets the corpus holds.
The sweep flipped `+0x22`–`+0x27`, `+0x2C`–`+0x2F`, `+0x31` and `+0x32` on four `BOMBING.SET` prop records (Face, Spot and two Free) and compared the resulting `TYPESET` dumps.
The sweep tested Locked on all four records and Placed on the Face prop in slot 0.
Every tested anim word prints within 1 of $\text{value} \times 360 / 65536 \times 50$, so `0x4000` prints 4500 and `0x0001` prints 0; the Yawing, Heading Yaw and Offset Yaw anims print negated, as the yaw angles do, and the roll and pitch anims do not.
That scale is degrees per second for a word in BAM per tick at 50 Hz, and the heading anims would then be the rates of `+0x28` and `+0x2A`; both readings are `[Supported Inference]`, since no flip shows a prop move.
Seek, Follow and Attach props were not flipped.
Where a prop's dump has no line for a field, flipping its bytes showed no change: `+0x22`–`+0x27` on the Spot prop and on the Free prop in a recording slot, whose dumps print no Roll, Pitch or Yaw, and `+0x2C`–`+0x2F` and `+0x32` on the Face prop, whose dump prints no heading or Acceleration.
`TYPESET` reads `+0x30`–`+0x31` as one method word: on the Spot prop a high byte of `0x01` prints an empty method name and `0x02` to `0x20` print `(null)`, with no other line changed, `0x40` changes nothing, and `0x80` and `0xFF` change which lines it prints; on the Face and Free props every nonzero value tried changes which lines they print.

`+0x18`–`+0x19` and `+0x35`–`+0x3D` (every single-bit flip and the fills `0x00` and `0xFF` of each byte), bit 0 of `+0x02` and bits 1, 3 and 4 of `+0x03` printed no change in any variant tried on the four props; `TYPESET` does not print them, which leaves open whether the game reads them.
`[Bounded Observation]`: one set and one `TYPESET` build (MD5 `40a0c481…`).

**Lives in** [`set.md` § 3.1](../../../research/formats/auxiliary/set.md#31-prop-record-table-exact-64-byte-stride-0x40), condensed to its results.

## 2026-12-02: the `change` operand scales and the action-code catalogue closed (`[BK-SET-03]`, `[BK-SET-05]`)

From § 4 as it stood at `b12f99e`; the closing evidence is the [rule engine entry](../../2026-12/1618_set-rule-engine/journal.md#2026-12-02-the-rule-engine-and-the-prop-loader-in-stuntexe) of `1618_set-rule-engine` and the [rule formatter entry](../../2026-12/1608_set-event-fields/journal.md#2026-12-02-the-rule-formatter-in-stuntexe-and-a-typeset-check) of `1608_set-event-fields`:

| Item ID | Topic | Description | Evidentiary Tier |
| :--- | :--- | :--- | :--- |
| `[BK-SET-03]` | `change` Operand Scales | Closed: `STUNT.EXE`'s printer gives every property's scale, and its rule engine writes each `change` into the prop's own field for that property, so every scale is the prop record's; zoom is 8192 per unit, and `TYPESET`'s 2.5 for `0x4000` is its printer's error ([`set-events.md` § 1](../../../research/formats/auxiliary/set-events.md#1-file-layout-the-event-table-at-0x54)). | `[Established]` |
| `[BK-SET-05]` | Event Action-Code Catalogue | Closed: `STUNT.EXE` picks each template by its type byte, its menus offer THEN `0`–`16`, and each handbook action matches one code by name ([`set-events.md` § 3](../../../research/formats/auxiliary/set-events.md#3-encoding)). | `[Supported Inference]` |

The note's Open questions section then opened with: "The backlog in § 4 is this note's open work, in its order there; `[BK-SET-03]`, `[BK-SET-04]` and `[BK-SET-05]` are closed."

**Lives in** [`set-events.md` § 1](../../../research/formats/auxiliary/set-events.md#1-file-layout-the-event-table-at-0x54) and [§ 3](../../../research/formats/auxiliary/set-events.md#3-encoding).
