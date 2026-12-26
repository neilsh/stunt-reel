---
title: "Open models still draw through the frozen stunt-core generators"
started: 2026-12-24
issue: 3260
outcome: "Done: every family draws through a stunt-gen recipe; open_model_gen keeps the wireframe floor, letter names and runway glyphs."
---

# Open models still draw through the frozen stunt-core generators

How do we delete the frozen generators in `stunt-core` without changing what the open-model island draws?

[plan.md](plan.md): four slices that change nothing in the default pack order, one that needs Neil's answer on Kenney split rows, then one redraw per family.
Its five slices landed on 2026-12-24.
[plan-family-redraws.md](plan-family-redraws.md): the redraws, 23 families and a last clean-up, #3446 to #3469, with every live row in exactly one of them.

Landed: #3469 removed what only the generators used; the people stay in `open_model_person.rs`.
