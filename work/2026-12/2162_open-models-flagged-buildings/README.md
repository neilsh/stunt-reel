---
title: "Open models for 36 unplaced building ids flagged by #2113 review"
started: 2026-12-09
issue: 2162
outcome: "All 37 flagged ids draw by footprint and mass: PR 2185 (22 plates, sparse blocks, lots) and the second PR (15 building masses); #2164 maps them to CC0 models later."
---

# Open models for 36 unplaced building ids flagged by #2113 review

Plan and decisions are on the issue.
Two PRs: A (PR 2185) draws 22 ids: 9 flat plates, 7 sparse town blocks, 6 small lots (`buildings.rs`, `flat:footprint:*`, `town_block:sparse:*`, `lot:small:*`).
B draws the other 15 building masses (0x05A0, 0x0668, 0x06B8, 0x06CB, 0x06CC, 0x071E-0x0720, 0x07C8, 0x07CA, 0x07D5, 0x07D8, 0x07E1, 0x07E5, 0x07EC) as new variants in the same module, and writes the `outcome`.
Authoring gotchas: a non-`:z` row needs `:t` (the prop sheet shows a generator half-turned); a box long in z needs `:z`.
