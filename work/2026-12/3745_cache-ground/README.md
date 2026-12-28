---
title: "perf(stunt-render): stop restaging the world's ground every frame in the modern look"
started: 2026-12-28
issue: 3745
outcome: "The modern look keeps seen ground on the device within 64 MiB; restage plus stream write fell by 64–95% natively on the six spans, not counting each run's first frame."
---

# perf(stunt-render): stop restaging the world's ground every frame in the modern look

The plan is on the issue; [`journal.md`](journal.md) holds the measurement.
