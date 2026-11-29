---
title: "Instruction counts of PR 1291 against its parent"
started: 2026-11-29
issue: 1288
outcome: "PR 1291 cut outside-allocator instructions 23.65% (LOCATION 3680..=3709), 6.16% (INTRO 2500..=2529) and 6.85% (INTRO 1350..=1379); stores matched"
---

# Instruction counts of PR 1291 against its parent

`mise run icount-suite` on release builds of `b557c8e` (baseline) and `cc2b41a` (PR 1291's squash commit), 3 repeats each, in a 4-vCPU cloud container.
Each span's change is 397x to 2788x its baseline repeat range; the `*-summary.md` files list the top function differences.
