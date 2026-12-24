---
title: "Draw generator-copied buildings with CC0 open models"
started: 2026-12-09
issue: 2164
outcome: "33 standalone buildings (#2202), 5 form-specific (#2204) and 182 lots, towers and blocks as Kenney composites (#2206) draw open models; hangars, control towers and 4 other forms left for #2207"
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

1. **A** (#2202, merged): the 33 standalone buildings (mostly the 0x40xx actor buildings) take the Kenney model of their kind that fits their box: Suburban for houses, Commercial for shops and offices, Industrial for sheds and works.
2. **C** (#2204): form-specific models from Neil's list, fetched on his laptop to branch `claude/2164-asset-staging`: the stilt house 0x4044 (Elbolilloduro Stilt Shed, stilts shortened), silos 0x03DD and 0x03DE and water tower 0x407E (Kenney Industrial), barn 0x4084 (Poly Pizza, CC-BY).
   The rest of the list failed the 1.5x guard or read as the wrong kind; the PR body lists why.
3. **B** (D1): a `split = true` mapping row keeps a prop's generator mesh but draws each building mass in it (`stunt_core::world::building_masses`) as the best-fitting of its `models`, a wide mass cut into up to `lots` x `lots` lots; 182 lot tiles, towers, town blocks and city tiles.
   Town blocks take Kenney's low-detail models, one per mass (`lots = 1`): they tile the city, and detailed models there raised PONCA's world from 16.8 M to 232 M vertices (19.6 M as committed).

Hangars, control towers, the civic tower 0x401E, the mural wall 0x401B, 0x0515 and 0x03E3 still draw their generators: no model in reach fit them, and the Building Kit piece composites D1 named for such forms were not built; #2207 follows up.
Churches and landmarks keep their generators (the standing stone 0x407C keeps its Nature Kit model); non-building rows, sparse town blocks (whose generator draws trees) and pads and fields keep their generators.

## Handoff

Film frames: `stuntreel FILM --game <patched> --player <kit PLAYONE.EXE>` draws the game shapes on the kit island, and the film alone (no `.ALL`) draws open models, so the two renders pair game against ours.
PONCA.FLM (siarchive OldPLAY) creates 17 of A's 33 ids.
