# CI scopes a docs-only pull request

## Status

accepted 2026-11-17 for [#659](https://github.com/neilsh/stunt-reel/issues/659), designed in its
[spec](../../work/2026-11/659_ci-scope-by-changed-paths/spec.md). Supersedes in part
[ADR 0038](0038-the-local-gate-runs-what-a-change-touches.md): its Context's "CI's `quality` job
runs the gate on every pull request" no longer holds for a docs-only pull request, which runs the
docs half. ADR 0038's rules for `mise run check` are unchanged, a set `CI` included.
Amended 2026-11-28 for [#1050](https://github.com/neilsh/stunt-reel/issues/1050): `scope` runs on the runner's `python3` with no toolchain install, and also prints `msrv_differs`, by which `msrv` skips while `Cargo.toml`'s `rust-version` and `mise.toml`'s rust pin agree (below).
Amended 2026-12-14: `windows-smoke` runs on pushes to `main` and non-docs pull requests, and the full Windows gate runs only on manual runs ([`docs/quality-gate.md`](../quality-gate.md)).
Amended 2026-12-17 for [#2656](https://github.com/neilsh/stunt-reel/issues/2656): the classifier is loaded from the immutable base revision and handed the changed paths and manifests as data, so a pull request cannot mark itself docs-only by editing the classifier it runs under.
Amended 2026-12-18 for [#2749](https://github.com/neilsh/stunt-reel/issues/2749): no ruleset enforces approval of a change to `ci.yml`; a pull request removing the trusted checkout is an accepted risk (below).

## Context

A pull request that changed only Markdown waited on the same CI as a code change: `quality`
installed lavapipe and the Rust toolchain, restored the cargo cache and ran the full gate, beside
`msrv`, `deny` and `windows-smoke`. The owner's complaint was the wait.

On 2026-11-17 no `include_str!` or `include_bytes!` in `crates/` named a `.md` or `.ksy` file
(the fixture includes are under `tests/fixtures/`, an `other` path), and no `docs`-marked test
called cargo. So a change whose paths are all in ADR 0038's docs category reaches neither the Rust
build, nor `msrv`, nor `deny`.

The `main` ruleset (read through the API on 2026-11-17) requires five checks, matched by display
name: `Quality gate (ubuntu)`, `Windows smoke`, `MSRV check`, `Dependency policy` and `PR title`.
GitHub documents that a job skipped by its own `if:` reports as passing; a workflow that a `paths:`
filter never starts leaves its check pending, which blocks the merge.

## Decision

- **CI asks the gate's classifier.** `gate.py scope [--base REF]`
  ([`gate.py`](../../python/scripts/gate.py)) prints `docs_only=true` when ADR 0038's
  `scope_for`, with `CI` ignored, is not full and its halves are exactly the docs half; it prints
  `docs_only=false` otherwise, also when git cannot give the paths. `ci.yml` holds no path globs
  of its own.
  A second line, `msrv_differs=true` or `msrv_differs=false`, says whether `Cargo.toml`'s `rust-version` and `mise.toml`'s rust pin name different major.minor versions; a manifest it cannot read, or one that names no version, answers `true` (amended 2026-11-28).
- **A `scope` job runs it on pull requests only**
  ([`ci.yml`](../../.github/workflows/ci.yml)), with the runner's `python3`: no `mise-action` and no pinned Python install (amended 2026-11-28).
  Amended 2026-12-17 (#2656): the head checkout first writes the changed paths (diffed from the merge base with `origin/<base>`, NUL-separated) to a file, then a second checkout of `github.event.pull_request.base.sha` into `.trusted-base` supplies the classifier; the base copy runs as `gate.py scope --changed-paths-file … --cargo-toml … --mise-toml …` over the pull request's paths and manifests as data, so a pull request editing `gate.py` or `changed_paths.py` cannot obtain `docs_only=true` for a code change.
  Any checkout, diff or classifier failure fails `scope` or yields `docs_only=false`, which runs the full gate.
  `gate.py` defers its `python_pin.guard` handoff and its `stunt_reel` loads, which use PEP 810 lazy imports, past `scope`, which needs git, the classifier and `tomllib` for the two manifests; `tests/test_python_pin.py` holds `gate.py` to Python 3.12's grammar, the stock `python3` of the `ubuntu-latest` image on 2026-11-28.
  Until 2026-11-28 the job installed mise's pinned Python, because `gate.py` loaded those modules first.
  Each output line must be one of the four, and the output must start with the `docs_only` line and carry the `msrv_differs` line after it, or the job fails.
  `scope` is not a required check.
- **One docs-only skip condition**: `scope` succeeded and said `docs_only=true`.
  A failed `scope` or a skipped one (a push to `main`, a manual run) runs every job as before,
  except that a push to `main` runs `windows-smoke` in place of the full Windows gate
  (amended 2026-12-14).
  `docs_only=false` runs every job but `msrv`, which runs only when `msrv_differs=true` (amended 2026-11-28).
- **`quality` always runs** (`!cancelled()`), under its own name. Under the skip condition its
  steps leave out the lavapipe install, `rust` from the mise install, the cargo cache and
  `mise run check`, and run `mise run check-docs` instead; the empty-diff check, `uv sync`, the
  Java and Kaitai install and the prek built-ins still run.
- **`msrv`, `deny` and `windows-smoke` skip** under the skip condition, by their own `if:`, and
  run otherwise unless the run was cancelled.
  `windows-smoke` also skips manual runs, where the full Windows gate runs (amended 2026-12-14).
  `msrv` also skips when `scope` succeeded and said `msrv_differs=false`, since the gate's Rust half then builds with the declared MSRV's major.minor; a failed or skipped `scope` runs it (amended 2026-11-28).
- **No workflow-level `paths:` or `paths-ignore:`**, and no job `name:` changes: the ruleset
  matches by those names.

## Considered Options

- **A path filter in the workflow** (`dorny/paths-filter` or hand-written globs). Rejected: a
  second path table that drifts from ADR 0038's, and possibly a new action for the
  allowed-actions policy.
- **Split `quality` into Rust, Python and docs jobs behind one aggregate check.** Rejected for
  now: it needs the ruleset's required checks re-pointed, an admin change, and it shortens
  full-gate pull requests rather than the docs-only wait.
  Later adopted for speed, splitting Rust and Python only, with `quality-result` keeping the
  required check's name, so no ruleset change was needed (`docs/quality-gate.md`).

## Consequences

- A docs-only pull request that breaks a test only the full gate catches can merge, and the
  failure shows as a red check on `main`'s push run. ADR 0038's example is a Python test that
  reads `AGENTS.md` without the `docs` marker. The owner accepted this on 2026-11-17.
- `deny` does not run on a docs-only pull request, so a new advisory first shows on the next code
  pull request or push to `main`.
  Pushes to `main` still run every Ubuntu job they ran before, plus `windows-smoke`;
  `workflow_dispatch` runs the full Windows gate in place of `windows-smoke` (amended 2026-12-14).
- A change to `ci.yml` or `mise.toml` is an `other` path, so its pull request runs every
  pull-request job, as before, but `msrv` while the pins agree (amended 2026-11-28).
- While `Cargo.toml`'s `rust-version` and `mise.toml`'s rust pin agree, as `1.100` and `1.100.0` did on 2026-11-28, a pull request does not run the `msrv` job's `cargo +1.100 check --workspace --all-features --locked`.
  The gate's Rust half builds every feature with mise's toolchain instead, and a push to `main` or a manual run still runs the job.
  A pull request that moves either pin apart runs it, since `scope` reads both from the pull request's checkout (amended 2026-12-17: read as data by the base copy, so the pull request's manifests are compared but its classifier never runs).
- A future `include_str!` or `include_bytes!` in `crates/` of a docs-category file outside it (a `.md` or `.ksy` file, a debugger plan or a work folder's data file, amended 2026-11-28)
  would escape the scope, since `classify` would call that path docs. `tests/test_gate_plan.py`
  finds only the reads written as `"../../` and `workspace_root().join("`; such an include would
  need its path in `_RUST_READS`.
- Dropping `rust` from the docs-only install was first checked in one local run (2026-11-17): with
  cargo and rustup off `PATH`, `rust` listed as missing by mise and `MISE_AUTO_INSTALL=false`,
  `mise run check-docs` passed. That run used the system Java and had `CI` unset, which
  `gate.py docs` does not read; the docs-only run on GitHub below used CI's mise Java.
- Seen on GitHub on 2026-11-17, in the pull request that landed this ADR (#667) and three throwaway
  draft pull requests based on its branch (#668 to #670), recorded on #659:
  - a docs-only edit ran `check-docs` and the commit-hook built-ins in `quality` without lavapipe,
    the cargo cache or `mise run check`, so the prek built-ins step starts without mise's `rust` (the runner's own `cargo` was not checked);
    that job took about 34 s, where the full gate on #667 took about 2 min 14 s with a warm cache;
    `msrv`, `deny` and `windows-smoke` were skipped;
  - a `.py` edit started every job;
  - a `scope` made to fail by an edit to `ci.yml` (so a working `scope` would have said `false`:
    the diff was not docs-only) left every other job running and passing; a failed `scope` beside
    a docs-only diff was not run;
  - a run cancelled while `scope` was running ended with all four gated checks `cancelled`, not
    skipped.
- The four gated jobs (`quality`, `msrv`, `deny`, `windows-smoke`) start only after `scope` finishes
  its full-history checkout and classification; `PR title` does not wait.
  Until 2026-11-28 `scope` also installed mise's pinned Python and took 12 s on #667, 19 s on #668 and 22 s on #669.
  Since the 2026-11-28 amendment `scope` installs no toolchain: it took 7 s on the pull request that made that change (#1263), whose `MSRV check` skipped.
- A docs-only pull request to `main` (#675, the one that wrote these lines) showed the skipped
  `MSRV check`, `Dependency policy` and `Windows smoke` not blocking `main`'s ruleset: with
  `Quality gate (ubuntu)` and `PR title` passed, its merge state read `clean` once the Pages
  `build` check, which the ruleset does not require, finished.
- `tests/test_ci_scope.py` pins the skip condition, the job names and the absence of path filters
  in `ci.yml`; `tests/test_gate_plan.py` covers `gate.py scope`.
  Since 2026-11-28 `test_ci_scope.py` also pins `scope`'s two outputs, its `python3` run without mise and the `msrv` skip, and `tests/test_python_pin.py` pins that `scope` skips the guard.
  Since 2026-12-17 (#2656) `test_ci_scope.py` also pins the base-SHA trusted checkout, the base `gate.py` invocation and the data-only inputs, and `test_gate_plan.py` covers the data mode and the policy paths that never classify as docs-only.
  A pull request that edits `.github/workflows/ci.yml` itself can still remove the trusted checkout; no ruleset enforces independent approval of workflow and policy changes, and that gap is an accepted risk (#2656, 2026-12-17).
  `CODEOWNERS` lists those paths and requests the owner's review.
