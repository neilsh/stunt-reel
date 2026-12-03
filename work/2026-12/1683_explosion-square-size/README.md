---
title: "Find why our explosion square draws about 2 px smaller than its quad, so PLAYONE's integer square can be judged"
started: 2026-12-03
issue: 1683
outcome: "Adopted: the sprite's run quads no longer take the polygon vertex snap, which lost 2 of 208 columns at INTRO 1508, and the sprite is drawn as PLAYONE's blit square at the blit's phase (INTRO 0.9599 to 0.9610); INTRO 1508's 1 px larger capture square stays open in sod-animate.md."
---

# Find why our explosion square draws about 2 px smaller than its quad, so PLAYONE's integer square can be judged
