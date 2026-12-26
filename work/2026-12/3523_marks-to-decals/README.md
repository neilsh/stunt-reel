---
title: "Most stunt-gen recipes still build their marks as raised slabs"
started: 2026-12-25
issue: 3523
outcome: "Every raised face the tool lists was read, on one to three rows of each recipe and kind and matched by colour on the rest; four marks the batches had missed are flat (#3579), and the ones a record leaves raised stay so. The overlap list is empty."
---

# Most stunt-gen recipes still build their marks as raised slabs

Which marks on the `stunt-gen` models still stand off their surface, and what each should be.
The rule is in [the recipe guide](../../../docs/howto/write-a-stunt-gen-recipe.md#a-decal-or-a-raised-part), and the plan is a comment on #3523.

Each sizing batch adds one file, `marks-<batch>.md`, so that parallel batches do not meet:

| Kind | Piece | Verdict |
|---|---|---|
| the row's kind | what lies on what | painted, raised (and why) or cut |

Every recipe of a batch gets a line, also one with no candidate.
Only the last check, #3579, fills in `outcome`: no file can be added after that.
