# Journal

## 2026-12-31: The enclosure hits code 2 in the port probe

**Question.** Can a different partition plane choice put the barrel in front?

**Method.** On `e585c92d`, set `F` to `corpus/siarchive/Films/MultiFLM/Boz/CITY.FLM` under the data root, and `S` to its `builds/patch3` directory.
Use Windows llvmpipe (LLVM 21.1.7, 256 bits).

```sh
mise run frame -- --film "$F" --ticks 19098 --look both --scale 3 --software-only
mise run exe:scene -- walk "$F" --tick 19098 --slot 31
mise run exe:scene -- walk "$F" --tick 19098 --slot 32
target/release/stuntreel.exe sod-trace --archive "${F%.FLM}.ALL" --shape 0x02DA --sidata "$S"
target/release/stuntreel.exe --headless "$F" --at-ticks 19099 --out-dir build/scratch/next --width 320 --height 200 --viewport-rows 185 --software-only --sidata "$S"
```

The direct headless run without `--sidata` reported no world.
Omitting actor index 23 from the queue there removed the brown walls, ceiling and floor.
Both looks clipped the barrel in the frame command.
The first `boz-city` video log sample at film tick 19098 shows it whole (AVI frame 26768, log frame minus capture start).
Headless tick 19098 sampled scene tick 19097, so repeat at 19099 for scene tick 19098.

**Result.** [Diagnostic excerpt](probe.txt) for scene tick 19098.
Log the actor index, slot, shape, masked moves bit and entry at `walk_entry`, then print `paint_order`.
Call `shadow_top` for each of these slots with the previous and current positions, logging own-list count, placement shape, raw position and node before the walk and code in `box_hit`.
The placement log covered origins within 70 m on each horizontal axis of (−3421, −140) for actors near that x coordinate.
The hit log had no distance filter.
The attribution to `0x02DA` is inferred from the preceding placement line and the matching leaf, pending a direct node trace.
Slot 31 also ran the ordinary shadow probe, hence two calls on the same placement.
The collision lines give actor index, own-list count and optional top.
Log plane node index, actor index, signed gap, extent and eye side inside the plane split, then the leaf list.

| Slot | Shape | Index | Moves bit | Depth | Exponent | Box hit |
| --- | --- | --- | --- | --- | --- | --- |
| 31 | `0x3E3A` | 23 | 8 | -1005 | 12 | code 2 following `0x02DA` at (3443, 0, -149) |
| 32 | `0x3F4A` | 24 | 8 | 7738 | 14 | none observed |

The same depths and hits appeared at scene tick 19097.
The order was `15 1 5 16 0 3 2 24 23 6 4 14`.
At exponent 12 the barrel's depth is 1934, ahead in paint order of -1005.
The smallest absolute plane gap was 6 against extents 3 and 1.
Both walks reach leaf `0x0DB0` with object `0x02DA`.
Twice code 2 gives operand 4.
The trace prints `IPG 0004 0004` at `0x037E` between `POLYZ` at `0x0370` and `0x0390`.

**Verdict.** Control.
Stop for the [maintainer's decision](https://github.com/neilsh/stunt-reel/issues/3840#issuecomment-8198998211) on mid-object drawing.
The trace does not establish which branch ran live.

**Lives in** [the scenery walk note](../../../research/playone-exe/scene-walk-actors.md#the-barrel-in-city).
