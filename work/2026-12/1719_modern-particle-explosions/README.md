---
title: "Modern look: spike particle-based explosions"
started: 2026-12-04
issue: 1719
outcome: "recommended: lit 3D sphere particles (G) replace the modern look's explosion cels, age held after the word falls, kept out of the ground and nearby solids, light from the fire; spike code kept as a patch, productionising in #1741; Mode 13h unchanged"
---

# Modern look: spike particle-based explosions

A spike of particle explosions in the modern look: lit, noise-textured 3D spheres of fire and smoke and additive sparks, driven by the animate word with its age held after the word falls, drawn in true depth and kept out of the ground and nearby solids, the explosion light coming from the fire.
Neil chose lit spheres (G) with faceted spheres (H) as a switch on 2026-12-03; the [journal](journal.md) recommends G.
The spike's code is the patch [`switches/DBG_PARTICLES.diff`](switches/DBG_PARTICLES.diff) on `ca8f1e3`; productionising it is [#1741](https://github.com/neilsh/stunt-reel/issues/1741).
