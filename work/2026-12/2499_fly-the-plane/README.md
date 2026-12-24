---
title: "Take the stick: fly the hero plane from any film in the web player"
started: 2026-12-24
issue: 2499
outcome: "Shipped: any film's plane can be flown in the web player; on an RTX 4070 CTRY takes over in at most 0.66 s and flies at a 6.2 ms 95th-percentile frame (bars 1.5 s, 16.7 ms)."
---

# Take the stick: fly the hero plane from any film in the web player

- [`spec.md`](spec.md): what it does, and the measurements behind it.
- [`plan.md`](plan.md): three pull requests and a measurement on the owner's GPU.
- [`flight-model.rs`](flight-model.rs): the flight model for PR 1, rewritten from the trial's.
- [`fly.cjs`](fly.cjs): PR 3's browser checks on the built site, with the page's clock stepped by hand.
- [`journal.md`](journal.md): the minute's flight on the RTX 4070, with [`measure.cjs`](measure.cjs) and [`flight-frames.csv`](flight-frames.csv).
- [ADR 0079](../../../docs/adr/0079-the-web-player-can-fly-a-films-plane.md): the scope decision.
