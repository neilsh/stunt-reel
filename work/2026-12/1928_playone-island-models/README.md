---
title: "Combine the PLAYONE island layout with stand-in models"
started: 2026-12-07
issue: 1928
outcome: ""
---

# Combine the PLAYONE island layout with stand-in models

Plan: [`plan.md`](plan.md).

## Handoff

The plan waits on #1920 for step 5 (D1 and D6 decided 2026-12-07); step 1 (inventory) and step 3 (census) can start before #1920 lands.

Step 1 (2026-12-07, code read, not run): beside shape geometry, a render takes sprite cels, the smoke cels `0x1F11`-`0x1F14`, explosion cels and `SMOKE.BIN` (shape `0x3A80`) from the `.ALL` or `RES` tree.
Palette, sky and fonts do not come from it.
`--look modern` draws smoke and explosions procedurally but finds them through the shapes' sprite records, so it still needs `SMOKE.BIN` and the explosion shapes.
So step 5 must supply those shapes or their sprite tables, and every other sprite's cel images, whichever look is used; the classic look also needs the smoke and explosion cels.
Step 3: [`census.md`](census.md).
Step 4 note: the lift is `+ground_y_offset * scale_factor` (what the decoder adds to y), not the plan's `−ground_y_offset >> scale_index`; with that sign 86 of the 91 measurable `props.toml` rows equal extent plus lift within 0.05 m.
