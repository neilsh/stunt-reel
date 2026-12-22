---
title: "Open models: 68 road and rail vehicles draw the wrong vehicle or look"
started: 2026-12-21
issue: 2523
outcome: ""
---

# Open models: 68 road and rail vehicles draw the wrong vehicle or look

## Hand-off

PR #2893 holds the 41 road rows (PR B); the other 27 ids of the issue are outside it.
The history and Neil's directions are in [journal.md](journal.md).

`final24-blind-grades.csv` is the last saved blind grade and predates the current designs.
A later round, not saved here, flagged `0x4136`, `0x4158`, `0x3E4F` and `0x4131`; their corrections are in the recipes but not yet rendered or graded.
Neil's directions from that round: `0x4134` is a black limo (this supersedes the postal truck), `0x4136` carries a generic postal emblem, `0x4137` is plain.

Remaining, in order:

1. Render the 41 rows, grade them blind and fix what the grade finds.
2. Run `open-model-stills` and the budget gate, and record the results.
3. Rewrite the PR body with the final grades and evidence, then get the review.
