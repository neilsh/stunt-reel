# Journal: the six films adversarial reported as unparseable

## 2026-11-29: five films are padded after their epilogue and SR71FLM is truncated

- **Question**: are `JASON`, `MOVIE`, `PITTS`, `ROD`, `SR71FLM` and `TUTORIAL` (all in `siarchive/Films/FLMOnly/`), which the corpus `FilmParser(strict=False)` stops in with "Unexpected EOF" under `mise run adversarial`, truncated on disk, or does the parser read past the end of the film?
- **Method**: on `main` `046272eb`, `mise exec -- uv run python work/2026-11/1276_adversarial-unparseable/census.py`, output in [`census.txt`](census.txt).
  It walks each film with `stunt_reel.flm_walk.walk_film`, which since #1303 stops at the `0xFF` epilogue header (`flm.md` § 2.2 rule 2), and drives `FilmParser` the way the adversarial suite did, slice after slice until it returns `None`; offsets below are file offsets, `FilmParser`'s own messages count from byte 4.
  For `SR71FLM` it closes the cut slice in place of the cut opcode to read the slot masks in force there.
  It also lists the `FLMOnly` films whose size is a multiple of 128 bytes and walks every `.FLM` under the corpus.
  `PLAYONE.EXE`'s film step was read statically with `mise run re-tool -- disasm 0x3A88 0x3BC0`, `disasm 0x3BBC 0x3BF0`, `disasm 0x3834 0x3900`, `disasm 0x3A40 0x3A72`, `disasm 0x46D3 0x46EA` and `xref 0x2280 --context 3`.
- **Result**:

  | Film | Size (bytes) | `flm_walk` | Epilogue at, back-pointer | After the epilogue | `FilmParser` stops at |
  |---|---|---|---|---|---|
  | `JASON.FLM` | 91,776 (`0x16680`) | 1,065 slices | `0x1661C`, 81 (matches) | 97 bytes, none `0x1A` | `0x1667F`, reading a word, in its 1,067th slice |
  | `MOVIE.FLM` | 15,744 (`0x3D80`) | 59 slices | `0x3D18`, 159 (matches) | 101 bytes, all `0x1A` | `0x3D80`, reading a byte, in the epilogue taken as slice 60 |
  | `PITTS.FLM` | 37,632 (`0x9300`) | 768 slices | `0x9289`, 98 (matches) | 116 bytes, none `0x1A` | `0x9300`, reading a word, in its 771st slice |
  | `ROD.FLM` | 12,288 (`0x3000`) | 62 slices | `0x2FF2`, 349 (matches) | 11 bytes, all `0x1A` | `0x3000`, reading a byte, in the epilogue taken as slice 63 |
  | `TUTORIAL.FLM` | 24,064 (`0x5E00`) | 136 slices | `0x5DEC`, 164 (matches) | 17 bytes, all `0x1A` | `0x5E00`, reading a byte, in the epilogue taken as slice 137 |
  | `SR71FLM.FLM` | 79,104 (`0x13500`) | rejects: truncated opcode `0x41` at 79,100 | none | none | `0x134FF`, reading a word, in slice 1,265 |

  Five of the six walk to a `0xFF` epilogue whose back-pointer equals the last slice's length, and carry bytes after it.
  `FilmParser` has no epilogue rule: it reads the epilogue as a slice header and the bytes after it as opcodes until a payload runs past the end of the file.
  Every `strict=False` anomaly it records in `JASON`, `PITTS` and `CORSAIR` lies after that film's epilogue: `JASON`'s class-3 `0xCC` at `0x1665A` and four `interp` of uncreated slots from `0x16633`, `PITTS`'s eleven from `0x92A4` (class-3 tags `0xFD`, `0xF2`, `0xE0`, `0xC0`, `0xC5`, `0xDF` among them), and `CORSAIR`'s `interp` of slot 56 (`0x78`) at `0x42DE` and class-3 `0xF0` at `0x42DF`, after its epilogue at `0x42D8`.
  `CORSAIR` and `UFO` end without an error, so `FilmParser` counts their epilogue (and in `CORSAIR` the bytes after it) as extra slices: 385 against the walk's 383, and 267 against 266.

  `SR71FLM` is cut inside a slice: 1,264 slices are complete, the last ending at `0x134E3`; the next starts there (duration 12, back-pointer 45, which matches) and its `interp` `0x41` at `0x134FC` needs 18 payload bytes for slot 1's masks, of which 3 remain before the end of the file.
  At least 19 bytes are missing: 15 of that payload, the slice's `0xFF` terminator and a 3-byte epilogue.
  `Films/FLMOnly/SR71.FLM` is a different film (37,018 bytes, 189 slices; the two share their first 7 bytes), not a complete copy.

  Eleven `FLMOnly` films walk with bytes after the last slice's header, each a `0xFF` epilogue whose back-pointer matches, followed by 11 (`ROD`) to 116 (`PITTS`) bytes.
  Exactly 12 of the 143 `FLMOnly` films have a size that is a multiple of 128 bytes: the 11 that carry bytes after their epilogue (`AFS`, `BATHROOM`, `BATTLE`, `COLLISN`, `CORSAIR`, `JASON`, `MOVIE`, `PITTS`, `ROD`, `TUTORIAL`, `UFO`) and `SR71FLM`.
  Of the 579 `.FLM` files under the corpus, `flm_walk` rejects only `SR71FLM.FLM`.

  `PLAYONE.EXE` reads the next slice's duration byte with `lodsb; cbw` at `0x3B03` and `0x3B8D`; a negative byte (`0x80`–`0xFF`) branches to `0x3BCA` (`jns` at `0x3B08` falls to `jmp 0x3BCA`; `js 0x3BC3` at `0x3B94` reaches it), which stores `0xFF` to `DS:0x2280` and sets `[bx+0x0E]` to the running tick `[bx+0x16]` plus the last duration `[bx+0x18]`.
  `DS:0x2280` is cleared at `0x3A5B`, set at `0x3A6C` when the struct's words `+0x0A` and `+0x0C` are 9 and 0, and tested at `0x3FA6` and `0x3FE2`.
  `0x46D3` seeks to the end of the file (`int 21h`, `AX = 0x4202`), returning its size in `DX:AX`, and seeks back to the start; `0x3834` stores that size plus 2 at `+0x0A:+0x0C`, so `0x3A6C` ends a 7-byte film (the magic and one header) at once.
  The loader `0x3834` checks the `FILM` magic and reads the file in windows of up to `0xFFFE` bytes; it does not compare the stream against the file size.
- **Verdict**: `JASON`, `MOVIE`, `PITTS`, `ROD` and `TUTORIAL` are complete films with filler after the epilogue, a gap in how the suite drove `FilmParser`, not truncation; the suite now stops at the epilogue as `flm_walk` does.
  `SR71FLM` is truncated on disk and becomes the suite's one expected truncation.
  That the 12 sizes come from a transfer or archiver that rounds a file up to 128-byte records (XMODEM and CP/M pad with `0x1A`) is a hypothesis: it does not explain the fillers of `JASON`, `PITTS` and `CORSAIR`, which hold no `0x1A`, nor `SR71FLM`'s cut, and the fillers of `AFS`, `BATHROOM`, `BATTLE` and `COLLISN` were not inspected.
  Ruled out: that `JASON`, `MOVIE`, `PITTS`, `ROD` and `TUTORIAL` are truncated; that these films carry class-3 opcodes `0xF0`, `0xCC` and `0xFD`, or that `CORSAIR` interpolates slot 56 before creating it: all lie in filler after an epilogue, and no corpus film uses a class-3 tag other than `0xFF` inside a slice (`flm_walk` rejects only `SR71FLM`, at a truncated `interp`). `PLAYONE.EXE`'s class-3 dispatch was not read.
- **Lives in**: [`research/formats/flm.md` § 2.3](../../../research/formats/flm.md#23-padded-and-truncated-corpus-films).
