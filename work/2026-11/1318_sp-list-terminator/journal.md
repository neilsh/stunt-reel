# Journal: the word after an SP_LIST terminator

## 2026-11-29: SCENERY.scn census for continuation after the terminator

- **Question**: For each `SP_LIST` in the scenery tree, what word follows its `0` terminator, and does the current walker's continuation there add placements the branch-ending walk does not produce ([#1318](https://github.com/neilsh/stunt-reel/issues/1318))?
- **Method**: `python work/2026-11/1318_sp-list-terminator/census.py <SCENERY.scn>` (this folder's `census.py`), on `corpus/siarchive/Developer/SIRes/SiData/SCENERY.scn`, SHA-256 `1955a3cb5b4213f97588012c42ad16f63f9da22cd174f9339c7c83ba61172125`, 118,236 bytes, 29,559 words. The `FreeFlight/SIDATA/SCENERY.scn` copy is byte-identical (`cmp`). Run on `neilsh/1318-sp-list-terminator` from `origin/main` `612af92c`.
- **Result**:
  - Word after each terminator, over the 102 reachable `SP_LIST` nodes: opcode `22` (`SP_POSXZ`) for 101 and opcode `10` (`SP_LEAF`) for 1. Counted per walk path (10,238 arrivals), it is 10,237 and 1. Every continuation word is a valid opcode.
  - Placement occurrences per walk path: 187,906 with continuation, 141,386 ending at the terminator.
  - Occurrences present only in the continuing walk: 21,948 `SP_LEAF` (58 object ids) and 24,572 `SP_1NODE` objects (50 ids), keyed by node, object and accumulated position.
- **Not applied**: level-of-detail gating (every `SP_1NODE` counts as drawn) and the shape-archive filter `place()` applies, so these counts are an upper bound on what the Rust walker would place. Neither affects the direction of the result, but the exact count needs the Rust walker.
- **Verdict**: the continuation adds placements, so the issue's stop condition holds. The walker is not changed; the fixture change waits for plan review.
- **Lives in**: [`scenery.md` § 3.1](../../../research/formats/auxiliary/scenery.md#3-data-structures--opcode-table).
