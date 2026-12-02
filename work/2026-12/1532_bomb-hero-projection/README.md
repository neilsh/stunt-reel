---
title: "Find why BOMB's hero corners project a row below PLAYONE's"
started: 2026-12-02
issue: 1532
outcome: "the camera, not the placement: PLAYONE builds its view from 12-bit angle words (low 4 bits cleared) and we from 16-bit ones, which on BOMB's hero is nearly all the row bias (mean +0.30 to +0.02 rows) (ours 0.05 to 0.45 rows low, mean 0.30, on all 34 hull registers with a vertex of ours over 37 traced frames); placement, attitude, eye and the 16-bit registers each move a row less than 0.1 either way and decide face 13's corners, which PLAYONE puts within 0.02 of a row boundary; the fix is #1553"
---

# Find why BOMB's hero corners project a row below PLAYONE's

Parent [#1532](https://github.com/neilsh/stunt-reel/issues/1532): BOMB's hero aircraft (`0x7F0E`) face-13 corners project a row below `PLAYONE`'s in our render ([#1530](../1530_face-13-fill-replay/README.md)).
Two sub-issues share this folder: [#1537](https://github.com/neilsh/stunt-reel/issues/1537) traces `PLAYONE`'s side, [#1538](https://github.com/neilsh/stunt-reel/issues/1538) measures ours against it and splits the difference into projection, 16-bit pipeline, camera and placement.
The measurements are in [`journal.md`](journal.md).

## PLAYONE's side (#1537)

The plan is [`tools/dosbox-x/plans/bomb-hero-projection.toml`](../../../tools/dosbox-x/plans/bomb-hero-projection.toml), run with `mise run debug-x -- --plan <plan> --film <dir>/BOMB.FLM --build patch3`, where `<dir>` holds `BOMB.FLM` beside the pinned `captures/vault-bomb/archives/BOMB.ALL`, once per window with the arm and stop ticks moved (1540/1640, 1840/1950, 2810/2900).
In a cloud session run `mise run dosbox-x-build` first; each window took about 4 to 6 minutes there.
The runs are `<plan name>-patch3-*.jsonl` under `<data root>/debug/BOMB/`; [`trace.py`](trace.py) summarises one into `raw/trace-<window>.txt`, named for the window's capture tick (1585, 1904, 2850).

## Handoff to #1538

Each `raw/` summary holds, per hero frame: the eye `DS:0x2A68` (16.16, from the frame's `0x1D49` hit, whose tick it names), the slot angles, the origin, shift, draw matrix `0x808A`, view matrix `0x80C0`, centre and anchor translation `0x41D4`, and registers 0 to 51 (`x, y, z`, screen point, outcode byte).
Pair a traced frame with our tick by its eye: two runs of a window do not catch identical frames at one film tick label (journal).
Registers 42 to 51 (the propeller) are relative to the origin plus register 20.

## Our side and the split (#1538)

[`switches/DBG_DUMP.diff`](switches/DBG_DUMP.diff) (never committed) adds a test that writes our camera and the hero's model matrix per whole scene tick, and the shape's vertices, to `build/scratch/1538/` (not committed): apply it, then `DBG_OUT=$PWD/build/scratch/1538/ours.jsonl cargo test -p stunt-cli --release dbg_dump -- --ignored` with `STUNT_DATA_ROOT` set.
From this folder, `mise exec -- uv run python ours.py ../../../build/scratch/1538` gates our corner offsets against #1530's ([`raw/ours.txt`](raw/ours.txt)), and `split.py` with the same argument pairs the traced frames with our ticks by eye and splits the difference by term ([`raw/split.txt`](raw/split.txt)).
The verdict is the journal's last entry; the fix it points to is [#1553](https://github.com/neilsh/stunt-reel/issues/1553).
