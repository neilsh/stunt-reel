---
title: "feat(render): draw SMOKE.BIN smoke as particles in the modern look"
started: 2026-12-05
issue: 1749
outcome: ""
---

# feat(render): draw SMOKE.BIN smoke as particles in the modern look

The [Tentative plan](https://github.com/neilsh/stunt-reel/issues/1749#issuecomment-7428738224) on the issue is the plan; the [journal](journal.md) records the run.

## Handoff

`--smoke cels|particles|billboards` is built, `cels` the default.
Left: Neil picks the default from the clips in `/mnt/project-files/1749-smoke/` (recommendation: `billboards`), and the finishing PR sets it in `crates/stunt-cli/src/config/mod.rs` and `render-the-modern-look.md` and writes `outcome`.
