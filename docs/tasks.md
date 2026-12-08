# Task map

A quick map of the `mise` tasks a developer runs most, mostly one row each; `mise run help` lists the tasks by group (`-- --hidden` adds the hidden ones; `mise tasks` lists them flat), and the gate script, its step list, the pre-commit hook, its lanes and CI are in [quality gate](quality-gate.md).
For setup and project layout see the [development guide](development.md).

| Task | Runs |
| --- | --- |
| `check` / `check-rust` / `check-py` / `check-docs` | `gate.py` over the steps the branch touches (`check`; `-- --full` for every step) or one half (format, lint, module layers, strict typing, rustdoc, both test suites, the no-default-features matrix, the wasm32 check), one line per step, log in `target/check.log` |
| `pre-commit` | what the committed pre-commit hook runs: `prek run --quiet --config prek.toml` over the staged content, printing only the hooks that fail ([ADR 0026](adr/0026-commit-hooks-run-the-gates-own-tasks.md)). A fast subset, not the gate |
| `check-work-frozen` | [check_work_frozen.py](../python/scripts/check_work_frozen.py): a staged file added to a frozen work folder (its README has an `outcome` at the merge base of `HEAD` and the gate's base, `HEAD` when no base resolves), or a staged change to that README's `outcome` line ([work/README.md, Lifecycle](../work/README.md#lifecycle)); edits to existing files pass; a pre-commit hook on every commit. `-- --branch` checks the branch since the gate's base instead, which `tests/test_work_frozen.py` runs in the gate |
| `test-py-docs` | every test module marked `docs` (`pytest -m docs`: the documentation invariants, the formats catalog, the schema contract); the docs half of the gate, run by `check-docs` and by a scoped `check` without the Python half |
| `test-docs` | `tests/test_doc_invariants.py` alone: anchors, Markdown links, cited paths, links into dated records only where [`work/README.md`](../work/README.md#links) allows; a pre-commit hook on every commit |
| `claim-words` | [claim_words.py](../python/scripts/claim_words.py): each line the branch adds under an [AGENTS.md rule 5](../AGENTS.md#committing) path that holds one of that rule's over-broad words as a whole word, with the line and its nearest evidentiary tier tag; advisory, exits 0 whatever it finds, so each hit is a line to narrow or justify (`mise run claim-words -- [<base>]`) |
| `check-windows` | the full gate used by the Windows job on `main`: `gate.py all --full`, so every Rust and Python step (format, lint, module layers, typecheck, rustdoc, both test suites in parallel, the no-default-features matrix and the wasm32 check), with the Kaitai compiler and prek required; GPU tests skip without a driver |
| `check-windows-smoke` | the Windows-only slice of the pytest suite, every module marked `windows` (junctions, reparse points, the pytest basetemp workaround, the target seed's build locks, and tach's module layers), used by the pull-request Windows job; `tests/test_windows_marker.py` fails a module that checks the platform without the marker
| `fmt-check` / `fmt` | `cargo fmt` and `ruff format` check/apply |
| `fix` | every automatic fix the gate's lint and format steps can apply: `ruff check --fix`, `ruff format`, `cargo fmt`. The gate names it when `lint-py`, `fmt-check-py` or `fmt-check-rust` fails; it changes nothing on a clean tree |
| `lint` | `cargo clippy -- -D warnings` and `ruff check .` |
| `check-layers` | `uv run tach check`: the module layers of `python/stunt_reel/` and the scripts above them, as [`tach.toml`](../tach.toml) states them ([ADR 0050](adr/0050-the-python-packages-module-layers-are-checked-by-tach.md)); a step of `check-py` |
| `typecheck` | `uv run mypy` (strict), once with `--platform win32` and once with `--platform linux` |
| `doc` | rustdoc with `RUSTDOCFLAGS=-D warnings` |
| `check-rust-matrix` | `stunt-core` without the `serde`/`bytemuck` features |
| `check-wasm` | `stunt-plane-wasm` builds for `wasm32-unknown-unknown` |
| `test` | `cargo test --workspace --all-features`, with stunt-render's `gpu` binary run as parallel processes ([`test_rust.py`](../python/scripts/test_rust.py)), and `uv run pytest` |
| `fmt-rust`, `fmt-py`, `fmt-check-rust`, `fmt-check-py`, `lint-rust`, `lint-py`, `test-rust`, `test-py` | single-language halves of the tasks above. Arguments after `--` reach the tool, so `mise run test-py -- tests/test_target_seed.py` runs one file; `test-rust` with arguments runs one `cargo test --all-features` with them, skipping `gpu` unless they name `--test gpu` |
| `cov-rust` | `cargo llvm-cov` test coverage (line and region) of the whole Rust workspace, GPU tests included; prints a summary and writes `target/coverage/lcov.info`; not part of `check`; the local whole run |
| `cov-rust-part` | one part of the sharded run the CI `coverage` job does on main: `STUNT_GPU_PART=0/n` the workspace tests, `k/n` the `k`-th deal of the `gpu` tests; writes `target/coverage/lcov-part-<k>.info` |
| `cov-merge` | sums the `lcov-part-*.info` files into `target/coverage/lcov.info` (the CI `coverage-report` job) |
| `cov-py` | `pytest` with coverage.py over `python/stunt_reel` and `python/scripts` (lines and branches, subprocesses included, [`[tool.coverage]`](../pyproject.toml)); prints a term-missing report and writes `target/coverage/coverage.xml` and `coverage.json`; no fail-under; run by part 0/2 of the CI `coverage` job on main |
| `cov-summary` | the Rust table (a row per crate) and the Python table (a row per package) from the files `cov-rust` (or `cov-merge`) and `cov-py` wrote, as Markdown (the CI `coverage-report` job's summary) |
| `deny` | `cargo deny check` — advisories, license allow-list, wildcard bans, and registry sources |
| `fuzz` | [fuzz_run.py](../python/scripts/fuzz_run.py): each `cargo-fuzz` target in [`fuzz/`](../fuzz/Cargo.toml) on a stunt-core byte parser for `--seconds` (default 60) each, its corpus seeded from `tests/fixtures/` under `target/fuzz/`, with debug assertions on; exits 1 naming the targets that crashed, their inputs in `target/fuzz/artifacts/<target>/`. Needs nightly and `cargo-fuzz` ([Nightly for fuzzing](toolchain.md#nightly-for-fuzzing)); not part of `check` or CI, where `stunt-core`'s fixed-seed `*_fuzz.rs` tests stand in (`mise run fuzz -- [--seconds 60] [--targets set,font]`) |
| `capture-digest` | a capture's `sha256` as `references.toml` pins it, and the entry that would promote it (`mise run capture-digest -- vault-ctry`) |
| `capture-compare` | two frame captures of one film compared page by page, paired by exact `film_tick`, or by render tick with `--pair render`: identical pages, median and p90 differing pixels, equal palettes (`mise run capture-compare -- A B`) |
| `capture-ref` | the film's frame capture, `<data root>/captures/<film>/frames`, replaced by swap once a capture succeeds, except that a default run exits 2 before launching when the stored capture hashes to the film's `references.toml` pin and names `--out <data root>/bench/<film>/recapture`; `--replace` overrides that, and a capture matching no pin is replaced as before; `--out` writes elsewhere and replaces nothing (`--max-frames` defaults to 2,000) |
| `stub-sound-samples` | write a copy of a `.ALL` with every sound sample stubbed, as captures play it, and print both hashes (`mise run stub-sound-samples -- IN.ALL -o OUT.ALL [--sound-ids-from OWN.ALL]`) |
| `verify-corpus` | `.ksy` catalog check against `corpus/` |
| `test-corpus` | the Rust tests that read the game files, which `test-rust` skips |
| `play` | play a film in `PLAYONE.EXE` on dosbox-automation |
| `frame` | render a list of film ticks in one process and write each beside its reference capture frame ([Render a film](howto/render-a-film.md#render-chosen-ticks-beside-their-capture)) |
| `shape-diff` | list the shapes whose geometry hash or decode failure changes with a `DBG_*` switch, and draw only those ([Inspect a shape](howto/inspect-a-shape.md#find-the-shapes-a-switch-changes)) |
| `shape-catalog` | every stock shape's name, polygon kinds, colour families and screen coverage in the ten vault films, written to `<data root>/catalog/shapes/` ([Catalog the stock shapes](howto/catalog-the-stock-shapes.md)) |
| `map-contacts` | which island placements each film touches, passes near or frames, and its ground runs, written to `<data root>/catalog/map-contacts/` |
| `parity-residue` | differing index-plane pixels between two render-store trees of `<film>_current` stores, film by film: ticks compared and differing, mean differing pixels per tick, the largest and its tick, and with `--ticks` the count at each named tick under the film that holds it, a tick no store holds going to stderr instead (`mise run parity-residue -- <render root A> <render root B> [--films f1,f2] [--ticks t1,t2]`) |
| `parity-probe`, `verify-docs`, `unlzexe`, `pair-builds`, `re-tool`, `flm-events`, `typeset-flip`, `adversarial` | analysis and diagnostic scripts |

The quality gate page also holds [the GPU tests' hang rationale](quality-gate.md#gpu-tests), [the Windows `PermissionError` investigation](quality-gate.md#a-permissionerror-on-windows) with its ruled-out causes, and [the `stunt-core` spec, fuzz and props test kinds](quality-gate.md#stunt-core-test-kinds).
The toolchain page holds [the shared tool cache and target seeding](toolchain.md#shared-tool-cache), [running a tool outside a task](toolchain.md#running-individual-commands), [the Python dependency bar](toolchain.md#python-dependencies), and [Renovate with the pin, floor and target conventions](toolchain.md#dependency-updates).
