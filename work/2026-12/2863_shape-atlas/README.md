---
title: "Browse each shape's game original, open-model versions and notes in one place"
started: 2026-12-22
issue: 2863
outcome: ""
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

For PR 2:

- Lanes are `Run` values in [`shape_atlas.py`](../../../python/scripts/shape_atlas.py), each keyed by its slug, packs and manifest hashes; a ref lane adds the commit SHA.
- `parity_pipeline.run_command` runs with the checkout as its working directory and `_views` takes `binary_path()`, so a ref lane needs its own working directory and binary.
