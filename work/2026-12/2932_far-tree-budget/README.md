---
title: "Far versions get a bigger triangle budget than the near shapes they replace"
started: 2026-12-23
issue: 2932
outcome: "PR 3207 budgets far versions by their own placements; ten far trees and 0x0568 build with fewer triangles"
---

# Far versions get a bigger triangle budget than the near shapes they replace

The far trees have no `near` placement, so their triangle budget kept the 200 floor, and some drew more triangles than the near shapes they replace.
The fix counts a far version's own `placed` placements in `far-shapes.csv` (see [budget.md](../../../docs/open-models/budget.md)).

Before and after, on `origin/main` at `f9e52bf`:

![Far trees before and after](images/sz3-backstab-far-trees-before-after.png)

![Changed shapes before and after](images/sheet-far-shapes-before-after.png)

The owner approved the pictures in the project thread on 2026-12-23.

## Left to do

- GPU frame time is not measured; see the issue's plan for the check to run on the RTX 4070 laptop.
