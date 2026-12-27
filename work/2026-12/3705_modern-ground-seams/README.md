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

Stills at the branch base `f76e8c9b` and with the fix, on lavapipe, `--look modern`:

- ![BOMB 2377](images/bomb-2377-ground-seams.png)
- ![BOMB 2487](images/bomb-2487-ground-seams.png)
- ![CTRY 700](images/ctry-700-ground-seams.png)

Fourteen further stills from six films were compared by difference.
Ten differed by more than 8 levels in some pixel, in all six films (BOMB, CTRY, INTRO, LAND, LOCATION, TRAINTNL); the seven with the most were looked at.
Most of what changed there is removed ink along ground edges and lines.
Not all of it is ink: with `--no-cel`, review still found moved pixels at building bases and far ground edges (345 at BOMB 300, 266 at CTRY 700), and far runway lamps that were hidden now show at LAND 1025 with `--sun dusk`.
Both follow from the same change, since what draws later is now tested against the fill's depth, not the line's.
Review checked the other readers of the main pass's depth (soft ground shadows, lamps) in its renders and saw no harm.
The CTRY 700 picture has no original panel, because the capture has no tick 700.
