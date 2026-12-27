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
