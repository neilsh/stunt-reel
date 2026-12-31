---
title: "fix(render): a hilltop hides a man's legs in both looks in COLLAGE5-COL5-8"
started: 2026-12-30
issue: 3839
outcome: "Documented the hilltop occlusion under ADRs 0081 and 0085. The renderer still tests actors against props by depth."
---

# fix(render): a hilltop hides a man's legs in both looks in COLLAGE5-COL5-8

The [walk replay and mesh probe](journal.md#2026-12-30-hilltop-draw-order) support the [maintainer's Option A](https://github.com/neilsh/stunt-reel/issues/3839#issuecomment-8198997820).
Changing how the renderer orders props against actors would require revisiting the ADRs.
