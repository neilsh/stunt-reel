# The local gate runs what a change touches

## Status

accepted 2026-11-06. Designed in the
[scoped-gate plan](../../work/2026-11/scoped-gate/spec.md); narrows the plan of
[ADR 0014](0014-the-gate-is-one-ordered-script.md) per run, keeps the lanes of
[ADR 0016](0016-the-gate-runs-independent-lanes.md). Amended 2026-11-08: the paths count from
`origin/main` when it resolves, else `main` (below). Superseded in part 2026-11-09 by
[ADR 0044](0044-commit-messages-carry-no-gate-line.md): a passing run prints no gate line.
Superseded in part 2026-11-17 by [ADR 0047](0047-ci-scopes-a-docs-only-pull-request.md): CI's
`quality` job runs the docs half, not the full gate, for a docs-only pull request.
Amended 2026-11-28 for [#1050](https://github.com/neilsh/stunt-reel/issues/1050): the Rust tools' configs, `prek.toml` and the parity data join a language half, and the debugger plans and a work folder's data files join docs (below).
Amended 2026-12-22 for [#2824](https://github.com/neilsh/stunt-reel/issues/2824): the `gpu` test binary is skipped when no changed path reaches it ([below](#amendment-2026-12-22-the-gpu-binary-is-skipped-when-no-changed-path-reaches-it)).

## Context

Every commit paid for the whole gate. A warm `mise run check` is `test-py`'s wall time, 39-51 s on
the workstation and 88-100 s beside a cold Rust build, while most commits touch one language or
none: of 483 commits on `main` from 2026-10-01 to 2026-11-06, 144 touched only `*.md` or `*.ksy`,
91 Rust and 90 Python with or without documentation, 32 both languages, 105 some other file.

CI's `quality` job runs the gate on every pull request, so what merges is decided there. The local
gate's job is to catch a failure before the push, for the code the change can break.

## Decision

`mise run check` (`gate.py all`) reads the branch's changed paths and runs only the halves they
need. The paths are `git diff --name-only --no-renames` against `git merge-base HEAD origin/main`
(committed, staged and unstaged), plus the untracked files; both read `-z`. Without an
`origin/main` the base is `main`. A local `main` is often stale, and counting from it charged the
branch with every commit landed since (amended 2026-11-08). Each path takes the first category
whose rule matches:

| order | paths | category |
| --- | --- | --- |
| 1 | `tests/fixtures/**` | other |
| 2 | `crates/**`, `Cargo.toml`, `Cargo.lock`, `deny.toml`, `rustfmt.toml`, `clippy.toml`, `research/parity/measurement/report-fields.md` | rust |
| 3 | `*.py`, `pyproject.toml`, `uv.lock`, `tach.toml`, `prek.toml` | python |
| 4 | `research/parity/{error-examples,expected,readouts}/**` but `*.md` and `*.ksy`; `research/parity/**/*.toml` | python |
| 5 | `*.md`, `*.ksy` | docs |
| 6 | `tools/dosbox-x/plans/**/*.toml`; `work/**/*.{csv,diff,json,patch,png,toml,txt,xz}` but a `Cargo.toml` | docs |
| 7 | anything else | other |

Fixtures come first because both languages' tests read them; `report-fields.md` is rust because
`stunt-score`'s `report_doc.rs` test checks the parity report against it (the field tables moved there from `method.md`, amended 2026-11-09). A rust path runs the Rust half; a
python path the Python half; and every scoped run without the Python half runs the docs half,
`test-py-docs` (`pytest -m docs`: the documentation invariants, the formats catalog, the schema
contract, and the tests that read one schema or plan), since a Rust or Markdown change can break a cited path. A test joins the docs half by
taking the `docs` marker.

Amended 2026-11-28: `rustfmt.toml`, `clippy.toml`, `prek.toml` and rows 4 and 6 were other, so a change to one ran the full gate (`tach.toml` is python since [ADR 0050](0050-the-python-packages-module-layers-are-checked-by-tach.md)).
`rustfmt.toml` and `clippy.toml` configure cargo's format and lint steps, and `prek.toml` is checked by a Python test without the `docs` marker (`tests/test_prek_config.py`).
The parity data is python, not docs, because tests that read it, such as `test_references.py` (`references.toml`) and `test_bench_errors.py` (`error-examples/`), carry no `docs` marker: the docs half would skip them, while `test-py` runs every test.
The test that reads a debugger plan, `test_debug_x_script.py`, carries the `docs` marker.
A work folder's data files are frozen records that no build reads, and the docs half's `test_work_frozen.py` checks their folders; the folder's `.rs`, `.lock`, `.sh` and `Cargo.toml` files stay other, so a repro crate's code is not split across categories.
At `f72028f` (2026-11-28), 872 of the 2,237 tracked paths fell under the pre-#1263 `gate.py`'s other and 125 fall under this one's.

The full gate runs, and says why, on `--full` (`mise run check -- --full`), when `CI` is set to
anything but `false` or `0`, for any path in the other category, when nothing changed, and when
git cannot give the paths (neither `origin/main` nor `main`). `--base REF` counts from another
branch, for a stacked branch. `check-rust` and `check-py` stay whole halves; `check-docs` runs the docs half.

The gate prints its scope and the paths behind each category before the steps, and on PASS the
line the commit body closes with, in the form the commit-msg hook already accepts:
`mise run check passes.` for a full run, or each half as `passes` or `not run`, e.g.
`mise run check-docs passes; check-rust not run; check-py not run.` `check-docs` is not named when
`check-py` ran, since `test-py` runs the same tests.

## Considered Options

- **mise `sources`/`outputs`.** Rejected: it compares file times, which a checkout or a new
  worktree resets; a skipped task exits 0, so the gate would print `ok` for a step that never ran;
  and it ignores the step's environment and tool versions.
- **The gate through prek's file filters** (`types`, `files`, `--from-ref`). Rejected: it gives up
  the gate's lanes, verdict and log, and the test steps do not map onto file patterns.
- **Select tests from the diff** (pytest-testmon, pytest-picked, a hand-kept map). Rejected:
  testmon tracks only the Python a test imports, not the Markdown, `.ksy` and TOML the tests read;
  picked runs only the changed test files; a map goes stale.
- **A build graph** (Pants, Bazel, Nx, moon). Rejected: weak Rust support in most, and a rewrite
  of how the repository builds.
- **Skip the documentation tests on a Rust-only change.** Rejected: a Rust change can break a
  cited path.
- **`mise.toml` as a category of its own.** Rejected: it pins every toolchain and defines every
  step, so a change to it can break either half.

## Consequences

- A scoped local run can miss a failure only CI's full gate sees, such as a Python test that reads
  AGENTS.md after a documentation-only change. CI is the backstop; the cost is a later red check,
  not a broken `main`.
- Commit bodies may close with a scoped gate line; AGENTS.md's Committing step accepts it
  (superseded by [ADR 0044](0044-commit-messages-carry-no-gate-line.md): no gate line).
- `tests/test_gate_plan.py` holds the category table, the forced-full triggers and, until
  ADR 0044, the gate lines,
  and runs `changed_paths` against throwaway repositories.
- The commit hooks (prek, [ADR 0026](0026-commit-hooks-run-the-gates-own-tasks.md)) still check
  staged content; this reads the branch's whole diff, for the gate before a commit or hand-off.
- Measured warm on the workstation on 2026-11-06, with other sessions loading it: a
  documentation-only run took 22-25 s (pytest alone, 14-15 s: worker startup and the formats
  catalog's 4 s tests) and a Rust-only run 21-27 s, both bounded by `test-py-docs`, against 50-66 s
  for the full gate the same day.

## Amendment 2026-12-22: the `gpu` binary is skipped when no changed path reaches it

`test-rust` ran stunt-render's `gpu` test binary whenever the Rust half ran, though a branch that changes nothing the binary is built or run from cannot change its result ([#2824](https://github.com/neilsh/stunt-reel/issues/2824)).
`gate.py all` now decides that apart from the halves (`gpu_needed`).
The binary runs when a changed path is in `gate.py`'s `GPU_INPUTS`, or is in the other category and outside `data/`, and also on `--full`, with `CI` set, with unreadable paths and with no changes.
`GPU_INPUTS` names every crate's `Cargo.toml`, those of crates stunt-render does not depend on included: the binary is built with `--workspace`, and cargo unifies features across the workspace, so such a manifest can change the build and leave `Cargo.lock` as it was.
Otherwise `test-rust` gets `STUNT_GPU_PART=0/1`, so it runs `cargo test --workspace` alone, and the scope lines and the PASS line say the binary did not run.
A `data/`-only branch therefore runs the full gate without the binary.
A change to `python/scripts/gate.py` or `python/scripts/test_rust.py` now runs the Rust half too: both are GPU inputs that the table above sorts as python, so without this no `gpu` test would run for them.
`check-rust`, `test-rust` and CI run the binary as before, and `check-rust-matrix` stays unconditional, since it takes a few seconds warm.

`GPU_INPUTS` is kept by hand, not derived, so a path the table above does not sort runs the tests; `data/` is the one exempt tree of the other category.
`tests/test_gate_plan.py` fails when a crate that stunt-render depends on by path is not listed, when one of those crates gains a build script, or when their `src/` or stunt-render's `tests/gpu/` names an unlisted file through an `include!` macro, `#[path]`, `workspace_root()` or a `..` literal.
It does not see a path put together some other way at run time; CI, which runs the binary for every pull request but a docs-only one, stays the backstop.
