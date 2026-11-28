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
- Next: PRs 2, 3 and 4 in any order (RE libraries; the branch diff and the formats verifier; the parity scripts' shared code), then PR 5 (the PR-review libraries and the script-import test), and PR 6 (retiring `tac/palette.py`) independently.
  Each new group's `[[modules]]` block (branch, `dbx`) is added by the PR that moves its first member.
  PR 2 also rewrites `docs/architecture-python.md`'s "only `cloud_assets` names a capture module", which `dbx`'s block makes false.
