# Journal

## 2026-12-28: impact dust with an indexed ground cover and placement bounds

**Question**: what does `impact_draws` cost before and after #3759, are the draws the same, and what does building the indexes cost?

**Method**: a cloud session (4 vCPUs), release builds of `b7c999b` and of the branch over it, each with [`probe.py`](probe.py)'s timers, run by [`time.py`](time.py) on SZ3 ticks 5500-5599 in the modern look at 320x240 with no frame drawn.
Dust is up on 52 of them, from tick 5547 as the run labels them.
A third build ran the old linear search of the cover triangles and the old choice of placement records beside the new ones and asserted them equal, on those ticks and on ticks 0-1399 of `CTRY` and `INTRO`, whose explosions call the same two functions.

The build times below came from further scratch timers round the grid's and the bounds' construction, not kept, printed over three runs of ticks 5540-5551 and one `--detail-window 100 --report-timing` run at ticks 10, 2000, 4000 and 5549.

**Result** (ms a frame over the 51 dust ticks after the first, which has its own row; median of five rounds' means, lowest to highest; [`rounds.csv`](rounds.csv)):

| Part | Before | After |
|---|--:|--:|
| `impact_draws` | 2.87 (2.82-2.96) | 0.19 (0.19-0.20) |
| of which the ground colour | 1.77 (1.74-1.83) | 0.001 |
| of which the solids | 1.04 (1.01-1.06) | 0.16 (0.16-0.17) |
| `impact_draws`, first dust tick | 13.3 (13.0-14.2) | 11.3 (10.8-11.4) |

No assertion fired (52 calls on SZ3, 34 on `CTRY`, 203 on `INTRO`).
On SZ3 the grid over 872,749 cover triangles (15,252 cells, 920,267 entries) took 37-38 ms to build, and the bounds of 131,103 placements 1.8 ms.
The grid is built at load when dust or blasts are on.
The plan had it built at a world swap too; a `--detail-window 100` run built it in 33-35 ms for each window, against 46-64 ms for the rest of the install, so a swapped-in world now indexes on its first colour lookup instead.

**Verdict**: adopted: `impact_draws` fell by 93%, past the issue's half, with the same colours and records.

**Lives in**: [`modern-cpu-frame.md`](../../../research/render-perf/modern-cpu-frame.md) section 4.
