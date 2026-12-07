---
title: "Combine the PLAYONE island layout with open models"
started: 2026-12-07
issue: 1928
outcome: ""
---

# Combine the PLAYONE island layout with open models

Plan: [`plan.md`](plan.md).

## Handoff

The plan waits on #1920 for step 5 (D1 and D6 decided 2026-12-07); step 1 (inventory) and step 3 (census) can start before #1920 lands.

Step 1 (2026-12-07, code read, not run): beside shape geometry, a render takes sprite cels, the smoke cels `0x1F11`-`0x1F14`, explosion cels and `SMOKE.BIN` (shape `0x3A80`) from the `.ALL` or `RES` tree.
Palette, sky and fonts do not come from it.
`--look modern` draws smoke and explosions procedurally but finds them through the shapes' sprite records, so it still needs `SMOKE.BIN` and the explosion shapes.
So step 5 must supply those shapes or their sprite tables, and every other sprite's cel images, whichever look is used; the classic look also needs the smoke and explosion cels.
Step 3: [`census.md`](census.md).
Step 4 note: the lift is `+ground_y_offset * scale_factor` (what the decoder adds to y), not the plan's `−ground_y_offset >> scale_index`; with that sign about 86 of the 91 measurable `props.toml` rows equal extent plus lift within 0.05 m.

Step 4 (2026-12-07): [`data/open/shapes.csv`](../../../data/open/shapes.csv), 2,341 stock ids (1,504 tree ids and 837 film ids).
Columns: `min_*`/`max_*` the decoded box in the shape's own axes without the lift, `lift`, `family` (shape catalog), `category` (near scenery ids only), and three contact counts.
Boxes are blank for the 14 `OP_TAP` hills (their decoded corners are anchors, not a box) and 12 shapes with no vertices.
Categories: a name-prefix pass over the SODParse names, then a picture check of the 180 unsure ids (81 changed); counts are flat piece 156, building 137, hill 69, tree 67, bridge 66, sign and small prop 56, water and dock 30, tower and mast 18, fence and wall 17, town block 16, stadium and stand 12, vehicle 11 (the carrier decks among them), tunnel 5.
Contacts, for the owner's ask about films that need an exact box: `films_scenery_solid` and `films_scenery_box_only` count community films whose actors touch the shape's solids or only enter its box (a hole, as TRAINTNL's tunnel), from the 2026-12-06 `map-contacts` survey (321 and 512 shapes); `films_actor_inside` counts films where another actor's box corner or centre lies inside this actor shape's box, sampled every 2 ticks, which riders and attached parts dominate, so it is an upper bound.
A test holds each `props.toml` box to its row's extent plus lift within 0.21 m.
