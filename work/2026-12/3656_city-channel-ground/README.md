---
title: "Open models: two strips beside the city channel draw as grey ground, not water"
started: 2026-12-26
issue: 3656
outcome: "Live PLAYONE.EXE draws patch 131 (0x060E) at LOCATION.FLM tick 3776; island_mosaic.py switched to default to --player so both panels use the same anchor table."
---

# Open models: two strips beside the city channel draw as grey ground, not water

## Handoff

No open-model recipe is at fault: `island_mosaic.py`'s `game` panel used `FreeFlight/SIDATA/ANCHORPT.DAT`, which marks anchors `51`, `68` and `71` as `-32768` sentinels and drops leaf `0x060E` (patch `131`), whereas `PLAYONE.EXE` (and `ours` via `--force-open-models`) keeps `y = 0` and draws `0x060E`.
Live `PLAYONE.EXE` in `dosbox-automation` confirms patch `131` draws at `LOCATION.FLM` tick `3776` ([journal](journal.md#2026-12-26-patch-131-draws-in-playoneexe-and-island-mosaic-used-freeflights-anchors)).

`python/scripts/island_mosaic.py` now defaults to `--player <data root>/playone-dist/PLAYONE.EXE` (matching `open_compare.py` and `open_model_stills.py`), with `--sidata` kept as an explicit override.
The remaining unmeasured item (outside #3656, needing the pinned `captures` archive) is rescoring `CTRY`, `INTRO` and `LOCATION` with patch `131` drawn via `--player` (`research/formats/auxiliary/anchorpt.md` § 3.2).
