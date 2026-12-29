---
title: "fix(render): distant fence in LOCATION breaks into patches since 32-bit depth"
started: 2026-12-29
issue: 3686
outcome: "fixed on lavapipe with corpus/stuntisl/VAULT/LOCATION.FLM by culling back-facing instanced prop outlines and breaking shared-edge ties by facing; RTX 4070 and patch3 untested"
---

# fix(render): distant fence in LOCATION breaks into patches since 32-bit depth

The horizon structure in `LOCATION.FLM` tick 6090 is the power-line spans (`0x058D`) between lattice pylons (`0x05B7`).
On the tested inputs (`corpus/stuntisl/VAULT/LOCATION.FLM` with unpatched `PLAYONE.EXE` on lavapipe), the regression came from `Depth32Float`, not the decal bias constant, exposing back-facing and grazing underside outlines drawn by `vs_modern_edge_instanced`.
See [`journal.md`](journal.md) for the separation matrix, root cause, ruled-out options, GPU test numbers and comparison stills.

Open follow-up: confirm on the RTX 4070 and `patch3/VAULT/LOCATION.FLM` (neither is available in this VM).
Faint 1-pixel joint ticks remain in the zoomed crop where segment-end depth extrapolation meets the curved wire joint.
