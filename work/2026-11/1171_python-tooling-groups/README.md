---
title: "Library code in python/scripts sits outside tach layers and under blanket Ruff ignores"
started: 2026-11-28
issue: 1171
outcome: ""
---

# Library code in python/scripts sits outside tach layers and under blanket Ruff ignores

How should the library code in `python/scripts/` come under tach's layers, so that the scripts are CLIs over grouped package modules?

The plan is the [issue comment](https://github.com/neilsh/stunt-reel/issues/1171#issuecomment-7237015813), approved with its recommended D1–D8 in [this comment](https://github.com/neilsh/stunt-reel/issues/1171#issuecomment-7245272464); its six PRs are numbered there.

## Hand-off

- PR 1 shipped in two parts: [#1266](https://github.com/neilsh/stunt-reel/pull/1266) narrowed the `python/scripts/**` Ruff ignores to `T20`, and the second part adds [ADR 0061](../../../docs/adr/0061-python-scripts-holds-clis-over-the-packages-tooling-groups.md), ADR 0050's Status line, the `tach.toml` regroup, the planted cases in `tests/test_module_layers.py` and the `docs/architecture-python.md` rewrite.
- PR 2 is done: `build_pairing`, `unlzexe`'s library half, `xref`'s library moved into `stunt_reel`'s RE group and `dbx/` into its own `dbx` group, and `docs/architecture-python.md` now names it as the second capture exception.
- PR 3 is done (the branch diff and the formats verifier): `changed_paths` moved out of `gate.py` into `stunt_reel`, which `gate.py` loads by path for `scope` and `all` only; `added_lines` and `formats_docs/` moved whole; `verify_formats_docs.py` now holds the CLI's `main`; the `branch` `[[modules]]` block is in `tach.toml`.
- Next: PR 4 (the parity scripts' shared code), then PR 5 (the PR-review libraries and the script-import test), and PR 6 (retiring `tac/palette.py`) independently.
