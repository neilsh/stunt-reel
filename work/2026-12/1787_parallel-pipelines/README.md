---
title: "perf(render): cache or lazily create render pipelines to cut renderer_open"
started: 2026-12-05
issue: 1787
outcome: "Pipelines build on scoped threads; renderer_open about 0.65 s faster modern, 0.3 s Mode 13h on lavapipe; stores byte-identical."
---

# perf(render): cache or lazily create render pipelines to cut renderer_open
