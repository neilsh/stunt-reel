---
title: "fix(render): modern look panics with a wgpu buffer validation error on SZilla films"
started: 2026-12-10
issue: 2220
outcome: ""
---

# fix(render): modern look panics with a wgpu buffer validation error on SZilla films

The [plan](https://github.com/neilsh/stunt-reel/issues/2220#issuecomment-7568647752) is on the issue (approved 2026-12-09).
The first PR does steps 1 to 4: the renderer takes the world mesh instead of copying it, and the world stream's buffer stops at the device's limit, which the device requests at the adapter's own.

## Handoff

Step 5's count (issue comment 7573195641) found about 98% of the baked prop vertices in gated meshes that `Sharing::share` refused only because they also had ground-plane triangles.
Neil's cut (issue comment 7575132898): PR A shares the off-ground part of such a mesh, keyed by the triangles each placement lays flat, byte-identical; PR B drops the tree crowns' hidden faces in `lowpoly_tree.rs`.
PR A is done ([journal](journal.md#2026-12-10-sharing-the-part-of-a-mesh-off-the-ground-plane)): SZ3's modern peak 5,586.9 to 1,734.9 MiB.
PR B drops the round trees' hidden crown faces ([journal](journal.md#2026-12-10-dropping-the-round-trees-hidden-crown-faces)): 1,776 to 1,479 triangles a tree with no gaps, SZ3's counted vertices 83.2M to 72.0M (the centroid-only cut reached 966 and 52.7M but opened gaps).
Shared corners, distance detail and instancing (#2263) are deferred.
