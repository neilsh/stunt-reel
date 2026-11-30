---
title: "A camera cut holds every actor still for the whole slice"
started: 2026-11-29
issue: 1317
outcome: "Findings recorded in #1420 (Part of #1317, merged 2026-11-30): a cut holds no slot in PLAYONE, and no cut our player flags in the corpus spans a tick. The fix on `proto/1317-cut-holds-actors` at `5e4881c5` was not merged, because the adoption rule cannot adopt it."
---

# A camera cut holds every actor still for the whole slice

## Handoff

- The static read is done: `PLAYONE`'s slot pass and the interpolation `0x3E6C` read no view, so a cut holds no slot ([journal](journal.md#2026-11-29-the-slot-interpolation-reads-no-view)).
- The fix (actors by the raw fraction; the camera, the `view` flag and one-sided membership held until the cut tick) and its tests are on `proto/1317-cut-holds-actors` at `5e4881c5`, without the `[I4]`, `G04` and `flm.md` § 3.5 wording, which would change with it.
- The sweep could not adopt it: every cut our player flags (a `view_obj` change between decoded slices) in the 529 distinct corpus films is on a zero-duration slice, so no tick of any corpus film changes; `[BK-TIME-07]` asks whether it misses switches the original makes ([journal](journal.md#2026-11-29-every-cut-our-player-flags-is-on-a-zero-duration-slice)).
  Whether to merge a change that no cut our player flags in the corpus exercises is the owner's call.
