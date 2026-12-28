---
title: "test(parity): reference-film renders show water where LOCATION has city ground"
started: 2026-12-28
issue: 3765
outcome: "parse_anchor_table reads anchors 51, 68 and 71 at sea level, so LOCATION draws the river bank (patch 131)."
---

# test(parity): reference-film renders show water where LOCATION has city ground

The reference renders showed water where LOCATION has city ground, because FreeFlight's `ANCHORPT.DAT` marks the three corners of terrain patch 131 as unused.
The parser now restores them ([journal](journal.md#2026-12-28-restoring-the-three-river-bank-anchors)).

Left open: the extra blue dots beside the far road in `ctry` tick 331, which the issue saw `--player` remove.
Patch 131 is not their cause, since that tick renders the same with it restored; which difference is remains untraced.
