# Journal: #1789 batched painter draws

## 2026-12-05: draws per frame and the loop before and after

Cloud session, 4 vCPUs, Ubuntu lavapipe (`llvmpipe (LLVM 20.1.2, 256 bits)`), `--software-only`, Patch #3 `INTRO` with its capture's `.ALL`, ticks `1350..=1649`, the parity loop's size flags.
Base `7642a5e`; new is this branch.

The painter already put a frame's painted indices in one buffer and drew each run at its first index (`PaintIndices`, `PaintRun`), so the draw count, not the buffer layout, was left to cut.
A temporary counter on the base over the span: 2,453 painted actor draws issued 27,215 paint runs and 70,258 depth-only slice draws, about 11 and 29 a painted actor; after the change the depth-only pass is one draw a painted actor with any run (2,453 here, counted from the base's actors, not measured again).
A run changes pipeline between base and decal triangles, so runs stay; the depth-only pass draws every visible base and decal triangle through one pipeline, and the runs hold exactly those triangles one after another, so it became one `draw_indexed` over the actor's whole run range, and the model's buffers bind once per actor rather than once per run.
The depth pass compares `Greater` and writes, so its result does not depend on triangle order.

`mise run ab`, `--order alternate`, one warm-up round, `--max-load 0.15`, other load at most `3%`, stores the same in every run:

| Rounds | Base median (range) ms | New median (range) ms | Change | New faster | CSV |
|---|---|---|---|---|---|
| 8 | `2076.6` (`1624.5..2370.4`) | `1771.9` (`1454.3..2254.2`) | `-14.7%` | 6 of 8 | [`intro-close.csv`](intro-close.csv) |
| 20 | `1572.8` (`1379.5..1778.5`) | `1502.4` (`1424.4..1841.0`) | `-4.5%` | 12 of 20 | [`intro-close-20.csv`](intro-close-20.csv) |

The ranges overlap in both runs, and the first run's paired changes went from `-26.4%` to `+26.9%`, so no loop cut resolves from the spread; the issue's expected `5..10%` is neither shown nor ruled out.

`--out-dir` renders of `TRAINTNL`, `BOMB` and `BALLOON` `1..=1500`: every store file byte-identical (`diff -r`, run in this session, not committed).
