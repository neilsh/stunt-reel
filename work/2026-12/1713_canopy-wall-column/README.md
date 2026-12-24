---
title: "BALLOON 749: canopy end wall misses its edge-on column 226 (coverage, not order)"
started: 2026-12-08
issue: 1713
outcome: "coverage from the vertices: PLAYONE's registers put the wall's top corners in column 226, ours in 225; fix filed as #2005"
---

# BALLOON 749: canopy end wall misses its edge-on column 226 (coverage, not order)

Measured why the canopy's right end wall misses column 226 at `balloon` 749: [journal](journal.md). The fix, vertices on the replayed integer registers, is #2005.
