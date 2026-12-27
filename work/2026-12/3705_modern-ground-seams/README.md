---
title: "Modern look shows dark horizontal seams across the BOMB road surface"
started: 2026-12-27
issue: 3705
outcome: "Modern-look ground outlines give depth only where no ground covers them; the ink seams are gone"
---

# Modern look shows dark horizontal seams across the BOMB road surface

## 2026-12-27

The cause was the depth a ground outline wrote over the ground's own fill.
A line's depth is its own, not the pixel's, so the cel ink pass read a crease along the edge.
In the modern look the outlines' depth is now drawn before any fill, and the fills overwrite it.
Turning the depth write off alone lets the sky paint over an outline that no fill covers, which `a_ground_outline_wider_than_its_tile_shows_over_the_sky` pins.

Stills at the branch base `f76e8c93` and with the fix, on lavapipe, `--look modern`:

- ![BOMB 2377](images/bomb-2377-ground-seams.png)
- ![BOMB 2487](images/bomb-2487-ground-seams.png)
- ![CTRY 700](images/ctry-700-ground-seams.png)

Fourteen further stills from six films were compared by difference.
Ten differed by more than 8 levels in some pixel; the seven with the most were looked at, and each change was a removed ink mark along ground edges or lines.
