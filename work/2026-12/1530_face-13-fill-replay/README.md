---
title: "Replay PLAYONE's fill for BOMB face 13 from the traced corners"
started: 2026-12-01
issue: 1530
outcome: "BOMB ordinal 13's darker corners at 1585 and 1904 are our screen corners: some sit a row below PLAYONE's traced ones, and the walk fed PLAYONE's corners and levels gives the capture (84 of the 92 pixels it covers at 1904, the rest another colour group); refitted through the walk, 1 of the 25 of #1498's 28 outlier vertices the walk draws passes as a level difference (1.64 levels), 16 are poor fits or unsupported; the corner cause is #1532"
---

# Replay PLAYONE's fill for BOMB face 13 from the traced corners

Part of [#1498](https://github.com/neilsh/stunt-reel/issues/1498), whose own folder ([`1498_vertex-level-offsets`](../1498_vertex-level-offsets/README.md)) is frozen; it carries out #1498's plan, Steps 1 to 3.
The finding is in [`aircraft-shading.md`](../../../research/parity/aircraft/aircraft-shading.md) section 1, Ruled out and open questions 1 and 3; the measurements are in [`journal.md`](journal.md), their raw output in `raw/`.

[`walk.py`](walk.py) ports `stunt_core::sod::gouraud::walk_value` and adds the span table's coverage; run alone it checks itself against `gouraud_tests.rs`'s cases.
The renders are under `build/scratch/1530/` (not committed), made at `main` `1f885c4` on lavapipe with [`switches/DBG_CORNER.diff`](switches/DBG_CORNER.diff) applied, which holds #1497's [`DBG_FACE_ID.diff`](../1497_post-walk-mismatches/switches/DBG_FACE_ID.diff) and the corner switch (never committed):

- `mise run frame -- --film bomb --ticks <1584..1612, 1900..1914, 2848..2888> --software-only --var DBG_VWEIGHT=base,face`, then `--var DBG_CORNER=0x,0y,1x,1y,2x,2y,3x,3y`, each store moved to `base`, `face` and `c<k><x|y>`;
- for the refit, the same at #1434's ten frames per film into `fit/<film>/`, with corners 0 to 5 and the column's high byte (`DBG_CORNER=<k>h`).

`DBG_CORNER=<k><x|y|h>` makes every walked polygon draw its corner `k`'s screen column's low byte, row or column's high byte, as the walk sees it (`playone_pixel`), and 255 where the polygon has no corner `k`.
[`corners.py`](corners.py) reads face 13's corners per tick ([`raw/corners.txt`](raw/corners.txt)); [`align.py`](align.py) lines them up with #1518's traced ones ([`raw/align.txt`](raw/align.txt)); [`replay.py`](replay.py) runs gate 2 and the replay against the capture ([`raw/replay.txt`](raw/replay.txt)); [`wfit.py`](wfit.py) refits #1498's outlier faces through the walk ([`raw/wfit.txt`](raw/wfit.txt)), and [`classes.py`](classes.py) classes their outlier vertices ([`raw/classes.txt`](raw/classes.txt)).
Each runs as `mise exec -- uv run python <script>` from this folder: `corners.py ../../../build/scratch/1530 <data root>/captures/vault-bomb/frames`, `replay.py` the same, `wfit.py ../../../build/scratch/1530/fit <data root>/captures ../1498_vertex-level-offsets/raw/outliers.txt`.

Handoff: why our corners sit up to a row low is [#1532](https://github.com/neilsh/stunt-reel/issues/1532).
