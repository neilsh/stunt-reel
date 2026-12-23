## 2026-12-23: where `test-rust` spends its time on Legion

**Question**: what is the critical path of `mise run test-rust` and of the full gate on local Windows with `STUNT_GPU_SHARDS=1`, and is there room for more parallelism inside the gate (#2682)?

**Method**:

- Host `LEGION`: Windows 11 Home 10.0.26300, AMD Ryzen 7 7745HX (8 cores, 16 threads), 31.2 GB RAM, NVIDIA GeForce RTX 4070 Laptop (driver 621.40) and AMD Radeon integrated (driver 32.0.21045.16010).
  Which adapter the GPU tests used was not recorded.
- Revision `08fcfcf894f51d8e16b9ae03945a15d9d94b5344`, tree clean at the start of each run; `rustc` 1.100.1, dev test profile.
- `CARGO_TARGET_DIR=%TEMP%\t2682-target-a`; the tasks' `CARGO_HOME` is the primary checkout's `.cache/cargo`, whose registry was already populated; `CARGO_INCREMENTAL` and `RUSTFLAGS` unset in the shell; `STUNT_DATA_ROOT` unset.
- Cell A: one run into a new target directory (cold target, warm registry).
  Cell B: two repeats in it.
  Cell D: `mise run check -- --full`, one unmeasured warm-up and one measured run, in the **same isolated target directory**, not the shared `target/` the plan named.
- Before each run, no `cargo`, `rustc`, `stuntreel`, `dosbox`, `gpu-*` or `link` process was running; load during a run was not monitored.
- One row per run, with phase offsets in seconds, is in [`runs.csv`](runs.csv); cell D's lane times and failing tests are in [`gate-lanes.txt`](gate-lanes.txt).

**Result**:

| Run | GPU prebuild | Workspace prebuild | Workspace tests (start–end) | GPU shard, 295 tests (start–end) | `test-rust` total |
| --- | --- | --- | --- | --- | --- |
| A, cold | 39.8 s | 50.5 s | 90.9–214.0 | 90.9–318.3 | 318.3 s |
| B1, warm | 0.3 s | 0.3 s | 0.7–123.0 | 0.7–234.0 | 234.0 s |
| B2, warm | 0.9 s | 2.3 s | 3.2–128.1 | 3.2–239.7 | 239.7 s |
| D, in gate | 1.4 s | 0.5 s | 1.9–214.4 | 1.9–331.0 | 331.0 s |

- Warm median (B): 236.9 s.
- The workspace tests ran wholly inside the GPU shard's interval in every run.
- Cell A is a single observation: compilation took 90.3 s of 318.3 s.
- Cell D is a single observation: gate 338 s; `test-rust` 338 s, `test-py` 243 s, every other lane at most 17 s.
  The warm-up gave 361 s, `test-rust` 361 s, `test-py` 290 s, every other lane at most 74 s.
- Inside the gate the GPU shard took 329 s against 233–237 s alone, and the workspace tests 212 s against 122–125 s.
  Contention with the other lanes is the likely reason; it was not isolated.
- Both gate runs ended `FAIL (test-py)`; the measured run had 13 failures.
  Rerunning their eight files without the isolated `CARGO_TARGET_DIR` failed the same 13 tests, so `test-py`'s times are from a failing lane.
  The same 13 also failed on `origin/main` (`20d42ce1`) on this host.
  The checkout's `.claude` directory carries a Windows Low integrity label, and the worktree's test Python ran at Low integrity; several of the failures show an access denial, and the rest are inferred to share that cause.
  Running from a worktree outside `.claude` was not tried.
- Each `test-rust` run printed 7 `[test] Skipping` lines in every run, A, B and D.
- Cell C (default shards) was skipped: no record was found that three shards had completed safely on this host.

**Verdict**: in these runs the GPU shard set the `test-rust` wall time, and `test-rust` set the gate's.
Splitting the workspace test binaries would not have shortened any measured run, so no scheduler, lane or shard change is made.
Candidates that remain, none measured as a change:

- More GPU shards: not measured here, and would need its own issue with a watchdog-safe procedure.
- Lane scheduling, such as running the GPU shard without other lanes beside it: the shard was 93–96 s slower inside the gate, but the other lanes would then add their own time to the gate, and contention was not isolated as the cause.
- Compile time, on a cold target only: 90.3 s of cell A.

Shortening `test-rust` alone could bring the gate down only to its next lane (`test-py`, 243 s here).

**Lives in**: [Gate duration and harness timeouts](../../../docs/quality-gate.md#gate-duration-and-harness-timeouts); the figures are in [`runs.csv`](runs.csv); phase lines come from [`test_rust.py`](../../../python/scripts/test_rust.py).
