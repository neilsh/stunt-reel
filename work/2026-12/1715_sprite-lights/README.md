---
title: "Modern look: explosions light nearby geometry (dynamic point light)"
started: 2026-12-03
issue: 1715
outcome: "adopted: in the modern look up to 8 OP_ANIMATE sprites a frame whose cels have fiery texels light nearby geometry as point lights (gain 1.5 of each cel's emissive share, reach 4 sides, colour from its texels); Mode 13h and diagnostic unchanged"
---

# Modern look: explosions light nearby geometry (dynamic point light)

In the modern look up to 8 `OP_ANIMATE` sprites a frame whose cels have fiery texels are each a point light at the sprite's centre: its strength `SPRITE_LIGHT_GAIN` (1.5) times the cel's emissive share, its colour the cel's fiery texels' mean at unit luma, reaching `SPRITE_LIGHT_REACH` (4) times the sprite's side, added past the sun's cap (`sprite_light.rs`, `sprite_light` in `mode13h.wgsl`).
Neil approved the plan's recommended answer to each open decision on 2026-12-03 (always on, the cel's own colour, past the cap); the gain is tuned on the pictures in the [journal](journal.md).
