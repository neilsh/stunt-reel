---
title: "Local-windows unattended runs lose time to worktree bootstrap and untrustworthy gate failures"
started: 2026-12-19
issue: 2701
outcome: ""
---

# Local-windows unattended runs lose time to worktree bootstrap and untrustworthy gate failures

## Handoff

#2831 (this PR) makes the reap tests pass in an Orca checkout and names the integrity label when `mise run init`'s `uv sync` fails.
#2832 follows it with the owner repair and the Windows verification on local-windows.
