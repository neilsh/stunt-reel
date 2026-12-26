# Journal

## 2026-12-24: The actor cull

**Question.** Does applying `PLAYONE`'s cull `0x1B0C` to actors remove what the capture does not show, without costing a frame?

**Method.** `mise run re-tool -- disasm` on the unpatched image: the actor queue `0x1A90..0x1B0B`, the cull `0x1B0C..0x1B74`, the normaliser `0x31CF..0x3239`, the matrix multiply `0x88FB..0x895C` and the frustum factors `0x1151..0x11BD` (factors written from `0x1192`).
Then two renders of one binary, `main` at `666b3cd` with the cull behind [`switches/DBG_CULL.diff`](switches/DBG_CULL.diff) (0 is before, 1 is after), on lavapipe at 320x200:
`mise run sweep -- --var DBG_CULL=0,1 --track evidence` over the reference films,
and `mise run batch-parity -- --stages render,score --rerun render --no-build --software-only` over the seven community films #3350's plan names, once per value.

**Result.**

| Image offset | What it does |
|---|---|
| `0x31CF` | Shifts the 16.16 eye-relative position down by `s`, one more than the bit length of the largest high word, and returns `CL = 16 - s`. |
| `0x88FB` | Returns each view row's 32-bit sum of products; the queue keeps the high words. |
| `0x1B0C..0x1B21` | Gap `scale_index - CL`; when negative, shifts the three view words down by it and takes `scale_index` as the exponent. |
| `0x1B23..0x1B2A` | Culls a gap above `[0x229E] + 7`. |
| `0x1B2C..0x1B3E` | Culls a depth word plus half the reach shifted by `[0x229E]` below 0. |
| `0x1B40..0x1B67` | Culls `x` or `y` outside `((far * factor) >> 16) + ((reach * [0x229C]) >> 16)`, `far` the depth word plus that half reach and the sum a 16-bit word. |
| `0x1192..0x11B9` | The factors are the view's larger half-width and half-height times 256: 40960 and 23552 for 320x185. |

Reference films ([`sweeps/cull.toml`](sweeps/cull.toml)): the mean rises from 0.9680 to 0.9681 (`bomb` 0.9704 to 0.9705), no frame falls by more than 0.005, and the winner line is `winner: DBG_CULL=1 adopts (evidence, film means)`.

Community films ([`community-means.csv`](community-means.csv)), mean SSIM over scored frames, with `PFONT.BIN`:

| Film | Before | After | Frames up > 0.005 | Frames down > 0.005 |
|---|---|---|---|---|
| `ufoact2-devscn23` | 0.5758 | 0.5795 | 16 | 0 |
| `egalloc-egalloc1` | 0.8807 | 0.8807 | 0 | 0 |
| `egalloc-egalloc5` | 0.8619 | 0.8619 | 0 | 0 |
| `boz-end3` | 0.9165 | 0.9165 | 0 | 0 |
| `twars2-b` | 0.9196 | 0.9197 | 0 | 0 |
| `twars2-t` | 0.9219 | 0.9219 | 0 | 0 |
| `twars2-u` | 0.7818 | 0.7818 | 0 | 0 |

`ufoact2-devscn23` 1860 ([capture, before, after](images/ufoact2-devscn23-1860-culled-sphere.png)): the red sphere goes and the ship behind it shows, as in the capture.
The sea we still draw there is part C's (actors painted over the sea).

Modern look: with the renderer's gate, `ufoact2-devscn23` ticks 265, 1000, 1860, 3000 and 4500 render identical files with the switch at 0 and at 1.

**Verdict.** Adopted: the rule is read from the binary (`[Established]`, not watched live), the reference sweep adopts, and no scored frame falls by more than 0.005 (the worst is -0.0003, `boz-end3` 10287).

**Lives in.** [`scene-walk-actors.md` § 1](../../../research/playone-exe/scene-walk-actors.md#1-the-pending-list).
