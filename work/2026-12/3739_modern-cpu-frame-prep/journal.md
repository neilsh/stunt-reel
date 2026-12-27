# Journal

## 2026-12-27: a planning trial of the CPU timers

- **Question**: can a cloud session split the modern look's CPU frame, and which spans of the films are worth timing (#3739).
- **Method**: `main` at `f8dd37b`, release build with [`probe.patch`](probe.patch), 4-vCPU cloud container, 1280x960, open models, wgpu's noop backend.
  [`spans.py`](spans.py) ran each span three times, one after the other rather than interleaved, and a cell is the median.
  Then [`prof.cjs`](prof.cjs) `--mode cpu` on the unmodified web player in cloud Chromium on SwiftShader, `POLICE` ticks 10 to 30, Standard quality, a 96x72 canvas.
- **Result**: [`trial-spans.csv`](trial-spans.csv), ms a frame and counts a frame.
  `prepare` took 9.4 ms on `POLICE` 0 to 499, 24.3 on `LOCATION` 1300 to 1399, 17.5 on `LOCATION` 2350 to 2449, 11.3 on `SZ3` 5500 to 5599, 3.1 on `SZ3` 6180 to 6279 and 22.3 on `SZ3` 400 to 499.
  Runs of one span differed by up to 3.8 ms.
  The scenery walk was the largest part in six of the seven columns; `partition`, `cull_casters` and `upload` together stayed under 1.4 ms.
  The web player's frame callback took 23.2 ms, `prepare_view` 17.6 of it and recording the draws 2.4.
  A separate `--calls` run of the same ticks counted 2,621 `setPipeline`, 5,249 `setVertexBuffer` and 2,626 `setIndexBuffer` calls and 5.4 MB written a frame.
- **Verdict**: control; the method works, and nothing is adopted from one trial.
- **Lives in**: the plan on #3739.

## 2026-12-27: CPU time of a modern-look frame, native and in the web player

- **Question**: where the CPU time of a modern-look frame goes on `POLICE`, `LOCATION` and `SZ3` (#3739).
- **Method**: `main` at `f8dd37b`, 4-vCPU cloud container.
  Native: release build with [`probe.patch`](probe.patch), wgpu's noop backend, 1280x960, open models.
  [`spans.py`](spans.py) with `REPS=1` ran five rounds, each through POLICE `0:500:10`, LOCATION `1300:1400:4` and `2350:2450:4`, SZ3 `5500:5600:4`, `6180:6280:4` and `400:500:4`, at Standard and with `--sun-shadows --ambient-occlusion --clouds` (High); the first frame of each run is not counted.
  A share is a part's median of the five rounds over the sum of the medians of `scene_frame`, `prepare`, every `encode/*` pass (`paint_ground` and `world_decals` lie inside `main_pass`), `finish` and `submit`.
  One further round stepped every tick; one `STUNT_EACH=1` run a span gave per-tick figures; `STUNT_HOLD=<tick>` drew one tick 30 times for a frame where nothing moves (the first tick dropped).
  Web: `mise run site`, the kit zip, `prof.cjs --software --size 96x72 --mode cpu --serial`, Standard, `cpuprofile.py`'s sampling.
  Three runs each of POLICE `10:30:1` (three passes), LOCATION `1300:1308:1` and SZ3 `400:408:1` (two passes, shortened because a SwiftShader frame of these takes about 10 s), plus one `--calls` run each and one longer LOCATION `1300:1320:1` run.
  Without `--serial`, SwiftShader's queue stalled `writeBuffer` for about 1.7 s a frame.
  Extra single runs with `dirty_runs` and `pack` marked `#[inline(never)]` in `stream_buffers.rs` split the stream write; SZ3 `5500:5508:1` and `6180:6188:1` ran only that way.
  PR #3733's `crates/` diff at `39b6b21`, applied over the probe, was timed against it for three rounds on four spans.
- **Result**: [`native-rounds.csv`](native-rounds.csv), [`native-step1.csv`](native-step1.csv), [`native-ticks.csv`](native-ticks.csv), [`web-profiles.csv`](web-profiles.csv), [`web-calls.txt`](web-calls.txt), [`segments.csv`](segments.csv), [`segment-buffer.txt`](segment-buffer.txt) and [`decode-turned.csv`](decode-turned.csv).
  The tables are in the note.
  `dirty_runs` took 6.16 of 27.1 ms in the web player on POLICE, 3.75 of 30.4 on LOCATION, 3.44 of 25.7 and 9.26 of 38.3 on SZ3 400 and 5500, and 0.09 of 12.7 on SZ3 6180; natively it took 0.04 to 0.93 ms.
  Outlining decoded actors on SZ3 400 fell from 4.79 to 0.13 ms with #3733.
  SZ3 5500-5599 is not a still span: ticks to 5547 cost about 20 ms or more of `prepare`, and from 5548 the view holds 544 nodes and costs about 0.4 ms.
  Stepping every tick wrote fewer bytes a frame than the wider step (POLICE 1.55 against 3.46 MB).
- **Verdict**: adopted as the note's figures; four issues filed (#3744, #3745, #3746, #3747), by the plan's lines of 10% (issue) and 5% (ruled out).
- **Lives in**: [`modern-cpu-frame.md`](../../../research/render-perf/modern-cpu-frame.md).
