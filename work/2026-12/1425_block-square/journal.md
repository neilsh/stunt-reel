# Journal: `OP_BLOCK` as `PLAYONE`'s screen square

## 2026-12-01: `0xA405` and `0xBECE` read

- **Question**: which pixels `OP_BLOCK` (`0xA405`) fills: the rectangle it hands `0xBECE`, how `0xBECE` clips it and lays out its rows, `size`'s signedness, and what it does in shadow mode.
- **Method**: `mise run re-tool -- disasm 0xA405 0xA490` and `mise run re-tool -- disasm 0xBECE 0xBF23` on the unpatched image, static; nothing observed live.
- **Result**: `0xA405` reads `reg` and `size`, and runs the next opcode when the register's flag byte `+0x0A` is nonzero (`0xA40B`).
  It multiplies `size` (in `AX` from the second `lodsw`) by `work:0x8070` with a signed `imul`, shifts the product right 8 with three byte moves and `cbw`, and divides by `z + work:0x8088` with an unsigned `div` (`0xA412`..`0xA426`): `OP_SPHERE`'s arithmetic, so `h` is truncated and a `size` of `0x8000` or more is negative at the `imul`; `vm.rs` reads `size` unsigned, and whether any model holds such a size was not checked.
  At `h = 0` (`0xA42A`) it plots the projected point (`+6`, `+8`) with `0x7FFB` in colour `work:0x41E8` when `x` lies within `0x41C0..0x41C2` and `y` within `0x41C4..0x41C6`, inclusive (`0xA452`..`0xA476`).
  Otherwise it passes `AX = sx − h`, `BX = sy − h`, `CX = sx + h`, `DX = sy + h` (`0xA42C`..`0xA440`) to `0xBECE`, and on no carry calls `0:8010`.
  `0xBECE` sets `ES = 0x0D51` and `DI = [work:0x1952]`, clamps `BX` up to `work:0x41C4`, `DX` down to `0x41C6`, `AX` up to `0x41C0` and `CX` down to `0x41C2`, and writes the header `x0, x1, y0, y1` and a zero word.
  It returns carry when the clamped `y1 − y0` is negative (`0xBF06`, a rectangle wholly above or below the view); it makes no such test on `x`, so a rectangle wholly left or right of the view writes rows whose left word exceeds the right.
  Otherwise it writes `y1 − y0 + 1` rows from `[work:0x1952] + 0x0A`, each the pair `x0, x1`, by storing the first pair and copying it forward with an overlapping `rep movsw` (`0xBF0C`..`0xBF1B`).
  The flat filler's spans are inclusive ([`sod-vm-lines-spans.md`](../../../research/playone-exe/sod-vm-lines-spans.md)), so the square is columns `sx − h..sx + h` by rows `sy − h..sy + h`, `2h + 1` of each, clipped to the view; `0xCF39`'s disc has `2r` rows.
  Neither `0xA405` nor `0xBECE` reads the shadow mode `work:0x806C`; `0x8010` fills in index 0 when it is set and `0x7FFB` draws nothing ([`memory-map-vm.md`](../../../research/playone-exe/memory-map-vm.md), `0x806C`), so a shadow draws the square at `h ≥ 1` and nothing at `h = 0`.
  `0x8010` reaches the flat filler `0x7571` through driver slot `DGROUP:[0x2246]`, which skips a row whose right word is less than its left (`0x75A1`, [`sod-vm-lines-spans.md`](../../../research/playone-exe/sod-vm-lines-spans.md)), so such a square draws nothing.
- **Verdict**: the issue's rule holds as read.
- **Lives in**: [`sod-vm-generators.md` § 8.8](../../../research/playone-exe/sod-vm-generators.md#88-model-frame-the-other-generators).

## 2026-12-01: which models and films hold an `OP_BLOCK`

- **Question**: which models step on `OP_BLOCK`, and which reference films' archives hold one, so the sweep's films that cannot move are known.
- **Method**: on `b38cb3c`, a throwaway `stunt-cli` example (not committed) walked every unique `0x000C`-magic entry of every `.ALL` archive under the data root's `corpus/`, and then of `corpus/` with `captures/*/archives/`, with `trace_sod` (no anchors, the default light), counting steps of opcode `0x02D9`; then each reference film's `captures/vault-<film>/archives/` alone.
  `.RES` archives are not walked, so this is a narrower scope than [the #479 census](../../2026-11/479_perfdisk-sliced-streamer/journal.md)'s 2,425 models.
- **Result**: `corpus/`'s `.ALL` archives hold 420 unique models, 7 of which step on 329 `BLOCK`s; with the reference archives, 1,244 models, 15 of them on 438 `BLOCK`s.
  By reference film, unique models / models with a `BLOCK` / `BLOCK` steps:

  | Film | Models | With `BLOCK` | `BLOCK` steps |
  |---|---|---|---|
  | `balloon` | 58 | 0 | 0 |
  | `bomb` | 187 | 5 | 181 |
  | `ctry` | 131 | 0 | 0 |
  | `intro` | 249 | 2 | 20 |
  | `land` | 175 | 4 | 71 |
  | `location` | 1,119 | 10 | 207 |
  | `traintnl` | 69 | 1 | 2 |

  The town stand-ins `0x0669`..`0x066F` hold 23 to 93 each (`0x066E` 41, `0x0669` 44, `0x066B` 43); `0x073D` (in `LAND` and `LOCATION`) 50 and `0x036F` (`INTRO`, `LAND`) 18.
- **Verdict**: `balloon` and `ctry` hold no `BLOCK` in their `.ALL` archives, so the square should not move them, which [the sweep](#2026-12-01-the-block-square-swept-over-the-seven-films) confirms (both bit-identical); an archive holding a model does not show that the film places it, which the sweep's per-film table does.
- **Lives in**: [`sod-vm-generators.md` § 8.8](../../../research/playone-exe/sod-vm-generators.md#88-model-frame-the-other-generators).

## 2026-12-01: the block square swept over the seven films

- **Question**: whether drawing `OP_BLOCK` as `0xA405`'s screen square adopts on the evidence track against the cube.
- **Method**: on `b38cb3c` plus this branch's uncommitted change behind a temporary `DBG_BLOCK_SQUARE` switch in `vm.rs` (`0` the cube, `1` the square; [`switches/DBG_BLOCK_SQUARE.diff`](switches/DBG_BLOCK_SQUARE.diff)), lavapipe in a cloud container, the seven reference films.
  Flags, quoted before it ran: `mise run sweep -- --var DBG_BLOCK_SQUARE=0,1 --track evidence --record work/2026-12/1425_block-square --topic block-square --images work/2026-12/1425_block-square/images --target bomb:1574-1596 --target bomb:1894-1915`.
  The targets are reference ticks of `work/2026-11/1163_pair-by-slot-clock/pairs.csv` where `0x066E`'s blocks draw the far town ([#1032](https://github.com/neilsh/stunt-reel/issues/1032)).
  Figures: [`sweeps/block-square.toml`](sweeps/block-square.toml); `mise run judge -- --recheck` on it gives the same winner line.
  The per-frame figures below are differences of that file's frame SSIMs.
- **Result**: film SSIM, cube then square:

  | Film | Cube | Square |
  |---|---|---|
  | `ctry` | 0.9505 | 0.9505 |
  | `intro` | 0.9262 | 0.9262 |
  | `land` | 0.9431 | 0.9431 |
  | `balloon` | 0.9101 | 0.9101 |
  | `traintnl` | 0.9221 | 0.9221 |
  | `bomb` | 0.9299 | 0.9327 |
  | `location` | 0.9241 | 0.9242 |

  `ctry` and `balloon`, whose archives hold no `BLOCK` (entry above), are bit-identical; `intro` changed in 13 frames, `land` 24, `traintnl` 15, `bomb` 56 and `location` 29.
  Over the targets SSIM rose 0.0118 and index match 0.0081; of the target frames scored, `bomb` 1574 rose 0.0116, 1585 0.0075, 1596 0.0153 and 1904 0.0247, and 1915 did not move (1894 has no frame in the film's list).
  No frame fell more than 0.005; the largest fall is 0.0007 (`location` 2355), and outside the targets 42 frames rose more than 0.005 (`bomb` 34, `location` 8), the most 0.0332 (`bomb` 1783).
  [`bomb-1596-block-square.png`](images/bomb-1596-block-square.png) and [`bomb-1915-block-square.png`](images/bomb-1915-block-square.png) set the capture beside both renders; at 1596 the sheet's legend counts index mismatch where the render drew a prop falling from 1,492 to 858 pixels.
- **Verdict**: `winner: DBG_BLOCK_SQUARE=1 adopts (evidence, film means; target idx +0.0081 attribution; worst target frame +0.0000 bomb:1915)`.
  Evidence-backed: `0xA405` and `0xBECE`, read at their image offsets ([the first entry](#2026-12-01-0xa405-and-0xbece-read)).
  The square is now the only path; the switch and the cube are gone, and glTF export still writes a cube.
- **Lives in**: [`sod-vm-generators.md` § 8.8](../../../research/playone-exe/sod-vm-generators.md#88-model-frame-the-other-generators).
