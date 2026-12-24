# Journal

## 2026-12-24: The walk's slot count and draw bit

**Question.** Does `PLAYONE` draw a slot a film has re-created without `SIF_DRAW`, or one at or above `max_obj` (opcode `0x9B`)?

**Method.** `mise run re-tool -- disasm` on the unpatched image, at the ranges below.
Then two renders of one binary, `main` at `10eb915` with the fix behind [`switches/DBG_DRAWN.diff`](switches/DBG_DRAWN.diff) (0 is before, 1 is after), on lavapipe at 320x200:
`mise run sweep -- --var DBG_DRAWN=0,1 --track evidence` over the reference films,
and `mise run batch-parity -- --stages render,score --rerun render --no-build --software-only` over the seven community films #3350's plan names, once per value.

**Result.**

| Image offset | What it does |
|---|---|
| `0x3750..0x376B` | Builds the state's list at `+0x2E`: 40 pointers, one per slot in index order. |
| `0x37BA` | Film reset: `mov [bx+1Eh],ax` with `ax` 0. |
| `0x3DD0..0x3DD4` | Opcode `0x9B`: `lodsb` into the word at `+0x1E`. |
| `0x1E0A`, `0x1E3A` | The scene walk loads `+0x1E` into `cx` and loops on it. |
| `0x1E13` | Skips a slot whose flag byte lacks bit 1. |

Reference films ([`sweeps/drawn-slots.toml`](sweeps/drawn-slots.toml)): the mean is 0.9680 both ways, `intro` rises 0.9701 to 0.9703 and `location` 0.9532 to 0.9533, no frame falls by more than 0.005, and the winner line is `winner: DBG_DRAWN=1 adopts (evidence, film means)`.

Community films ([`community-means.csv`](community-means.csv)), mean SSIM over scored frames, with `PFONT.BIN`:

| Film | Before | After | Frames up > 0.005 | Frames down > 0.005 |
|---|---|---|---|---|
| `ufoact2-devscn23` | 0.5758 | 0.5758 | 0 | 0 |
| `egalloc-egalloc1` | 0.8754 | 0.8807 | 313 | 0 |
| `egalloc-egalloc5` | 0.8618 | 0.8619 | 3 | 0 |
| `boz-end3` | 0.9092 | 0.9165 | 249 | 1 |
| `twars2-b` | 0.7878 | 0.9196 | 679 | 0 |
| `twars2-t` | 0.7645 | 0.9219 | 415 | 0 |
| `twars2-u` | 0.7734 | 0.7818 | 14 | 0 |

The one frame down is `boz-end3` tick 12915 (-0.040).
The capture there is one flat grey.
At that tick `max_obj` is 40 and slots 0, 4, 6 and 7 have been re-created without `SIF_DRAW`, and the wall we drew from one of them matched part of the grey by chance.
What fills the capture's view was not looked into.

Pictures (capture, before, after):
[`twars2-b` 6007](images/twars2-b-6007-switched-off.png) (the pilot and ship come into view),
[`boz-end3` 18525](images/boz-end3-18525-switched-off.png) (the explosion shows),
[`egalloc1` 7536](images/egalloc1-7536-switched-off.png) (three switched-off props go),
and the lower frame, [`boz-end3` 12915](images/boz-end3-12915-hidden-wall.png).

**Verdict.** Adopted: the rule is read from the binary (`[Established]`, not watched live), the reference sweep adopts, and no film falls.

**Lives in.** [`actor-shadow.md` § 1](../../../research/playone-exe/actor-shadow.md#1-the-scene-walk-queues-a-shadow).
