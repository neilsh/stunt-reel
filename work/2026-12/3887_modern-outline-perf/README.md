---
title: "perf(render): modern-look outlines still cost much of the main pass on the Radeon 610M"
started: 2026-12-31
issue: 3887
outcome: "Adopted the back-facing instanced outline early exit: median 1.72 ms main-pass saving on LOCATION 1300 and 0.33 ms on POLICE on the Radeon 610M; 84 stills pixel-identical on lavapipe."
---

# perf(render): modern-look outlines still cost much of the main pass on the Radeon 610M
