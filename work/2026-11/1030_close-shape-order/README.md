---
title: "Close-range shapes show their polygons in another cover order than our depth buffer (LOCATION canyon rocks, BOMB trees)"
started: 2026-11-24
issue: 1030
outcome: "List order explains BOMB trees (#1066); LOCATION 7019 canyon rock 1145 was the held camera (#1031) plus one-tick pairing (#1163); separate 7097 shape 1167 quad defect filed as #1278."
---

# Close-range shapes show their polygons in another cover order than our depth buffer (LOCATION canyon rocks, BOMB trees)

## Handoff

Both halves of the original #1030 question are closed:

- **BOMB trees (542, 545):** list order is the cause; [#1066](https://github.com/neilsh/stunt-reel/issues/1066) shipped the sphere list-order renderer change.
- **LOCATION 7019 canyon rock 1145:** two camera fixes already on `main` removed the lower-left near face (`#1031` removed the 50 m displacement cut, and [#1163](https://github.com/neilsh/stunt-reel/issues/1163) / PR `#1165` paired tag `7019` with `render_tick = 7020`, raising shape `1145` agreement from `0.3644` at the `render_tick = 7013` `e86905ac` stand-in for the held `7012` slice start to `0.8524` at `7019` and `0.9876` at `7020` with `0` strictly interior differing pixels).
  `SORTON` branch order, back-face/near-plane clipping, and LOD or shape cut-outs were not exercised at `7020` and are not needed to explain `1145` at `location` 7019 (worst `1145` mismatch in the `69`-frame canyon scan is `717` of `50,109` px at tag `6975`; [journal](journal.md#2026-11-28-canyon-rock-1145-at-location-7019-was-the-held-camera-plus-one-tick-pairing)).
- **Follow-up filed:** a separate `location` canyon mismatch on tick `7097` (shape `1167` non-planar quad `0x0204` spilling `3,741 px` across the lower left where the capture draws none) is filed as [#1278](https://github.com/neilsh/stunt-reel/issues/1278).
