---
title: "Local-windows unattended runs lose time to worktree bootstrap and untrustworthy gate failures"
started: 2026-12-19
issue: 2701
outcome: "With .venv and target/ pre-built by Orca and no Low label, one fresh local-windows worktree passed `mise run check -- --full` 11/11 in 370 s (7 GPU tests skipped); see journal.md."
---

# Local-windows unattended runs lose time to worktree bootstrap and untrustworthy gate failures

## Handoff

#2831 (merged in #2871) made the reap tests pass in an Orca checkout and named the integrity label when `mise run init`'s `uv sync` fails.
#2832 (done) ran the Windows verification: see [journal.md](journal.md).
Left for the owner: the primary checkout's `.venv` has no `python.exe`, so `mise run doctor` fails there until `mise run init` rebuilds it.
