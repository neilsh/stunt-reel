---
title: "perf(render): surface noise is computed where it has faded out"
started: 2026-12-26
issue: 3651
outcome: "The ground and ripple noise is skipped where its fade is zero; on cloud lavapipe the stills are unchanged and pixel-shader time falls. On an RTX 4070 it is not measurably slower, and no speed-up is visible."
---

# perf(render): surface noise is computed where it has faded out
