---
title: "Restructure docs and research by subject, with headroom"
started: 2026-12-01
issue: 1511
outcome: "docs and research restructured by subject, with research/parity/ subfolders, research/render-perf/ and the SOD VM notes re-cut (#1526, #1527)"
---

# Restructure docs and research by subject, with headroom

**Question.** The 2026-11-30 distillation (#1433, #1441 to #1456) trimmed each over-budget note until it fitted.
Eight of its 17 files landed at 86% of their budget or more, and four files were over again within a day.
How should `docs/` and `research/` change so that notes keep room for new findings and each subject has one home?

**Decisions** (Neil, 2026-12-01):

- Agents and site readers count equally; the folder moves wait for a window with no render threads open, and every moved note gets a site redirect.
- The six render-speed `lavapipe-*` notes move to a new `research/render-perf/` folder with its own routing row.
- The SOD VM re-cut rewrites the code comments that cite a section number as `file#heading` links, extending the link check to code comments if it does not cover them.
- Distil to about three quarters of the budget; `pr-lint` notes, never fails, a branch that grows an over-budget file.
- Separate threads by area.

**Handoff.** The items, in order; each PR says `Part of #1511`:

1. Headroom, routine unblock, two `doc-health` kinds, the `pr-lint` budget note, and the 32 long summaries: one PR.
2. One home for the actor shadow: `playone-exe/actor-shadow.md` from `sod-vm-frame.md` § 9.1, and `parity/hero-shadow.md` distilled to our residual.
3. Lighting from `terrain-shade.md` § 4 to § 4.3 and § 8 to `playone-exe/light.md`.
4. "Watch it lit and fogged" from `docs/howto/render-a-film.md` to its own how-to.
5. The DOSBox-X notes: `capture.md` § 4's page-timing findings to a subject note, then `capture.md`, `capture-speed.md` and `dosbox-x-legacy.md` merged into one.
6. `metric-bench.md` § 2.3 and `batch-vault-films.md` § 7 each to its own note.
7. Later: `research/parity/` subfolders with `research/render-perf/`, then the SOD VM re-cut.
