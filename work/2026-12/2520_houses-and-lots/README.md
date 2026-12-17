---
title: "Open models: 72 houses and lots draw the wrong house or look"
started: 2026-12-17
issue: 2520
outcome: "75 new house and lot rows on the building recipe (79 graded ids: 75 ok, 4 waived), lawn and plaza ground features, 54 sand3d rows deleted"
---

# Open models: 72 houses and lots draw the wrong house or look

The plan is the cluster plan on [#2520](https://github.com/neilsh/stunt-reel/issues/2520#issuecomment-7817633000), approved by Neil on 2026-12-17 (C1-C3 as recommended).

## Handoff

- All of #2520 lands in PR 2759: the checklist ids after C1, the 11 C2 lots (one is `0x0725`) and `0x0372`.
- S1 drops the hospital sign from `house`; none of the four existing `house` rows' seeds drew it, so their meshes are unchanged by S1.
- `lawn` and `plaza` (`recipes/building/ground.rs`) run last in the design, after the other features, so the chequer roof and rising features never land on the ground slab.
  This departs from the plan's "before the rising features".
- The lawn is one grass colour, matched on rendered frames to the terrain beside it (Neil, 2026-12-17).
- Wedge-roofed lots use `low_block` in the `industrial` style, since `lean_to` draws a small shed on a pale pad.
- `house.toml` keeps `0x0676` (#2521) and the eight lot ground pieces moved to #2345.
