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

## 2026-12-31: The live run takes the enclosure inside object 0x02DA

**Question.** Does `PLAYONE` push the CITY enclosure onto a bucket head and draw it from inside object `0x02DA`, and does the barrel take part?

**Method.** Cloud container, DOSBox-X v2026.10.01, on the branch's base `e585c92d` merged with `origin/main`.
Film `corpus/siarchive/Films/MultiFLM/Boz/CITY.FLM` with its `.ALL`, build `patch3`; [the plan](live-bucket.toml) holds unpatched offsets, which `debug-x` maps to Patch #3.
Probes are armed at film tick 19000 and the run stops at 19600 (about 9.5 minutes).

```sh
mise run debug-x -- --plan work/2026-12/3840_barrel-order/live-bucket.toml \
  --film "$STUNT_DATA_ROOT/corpus/siarchive/Films/MultiFLM/Boz/CITY.FLM" --build patch3
```

Slots are told apart by record address and by the depth word of their pending entry (offset `+0xA`), matched with [the probe](probe.txt): `0x3DA6` has −1005 at exponent 12 (enclosure, slot 31), `0x3E00` has 7738 at exponent 14 (barrel, slot 32).
`+0xF` bit `0x80` marks an actor-queue entry; without it the entry is the shadow's.
The film tick of a hit is read after the stop, while the guest clock runs, so it labels a frame only approximately.

**Result.** The frame read at film ticks 19095 and 19096, in hit order:

| Breakpoint (unpatched offset) | What it showed |
|---|---|
| `0x22A8` leaf push | slot `0x3DA6`, `w = 4`, node `0x0DB0`, entry `0x4426` (shadow), head was empty |
| `0x22A8` leaf push | slot `0x3DA6`, `w = 4`, entry `0x4416` (actor), head was `0x4426` |
| `0x1B83` take | `BX = 4`, head `0x4416`, whose next entry is `0x4426` |
| `0x1C00` actor draw | entry `0x4426`, then `0x4416` |
| `0x1C00` actor draw, later | entry `0x4436`, slot `0x3E00` (barrel), depth 7738 |

The frames at 19047 to 19087 and 19103 to 19159 show the same two pushes and one take, with the entry addresses changing from 19103.
Later frames also push slot `0x3DA6` with `w = 8` at node `0x62D0`, four times by 19235; those are outside the reported moment.
Every recorded probe write and leaf push names slot `0x3DA6`, `0x3590` or `0x35EA`, never `0x3E00`.
Several probes stop at their hit caps: `0x2A47` covers film ticks to 19349, `0x2A51` to 19545, `0x22A8` to 19235, `0x1B83` to 19287 and `0x1C00` to 19175.
`0x22B8` stayed under its cap (14 of 20 hits, the last at 19369).
All heads read 0 at each watched walk start (`0x1E82`, 12 hits, film ticks 19049 to 19143).

The display-list handler was watched at `0xB54C` for its first 60 hits (film ticks 19045 to 19054).
In one shape segment it runs with operand 2 at `SI = 0x354` and operand 4 at `SI = 0x384`, with head `+4` holding `0x4416`.
Those are the two `IPG` instructions of `0x02DA`'s `sod-trace` (`0x034E` operand 2, `0x037E` operand 4, each operand 4 bytes on, plus the segment's 2-byte offset from the file).
The shape is identified by these two positions; its bytes were not compared.

**Verdict.** Adopted as the diagnosis of [ADR 0086](../../../docs/adr/0086-draw-bucketed-actors-inside-world-objects.md): the original draws the enclosure at the bucket inside `0x02DA` and the barrel afterwards.
The shadow entry goes into the same bucket.
The display-list handler and the take are tied together only in the frames to 19054.
Head lifetime when a head is never taken was not exercised.
No picture was captured, and the polygons either side of the take were not watched.

**Lives in** [the scenery walk note](../../../research/playone-exe/scene-walk-actors.md#the-barrel-in-city).

## 2027-01-01: the enclosure takes its place at the leaf

Change: the port's probe records the leaf nodes of bucket boxes for moving slots, and the actor walk paints the recorded entries, sorted among themselves, between the leaf's farther and nearer lists (commit `1dd59b8` and the bucket sort after it).
`1dd59b8` also sent a cut entry with one bucket to its centre's side; `2444ffa` removed that, and the figures below are the same with and without it.
Inputs: Patch #3 (`$STUNT_DATA_ROOT/builds/patch3`), release build, lavapipe, cloud.
Headless `--at-ticks N` samples scene tick N − 1.

* CITY: `stuntreel $STUNT_DATA_ROOT/corpus/siarchive/Films/MultiFLM/Boz/CITY.FLM --game builds/patch3 --player builds/patch3/PLAYONE.EXE --headless --software-only --at-ticks 19099 --width 320 --height 200 --viewport-rows 185`, once with `--look mode13h` and once with `--look modern`.
  Beside capture frame `boz-city` 19098 the barrel shows whole in both looks; a render without the change cuts it at the wall's edge.
* EGALLOC5: the same command on `MultiFLM/egalloC/EGALLOC5.FLM`, `--look modern --at-ticks 7317`, built from this change and from `origin/main`'s `crates/`: the two PNGs are byte-identical.
* `mise run parity -- --software-only`: every reference film's SSIM differs from its lavapipe expected value by 0.0000000 at the seven places printed (each row is marked not comparable until a repin, as `crates/` moved).

| film | ssim | iou | scored |
|---|---|---|---|
| ctry | 0.9768 | 0.9973 | 114/121 |
| intro | 0.9712 | 0.9913 | 209/347 |
| land | 0.9755 | 0.9896 | 97/103 |
| balloon | 0.9666 | 0.9599 | 107/108 |
| traintnl | 0.9697 | 0.9737 | 112/112 |
| bomb | 0.9736 | 0.9824 | 316/339 |
| location | 0.9561 | 0.9878 | 732/745 |

* Cost: the reviewer timed the probe calls in an instrumented release build, Modern look, one run each.
  CITY (21 frames) spends 3.58 ms a frame in them, 2.75 ms of it new; INTRO (21 frames) 1.53 ms, 0.58 ms new; CTRY (13 frames) 0.13 ms, none new.

Without `--game` the renderer loads no scenery, probes nothing and draws the barrel cut.
