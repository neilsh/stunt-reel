---
title: "perf(stunt-render): walk the scenery tree once a frame and reuse it when nothing moved"
started: 2026-12-27
issue: 3746
outcome: "Flat single-pass WalkPlan cut moving-frame walk time by 80.6–88.9% and CachedWorldStream cut unchanged-frame prepare by 95.4–99.4% on LOCATION/INTRO (identical stills and Mode 13h store hashes)."
---

# perf(stunt-render): walk the scenery tree once a frame and reuse it when nothing moved
