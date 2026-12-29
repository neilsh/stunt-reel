# The static world is streamed each frame, not uploaded

## Status

accepted 2026-11-26 for [#999](https://github.com/neilsh/stunt-reel/issues/999): the owner accepted the design note ([`design.md`](../../work/2026-11/999_frame-streamed-world/design.md)) and settled its open calls ([comment](https://github.com/neilsh/stunt-reel/issues/999#issuecomment-7184561095)), on the condition that the ADR enters `docs/adr/` only once stage C passes its gates; stage C ([#1093](https://github.com/neilsh/stunt-reel/issues/1093)) passed them and was implemented on 2026-11-28.
Stage D, un-baking the static props onto shared shapes ([#1094](https://github.com/neilsh/stunt-reel/issues/1094)), passed its gates ([journal](../../work/2026-11/999_frame-streamed-world/journal.md#2026-11-28-stage-d-the-un-baked-static-props-loop-memory-stores-and-gltf)) and was implemented on 2026-11-28 by [#1290](https://github.com/neilsh/stunt-reel/pull/1290) and [#1291](https://github.com/neilsh/stunt-reel/pull/1291).
It leaves ADRs [0035](0035-ground-lying-props-are-terrain-decals.md), [0045](0045-flat-ground-is-painted-in-walk-order.md) and [0046](0046-coplanar-decals-are-drawn-in-an-ordered-pass.md) standing: the draw order, the passes and the pipelines are theirs.
The draft it was made from is [`adr-draft.md`](../../work/2026-11/999_frame-streamed-world/adr-draft.md).

## Context

`build_world_ir` copies every static prop placement's geometry into one world mesh, and every render worker uploaded all of it: on `LOCATION` `6,704,202` vertices and `333.75` MiB of buffers, of which one frame draws at most `60,838` vertices and on average about `7,000`, ground included ([journal](../../work/2026-11/999_frame-streamed-world/journal.md#2026-11-23-world-stream-sizes-a-frame-on-the-seven-reference-films)).
The walk already culls each placement on its own nodes, so un-baking buys no cull (#920).
On 2026-11-22 the owner ruled that architecture alone justifies changing this if it costs no performance and moves toward a more modern, maintainable design.
Instanced draws per shape cannot keep the stores byte-identical: the bake rounds twice (`fl(v + pos)`, plus `base_y` on y, then the shader adds the eye offset), and a per-instance matrix or eye-relative position rounds once.

## Decision

* **Stream the visible slices.**
  The world mesh is not uploaded.
  Each frame the renderer copies the slices the walk keeps (`collect_world_meshes`: ground, base and decal, ground included), with their vertices, apexes, rebased indices and rebased outline indices, into one buffer, in walk order, and draws them from it (`world_stream.rs`, `stream_buffers.rs`).
  The vertices, primitives and their order are the bake's, so only `vertex_index` changes.
* **One write a frame into one growable buffer.**
  The four sections share one buffer, written with one `write_buffer` a frame; it grows to the next power of two, at least double, from an 8 MiB floor, and never shrinks.
* **Pipelines untouched.**
  The apex stream stays: each streamed vertex carries its apex and its prop shape word in the second vertex stream, as the baked buffer held it.
* **No buffer splitting.**
  Only the world could outgrow a buffer, so every other model is uploaded as one buffer set.
* **Un-bake the CPU side (stage D).**
  A prop node references a shared shape mesh and a placement through a world-side table keyed by `NodeId`, not a new IR node kind, so seam 3 is unchanged; a function expands it back to baked geometry for the glTF export.
  The stream builder replays the bake's own additions (`Placed::position`), so the streamed vertices stay bit-identical; placements whose triangles depend on where they stand (ADR 0045's flat-ground split, ADR 0035's snap, per-placement `OP_TAP` decodes) stay baked and stream like any other node.
* **Byte-identical, or it does not land.**
  Each stage lands only if the stores of all seven reference films are byte-identical on lavapipe and the RTX 4070.

## Consequences

`[Bounded Observation]`, stage C against `main`, one run of each gate on one machine ([journal](../../work/2026-11/999_frame-streamed-world/journal.md#2026-11-28-stage-c-the-stream-as-the-only-world-path-loop-memory-and-stores)):

* The whole `LOCATION` loop on Windows lavapipe moved `-0.4%` (faster in 3 of 4 pairs), within the issue's `+2%` bar; on the RTX 4070 it was `+14.5%` slower (all 4 pairs), which the issue reports and does not gate on.
* Peak memory on `LOCATION` ticks 12-120 fell `285.6` to `287.4` MiB on lavapipe and `16.3` to `17.3` MiB on the RTX 4070; the stores were identical on all seven films on both.
* Removed: the world's device buffers and staging copies, the per-worker world upload, buffer splitting, and the `STUNT_WORLD_STREAM` switch.
  `cut_out` stays: a sprite's props are cut out of a shared slice at their placement's span ends.
  [#1228](https://github.com/neilsh/stunt-reel/issues/1228) removed `marks` and `GpuModel::cut`, which precomputed the outline offset at each end; the stream source cuts at a span end from the baked mesh's own vertices (`WorldSource::cut` in `world_stream.rs`).
* Stage C kept a CPU copy of the mesh for the stream after the scene freed its own, and on the RTX 4070 the resident set after the renderer opened rose about `277` MiB, which that copy was inferred, not measured, to account for.
  Stage D's stream copies only the baked remainder (the ground-split, snapped and `OP_TAP` placements stay baked), not the un-baked props: `[Bounded Observation]`, stage D against its merge base, one run of each gate on one machine ([journal](../../work/2026-11/999_frame-streamed-world/journal.md#2026-11-28-stage-d-the-un-baked-static-props-loop-memory-stores-and-gltf)), peak memory on `LOCATION` ticks 12-120 fell `464.6` to `465.3` MiB on lavapipe and `464.9` to `466.8` MiB on the RTX 4070, of the order of two copies of the un-baked props' mesh (inferred from sizes, not isolated), the whole loop moved `+0.3%` on lavapipe and `-0.1%` on the RTX 4070, and the stores and the `export-gltf` bytes were identical.
* Each frame copies its visible world on the CPU and writes it to the device: on the seven films' captured ranges at `320 x 200`, up to about `4.61` MiB a frame at today's vertex and apex sizes (`stream_buffers.rs`); a frame that needs more grows the buffer.

## Considered Options

* **Keep the baked world** (the status quo before #999). It cost about `333.75` MiB of buffers and an upload a worker on `LOCATION`, for no rendering benefit once the walk has culled.
* **Instanced draws per shape** (#920's candidate). Rejected: a per-instance transform rounds once where the bake rounds twice, so the vertex positions, and the stores, would differ.
* **A per-placement frustum test on the baked mesh** (#920 step 2). Rejected: it removes `0%` of the drawn world vertices, since each placement already has nodes of its own.
* **Un-bake only (stage D) and keep the upload of what stays.** Leaves the upload and the splitting in place, so it removes less of what the owner's maintainability condition asks to simplify.
* **One buffer per stream, each with its own write** (design note open call 1 (a)). The owner chose one buffer and one write a frame instead, as #596 packs a frame's uniforms into one write.

## Amendment 2026-12-10: a stream past the buffer limit is cut between slices

[#2220](https://github.com/neilsh/stunt-reel/issues/2220)'s approved plan ([step 3](https://github.com/neilsh/stunt-reel/issues/2220#issuecomment-7568647752)) left a second stream buffer until a frame was shown to pass the device's `max_buffer_size`.
The open-model kit island at the default `--scenery-detail 32` shows it: SZ3's and SZ2's densest frames stream 2.2 to 2.9 GB, past lavapipe's 2 GiB, and drew no world ([journal](../../work/2026-12/2220_open-model-island-memory/journal.md#2026-12-10-cutting-a-stream-past-the-buffer-limit)).
So "One write a frame into one growable buffer" and "No buffer splitting" hold only for a stream within the limit.
A larger stream is cut between slices into runs, each in a buffer of its own laid out as the one buffer is, its indices rebased to its first vertex, and written whole, keeping no copy of its own between frames; the slices draw in the same order, each run's buffers bound before its first slice.
A slice that alone passes the limit is not drawn, and the run says so once.

## Amendment 2026-12: the modern look draws repeated props instanced

[#2263](https://github.com/neilsh/stunt-reel/issues/2263)'s prototype measured dense SZ3 frames 53 to 93% faster on an RTX 4070 laptop with repeated props drawn instanced ([report](https://github.com/neilsh/stunt-reel/issues/2263#issuecomment-7981731166)).

* In the modern look, an un-baked prop whose shared mesh has no rank sphere and no line or disc vertex is not streamed (`world_instances.rs`).
  These meshes are uploaded together, once, at the first frame that draws one of them, and each mesh's visible placements are drawn with one instanced draw over a per-instance buffer of `pos`, `base_y`, prop shape and the push that orders ties in one plane ([ADR 0082](0082-the-modern-look-takes-32-bit-depth.md#amendment-2026-12-25-ties-between-placements-are-settled-by-a-push)).
  Props the scenery walk draws after a placed sprite are still streamed, and so are all props when the arena or a frame's instances pass a device buffer limit.
* The shader adds in the bake's order, `(local + pos) + base_y`.
* Instances are grouped by mesh and drawn after the streamed slices, so where an instanced prop and another face are at exactly the same depth, which one shows can differ from the streamed draw.
  The modern look accepts this: it is not scored against PLAYONE.
  "Byte-identical, or it does not land" continues to hold for Mode 13h.
* Mode 13h, the diagnostic look and every other slice stream as before.
* With `--sun-shadows` ([#3150](https://github.com/neilsh/stunt-reel/issues/3150)) the instanced props are also drawn into the sun maps, from the same buffers.
  Each map draws only the copies whose box touches it.
* A copy too small on screen draws no outlines ([#3655](https://github.com/neilsh/stunt-reel/issues/3655), [the rule](../modern-look.md#geometry)).
  Each group holds its outlined copies first, and the outline draw stops after them; the instance layout and the shader are unchanged.

This replaces the rejection of "Instanced draws per shape" under Considered Options for the modern look only.

## Amendment 2026-12-28: the modern look keeps the ground it has drawn

Ground was 80–99% of the bytes the modern look staged a frame on the spans [#3739](https://github.com/neilsh/stunt-reel/issues/3739) measured ([the measurement](../../research/render-perf/modern-cpu-frame.md#2-native-ms-a-frame-share)).
The modern look clips no ground, so a ground slice's staged vertices are the same on every frame, and its indices differ only by where the slice lands.
It now copies a slice to the device the first time a frame draws it and draws it from there afterwards (`ground_cache.rs`), within a budget of 64 MiB, split between vertices, indices and outline indices in the whole ground's ratio; a full cache is emptied and starts again with the frame at hand, and a frame whose ground passes any of those shares by itself streams it.
The whole ground is still not uploaded: the [planning trial](https://github.com/neilsh/stunt-reel/issues/3745#issuecomment-8138191268) put it at up to 284 MB on the open models.
So "One write a frame into one growable buffer" now holds for the stream alone, and the amendment above streams every slice but instanced props and this ground.
Mode 13h, the diagnostic look and a frame cut at the eye stream the ground as before.
