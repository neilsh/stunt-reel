# Draw the enclosure at the world object's bucket

Start after the owner accepts [ADR 0086](../../../docs/adr/0086-draw-bucketed-actors-inside-world-objects.md).
Scope is [#3840](https://github.com/neilsh/stunt-reel/issues/3840), with the cloud in [#3820](https://github.com/neilsh/stunt-reel/issues/3820) separate.

1. **Confirm the push and take.**
   Replay the [journal](journal.md) with the island loaded.
   Break at the patch3 equivalents of the [leaf push and bucket take](../../../research/playone-exe/scene-walk-actors.md#3-buckets).
   Record both slots' node and bucket words, the taken head and the polygons either side at the film camera.
   Stop and revisit the diagnosis if the enclosure is absent there.
   Make the comparison command resolve the same island explicitly and test the missing-island fallback.
2. **Probe moving slots.**
   In `world/probe.rs` preserve node identity and visit order, including pruned placements, and trace nested collision contexts before handling actors with their own lists.
   In `scene/frame.rs` share the result between shadows and moving actors without shadows.
   Test first hit per object, second and replacement hits, a still slot, and unchanged code-8 height.
3. **Test the walk before implementing it.**
   In `world/actor_walk_tests.rs` put two moving actors on the same side of every plane, one with a negative depth and a matching bucket, the other at positive depth.
   Require the first between two object ranges and the second after the object.
   In `actor_walk.rs` preserve the existing list sort, split a straddler by centre for a single bucket and route matching entries at the leaf.
   Cover no hit, two hits, culled object, repeated take and an unconsumed head across placements.
   Resolve head lifetime across frames against live evidence before shipping.
4. **Render the ranges.**
   Preserve active type-4 markers in SOD execution order through shape preparation.
   Follow the seam contract procedure for changes to shared shape records.
   Split participating placements out of ordinary batches and consume the walk in both looks, including Modern's depth pass.
   In `stunt-render/tests/gpu/draw_order.rs` test overlapping polygons on either side, a second placement of the same shape, and a camera outside the film path.
5. **Verify.**
   Run `mise exec -- cargo test -p stunt-core world` and `mise exec -- cargo test -p stunt-render --test gpu draw_order`.
   Compare CITY 19098 against the capture in both looks and check EGALLOC5 7316 against baseline.
   If unchanged, check island loading, active branch and draw submission before another edit.
   Run software parity and the evidence sweep under the [adoption rule](../../../.agents/skills/improving-render-parity/loop-rules.md).
   Record the verdict and repin an adopted change from clean committed crates on canonical lavapipe.
   Run `mise run check`.
