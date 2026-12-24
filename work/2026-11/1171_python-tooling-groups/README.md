---
title: "Library code in python/scripts sits outside tach layers and under blanket Ruff ignores"
started: 2026-11-28
issue: 1171
outcome: "Landed in seven PRs (#1266, #1273, #1346, #1407, #1409, #1459 and #1460): the library code in python/scripts moved into stunt_reel's tach groups under ADR 0061, scripts are thin CLIs that import no other script except the bare libraries python_pin, labels and gh_api (checked by tests/test_module_layers.py), and the unused Python palette copy is retired."
---

# Library code in python/scripts sits outside tach layers and under blanket Ruff ignores

How should the library code in `python/scripts/` come under tach's layers, so that the scripts are CLIs over grouped package modules?

The plan is the [issue comment](https://github.com/neilsh/stunt-reel/issues/1171#issuecomment-7237015813), approved with its recommended D1–D8 in [this comment](https://github.com/neilsh/stunt-reel/issues/1171#issuecomment-7245272464); its six PRs are numbered there.

## Hand-off

- PR 1 shipped in two parts: [#1266](https://github.com/neilsh/stunt-reel/pull/1266) narrowed the `python/scripts/**` Ruff ignores to `T20`, and the second part adds [ADR 0061](../../../docs/adr/0061-python-scripts-holds-clis-over-the-packages-tooling-groups.md), ADR 0050's Status line, the `tach.toml` regroup, the planted cases in `tests/test_module_layers.py` and the `docs/architecture-python.md` rewrite.
- PR 2 is done: `build_pairing`, `unlzexe`'s library half, `xref`'s library moved into `stunt_reel`'s RE group and `dbx/` into its own `dbx` group, and `docs/architecture-python.md` now names it as the second capture exception.
- PR 3 is done ([#1407](https://github.com/neilsh/stunt-reel/pull/1407); the branch diff and the formats verifier): `changed_paths` moved out of `gate.py` into `stunt_reel`, which `gate.py` loads by path for `scope` and `all` only; `added_lines` and `formats_docs/` moved whole; `verify_formats_docs.py` now holds the CLI's `main`; the `branch` `[[modules]]` block is in `tach.toml`.
- PR 4 is done ([#1409](https://github.com/neilsh/stunt-reel/pull/1409)): `cli.py` became `stunt_reel/parity_cli.py`, and `parity_probe`'s library half moved to `stunt_reel/parity_probe.py`.
- PR 5 is done ([#1459](https://github.com/neilsh/stunt-reel/pull/1459)): `pr_threads` and `merge_bar` moved into `stunt_reel` under `tooling: github`, with `attribution_failures` and the attribution constants in `stunt_reel/pr_body.py`.
  `tests/test_module_layers.py` gained the script-import and entry-point checks.
  `icount_suite` runs each span as a subprocess of `python/scripts/icount.py` instead of importing it, so `icount_suite` imports no other script and no printing CLI code moved into the package.
- PR 6 is done: `python/stunt_reel/tac/palette.py` and `tests/test_goldens.py` are gone, and the Rust palette table stays pinned to `tests/fixtures/mode13h_palette.json`.
- Nothing is left; [#1460](https://github.com/neilsh/stunt-reel/pull/1460) closes #1171.
