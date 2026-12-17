## Summary

Closes #

Route: built by <model> · <tier label or no tier> · escalated: no · refactor: none

## Why

## Evidence

## Checks

- [ ] `mise run check` passes.
- [ ] A new direct dependency adds its `dependencies.toml` admission entry (the admitting ADR or policy and the job it does) in the same change, its licence is checked (cargo-deny for Rust; the Python bar in ADR 0010 for Python), and `NOTICE.md` is updated where the admission requires one, or this change adds no direct dependency.
- [ ] New format, rendering or render-residual findings are in their `research/` note, or this change has none (AGENTS.md, Directive 4).
- [ ] A change to rendered output shows, under **Evidence**, each film it moves: the capture beside the render before and after, with that film's `mise run parity` line before and after ([Evidence for a rendering PR](https://github.com/neilsh/stunt-reel/blob/main/.agents/skills/improving-render-parity/pr-evidence.md)), or this change moves no pixel.
- [ ] An open-model change shows a still of each changed prop beside a car in `--look modern`, and `mise run open-model-score` totals before and after, or this change touches no open model.
- [ ] A change under `data/open/props/` or to an open-model generator attaches `mise run prop-sheet -- --ids <changed ids>` (each prop beside its original shape) under **Evidence**, or this change maps no prop.
- [ ] An open-model change posts the `mise run open-model-stills` sheets in its project thread, or this change touches no open model.
