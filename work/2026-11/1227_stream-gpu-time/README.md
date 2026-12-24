---
title: "perf(render): the frame-streamed world is 14.5% slower on the RTX 4070 loop"
started: 2026-11-29
issue: 1227
outcome: "Measured and partly fixed (#1227): of the RTX 4070's ~1.3 s a LOCATION loop of stream work, 0.92 s is the write_buffer call's CPU copy (2.88 B/ns, no per-call cost), 0.32 s restage, 0.06 s pack; StreamBuffers::write now writes only the changed 4 KiB chunks (lavapipe -1.3%, under its +2% bar, no cut resolved; RTX 4070 -1.8%, ranges overlapping, -3.4% with disjoint ranges in the probe run; stores identical on seven films on both). A staging ring and double buffers were ruled out from the probe; resident slices are the open next step. [Bounded Observation], one machine."
---

# perf(render): the frame-streamed world is 14.5% slower on the RTX 4070 loop

Figures, commands and verdicts are in [`journal.md`](journal.md#2026-11-29-where-the-streams-rtx-4070-time-goes-and-writing-only-the-chunks-that-changed); the note that holds them is [`lavapipe-render-time.md`](../../../research/render-perf/lavapipe-render-time.md).

## Recommendation on gating the GPU figure (for the owner)

The owner ruled on 2026-11-28 that the RTX 4070 figure is reported, not gating, for #1094 and #999; this is a recommendation for later stream work, not a decision.

Keep the RTX 4070 loop reported, not gating.
Its stream cost is the CPU's copy into `write_buffer`'s staging, proportional to the bytes written, so a stage that writes more bytes moves the GPU loop by about `0.35` ns a byte on this machine, and the figure is from one laptop whose memory types another machine need not share.
Instead, have a stream stage report two figures beside its GPU loop: the bytes the whole `LOCATION` loop streams and the bytes it writes (this folder's probe, `stream-probe.patch`, counts the first; the second needs a counter added to the changed-chunk write).
A rise in written bytes then explains a GPU slowdown without a new probe, and a GPU slowdown with flat bytes is the case worth a look.
If the owner wants a GPU bar, a bar on written bytes tracks this cost more directly than one on loop time.

## Next

Resident slices (the note's open question 4) would remove most of what remains, and rewrite the stream code that any later #999 or #1094 work edits; it waits for that work to settle.
