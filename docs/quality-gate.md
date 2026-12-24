# Quality gate and CI

The gate is `mise run check`: one script ([gate.py](../python/scripts/gate.py), [ADR 0014](adr/0014-the-gate-is-one-ordered-script.md) and [ADR 0016](adr/0016-the-gate-runs-independent-lanes.md)) that prints one line per step, quotes the tail of every failing step, writes the whole output to `target/check.log`, and ends with PASS or FAIL.
Independent steps run as concurrent lanes — cargo steps that share a target directory stay in one ordered lane, everything else runs beside them — so one run also reports every failing step, not only the first.
`mise run check-rust` and `mise run check-py` run the same step list for one language, and `mise run check-docs` runs only the documentation tests (`test-py-docs`, the modules marked `docs`).
A failing run's last line says what to run next: `fix: mise run fix` when a format or `lint-py` step failed, and `re-run: mise run check-rust` / `check-py` / `check-docs` for the half that failed (a scoped run never names itself).

A GPU test that finds no usable adapter writes `[test] Skipping ...` straight to stderr, past `cargo test`'s capture, and passes; the gate counts those lines and prints `[gate] NOTE <n> adapter-test skip(s)` before the verdict when it counts any (some tests need a software adapter and skip on a GPU-only machine too); [Render on lavapipe](howto/render-on-lavapipe.md) names the driver that runs them.

`mise run check` runs only what the branch touches ([ADR 0038](adr/0038-the-local-gate-runs-what-a-change-touches.md) has the reasons).
It reads the paths changed since the merge base with `origin/main` (with `main` when there is no `origin/main`), untracked files included.
The gate sorts each changed path into Rust, Python, docs or other by the rules in [`gate.py`'s `classify`](../python/scripts/gate.py).
Rust paths run the Rust half, Python paths the Python half, and a run without the Python half adds the docs half.
`gate.py` and `test_rust.py`, though Python, run the Rust half too ([ADR 0038](adr/0038-the-local-gate-runs-what-a-change-touches.md#amendment-2026-12-22-the-gpu-binary-is-skipped-when-no-changed-path-reaches-it)).
It runs the full gate, and prints why, on `mise run check -- --full`, when `CI` is set, for any other path, when nothing changed, and when git cannot say; `-- --base <ref>` counts from another branch.
The gate prints its scope and the paths behind it first.
Except on a docs-only pull request (below), CI's `quality` job runs the full gate as parallel lanes, `mise run check-rust` (with the non-GPU tests), three `mise run test-rust` lanes that each run a third of the GPU tests, and `mise run check-py`, and `quality-result` passes under the required name `Quality gate (ubuntu)` only when every lane does.
Each lane uploads its `target/check.log`, with per-step timings, and in the Python lane pytest's 25 slowest tests.

The pre-commit hook is installed by `mise run init` (`core.hooksPath = .githooks`) and holds no command of its own: it runs `mise run pre-commit`, which is [prek](https://github.com/j178/prek) over [`prek.toml`](../prek.toml) ([ADR 0026](adr/0026-commit-hooks-run-the-gates-own-tasks.md)). prek sets unstaged edits aside first, so the hooks check what is being committed.
Its local hooks are leaf mise tasks — `test-docs`, `lint-secrets` and `check-work-frozen` (a file added to a frozen work folder, or its outcome changed) on every commit, `fmt-check-rust` when Rust is staged, `fmt-check-py` and `lint-py` when Python is — so they cannot drift from the gate the way the deleted `.pre-commit-config.yaml` did; the rest are prek built-ins (large files, Windows-illegal names, case conflicts, merge conflicts, TOML and YAML syntax, private keys, trailing whitespace and final newlines, and others listed in ADR 0026).
No hook changes what is committed: `mise run fix` (or `mise run fmt`, which only formats) fixes a format failure.
It catches what commits most often broke (conflict markers left by a rebase, broken doc links) in seconds; it does not replace `mise run check` before a commit, and CI runs the built-ins on every pull request and push to `main`.
Setting `core.hooksPath` turns off untracked hooks in `.git/hooks`, so `.githooks/pre-commit` and `.githooks/pre-push` chain to one there if present, and `init` names any other it turns off.
`git commit --no-verify` skips the hook once.

The gate's lanes build the check profile into `target/check` and the no-default-features matrix into `target/matrix`, so those builds can run beside the `target/` build instead of waiting on its lock.
All three sit under `target/`, which `.gitignore`, ruff's exclude, the recursive walkers and `mise run clean` cover.

CI ([`ci.yml`](../.github/workflows/ci.yml)) invokes the mise tasks instead of restating them.
A push to `main` and a pull request that is not docs-only (below) run the full `mise run check` gate on Ubuntu, with Mesa's lavapipe installed and `STUNT_REQUIRE_GPU=1` set so a missing adapter fails the GPU tests instead of skipping them ([ADR 0006](adr/0006-ci-renders-on-lavapipe.md)), and `check-windows-smoke` on Windows for the tests marked `windows`, and the module-layers test that runs tach there.
Windows gets the smoke suite rather than the whole gate on pushes to `main` and non-docs pull requests because the Python tests that check the platform are marked `windows` (a few JVM-backed schema suites are excepted) — `crates/` has no `#[cfg(windows)]`, though a few Rust branches use `cfg!(windows)` or a target-OS check — while a warm Windows Rust build costs about nine minutes.
Routine CI therefore loses Windows-native Rust compile, link and runtime coverage, and the Python suites outside the smoke selection.
`workflow_dispatch` runs every job a push to `main` runs, with the full `check-windows` ([every step](tasks.md), `deny` included) in place of the smoke suite, on any branch; GPU tests skip without a driver.
Run `workflow_dispatch` on the branch before merging a change that touches Windows toolchains, linking or platform behaviour.
A separate job checks the declared MSRV (`1.100`), with a Cargo cache keyed on the lockfile and that toolchain, skipping on pull requests when `Cargo.toml`'s `rust-version` and `mise.toml`'s rust pin name the same major.minor; the `deny` job runs `mise run deny` (the gate's `deny` step: the root and `fuzz/` graphs), and audits the research site's Bun dependencies and the glTF validator's npm dependencies, failing on any advisory at high severity or above.
It also audits `uv.lock` with `mise run audit-py` ([ADR 0073](adr/0073-python-dependencies-are-audited-and-licence-checked.md)).
A `dependency-review` job compares the base and head dependency graphs of every pull request (docs-only included) and fails on high-severity advisories.
The `lint-secrets` job runs `mise run lint-secrets` on every pull request (docs-only included) and push to `main`; it is not required.
A `coverage` job on Ubuntu, on pushes to `main` and manual runs but never on a pull request ([#1776](https://github.com/neilsh/stunt-reel/issues/1776)), runs the Rust tests under coverage in three parallel parts (`mise run cov-rust-part` with `STUNT_GPU_PART` 0/2, 1/2 and 2/2: the workspace tests, then half the `gpu` tests each; [#1967](https://github.com/neilsh/stunt-reel/issues/1967)), with lavapipe and `STUNT_REQUIRE_GPU=1`.
A `coverage-py` job runs `cov-py` beside them ([#3269](https://github.com/neilsh/stunt-reel/issues/3269)).
A `coverage-report` job sums the parts' lcov tracefiles (`mise run cov-merge`), appends a Rust table with a row per crate and a Python table with a row per package to the job summary and keeps the lcov, XML and JSON files as an artifact ([#860](https://github.com/neilsh/stunt-reel/issues/860)).
It reports absolute figures only: no floor, no outside service, and it is not a required check, since `quality` decides whether the tests pass.
Its instrumented build has a cargo cache key of its own.
On a pull request or branch, the Cargo cache falls back to the newest previous lockfile through `restore-keys`, so a dependency bump rebuilds a delta instead of the whole workspace — a cold gate run measured 10m40 against 4m19 warm.
On `main` the `quality` lanes restore the exact key only and build cold on a new one, so a saved entry does not carry older lockfiles' artifacts ([#3270](https://github.com/neilsh/stunt-reel/issues/3270)).
Each job installs only the toolchain its task list uses (`rust`, `cargo-deny`, `python`, `uv`, `prek`, and Java with the Kaitai compiler where `test-py` runs), because `mise run` otherwise installs every tool `mise.toml` declares before its first task — compiling `cargo-llvm-cov` from source and downloading DOSBox inside the gate — so the jobs that use mise set `MISE_AUTO_INSTALL=false`.
Corpus- and emulator-dependent tasks stay local.
A pull request the base classifier reports as docs-only runs less ([ADR 0047](adr/0047-ci-scopes-a-docs-only-pull-request.md)): the `scope` job runs the base revision's `gate.py scope` over paths and manifests as data (#2656), so editing the classifier cannot change its own classification, and an empty list is not docs-only.
`quality`'s Python lane runs `mise run check-docs` without lavapipe, Rust or the cargo cache and its Rust lanes run no check, and `windows-smoke`, `msrv`, `deny` and `lint-workflows` skip; if `scope` fails, each of those jobs runs.
Pushes to `main` stay full on Ubuntu, so a failure only the full Ubuntu gate catches shows there after the merge; a Windows failure outside the smoke suite waits for a manual `check-windows` run.
A ruleset on `main` requires five checks by display name — `Quality gate (ubuntu)`, `Windows smoke`, `MSRV check`, `Dependency policy` and `PR title` — and blocks force pushes and deletion; repository admins may bypass it to push straight to `main`.
GitHub documents that a job skipped by its own `if:` reports as passing, while a workflow-level `paths:` filter would leave a required check pending, so the scoping lives in job conditions, and those display names must not change.
The skip, a failed `scope` and a run cancelled during `scope` each ran on GitHub as ADR 0047 records, and skipped jobs did not block a docs-only pull request.
The manual-only full Windows gate is not a required check.
A separate workflow, [`pr-title.yml`](../.github/workflows/pr-title.yml), checks the pull request's title as a Conventional Commit (job `PR title`).
Actions are pinned to commit SHAs with the release in a trailing comment, and Renovate bumps them ([Dependency updates](toolchain.md#dependency-updates)).

## Gate duration and harness timeouts

Three limits bind a long gate run, and they are not interchangeable.
`STEP_TIMEOUT_S = 1800` in [gate.py](../python/scripts/gate.py) is the gate's per-step kill limit, neither a whole-gate budget nor a harness limit.
Several lanes must still finish inside the harness's outer deadline, so a step can pass its limit and the harness still kill the run.
On one local host two passing gates took 386 s and 571 s, `test-rust` nearly all of each, and a third was killed at 900 s with `test-rust` still running (no logs, cache state unknown); CI's cold and warm figures above are no local expectation either.
On a Windows host with `STUNT_GPU_SHARDS=1`, `mise run test-rust` took 318 s on a cold target (1 run) and 234 s and 240 s on a warm one, with the GPU shard outlasting the workspace tests in each; the one measured full gate took 338 s, all of it `test-rust`, in an isolated target directory with `test-py` failing.
_Source: [journal, 2026-12-23](../work/2026-12/2682_test-rust-timing/journal.md#2026-12-23-where-test-rust-spends-its-time-on-legion)._
Background timeouts depend on the mechanism, and neither case here holds for every harness: one command started in the background with an explicit 120 s timeout was SIGTERMed at it, while DeepSeek Harness (dsh)'s `run_in_background` job carries no deadline ([Timeouts](harness/deepseek.md#timeouts)).
_Source: [journal, 2026-12-15](../work/2026-12/distill-quality-gate/journal.md#2026-12-15-gate-durations-and-a-background-timeout-on-one-host)._
To run the gate under such a deadline, see [Run the gate under a harness deadline](howto/run-the-gate-under-a-harness-deadline.md).

## Pages deploy

The [Pages workflow](../.github/workflows/pages.yml) runs `mise run player-release` after `mise run site` for the player zip, then `mise run site-sbom` to write the Rust CycloneDX SBOM `site/dist/sbom.cdx.json`, and `mise run site-checksums` after staging kit and films to write `site/dist/SHA256SUMS` covering the rest.
On `main` pushes and `main` workflow dispatches it attests both files with `actions/attest-build-provenance`; pull requests skip the attestation.
[Verify a site release](howto/verify-a-site-release.md) checks it.

## GPU tests

The `gpu` test binary (`crates/stunt-render/tests/gpu/`, kept apart from the merged `it` binary so the hang-rate loop can run it alone) exercises the Vulkan/DX12/GL loader and vendor driver locks, and a wedge there leaves a plain `cargo test` waiting forever without printing a result; [run it with the per-test deadline](howto/run-the-gpu-tests.md).
`mise run test-rust` runs it as `STUNT_GPU_SHARDS` child processes (default 3, or 1 for a whole run on Linux under 24 GB of memory), each given a disjoint `--exact` set of its tests, beside `cargo test --workspace`, which skips it (`test = false`); the lock below is per process ([ADR 0016](adr/0016-the-gate-runs-independent-lanes.md#amendment-2026-12-04-test-rust-runs-the-gpu-binary-as-parallel-processes)).
`STUNT_GPU_PART=k/n` runs only part *k* of *n* of those tests and not `cargo test --workspace`, and `0/n` only `cargo test --workspace`.
Every test in it wraps its body in `common::gpu_test`, which holds one process-wide lock and runs the body on a thread it joins before releasing the lock; opening a renderer outside it panics.
The join is the point (`[Bounded Observation]`, one NVIDIA RTX 4070 laptop): a thread that had used NVIDIA's OpenGL driver (`nvoglv64.dll`, reached through the software-only adapter's all-backends instance, or a dropped GL instance's `wgpu-hal WGL Instance Thread`) and exited after the lock was released ran its `DllMain` detach holding the loader lock, and deadlocked against the next test's Vulkan `request_device` loading a DLL (12 hangs in 150 runs without the join, none in 200 with it).
For the same reason a test that builds its own `wgpu::Instance` leaves out `Backends::GL`: wgpu ends the WGL thread after the instance drops, outside any lock.
_Source: [2026-11-07: GPU tests hang on an NVIDIA laptop](../work/2026-11/distill-development/journal.md#2026-11-07-gpu-tests-hang-on-an-nvidia-laptop)._

On Linux the tests of one process share one device and its scene pipelines (`GpuContext`, `common::shared_context`), since making the pipelines took most of opening a renderer on lavapipe (the binary took 71 s, against 418 s on main without sharing, in one run each on a 4-vCPU cloud box: warm Mesa cache, one process, `--test-threads 4`); elsewhere each test opens its own device until a run on NVIDIA's Windows driver shows sharing keeps clear of the deadlock above.
A `GpuContext` keeps every pipeline set it makes until it is dropped, and the one the tests share lasts as long as the process.
Its key holds only what changes a pipeline, so looks and effects that build the same pipelines share a set: keyed on every effect, the whole `gpu` binary in one process on lavapipe peaked at about 9 GiB, and keyed on what changes a pipeline it peaked at about 3 GiB (#3096).
CI's Mesa shader cache is keyed by the runner's CPU flags.
`[Hypothesis]` lavapipe's entries are machine code for the CPU that saved them, and restoring another runner model's entries is why GPU shards crashed with SIGILL (exit -4) after a cache restore.
_Source: [journal, 2026-12-07](../work/2026-12/distill-quality-gate/journal.md#2026-12-07-sharing-a-gpu-device-and-sigill-after-a-cache-restore)._

`mise run check` leaves the binary out when no changed path reaches it, and says so ([`gpu_needed`](../python/scripts/gate.py), [ADR 0038](adr/0038-the-local-gate-runs-what-a-change-touches.md)).

## A PermissionError on Windows

On the local Windows Dev Drive (`E:`, ReFS), the gate now and then fails a Python test with `PermissionError: [Errno 13] Permission denied` or `[WinError 5] Access is denied` on a file the test does not hold, and a rerun passes (`[Bounded Observation]`: 43 such minutes in session transcripts between 2026-10-29 and 2026-11-09, across many worktrees, under both `mise run check` and `mise run regate`).
The refused file varies: a tracked file untouched for an hour (`manifests/all/*.toml`, `python/scripts/*.py`), a file or directory under the pytest basetemp, or a scratch repository's `.git/config` read just after `git config` wrote it; a plain `git switch -c` outside pytest was once refused the checkout's `.git/config` the same way.
What holds the file is not yet named, and it did not recur on demand, even while a watcher polled 282 files for a refused open.
A scanner is neither confirmed nor ruled out: Defender's log shows nothing at either failure, but its exclusions and scan activity need admin to read, and Security Center lists no antivirus besides Defender but not every filter driver, such as backup or sync software.
_Source: [journal, 2026-11-09](../work/2026-12/distill-quality-gate/journal.md#2026-11-09-permissionerror-on-the-windows-dev-drive)._

The basetemp prune in `tests/pytest_helpers.py` clears the read-only bit on git's object files, runs only in the controller, skips a run given an explicit `--basetemp`, and spares a basetemp whose top-level directory changed in the last 10 minutes (under xdist, a run that started then), so it cannot delete a live run younger than that ([#879](https://github.com/neilsh/stunt-reel/issues/879)).
_Source: [journal, 2026-11-21](../work/2026-12/distill-quality-gate/journal.md#2026-11-21-the-basetemp-pruning-defect-fixed)._

When a test fails on a `PermissionError`, `tests/conftest.py` asks the Restart Manager which processes hold each path the error names and adds a `file holders` section to the failure report.
It sees a holder only while it still holds the file, and a file pending delete shows as held by no process.
Copy that section onto [#260](https://github.com/neilsh/stunt-reel/issues/260) before rerunning.
_Source: [#357](https://github.com/neilsh/stunt-reel/issues/357)._

### Ruled out

Each was ruled out as what holds the file ([journal, 2026-11-09](../work/2026-12/distill-quality-gate/journal.md#2026-11-09-permissionerror-on-the-windows-dev-drive)):

- `regate`'s checkout racing the tests: the plain gate fails the same way.
- The basetemp pruning: it could reach a live run only if four or more later runs started meanwhile.
- A gate in another worktree: none was running at the 2026-11-09 failures.
- A sandbox ACL: only inherited ACEs, and no restricted SID in the token.
- The search indexer: it held no items under `E:` when queried on 2026-11-09.
- ReFS keeping a deleted file's name: on the Dev Drive one deleted under a `FILE_SHARE_DELETE` handle lost it at once.

## Tests that failed under concurrent gates

Seven Python tests failed now and then while two or three gates ran at once on the local Windows machine and passed rerun alone ([#571](https://github.com/neilsh/stunt-reel/issues/571)).
Two causes reproduced later are fixed: elapsed-time bounds in `tests/test_process_tree.py`, which CPU load overran (they now assert what a kill leaves: a nonzero exit code, or a grandchild gone while its own sleep would still run), and a `git add` exiting 128 like `test_gate_plan`'s at long paths (`core.longpaths` is now set in `tests/conftest.py`).
`[Hypothesis]` The formats catalog's JVM crash came from the Kaitai compiler's fan-out under load, since reduced (#880).
A test that bounds a wait does it as a deadline on a condition, long enough not to matter under load (`_GONE_WITHIN`), never as a claim about speed.
The other four (`test_tac_capture`, `test_target_seed`, `test_capture_run`, `test_work_frozen`) did not fail again under concurrent runs beside busy-loop processes; file locks are suspected, unconfirmed.
The `_git` helpers in `test_gate_plan.py` and `test_work_frozen.py` quote git's stderr, so the next such failure names its cause.
_Source: [journal, 2026-11-16](../work/2026-12/distill-quality-gate/journal.md#2026-11-16-tests-that-failed-under-concurrent-gates)._

## `stunt-core` test kinds

`stunt-core` tests come in three kinds.
Named single inputs with exact expected results go in the `*_spec.rs` and `*_test.rs` files.
Never-panics checks over random or mutated bytes are the fixed-seed `XorShift64` loops in the `*_fuzz.rs` files.
A property that must hold for every valid input goes in a `*_props.rs` file, or in a `props` module beside the crate-private code it tests: write then read gives back the input, two implementations of one rotation agree, sampling at a keyframe returns that keyframe.
These use [proptest](https://docs.rs/proptest), which builds constrained inputs (unit quaternions, timelines with same-tick slices) from composable strategies and shrinks a failure to a minimal case.
Each runs 256 cases from a fixed seed, so the gate sees the same cases every run; setting `PROPTEST_CASES=10000` or `PROPTEST_RNG_SEED=<n>` for a `mise run test-rust` explores further without an edit.
No regression files are written: when a property fails, add its shrunk input to the matching spec file as a named test, then fix the code or the property.
