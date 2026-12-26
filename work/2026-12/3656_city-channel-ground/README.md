---
title: "Open models: two strips beside the city channel draw as grey ground, not water"
started: 2026-12-26
issue: 3656
outcome: "PLAYONE.EXE draws patch 131 (0x060E) as grey ground, so no model was at fault; island_mosaic.py switched to default to --player so both panels use the same anchor table."
---

# Open models: two strips beside the city channel draw as grey ground, not water

## Handoff

No open-model recipe is at fault: `island_mosaic.py`'s `game` panel used `FreeFlight/SIDATA/ANCHORPT.DAT`, which marks anchors `51`, `68` and `71` as `-32768` sentinels and drops leaf `0x060E` (patch `131`), whereas `PLAYONE.EXE` (and `ours` via `--force-open-models`) keeps `y = 0` and draws `0x060E`.
The pinned `LOCATION.FLM` capture shows that ground ([journal](journal.md#2026-12-26-the-pinned-captures-show-patch-131)).

`python/scripts/island_mosaic.py` now defaults to `--player <data root>/playone-dist/PLAYONE.EXE` (matching `open_compare.py` and `open_model_stills.py`), with `--sidata` kept as an explicit override.
Left open: the parity pipeline still reads FreeFlight's `SIDATA`; with `--player` every reference film stays inside the noise floor, and the INTRO, LAND and BOMB per-pixel difference is untraced (`research/formats/auxiliary/anchorpt.md` § 4.2).
