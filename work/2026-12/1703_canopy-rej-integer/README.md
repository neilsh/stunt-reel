---
title: "BALLOON 749: the canopy's grey end walls fail our facing gate and hide under its top"
started: 2026-12-03
issue: 1703
outcome: "Ruled out: REJ's own rounding does not pass the canopy's end-wall face; PLAYONE passes it from registers its vector program floors (replayed exactly, live trace). The fix, a per-draw integer replay, is #1707."
---

# BALLOON 749: the canopy's grey end walls fail our facing gate and hide under its top

`PLAYONE` passes the right end wall's face (flag 150) because the canopy's registers are the floors of its vector program under the 5.4× lens, which an integer replay reproduces exactly; `REJ`'s own rounding of our points does not flip it ([journal](journal.md)).
No renderer change here.
Next: [#1707](https://github.com/neilsh/stunt-reel/issues/1707), replaying the program in integers per draw, then the wall's paint order over the top faces.
