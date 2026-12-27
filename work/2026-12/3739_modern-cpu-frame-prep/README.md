---
title: "Where does modern-look CPU frame preparation spend time on dense scenes (SZ3, LOCATION, POLICE)?"
started: 2026-12-27
issue: 3739
outcome: ""
---

# Where does modern-look CPU frame preparation spend time on dense scenes (SZ3, LOCATION, POLICE)?

How the modern look's CPU time is measured, for #3739 and for the laptop run of #3738.
The issues hold the plans; [`journal.md`](journal.md) holds the planning trial.

| File | What it does |
|---|---|
| [`probe.patch`](probe.patch) | Scratch CPU timers and counters in `stunt-render`, and `STUNT_NOOP=1`, which opens wgpu's noop backend so no rasteriser runs. Never merged: it drops the crate's lints. |
| [`spans.py`](spans.py) | Runs the patched `stuntreel` over spans of films; prints and writes ms a frame by timer. |
| [`prof.cjs`](prof.cjs) | Drives the unmodified web player with Playwright: per-pass GPU ms, page CPU ms, WebGPU call counts, thread task time, skips by pipeline label. |
| [`instrument.js`](instrument.js) | The page script `prof.cjs` loads. |
| [`cpuprofile.py`](cpuprofile.py) | Splits a `prof.cjs --profile` file into ms a frame by function. |
| [`opaque-fill.json`](opaque-fill.json) | `prof.cjs --rewrite`'s WGSL text swaps: `fs_modern_terrain` without its depth output and `discard`. |
