---
title: "Browse each shape's game original, open-model versions and notes in one place"
started: 2026-12-22
issue: 2863
outcome: "mise run shape-atlas draws each stock shape's game original, open models, film frames and notes on one local page, with --ref and --pr lanes for other commits"
---

# Browse each shape's game original, open-model versions and notes in one place

Can one local page per stock shape show its game original, its open models and what we know about it, without a new viewer?
The approved plan is [`plan.md`](plan.md): PR 1 draws the current state, PR 2 adds `--ref` and `--pr` version lanes.
How to run the atlas is in [Browse shapes in the shape atlas](../../../docs/howto/browse-shapes-in-the-shape-atlas.md).

## Handoff

PR 1 is built on branch `build/2863-shape-atlas`: `mise run shape-atlas` and `stuntreel shape-views --hash-only`.

Where it differs from the plan:

- `--packs` sets both the current lane's order and which packs get a lane; with no `--packs`, a default pack with no table is skipped, as `shape-views` skips it.
- A `no open model` lane shows no picture, since `shape-views --open-models` would draw the game shape there.
- `index.html` keeps a row for every shape generated into the same `--out`, so a later run on a few ids does not empty it.
- The script also takes `--no-build`, `--archive`, `--sidata` and `--data-root`.
- The index's family column is the prop row's `class`, the family `prop-sheet` labels a prop with.
- The audit section's heading says a verdict may predate the current model: `findings.csv` is a dated record.
- A film frame that fails to render is a note on the page and exit 1; the plan names only missing inputs as notes.
- The film frames of an id with no `props/` row are still drawn, captioned with the current lane's `box` or `no open model`.

PR 2 is built on branch `build/2863-atlas-lanes`: `--ref REF ..` and `--pr N ..`, with the commits built by [`worktree_version.py`](../../../python/stunt_reel/worktree_version.py).

Where it differs from the plan:

- A commit's lane is keyed by its SHA and the game shape's hash, not by `--hash-only` hashes from its own binary, so a commit older than PR 1, which has no such flag, can be drawn back to #2860.
- A commit adds one lane, its current open model; the pack lanes and film frames stay the current tree's.
- A commit with no `data/open/features.toml` is refused: its binary would search the parent folders and draw the primary checkout's models.
- The worktrees are never removed by the atlas, and `mise run reap` does not remove them.
