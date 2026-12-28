---
title: "perf(stunt-render): walk the scenery tree once a frame and reuse it when nothing moved"
started: 2026-12-27
issue: 3746
outcome: "A flat single-pass walk plan cut the modern look's walk by 81–90% a frame where it still runs, and reusing the stream on unchanged frames cut `prepare` by 95% or more on held ticks, with identical pages and Mode 13h store hashes."
---

# perf(stunt-render): walk the scenery tree once a frame and reuse it when nothing moved
