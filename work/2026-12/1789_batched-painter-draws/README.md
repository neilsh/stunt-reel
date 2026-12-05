---
title: "perf(render): batch the per-actor list-order painter's draws"
started: 2026-12-05
issue: 1789
outcome: "A painted actor's depth is one draw and its buffers bind once (INTRO 1350..=1649 depth-only draws about 70,000 to about 2,500); stores byte-identical; loop median -4.5% over 20 rounds, not resolved from the spread."
---

# perf(render): batch the per-actor list-order painter's draws
