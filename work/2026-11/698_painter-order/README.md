---
title: "research: prototype a 320x200 software painter on CTRY and score it against the capture"
started: 2026-11-19
issue: 698
outcome: "Closed by #728 (Fixes #698): a draw-order painter measured on CTRY loses to the depth buffer on score and on visual inspection, the owner decided on 2026-11-20 that this answers #698, and no painter was adopted."
---

# research: prototype a 320x200 software painter on CTRY and score it against the capture

Draft PR #728 records two GPU painter variants in [`painter-order.md`](../../../research/parity/drawing/painter-order.md) and the comparison sheets in [`journal.md`](journal.md).
Open: a crop at each tie issue's own frames, a byte-identity check of two painter runs' planes, and whether this answers #698 (an owner's call).
