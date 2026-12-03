---
title: "Give shape decals and their bases exact plane depth so a decal ties only its own base"
started: 2026-12-03
issue: 1712
outcome: "Not adopted: plane depth for shape decal ties fixes intro's fuselage dots in the parity look but loses traintnl's top-wing decal there (the painter's list order decides both), and changes nothing seen side by side in the modern look; recorded in render-model.md Ruled out. The parity leak waits on #1736."
---

# Give shape decals and their bases exact plane depth so a decal ties only its own base

## Handoff

Nothing of this is in the code; PR #1721 is closed unmerged.
The parity look's fuselage leak (#1689) waits on #1736, a painter of actor shapes inside their true-depth footprint.
