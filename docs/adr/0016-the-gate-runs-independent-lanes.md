# The gate runs independent lanes concurrently

## Status

accepted; implemented. Amended 2026-11-02: `doc` moved from the `rust-build` lane to `rust-lint`
(below). Amended 2026-11-03 by [ADR 0040](0040-the-gate-runs-pytest-across-every-core.md): the
`py-test` lane runs pytest across every core. Amended 2026-11-15: the in-test GPU deadline replaces
`test-render` (below).

## Context

`mise run check` ran its nine leaf steps one after another although only three of them contend for
one resource: `lint-rust`, `test-rust` and `doc` build into `target/`, and cargo holds an exclusive
lock on a target directory for the whole of a build, so those cannot usefully overlap. The other
six steps — `fmt-check-rust`, `check-rust-matrix` and the four Python steps — only share the
machine. On a warm checkout the sequential gate took 34 s, and about 19 s of that was the Python
half queueing behind the last cargo step. On a cold checkout (a fresh worktree after
`mise run init`, so `target/` is empty) it took 79 s.

Cargo also serialises two builds that do not reuse each other's output: `cargo clippy` compiles in
the check profile while `cargo test` and `cargo doc` compile in the build profile. They share one
lock on `target/` even though neither waits for the other's artifacts, so much of a cold gate was
blocked by a lock held for work that could not help it.

[ADR 0008](0008-worktrees-share-one-read-only-data-root.md) and
[ADR 0013](0013-worktrees-share-one-writable-tool-cache.md) rejected one `CARGO_TARGET_DIR` shared
across *worktrees*. This decision does not reopen that: these directories are per worktree, live
under its own `target/`, and die with it.

## Decision

[gate.py](../../python/scripts/gate.py) groups the steps of the one `STEPS` plan into lanes
(`STEP_LANES`). The steps in a lane run in order; lanes run at the same time, with at most one
worker per CPU. A lane is the unit of an exclusively held resource:

- `rust-lint` owns `target/check` ([mise.toml](../../mise.toml)), so the check-profile compile runs
  beside the build-profile one instead of after it. `doc` follows `lint-rust` there: rustdoc reads
  its dependencies' metadata, the very units clippy has just built, where in `target/` it built a
  second copy (192 MB). Measured cold on 2026-11-02, `doc` took 3.6 s after clippy's 49 s, and
  the lane still finished well inside `test-rust`'s 78 s. The rendered docs move with it, from
  `target/doc` to `target/check/doc`; a `target/doc` left by an older gate is no longer written
  and can be deleted.
- `check-rust-matrix` owns `target/matrix`, so the no-default-features variant neither waits for
  nor invalidates the all-features artifacts under `target/`.
- `test-rust` owns the `rust-build` lane and `target/`.
- A test holds the rule: cargo steps share a lane exactly when they share a target directory.
- `fmt-check-rust` and each Python step own a lane; none of them touches a cargo target directory.
- `STEPS` remains the only step list, so `check`, `check-rust` and `check-py` still cannot run
  different gates ([ADR 0014](0014-the-gate-is-one-ordered-script.md)).
- The matrix task drops its `cargo check ... &&` prefix: `cargo test` already builds the plain
  library for the integration tests, so the check compiled the same no-default-features library a
  second time for no extra coverage.
- Step lines and log sections are written under one lock as each step completes, with stdout
  flushed. Completion order is not plan order, and a piped gate would otherwise print nothing
  until it exited.

Measured on a 16-logical-core Windows workstation with the shared cargo registry warm; a cold run
starts with `target/`, `target/check` and `target/matrix` removed (a fresh worktree's state), and
each figure is the whole `mise run check`:

| gate | warm | cold |
| --- | --- | --- |
| sequential (ADR 0014) | 34 s | 79 s |
| lanes (this decision) | 15 s | 65-70 s |

The new directories cost 0.6 GB (0.42 GB check profile, 0.20 GB matrix) against a cold `target/`
of about 2 GB. Measurements were taken outside the agent file sandbox: under DSH's
`workspace-write` sandbox the same build is several times slower because every file operation goes
through the restricted token, which is a property of the harness, not of the gate.

## What enforces this

- **A lane for every step.** `_lane_plan` refuses to run a step that has no lane, and
  [`tests/test_gate_plan.py`](../../tests/test_gate_plan.py) checks the map is total over `STEPS`
  and that each lane keeps plan order.
- **Cargo's own lock.** A shared target directory serialises even if a lane is mis-assigned, so the
  blast radius of a wrong mapping is a slow gate, not a corrupt build; the mapping comment names
  the resource each lane owns.
- **One step list.** `check`, `check-rust` and `check-py` all dispatch the same `STEPS` through
  `_plan`; a half only chooses which steps run.
- **The log.** `target/check.log` records the lane plan, then one section per completed step; the
  verdict still counts failures over the plan.

## Considered Options

- **Parallelise only the Python half.** Rejected: it leaves the check-profile and build-profile
  compiles serialised, which is most of a cold gate and several seconds of a warm one.
- **Run every step as its own lane.** Rejected: three cargo steps would queue on one
  target-directory lock in a nondeterministic order, and the matrix would keep invalidating the
  all-features artifacts.
- **Let mise dispatch the graph** (`run = [{ tasks = [...] }]`). Rejected: it puts a second copy of
  the step list in `mise.toml`, losing ADR 0014's one-list guarantee and the verdict and log.
- **`sccache`.** Rejected, not deferred: [ADR 0017](0017-the-gate-keeps-no-compiler-cache.md)
  measured it and the `kache` alternative against the cold gate and the Windows sandbox; lanes are
  orthogonal to it either way.
- **`pytest-xdist`.** Not taken: the Python suite is now the warm critical path (about 15 s), but a
  new dependency for it would have to clear [ADR 0010](0010-python-scripts-may-take-well-established-dependencies.md).
  Taken up by [ADR 0040](0040-the-gate-runs-pytest-across-every-core.md) once the suite reached 91 s.

## Consequences

- A warm gate is now bounded by the Python suite (about 15 s); the Rust lanes finish in 5-13 s.
- A cold gate is still compile-bound (about 63 s of cargo work); lanes recover the Python wait and
  the check-profile overlap, not the compile itself.
- One gate per checkout: two concurrent runs share the cargo locks and both write
  `target/check.log`.
- CI caches `target/`, so its cargo cache key is bumped once (`cargo-v2-`): a cache hit never saves,
  and the old key would leave the new directories cold on every run. The worker cap keeps a
  four-core runner from over-subscribing three concurrent cargo builds.
- `check-windows` is still a mise `depends` chain; it now builds clippy into `target/check`, so a
  cold Windows CI run pays that build once.

## Amendment 2026-11-03: the GPU tests open one adapter per process

Once pytest ran across every core, a warm gate was bound by `test-py` (33-34 s) and `test-rust`
(29-33 s) together. Of `test-rust`, `renderer_test` took 11.2 s for 9 tests and
`scene_renderer_test` 6.6 s for 4: every test paid about 2.4 s to open a renderer, and
`GPU_TEST_LOCK` runs them one at a time. Timed inside `Renderer::offscreen`, about 1.0 s was
creating the `wgpu::Instance` and 1.2 s enumerating adapters (the Vulkan loader and driver
start-up, not wgpu validation: turning off `VALIDATION` and `DEBUG`, or limiting the instance to
Vulkan, made no consistent difference). Opening the device took 0.13 s and compiling the pipelines 0.04 s.

`Renderer::offscreen` now chooses its adapter once per process and opens a fresh device from it
for each renderer (`offscreen_adapter` in
[renderer/adapter.rs](../../crates/stunt-render/src/renderer/adapter.rs)). The lanes do not change. Re-measured
warm on 2026-11-04, after #187 built the GPU tests as one `gpu` binary; three runs of the binary,
one of the workspace's tests, two gates:

| | `gpu` binary (16 tests) | `cargo test --workspace` | `test-rust` in the gate |
| --- | --- | --- | --- |
| before | 13.3-14.1 s | 17.1 s | 32-33 s |
| after | 3.2-3.6 s | 7.1 s | 12-19 s |

The gate is now bound by `test-py` (39-50 s) alone, with `test-rust` well behind it. Twenty runs of
`mise run test-render -- --runs 20 --require-gpu` (deleted 2026-11-15) passed with no hang, so the shared adapter does
not bring back the driver deadlock that `GPU_TEST_LOCK` guards against. Rejected: a
`rust-render` lane with its own target directory, which would build wgpu a second time to overlap
work that now takes about 3 s; and `cargo-nextest`, a new tool that runs each test in its own process,
so every GPU test would pay the 2.2 s again.

## Amendment 2026-11-15: the in-test GPU deadline replaces test-render

`test-render` and its watchdog script `watch_render_test.py` are deleted
([#577](https://github.com/neilsh/stunt-reel/issues/577)). Every test in the `gpu` binary now runs
under a per-test deadline inside `gpu_test`: a test still running after `STUNT_GPU_TEST_DEADLINE_S`
seconds (default 60) prints `HANG: <test> still running after <N>s` to stderr and aborts the
process, so a plain `mise run test-gpu` is bounded without an outer process. The hang-rate loop is
that task run repeatedly with `STUNT_REQUIRE_GPU=1`
([howto](../howto/run-the-gpu-tests.md)). The lanes do not change.

## Amendment 2026-12-04: `test-rust` runs the `gpu` binary as parallel processes

By December `test-rust` took 573 s in CI, most of it the `gpu` binary's 211 tests (650 s of them under coverage), with every other lane done in under 2 min ([#1769](https://github.com/neilsh/stunt-reel/issues/1769)).
`GPU_TEST_LOCK` runs one test at a time per process, so one process leaves most of a 4-core runner idle.
`test-rust` now runs [`test_rust.py`](../../python/scripts/test_rust.py): `gpu` carries `test = false`, so `cargo test --workspace` skips it, and the script builds it once, lists its tests, deals the sorted names round-robin into `STUNT_GPU_SHARDS` (default 3) `--exact` sets, and runs them as child processes beside the workspace run ([#1775](https://github.com/neilsh/stunt-reel/issues/1775)).
Dealing from the listed names puts each test in exactly one shard, so a new module needs no table entry; sorting first spreads each module, slow `modern` included, across the shards.
Processes rather than in-process devices, because child processes scaled on Ubuntu's Mesa where four devices sharing one instance regressed ([lavapipe-render-workers.md](../../research/render-perf/lavapipe-render-workers.md)).
The in-process lock, the NVIDIA guard and the per-test deadline are unchanged; `mise run test-gpu` still runs the binary whole, and `cov-rust` names it with `--test gpu`.
In a 4-vCPU cloud container on lavapipe, a cold `mise run test-rust` took 349 s with the three shards at 180, 248 and 201 s; the CI figures are on the pull request.
