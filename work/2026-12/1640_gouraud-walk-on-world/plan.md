# Plan: measure PLAYONE's Gouraud edge walk on the world

Issue [#1640](https://github.com/neilsh/stunt-reel/issues/1640).
The rule is [`terrain-shade.md` § 6](../../../research/playone-exe/terrain-shade.md#6-the-filler-writes-an-index-ramp) (`0xCA5D`, `0x75DB`); per-frame shapes draw it since [ADR 0062](../../../docs/adr/0062-per-frame-gouraud-polygons-are-filled-by-playones-edge-walk.md); the world keeps the fan by #1278.
The question is [`render-model.md` open question 3](../../../research/parity/drawing/render-model.md#open-questions): would the walk move a world pixel, by how much, and at what cost.

## Scope

A measurement.
The prototype lives behind `DBG_WORLD_WALK` and is kept as `switches/DBG_WORLD_WALK.diff`; it is not merged.
The PR lands the journal, the sweep's figures and pictures, and the answer in `render-model.md`; it repins nothing, so it does not collide with #1639's repin.
If the sweep adopts the walk on the evidence track, amending ADR 0062 is the owner's call: the PR says so and a follow-up issue carries the production change.

## Where the world loses the shade today

- `world/mesh.rs` `push_prop_mesh` and `shared_mesh` copy a shape node's triangles into the world (baked) or a `SharedMesh` (un-baked props, #1094), welding each shape vertex once per placement and keeping only `palette_index`, the 8.8 value's high byte.
- `SodModelIr::gouraud` (each polygon's corners, 8.8 values and fan index range) is dropped; `ShapeMesh::index_offset` maps a node's triangle back to that range.
- World draws bind the empty corner buffer (`no_gouraud`) at `@group(3)`, and the vertex stage skips the walk for `SCENERY_PROP` vertices, whose apex word is `shape id + 1`.

## The prototype (`DBG_WORLD_WALK`)

`DBG_WORLD_WALK=0` is today's render; `1` walks every world Gouraud polygon; `2` paints each world Gouraud fragment one fixed index (census only, never swept).

1. **Un-weld in the bake.**
   `push_prop_mesh` and `shared_mesh` keep their per-node walk over `prop_triangle`, but key the remap of a triangle that lies in a Gouraud polygon's fan (its position `index_offset + i` inside a `SodModelIr::gouraud` range) by `(polygon, corner k)` instead of by the shape vertex, so each polygon gets copies of its own corners inside the node's window, which `walked`'s append after every vertex would leave out of every `ShapeMesh` window.
   A polygon is walked only when every triangle of its fan is kept by one call (`prop_triangle` keeps them all and `lies_flat` gives them one side); otherwise it stays welded as today, and the census counts it.
   With an intact fan `(0,1,2), (0,2,3), …` the first-use order is corner 0, 1, 2, …, so a walked polygon's copies are consecutive in the world arena and in its `SharedMesh`.
   Each copy carries `(8.8 value, corner k, corner count)` in a `Vec<Option<WalkCorner>>` parallel to the world IR's and each `SharedMesh`'s vertices.
   The switch is read in `stunt-render` (or the CLI) and passed down as a flag, so `stunt-core` reads no environment (`[I7]`).
2. **A corner per streamed vertex.**
   `world_stream.rs` writes a per-frame corner buffer parallel to the streamed vertices: entry `i` is streamed vertex `i`'s `GpuCorner` (its streamed position and `floor_bias`; value, first corner `i - k`, count), zeroed for a vertex that is not a walked corner.
   The vertex stage names the corner by its own `vertex_index`, so the apex word (`shape id + 1`, read by the props-class shape plane at `mode13h.wgsl` `out.shape` and by the stream's tests) is untouched, and no packing can overflow.
   The parallel layout spends 32 B on every streamed vertex; the cost step reports it and the walked-corner share apart, since a production design would store only the corners.
3. **Walk in the shader.**
   World draws bind the frame's corner buffer at `@group(3)`.
   For a world vertex the corner's position is in the same placed world frame as the streamed vertex, so `gouraud_index` projects it with the world draw's `model_matrix` and floors it with `floor_moved` about the corner's own eye-relative position, as `floored` does for a `SCENERY_PROP` vertex, not about `model_matrix[3]`.
   A polygon the walk cannot take (over 16 corners, a corner off the view) falls back to the floored 8.8 fan, as for actors.
4. **Controls before the census.**
   With the walk forced to fall back, `DBG_WORLD_WALK=1` must differ from `0` only on world Gouraud fragments, by the 8.8 fraction's floor; outline triangles are counted at `0` and `1` (risk below).
   A unit test checks a baked polygon's `WalkCorner`s and their consecutive copies on a synthetic shape.

## Step 1: census

Per reference film, over the scored ticks (`COL3-2` excluded):

- **Placements**: static world placements whose drawn mesh holds a Gouraud polygon, baked and un-baked, and the mean and maximum per frame that the stream draws (a `DBG_WORLD_WALK_LOG` line per frame from `world_stream.rs`).
- **Pixels**: screen pixels drawn from world Gouraud polygons, from `DBG_WORLD_WALK=2` against `0` (pixels that differ), as a share of the frame and of the props class's pixels.
- **Moved pixels**: pixels `DBG_WORLD_WALK=1` changes against `0`, the most the walk can move.
- **Polygons**: world Gouraud polygons walked, and those left welded because their fan is split (risk below).

The census picks the target frames for step 2: on each film, the ranges with the most moved pixels, quoted in the journal before the sweep.

## Step 2: sweep

One round, evidence track (the rule is cited at `0xCA5D` and `0x75DB`):

```
mise run sweep -- --var DBG_WORLD_WALK=0,1 --track evidence --record work/2026-12/1640_gouraud-walk-on-world --topic "gouraud walk on world" <--target flags from step 1> --images work/2026-12/1640_gouraud-walk-on-world/images --jobs 4
```

on the canonical lavapipe, all seven films.
Report the props class's loss per film (`mise run judge`), the target mean, the winner line, and every frame down by more than 0.005 with its cause.

## Step 3: cost

- **Static world**: vertices of the baked remainder and of the `SharedMesh`es, before and after un-welding, per film; un-welding a shared mesh costs once per shape, not per placement.
- **Stream**: bytes streamed per frame (vertices, apexes and corners), mean and maximum, per film, against ADR 0060's 4.61 MiB a frame.
- **Time**: each film's whole parity run on lavapipe at `0` and `1`, from the sweep's timings or `time` around `mise run parity`.

## Done

- Journal entries for the controls, the census, the sweep and the cost.
- `render-model.md` open question 3 answered with the gain and cost (moved to a finding with a `_Source:` line, or kept open with the figures if the result is mixed), and ADR 0062's "not measured" option pointing at it through the note.
- The work README's `outcome` written; the issue closed by the PR.

## Risks

- **Outlines.** The world's outline edges come from `numbered_boundary_edges` (`outline.rs`), which counts an edge's uses by vertex index, so un-welding may outline an edge between two adjacent Gouraud polygons that is not outlined today; a fan's own diagonals stay used twice. The control in prototype step 4 counts outline triangles at `0` and `1`; if they differ, the prototype counts each copy as its original vertex when it numbers the world's edges, and says so.
- **Split polygons.** A fan split between the ground batch and the base batch, or cut by `prop_triangle`, stays welded; the census reports how many there are.
- **Size.** If the stream grows past the 8 MiB floor on a film, the buffer grows (ADR 0060); the cost step reports it.
