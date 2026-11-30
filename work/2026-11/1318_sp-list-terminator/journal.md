# Journal: the word after an SP_LIST terminator

## 2026-11-29: SCENERY.scn census for continuation after the terminator

- **Question**: For each `SP_LIST` in the scenery tree, what word follows its `0` terminator, and does the current walker's continuation there add placements the branch-ending walk does not produce ([#1318](https://github.com/neilsh/stunt-reel/issues/1318))?
- **Method**: `mise exec -- uv run python -I work/2026-11/1318_sp-list-terminator/census.py <SCENERY.scn>` (this folder's `census.py`), on `corpus/siarchive/Developer/SIRes/SiData/SCENERY.scn`, SHA-256 `1955a3cb5b4213f97588012c42ad16f63f9da22cd174f9339c7c83ba61172125`, 118,236 bytes, 29,559 words. The `FreeFlight/SIDATA/SCENERY.scn` copy is byte-identical (`cmp`). Run on `neilsh/1318-sp-list-terminator` from `origin/main` `612af92c`.
- **Result**:
  - Word after each terminator, over the 102 reachable `SP_LIST` nodes: opcode `22` (`SP_POSXZ`) for 101 and opcode `10` (`SP_LEAF`) for 1. Counted per walk path (10,238 arrivals), it is 10,237 and 1. `census.py` prints both splits. Every continuation word is a valid opcode.
  - Placement occurrences per walk path: 187,826 with continuation, 141,315 ending at the terminator.
  - Occurrences present only in the continuing walk: 21,939 `SP_LEAF` (57 object ids) and 24,572 `SP_1NODE` objects (50 ids), keyed by node, object and accumulated position. Object id `0` is skipped for both opcodes, as `place()` does.
- **Not applied**: level-of-detail gating (every `SP_1NODE` counts as drawn) and the shape-archive filter `place()` applies, so these counts are an upper bound on what the Rust walker would place. Whether any of the extra object ids is in the shape archive was not checked, so the filtered count, possibly zero, needs the Rust walker.
- **Reference walkers**: both corpus copies of `simap.cpp` continue after the terminator (`ni++` past the `0`, then `break` back into the dispatch loop: `corpus/siarchive/Developer/FreeFlight/src/simap.cpp:262-271`, `corpus/siarchive/Developer/SIRes/Src/simap.cpp:169-178`), as the Rust walker does; the `scene_tree.py` walkers of PLAYONE's image tree stop. PLAYONE's own `SP_LIST` handler (image `0x1FD0`) was not read, so which walker matches the game is open.
- **Verdict**: the continuation adds unfiltered placements, so the issue's stop condition holds. The walker is not changed; plan review decides, ideally on a read of `0x1FD0`.
- **Lives in**: [`scenery.md` § 3.1](../../../research/formats/auxiliary/scenery.md#3-data-structures--opcode-table).
