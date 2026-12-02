---
title: "Aircraft and vehicles have no specular shine in the modern look"
started: 2026-12-02
issue: 1476
outcome: "Shipped: an actor's grey or steel Gouraud polygon takes a Blinn-Phong highlight about its corners' SHADES normals in the modern look; Mode 13h pages unchanged."
---

# Aircraft and vehicles have no specular shine in the modern look

The modern look's highlight on aircraft and vehicles ([#1476](https://github.com/neilsh/stunt-reel/issues/1476)), from the issue's tentative plan, simplified once #1465 had given every Gouraud polygon its own corners.

## What landed

- The decoder keeps each Gouraud corner's `SHADES` normal (`GouraudPolygon::normals`), turned into the model frame as its vertex is.
- The renderer packs it into the corner buffer's spare word (`GpuCorner::info.w`), so no new vertex stream or uniform field was needed; `vs_modern` reads it by the vertex's corner word.
- `modern_specular` in `mode13h.wgsl` adds Blinn-Phong in the sun's tint for an actor (layer 16 or more) whose provoking vertex is in palette 32-63 or 144-159.
  Starting constants: grey strength 0.35, power 24; steel strength 0.5, power 48, chosen on the pictures below.

## Pictures

Rendered at 640x480 with `stuntreel --look modern --headless`, the left panel with both strengths set to 0 (the modern look as on `main`, since the normals are read nowhere else), the right with the constants above.

- [`bomb-1585-without-vs-with-highlight.png`](images/bomb-1585-without-vs-with-highlight.png): BOMB tick 1585, whole view; 183 pixels differ, all on the hero's grey body.
- [`bomb-1585-intro-1002-crops-without-vs-with-highlight.png`](images/bomb-1585-intro-1002-crops-without-vs-with-highlight.png): the same and INTRO tick 1002 cropped and enlarged 6x; INTRO's red triplane takes none by the family rule, and 32 pixels on its grey nose cap change.

## Handoff

- The shape catalog (#1472, merged as #1484) can check which actors with screen time are grey or steel; not done here.
- A faint flat-polygon term was left out, as the plan allowed.
