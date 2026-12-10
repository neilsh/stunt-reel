---
title: "fix(render): modern look panics with a wgpu buffer validation error on SZilla films"
started: 2026-12-10
issue: 2220
outcome: "The panic no longer reproduces; #2243 took the world mesh instead of copying it and capped the stream buffer, #2267 shared the off-ground part of partly flat props, #2269 dropped hidden tree-crown faces, and this PR cuts a stream past the buffer limit into several buffers so the frames compared draw their world. A 36-million-vertex frame still peaks near 10 GB on lavapipe, so a 66-tick default-detail sweep does not fit 15 GB; instancing (#2263) is the remaining memory cut."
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
The panic no longer reproduces on `main` (`3eb4035`); a frame whose stream passed the device's buffer limit drew no world instead, and PR C cuts such a stream into several buffers ([journal](journal.md#2026-12-10-cutting-a-stream-past-the-buffer-limit)).
Such a frame (about 36 million vertices at the default `--scenery-detail 32`) still peaks near 10 GB on lavapipe; #2263's instancing is what would cut it.
