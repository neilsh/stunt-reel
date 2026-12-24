---
title: "Count the capture's whole 0xD0 sky fill strip as sky, whatever the horizon's roll"
started: 2026-11-22
issue: 893
outcome: "Abandoned: closed as not planned on 2026-11-22 by the owner, who kept #844's roll-dependent rule (#894); #958 found that PLAYONE's sky drawer computes no horizon row, so the edge-line rule was not built."
---

# Count the capture's whole 0xD0 sky fill strip as sky, whatever the horizon's roll

## Handoff

2026-11-22: the sky drawer paints the `0xD0` fill from edge 14 to the view's bottom row, so no drawer row bounds the strip ([journal](journal.md#2026-11-22-where-the-sky-drawer-stops-the-0xd0-fill-read-statically)).
The issue's edge-line rule is not built: the next session should first decide, with the issue's author, whether a rule bounded by the first non-208 pixel can pass the adoption bar given that finding, before moving the band-edge projection into `stunt-core`.
