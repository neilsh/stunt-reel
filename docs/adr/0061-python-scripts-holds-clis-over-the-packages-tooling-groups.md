# python/scripts holds CLIs over the package's tooling groups

## Status

accepted 2026-11-28, on the owner's approval of the [#1171 plan](https://github.com/neilsh/stunt-reel/issues/1171#issuecomment-7237015813) with its recommended answers to decisions D1–D8 ([comment](https://github.com/neilsh/stunt-reel/issues/1171#issuecomment-7245272464)), after [ADR 0058](0058-stunt-reel-is-repo-internal-tooling-that-may-take-dev-dependencies.md) let the package take dev-group dependencies.
Amends [ADR 0050](0050-the-python-packages-module-layers-are-checked-by-tach.md): its stack of layers stays, its tooling group becomes several groups, its shared rule and the package root's layer change, and it gains a rule for `python/scripts/`.

## Context

ADR 0050 sorted `python/stunt_reel/` into four groups and left `python/scripts/` as tach's `<root>` module, which may import anything and which tach does not look inside.
`python/scripts/` holds 88 Python files and 21,810 lines against the package's 83 and 24,095 (`git ls-files` at acceptance), and part of it is library code: scripts with no `main()`, the `dbx/` and `formats_docs/` subpackages, and scripts that other scripts import ([#1051](https://github.com/neilsh/stunt-reel/issues/1051), recounted in the #1171 plan).
None of that is layer-checked.

ADR 0050's shared group had also become a place for modules with no group of their own: `flm_walk`, `gvpoly_stream`, `kaitai`, `pr_body` and `scene_tree` had no importer in the package, and only `worktree_ensure` imported `uv`.
ADR 0050 put the package root in capture because its `__init__` imported `tac`; it now imports nothing.
ADR 0050's member table has drifted from [`tach.toml`](../../tach.toml).

## Decision

### The groups

[`tach.toml`](../../tach.toml) is the one statement of which module is in which group; this record states the groups and their rules, not their members.
The stack stays `scripts > tooling > parity > capture > shared`, with `layers_explicit_depends_on` and shared as the `utility` layer, as ADR 0050 set it.

| Group | Layer | Holds | May use beyond shared |
|---|---|---|---|
| shared | shared | the package root and helpers with no domain of their own | nothing |
| capture | capture | the capture harness | capture |
| parity | parity | the parity loop | parity, capture |
| docs | tooling | frontmatter, work folders, research notes, anchors, links, the research site | the modules it names |
| branch | tooling | the paths and lines a branch changes against its base | the modules it names |
| formats | tooling | verifying the format schemas and their docs | the modules it names |
| github | tooling | pull-request bodies, review threads and the merge bar | the modules it names |
| worktree | tooling | worktree provisioning, seeding, cleaning, review and reaping, and the uv it runs | the modules it names |
| re | tooling | reverse engineering the game's executables | the modules it names |
| `cloud_assets` | tooling | the game archives cloud sessions fetch | `references` (capture) |
| `dbx` | tooling | breakpoint plans on DOSBox-X's debugger link | the re modules it names, `game_builds` and `tac` (capture) |
| scripts | scripts | `python/scripts/` | anything |

Each tooling group is its own `[[modules]]` block, whose `depends_on` names every module outside shared that the group uses, inside the group or outside it.
A group appears in `tach.toml` once it has a member; the branch group and `dbx` join as their code moves in.

- **Shared** holds a module that imports nothing outside shared and serves no single group's domain.
  A domain-free helper stays shared even when one group alone imports it today (`process_tree`, `scratch`), so the next group to need it does not have to move it back.
- **The package root is shared.**
  Its `__init__` imports nothing, and a module added to the package without a group is checked as shared, the strictest group, until it joins one.
- **A capture exception is scoped to the module that needs it.**
  A tooling module that needs a capture module gets its own `[[modules]]` block naming it, so the rest of its group cannot reach capture: `cloud_assets` names `references`, because the captures archive is pinned to each reference's capture digest, which only `references` computes, and `dbx` names `game_builds` and `tac`, because it boots a game build in the emulator through `tac`.

### python/scripts holds CLIs

- **A script is a CLI.**
  Every file in `python/scripts/` defines `main()` or has a `__main__` guard, and `python/scripts/` has no subpackages.
- **No script imports another, except three bare-interpreter libraries.**
  Code that two scripts share lives in the package, under a group.
  The exceptions stay beside the scripts that import them because those scripts run before the package is importable:
  - `python_pin`: `gate.py` and `worktree_init.py` import it before their interpreter guard runs, so it must sit in their own folder and parse on interpreters older than 3.15.
    `gate.py` runs under a bare `python` or `python3` with no `PYTHONPATH` (`mise.toml`'s gate tasks and the scope job in `.github/workflows/ci.yml`).
    `worktree_init.py` runs under a bare `python` in `mise.toml`'s `init`, `ensure` and `seed` tasks, which set `PYTHONPATH` to `python/`; the scripts' own folder is where it finds `python_pin`.
  - `labels` and `gh_api`: `project-sync.yml` runs `project_sync.py` under the runner's `python3` from a sparse checkout of those three files, with no toolchain.
- **A script that is both a CLI and a library splits.**
  The library half moves to `stunt_reel.<same name>` and joins a group; the CLI half (argument parsing, `print`, `main`) stays in the script, as `game_builds`, `icount` and `cloud_assets` already do.
  A script with no CLI moves whole, and its file is deleted.
- **A bare-`python` script reaches the package by path.**
  `gate.py` loads a standard-library `stunt_reel` module with `_load_stunt_reel`, as it loads `process_tree` and `uv` ([ADR 0014](0014-the-gate-is-one-ordered-script.md)), rather than importing the package.
- **A test enforces the scripts rule.**
  tach sees all of `python/scripts/` as one `<root>` module and cannot check it, so [`tests/test_module_layers.py`](../../tests/test_module_layers.py) walks each script's full syntax tree, function-local and `TYPE_CHECKING` imports included, once the library code has moved.

## Considered Options

- **A tach layer for each tooling group.** Rejected: tach's layers are one stack, so peer groups would need an order that means nothing, and a group's `depends_on` already says what a place in the stack would.
- **Moving `labels` and `gh_api` into the package.** Rejected: `project-sync.yml` would need the package in its sparse checkout and a `PYTHONPATH`, and pull-request CI never runs that workflow, so a mistake would surface only on `main`.
- **Moving a CLI-and-library script whole, leaving a three-line wrapper.** Rejected: argparse and `print` would move into the package and need a `T20` ignore there.
- **Sorting shared strictly by in-package importer.** Rejected: `process_tree` would move to parity and `scratch` to formats, and the next group to need either would move it back.
- **Importing the package from `gate.py` after the guard.** Deferred: it would drop `_load_stunt_reel` and `_KEPT`, its mirror of `git_env`'s variable scopes, a gate change that needs its own issue.
- **An amendments section in ADR 0050.** Rejected on the owner's decision D6 in the #1171 plan, which chose a new record plus a line in ADR 0050's Status, as ADR 0058 amends ADR 0010, over an in-place section as ADR 0015 has.

## Consequences

- ADR 0050's member table no longer holds; `tach.toml` does, and its group rules read as this record amends them.
- A module added to the package is checked as shared until it joins a group, and `test_every_package_module_is_in_a_group` fails until it does.
- `tests/test_module_layers.py` plants an import that crosses between two tooling groups, and one from a tooling group into parity, and each fails `tach check`.
- Library code moves into the package in steps, each its own pull request under #1171; until the last lands, `python/scripts/` still holds some of it.
- More of the package needs dev-group dependencies, extending ADR 0058's Consequences: once moved, `build_pairing`, `xref` and `dbx.watch` import `iced_x86`, the library half of `parity_probe` imports numpy and PIL, and `formats_docs.fixtures` imports `kaitaistruct` when it compiles a schema.
  With `tac.stream`, `video_check` and `bench/`, which import numpy already, a bare install of the wheel cannot import them.
  This was read from the code, not run.
