---
title: "Modern look: draw the distant town better than OP_BLOCK squares"
started: 2026-12-04
issue: 1738
outcome: "adopted: the modern look draws the scenery at 8 times PLAYONE's level of detail (--scenery-detail), so bomb's far town shows its houses; a gate mostly missing from the film's archive keeps its stand-in; Mode 13h and diagnostic unchanged"
---

# Modern look: draw the distant town better than OP_BLOCK squares

In the modern look each positive `SP_1NODE` split distance is multiplied by `--scenery-detail`, 8 by default, except as below, so a far town draws its houses' own models rather than `OP_BLOCK` stand-ins.
A gate keeps `PLAYONE`'s split distance when more of the shapes directly behind it are missing from the film's archive than placed, as `BOMB`'s lighthouse does.
The rule is `scaled_split` and `place_props` in `world/scenery/mod.rs`; the prototype, the fallback rule and the pictures are in the [journal](journal.md).
