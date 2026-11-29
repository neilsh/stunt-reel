---
title: "The modern ocean is fogged in full"
started: 2026-11-29
issue: 1362
outcome: ""
---

# The modern ocean is fogged in full

Issue #1362: the modern look measured fog to the interpolated eye-relative position, which the Mode 13h pixel snapping leaves kilometres off the point a pixel shows on the 32 km ocean quad.
The fix measures fog to `modern_surface_point`; the before and after pictures are in [`images/`](images/).

## Pictures

`--look modern` at 640x400 on lavapipe, our render only, before (`be0fb016`, the base) and after (the fix):

| Film and tick | Before | After |
|---|---|---|
| `LOCATION` 6500, the ocean 22 m up | [before](images/location-6500-modern-before-be0fb016.png) | [after](images/location-6500-modern-after-ocean-fog.png) |
| `CTRY` 700, terrain | [before](images/ctry-700-modern-before-be0fb016.png) | [after](images/ctry-700-modern-after-ocean-fog.png) |

Before, the ocean is the fog colour from the camera to the horizon; after, it is its lit blue, fading toward the horizon.
`CTRY`, which has no ocean in view, is unchanged to the eye.
