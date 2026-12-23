---
title: "Local `mise run check` wall time is dominated by test-rust and may not parallelize further as-is"
started: 2026-12-23
issue: 2682
outcome: "No change: on Legion the GPU shard set test-rust's wall time, and test-rust the full gate's, in the runs measured."
---

# Local `mise run check` wall time is dominated by test-rust and may not parallelize further as-is

Measured on Legion: [journal](journal.md), [runs](runs.csv).
The scheduler, lanes and shard default are unchanged.
