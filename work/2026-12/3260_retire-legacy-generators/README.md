---
title: "Open models still draw through the frozen stunt-core generators"
started: 2026-12-24
issue: 3260
outcome: ""
---

# Open models still draw through the frozen stunt-core generators

How do we delete the frozen generators in `stunt-core` without changing what the open-model island draws?

[plan.md](plan.md): four slices that change nothing in the default pack order, one that needs Neil's answer on Kenney split rows, then one redraw per family.
Its five slices landed on 2026-12-24.
[plan-family-redraws.md](plan-family-redraws.md): the redraws, 23 families and a last clean-up, #3446 to #3469, with every live row in exactly one of them.

Handoff: each issue names its slice and what blocks it; a family's sample rows wait for Neil's go.
