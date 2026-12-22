# Mise tasks plan

Base `fdc0abd`.
The owner chose "Plan with a few renames" on 2026-12-22 from the [proposal](https://claude.ai/artifact/WBYn5qwhx36SQcL63TJtpD).
The counts here are of `mise.toml` at `054f780`; no commit up to the base changed it.

## Requirements

- Every task that stays keeps its behaviour: the same command, dependencies and environment.
- `reap` keeps its name and gets no alias: `.claude/settings.json` denies `mise run reap *--force*` by name.
- An old flag spelling keeps working. An old task name keeps working as a mise `alias`, or as a hidden wrapper where the task became a subcommand, because an alias cannot carry one. PR 1 removes two names outright.
- A new or renamed task is `family:name`, or one word that is clear alone. Existing hyphen names otherwise stay.
- Frozen `work/` records, ADRs and issue bodies are not edited.
- `test`, `lint` and `fmt` keep naming their parts: a `test:*` pattern would also run hidden tasks.

## What the trials showed

Throwaway copies on Linux, mise 2026.12.11.

- **Split plus template**: `mise tasks ls --hidden --json` gave the same 161 tasks apart from the source fields and the order of `doc`'s environment variables. In the full Python suite 31 tests in 13 files failed, each of which passes on the base; the failures come from reading tasks out of `mise.toml` directly.
- **Name quiz**: 40 requests written from descriptions with the names hidden, answered by Haiku agents. [`quiz/`](quiz/prompt.md) has the prompt, names and answers. Names only, three runs each: 88 of 120 with today's names, 92 of 120 with a full `family:name` scheme. With descriptions, one run each: 40 of 40 and 38 of 40. An answer counts only when it is a listed name. Seven of the full scheme's misses without descriptions, and one of its two with them, chose the right task but gave it a name that is not listed, such as `worktree:seed` for `seed`; counting those as right gives 99 of 120 and 39 of 40. Agents that see descriptions, as `mise run help` prints them, gain nothing from the full scheme here, so it was not adopted.
- **CI time**: the split saves at most about 10 s a job, judged from two logs. It is not a reason for the split.

## PR 1: hide and drop (light)

- Add `hide = true` to the 12 tasks that mainly serve CI, hooks or other tasks: `check-rust-matrix`, `check-wasm`, `check-windows-smoke`, `check-work-frozen`, `commit-msg-check`, `pre-commit`, `cov-rust-part`, `cov-merge`, `cov-summary`, `site-sbom`, `site-checksums`, `player-release`. A hidden task still runs by name.
- Remove two tasks and keep their scripts and tests: `project-sync` (its workflow runs the script by path) and `flight-sets` (written for the landed #1830). Their usage lines then give the command without the task:
  - `mise exec -- uv run python python/scripts/project_sync.py --repo neilsh/stunt-reel --owner neilsh --project 1 <issue>...`, whose three flags the task supplied.
  - `mise exec -- uv run python python/scripts/flight_sets.py`, also in `docs/architecture-python.md`. It builds the release binary, so its usage says to set `CARGO_HOME` as the task did, or cargo builds a second copy of each dependency (ADR 0030).

`shape-measure-box` and `palette-swatch` stay, although the proposal listed them as retirement candidates: #2712 and #2713 added them on purpose.

## PRs 2 to 5: merge tools

Each PR adds one script with subcommands that call the existing modules' code, moves the tests' entry points, updates every live caller, and leaves each old name as a hidden wrapper running the new script with its subcommand.
A subcommand takes the flags its old task took.
The old scripts stay as modules, because some are run by path: `python/stunt_reel/batch_stages.py` runs `make_all.py`, and `icount_suite.py` runs `icount.py`.

| PR | New task | Subcommands (from) | Fewer listed |
|---|---|---|---|
| 2 (medium) | `film:archive` | `make` (`make-all`), `pad` (`pad-all`), `superset` (`superset-all`), `stub-sounds` (`stub-sound-samples`) | 3 |
| 3 (medium) | `exe:scene` | `ground`, `patches`, `walk` (`scene-*`), `polygons` (`gvpoly-stream`) | 3 |
| 4 (medium) | `shape:tables` | `created` (`films-create`), `far` (`far-shapes`), `island` (`island-shapes`) | 2 |
| 5 (medium) | `labels`, `capture:pin`, and `icount --suite` | `audit`, `sync`; `digest`, `swap`; the three standard spans | 3 |

- `film:archive` and `exe:scene` depend on `ensure` and set `CARGO_HOME`, since at least one subcommand of each builds Rust.
- `shape-catalog` stays out of PR 4: it builds Rust and writes to the data root, while the other three write committed tables.
- `icount --suite` adds `icount-suite`'s `--baseline`, `--new` and `--jobs`, keeps the flags both tools take (`--out`, `--repeats`, `--data-root`), and refuses `icount`'s other flags, such as `--variant`, `--span`, `--film` and `--all`.
- `labels` is one clear word, so it takes no family. Its script needs another file name, such as `label_tool.py`: `python/scripts/labels.py` is the label catalogue.
- `capture_run.py` prints `mise run {task}` with the name `make_all.py` passes it (`task="make-all"`). PR 2 changes that string, which no text scan for `mise run make-all` finds.

With PR 1, 161 tasks become 148 without counting wrappers, and the visible list drops from 158 to 133.

## PR 6: split the file (medium)

- Move the tasks to `mise-tasks/<area>.toml`, 13 files: `gate`, `test`, `session`, `worktree`, `work`, `docs`, `site`, `parity`, `perf`, `capture`, `film`, `exe`, `model`, plus `old-names.toml` for the hidden wrappers. The area of each task is the `file_and_tag` column of `names.csv` beside this plan; the merged tasks go to `film` (`film:archive`), `exe` (`exe:scene`), `model` (`shape:tables`), `work` (`labels`) and `capture` (`capture:pin`). Mise finds the folder without configuration; its files hold tables named `[name]`, with no `tasks.` prefix.
- Compare the tasks before and after in two ways, and put both results in the PR: `mise tasks ls --hidden --json` without its source fields, and the parsed TOML tables, old `[tasks]` against the union of the new files. The JSON omits `run_windows`, which the two SessionStart hook tasks use.
- In a worktree nested in the primary checkout, mise also lists the primary's tasks. Run mise with `MISE_CEILING_PATHS` set to the checkout's parent, in the comparison and the loader.
- Add a loader in `python/stunt_reel/` that returns the tasks from `mise tasks ls --hidden --json`, cached for the test session, and move `task_help.py` and the 13 test files to it. `mise run help` drops `--file`, which reads a single TOML file; its tests pass the tasks in directly. It turns the JSON's `env` list into a dict and a one-item `run` list into a string, which the tests index today. It runs mise with the checkout trusted, and reports a missing mise by name.
- Add `mise-tasks/` to `GPU_INPUTS` in `gate.py` and to the path filter in `pages.yml`. The gate already classifies the new files as `other`, which runs everything.
- Comments above a task move with it.
- Correct the places that say the tasks live in `mise.toml`: the Project Setup row of `AGENTS.md` (5 bytes under its limit), `docs/harness-setup.md`, `docs/quality-gate.md`, `docs/windows-acl.md`, `prek.toml`, the `tests/test_prek_config.py` docstring, and the docstring and comments of `gate.py`. Search live files for `mise.toml` for others.

## PR 7: consistent flags (medium)

The new spelling is added, the old one stays as an argparse alias, and `--help` and live docs show only the new one.

| Now | Becomes | Where |
|---|---|---|
| `--film` takes a `references.toml` name in `frame`, a path elsewhere | Either form | `frame`, `play`, `ab`, `icount`, `debug-x`, `film:archive make`, `capture-ref`, `capture-video` |
| `--flm PATH` | `--film PATH` | `frame` |
| `--only` for films | `--films` | `batch-parity`, `community-parity`, `film-sweep`, `open-model-stills` |
| `--only` for shape ids | `--ids` | `bake-sand3d`, `bake-people` |
| `--out-dir`, `--output` | `--out` | `blind-sheet`, `film-sweep`, `open-compare`, `open-model-stills`; `film:archive` `pad`, `superset` and `stub-sounds`, which keep `-o` |
| `--game-root` | `--game` | `play`, `capture-ref`, `capture-video`, `film:archive make` |
| `--force` | `--rerun` | `bake-sand3d`, `batch-parity` (which keeps its stage list) |
| `--force` | `--allow-busy` | `ab`, `modern-bench` |
| `--apply` | `--yes` | `labels sync` |
| `--check` (pack size only) | `--check-size` | `letter-glbs` |

- A shared argparse type resolves `--film`. In `frame` a name keeps the capture panel and a path has none, as `--flm` does today; `--open-models` still needs a path. Elsewhere a name means that reference film's `.FLM`. A value that is neither exits 2 and lists the names.
- In `ab` and `icount` a name also picks that film's default `--all`. Today `--all` defaults to LOCATION's archive whatever the film is.
- `composite-video --film` keeps taking a name only, since it needs the film's reference capture. A path exits 2 and says so.
- `--game` wins over `--game-root` because the `stuntreel` subcommands and `superset-all` already use it. The proposal had this the other way round.
- `bake-people` forwards its arguments to `tools/bake-people/pose_people.py`, which reads `--only` from `argv` by hand, so that file accepts both spellings.
- `letter-glbs --only` takes characters, neither films nor ids, so it stays. So do `sound-catalogue --only` and the `--force` of `reap`, `dosbox-x-build` and `parity-probe`.
- Argparse accepts unique prefixes, so check that no new flag makes an abbreviation used in the repository ambiguous.

## PR 8: tags, template and descriptions (medium)

- Give each task one tag equal to its file's name, and a test that they match. Drop the `[group]` prefix. `mise run help` groups by tag and keeps `--group` and `--hidden`.
- Set `min_version` to 2026.11.2, which tags need.
- Add the `rust-build` template (`depends = ["ensure"]` and `CARGO_HOME`) in `mise.toml`, and use it for each task that has both settings. Compare the resolved task list as in PR 6.
- Cut each description to one sentence. Usage goes to the script's `--help`, checked to hold it before it is cut. `docs/tasks.md` keeps only what neither says.
- Write clearer descriptions for the five tasks missed in all three runs under both lists of names: `icount`, `parity`, `parity-bench`, `commit-msg-check`, `bake-sand3d`. Repeat the quiz with descriptions from [`quiz/`](quiz/requests.md) (`answers.csv` holds the right task for each). Map the answers of merged tasks to their new names, and replace the request for `commit-msg-check`, which is hidden by then. The target is no wrong answer.

## PR 9: renames and the reference check (medium)

| Today | Becomes | Quiz, names only: today, then new |
|---|---|---|
| `scene-compare` | `render:variants` | 0 of 3, 3 of 3 |
| `film-sweep` | `open-model:film-sweep` | 0 of 3, 3 of 3 |
| `typeset-flip` | `sets:flip-bytes` | 0 of 3, 2 of 3 |

The other two misleading names, `make-all` and `films-create`, are already gone by then, merged in PRs 2 and 4.

- **Reference check**: a script with `--check` and a fixing mode, and a test that runs the check. It fails when a live file runs `mise run <name>` and the name is an alias, a hidden wrapper or no task, and the fixing mode rewrites aliases and wrappers. It takes the names from the task files, so it needs no map of its own. `work/`, `docs/adr/` and an allow list of dated mentions are skipped.
- **It has findings today**: `python/scripts/modern_bench.py:138` names `build-release`, which is not a task.
- **Bare names** in backticks or quotes are listed for review, never rewritten: `lint-secrets` is also a CI job, `pre-commit` a hook file, `capture-video` a value in saved data and `film-catalogue` a `stuntreel` command.
- **ADR**: the naming rule, tags by file, and aliases that stay. It notes which part of #1773 it replaces.

## Windows

Before PR 6 merges, `mise --version` and `mise tasks ls` on a split checkout are run on Legion (`env:local-only`).
If the split files do not load there, PR 6 stops and the owner is asked.

## Order

PR 1 first, then PRs 2 to 5 in any order, one at a time because each edits `mise.toml`.
Then 6, 7, 8 and 9 in order.
The owner can stop after any PR.
