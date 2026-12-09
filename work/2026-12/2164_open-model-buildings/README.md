---
title: "Draw generator-copied buildings with CC0 open models"
started: 2026-12-09
issue: 2164
outcome: ""
---

# Draw generator-copied buildings with CC0 open models

Plan and Neil's decisions (D1, D2) are on the issue.

## Survey

367 prop rows draw a building-family generator (`building:*`, `lot:*`, `town_block:*`, `hangar:*`, `tower:control`, `flat:footprint:*`, `church`, `barn:*`) across every `data/open/props/` file; 167 have a Kenney City Kit or Modular Buildings model inside the 1.5x stretch guard (the issue's 277 and 135 counted only `buildings.toml`, `buildings-lots.toml` and `actors-building.toml`).
A picture check of every original (shape-views, front and top) shows most of those fits are not single buildings:

- city lot tiles 0x0666-0x06FF and 0x0372-0x046D: a lawn or yard with one to four small buildings on part of it;
- town blocks 0x02C7-0x02E6 and sparse blocks 0x0669-0x066F: 36 m blocks of many buildings;
- towers 0x0610-0x0639: a thin tower on a 36 m plaza;
- compounds 0x05A0, 0x071E-0x0720 and long low rows 0x04BD, 0x04C5;
- not buildings at all: ground slabs under 1 m tall, the roof pieces 0x0378-0x0386, tilted slabs 0x07C8-0x07EC, gravestones and booths 0x3F2C-0x3F4C, tents, the teepee, stadiums 0x4008 and 0x4079, stalls and signs.

## PRs

1. **A**: the 33 standalone buildings (mostly the 0x40xx actor buildings) take the Kenney model of their kind that fits their box: Suburban for houses, Commercial for shops and offices, Industrial for sheds and works.
2. **B** (D1): composites for the multi-building props above, Kenney buildings laid out inside each box, and Building Kit pieces where no whole model fits.
3. **C** (D2): form-specific models from the CC0 packs Neil listed, fetched on his laptop to branch `claude/2164-asset-staging`: hangars, control towers, the silos 0x03DD and 0x03DE, civic tower 0x401E, stilt house 0x4044, mural wall 0x401B, 0x0515, 0x05C5.

Churches and landmarks keep their generators; the non-building rows stay as they are.

## Handoff

Film frames: `stuntreel FILM --game <patched> --player <kit PLAYONE.EXE>` draws the game shapes on the kit island, and the film alone (no `.ALL`) draws open models, so the two renders pair game against ours.
PONCA.FLM (siarchive OldPLAY) creates 17 of A's 33 ids.
