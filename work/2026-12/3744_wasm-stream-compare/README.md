---
title: "perf(stunt-render): make the world stream's chunk comparison cheap in wasm"
started: 2026-12-27
issue: 3744
outcome: "Wasm builds compare the stream by 16-byte words, under a third of the old share on four of five spans; research/render-perf/wasm-stream-compare.md records it."
---

# perf(stunt-render): make the world stream's chunk comparison cheap in wasm

[`journal.md`](journal.md) holds the measurement.

| File | What it is |
|---|---|
| [`web-profiles.csv`](web-profiles.csv) | Per run: ms a frame of the callback, the stream write and `dirty_runs`, with and without the change. |
| [`stills.cjs`](stills.cjs) | Stills of the web player's canvas at chosen ticks. |
| [`stills.txt`](stills.txt) | Their sizes and SHA-256 under both builds. |
