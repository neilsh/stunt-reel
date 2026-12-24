---
title: "Trace the light and shade words PLAYONE gives BOMB's hero aircraft"
started: 2026-12-01
issue: 1518
outcome: "Traced live on Patch #3: face 13's corner levels PLAYONE hands its filler are ours within 1/256 of a step at 1588, 1911 and 2852, the light within 2 units and the 33 shade words within 2 of ours, so ordinal 13's darker corners are not in its light, shades or levels (screen corners not compared)"
---

# Trace the light and shade words PLAYONE gives BOMB's hero aircraft

Part of [#1498](https://github.com/neilsh/stunt-reel/issues/1498), whose own folder ([`1498_vertex-level-offsets`](../1498_vertex-level-offsets/README.md)) had its outcome written before this trace.
The finding is in [`aircraft-shading.md`](../../../research/parity/aircraft/aircraft-shading.md); the measurement is in [`journal.md`](journal.md), its summaries in `raw/`.

The plan is [`tools/dosbox-x/plans/bomb-actor-shades.toml`](../../../tools/dosbox-x/plans/bomb-actor-shades.toml), run with `mise run debug-x -- --plan <plan> --film <dir>/BOMB.FLM --build patch3`, where `<dir>` holds `BOMB.FLM` beside the pinned `BOMB.ALL` (`target/linked/vault-bomb/BOMB.ALL`; `debug-x` stages a film only with its `.ALL` beside it), once per window with the arm and stop ticks moved (1540/1640, 1864/1950, 2810/2900).
The runs are `bas-<window>-patch3-*.jsonl` under `<data root>/debug/BOMB/`; [`trace.py`](trace.py) summarises one into `raw/trace-<window>.txt`.
Our side: a temporary `eprintln!` of each `SHADES` list's light and words in `vm.rs` (never committed), `stuntreel --headless` at each tick, the `0x7F0E` line kept as `raw/ours-shades-<tick>.txt`.
