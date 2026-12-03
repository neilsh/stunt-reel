---
title: "BALLOON 749: replay a shape's vector program in integers to pass the canopy's end-wall face"
started: 2026-12-03
issue: 1707
outcome: "Adopted: an actor's REJ gates take the verdict of its register program replayed in integers per draw; the canopy's right end wall draws 44 of the capture's 110 wall pixels at 749 (was 0), mean SSIM 0.9640 to 0.9641. Its paint over the top faces' edge column (list order inside 0x7F08, an ADR 0056 extension) is left to a follow-up."
---

# BALLOON 749: replay a shape's vector program in integers to pass the canopy's end-wall face

The decode records each shape's register program, and each actor draw replays it in 16-bit integers with that draw's matrix, shift and origin to decide its `REJ` gates, as `PLAYONE` does ([journal](journal.md)).
The canopy's right end wall now passes its gate; the switch that kept the float test is [`switches/DBG_REJ_REPLAY.diff`](switches/DBG_REJ_REPLAY.diff).
Next: the wall's second column, which `PLAYONE` paints over the top faces in list order ([#1713](https://github.com/neilsh/stunt-reel/issues/1713)).
