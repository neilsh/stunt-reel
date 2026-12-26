---
title: "perf(render): the sky is shaded under ground that covers it"
started: 2026-12-26
issue: 3650
outcome: "The sky is drawn after the flat ground, only where the depth is still clear; on cloud lavapipe the picture is unchanged and pixel-shader time falls on LAND and LOCATION, with POLICE within the rounds' spread. On an RTX 4070 it was judged not measurably slower, with no speed-up visible."
---

# perf(render): the sky is shaded under ground that covers it
