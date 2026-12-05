# Journal: a `.SET` prop's axes

## 2026-12-05: a prop record is in DOS axes

**Question**: which `[I1]` sign a `.SET` prop's `+0x06` x takes, for `stuntreel set export-glb` ([#1801](https://github.com/neilsh/stunt-reel/issues/1801)).

**Method**: no corpus in this session; read on commit `ca39ea6`: [`set.md` § 3.1](../../../research/formats/auxiliary/set.md#31-prop-record-table-exact-64-byte-stride-0x40) (the loader's record-to-actor copy), [`memory-map.md`](../../../research/playone-exe/memory-map.md) (`DS:0x2A68`), [`sod-animate.md`](../../../research/playone-exe/sod-animate.md) and [`coordinates-and-units.md` § 1.2](../../../research/formats/concepts/coordinates-and-units.md#12-right-handed-metric-basis-i1), and the review of [PR 1826](https://github.com/neilsh/stunt-reel/pull/1826#issuecomment-7440916397).

**Result**:
- `STUNT.EXE`'s loader moves record `+0x02`–`+0x19` to actor `0x00`–`0x17`, so the record's x, y, z (`+0x06`–`+0x11`) land at actor `+0x04`–`+0x0F`, its roll, pitch and yaw (`+0x12`–`+0x17`) at `+0x10`–`+0x15`, and `+0x18` at `+0x16`.
- `PLAYONE.EXE`'s film slot has the same layout: position `+0x04`–`+0x0F`, angles `+0x10`–`+0x14`, animate word `+0x16`; its view eye `DS:0x2A68` copies `+0x04`–`+0x0F`, in axes with x and y negated against `[I1]`.
- The record stores altitude negated, as a film slot does.
- The earlier reading `X = x` rested on `TYPESET` printing E/W as `x × 10 + 100000` (67 of 67 in [#483's journal](../../2026-11/483_set-prop-slots/journal.md#2026-11-20-printed-set-dumps-against-the-prop-bytes)); that fixes the scale, not which `[I1]` sign is East.
- So the record is in DOS axes and maps to `[I1]` as `(-x, -y, z)`, the same rigid turn that `dos_to_i1_actor_quat` applies to its angles; `+x` alone would mirror each prop against its own rotation and against the island's anchors.

**Next**: confirm on the corpus: a film recorded from a set whose tick-1 slot 0 position equals that `.SET`'s prop 1 raw words.
