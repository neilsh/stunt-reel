---
title: "fix(render): TRAINTNL draws a dotted row on the horizon that the game does not"
started: 2026-12-31
issue: 3764
outcome: "Fixed: scenery props replay PLAYONE's 16-bit REJ in the Mode 13h look, so the far town the game rejects on TRAINTNL is no longer drawn."
---

# fix(render): TRAINTNL draws a dotted row on the horizon that the game does not

World-prop `REJ` gates are replayed on `PLAYONE`'s integer registers; see the [journal](journal.md).
