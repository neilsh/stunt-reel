# CI

CI ([`ci.yml`](../.github/workflows/ci.yml)) invokes the mise tasks instead of restating them.
A push to `main` and a pull request that is not [docs-only](#docs-only-pull-requests) run the full [gate](quality-gate.md) on Ubuntu, with Mesa's lavapipe and `STUNT_REQUIRE_GPU=1`, so a missing adapter fails the GPU tests instead of skipping them ([ADR 0006](adr/0006-ci-renders-on-lavapipe.md)).
The `quality` job runs it as parallel lanes: `mise run check-rust` (with the non-GPU tests), three `mise run test-rust` lanes that each run a third of the GPU tests, and `mise run check-py`; `quality-result` passes under the required name `Quality gate (ubuntu)` only when every lane does.
Each lane uploads its `target/check.log`, with per-step timings, and the Python lane pytest's 25 slowest tests.

## Windows

A push to `main` and a non-docs pull request also run `check-windows-smoke` on Windows: the tests marked `windows`, and the module-layers test that runs tach there.
It stands in for the whole gate because the Python tests that check the platform are marked `windows` (bar a few JVM-backed schema suites), `crates/` has no `#[cfg(windows)]` (a few Rust branches use `cfg!(windows)` or a target-OS check), and a warm Windows Rust build costs about nine minutes.
Routine CI therefore loses Windows-native Rust compile, link and runtime coverage, and the Python suites outside the smoke selection.
`workflow_dispatch` runs every job a push to `main` runs, on any branch, with the full `check-windows` ([every step](tasks.md), `deny` included) in place of the smoke suite; GPU tests skip without a driver.
Run it on the branch before merging a change that touches Windows toolchains, linking or platform behaviour.

## Other jobs

`msrv` checks the declared MSRV (`1.100`), with a Cargo cache keyed on the lockfile and that toolchain, and skips on pull requests when `Cargo.toml`'s `rust-version` and `mise.toml`'s rust pin name the same major.minor.
`deny` runs `mise run deny` (the gate's `deny` step: the root and `fuzz/` graphs), audits the research site's Bun dependencies and the glTF validator's npm dependencies, failing on any advisory at high severity or above, and audits `uv.lock` with `mise run audit-py` ([ADR 0073](adr/0073-python-dependencies-are-audited-and-licence-checked.md)).
`dependency-review` compares the base and head dependency graphs of every pull request (docs-only included) and fails on high-severity advisories.
`lint-secrets` runs `mise run lint-secrets` on every pull request (docs-only included) and push to `main`; it is not required.
A separate workflow, [`pr-title.yml`](../.github/workflows/pr-title.yml), checks the pull request's title as a Conventional Commit (job `PR title`).

## Coverage

On pushes to `main` and manual runs, never on a pull request ([#1776](https://github.com/neilsh/stunt-reel/issues/1776)), `coverage` runs on Ubuntu the Rust tests under coverage in three parallel parts (`mise run cov-rust-part` with `STUNT_GPU_PART` 0/2, 1/2 and 2/2: the workspace tests, then half the `gpu` tests each; [#1967](https://github.com/neilsh/stunt-reel/issues/1967)), with lavapipe and `STUNT_REQUIRE_GPU=1`, and `coverage-py` runs `cov-py` beside them ([#3269](https://github.com/neilsh/stunt-reel/issues/3269)).
`coverage-report` sums the parts' lcov tracefiles (`mise run cov-merge`), appends a Rust table with a row per crate and a Python table with a row per package to the job summary, and keeps the lcov, XML and JSON files as an artifact ([#860](https://github.com/neilsh/stunt-reel/issues/860)).
It reports absolute figures only: no floor, no outside service, and it is not a required check, since `quality` decides whether the tests pass.
Its instrumented build has a cargo cache key of its own.

## Caches and tools

On a pull request or branch the Cargo cache falls back to the newest previous lockfile through `restore-keys`, so a dependency bump rebuilds a delta instead of the whole workspace (a cold gate run measured 10m40 against 4m19 warm).
On `main` the `quality` lanes restore the exact key only and build cold on a new one, so a saved entry does not carry older lockfiles' artifacts ([#3270](https://github.com/neilsh/stunt-reel/issues/3270)).
`mise run` otherwise installs every tool `mise.toml` declares before its first task, compiling `cargo-llvm-cov` from source and downloading DOSBox inside the gate, so the jobs that use mise set `MISE_AUTO_INSTALL=false` and each installs only the toolchain its tasks use (`rust`, `cargo-deny`, `python`, `uv`, `prek`, and Java with the Kaitai compiler where `test-py` runs).
Corpus- and emulator-dependent tasks stay local.
Actions are pinned to commit SHAs with the release in a trailing comment, and Renovate bumps them ([Dependency updates](toolchain.md#dependency-updates)).

## Docs-only pull requests

A pull request the base classifier reports as docs-only runs less ([ADR 0047](adr/0047-ci-scopes-a-docs-only-pull-request.md)).
The `scope` job runs the base revision's `gate.py scope` over paths and manifests as data (#2656), so editing the classifier cannot change its own classification, and an empty list is not docs-only.
`quality`'s Python lane runs `mise run check-docs` without lavapipe, Rust or the cargo cache, its Rust lanes run no check, and `windows-smoke`, `msrv`, `deny` and `lint-workflows` skip; if `scope` fails, each of those jobs runs.
Pushes to `main` stay full on Ubuntu, so a failure only the full Ubuntu gate catches shows there after the merge; a Windows failure outside the smoke suite waits for a manual `check-windows` run.

## Required checks

A ruleset on `main` requires five checks by display name (`Quality gate (ubuntu)`, `Windows smoke`, `MSRV check`, `Dependency policy` and `PR title`) and blocks force pushes and deletion; repository admins may bypass it to push straight to `main`.
GitHub documents that a job skipped by its own `if:` reports as passing, while a workflow-level `paths:` filter would leave a required check pending, so the scoping lives in job conditions and those display names must not change.
The skip, a failed `scope` and a run cancelled during `scope` each ran on GitHub as ADR 0047 records, and skipped jobs did not block a docs-only pull request.
The manual-only full Windows gate is not a required check.
