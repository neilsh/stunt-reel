# Journal: the open-model island's memory (#2220)

## 2026-12-10: Taking the world mesh instead of copying it

- **Question**: does moving the world mesh into the renderer, rather than copying it while the scene keeps its own, lower a render's peak memory and leave every output byte-identical?
- **Method**: release `stuntreel` built at `70ea279` (main) and at #2220's first change, run one after the other on a cloud session's lavapipe (4 vCPUs, 15 GB), each with `--headless --software-only --force-open-models --report-memory --out-dir D` from the repository root: CTRY (stisldem `VAULT/CTRY.FLM`) ticks 100, 700, 1100 and INTRO ticks 300, 1350, 2500, each with `--look mode13h` and with `--look modern --scenery-detail 1`, and siarchive `Films/MultiFLM/SZilla/SZ3.FLM` with `--look modern --scenery-detail 1 --at-ticks 100,4000,8000`; then SZ2 with the SZ3 flags on the change alone.
  The outputs were compared with `diff -r` and `sha256sum`.
- **Result**: every render store and still matched byte for byte; only the logs differ ([`memory.txt`](memory.txt)).
  Peaks (main, then the change): CTRY Mode 13h 948.8 and 947.6 MiB, CTRY modern 1,097.9 and 1,088.4 MiB (world 181,055 vertices), INTRO Mode 13h 1,734.1 and 1,385.1 MiB, INTRO modern 1,867.8 and 1,529.7 MiB (10,396,691 vertices), SZ3 modern 8,796.1 and 5,587.9 MiB (83,191,141 vertices).
  For INTRO and SZ3, main's peak is the "renderer opened" reading, before the scene's mesh is freed; with the change "renderer opened" reads about what main's "world mesh released" did (SZ3 5,268.9 against 5,271.3 MiB).
  SZ2 (120,188,482 vertices), which the plan's run saw killed at 12.3 GB at `0aa19f1` (SZ2 was not re-run on main here), rendered its three stills with a 7,521.2 MiB peak.
  A second round checked the `.ALL` path the parity loop scores: CTRY and INTRO with their own `.ALL` (no `--force-open-models`), Mode 13h, the whole film at `--frame-step 10` (135 and 383 frames), gave byte-identical stores on main and the change; and SZ2 rendered the sweep's 66 ticks (`100..9850` step 150) with an 8,271.8 MiB peak.
- **Verdict**: adopted; it changes no output and removes the second copy of the world during the open, and the window, which never freed the scene's copy, now holds one.
- **Lives in**: [`lavapipe-render-workers.md` § 3](../../../research/render-perf/lavapipe-render-workers.md#3-memory-per-worker).

## 2026-12-10: Sharing the part of a mesh off the ground plane

- **Question**: does sharing the off-ground triangles of a gated prop mesh that also has flat ones, keyed by shape, mesh and the triangles the placement lays flat, cut the open-model island's baked vertices and peak memory, and leave every output byte-identical?
- **Method**: release `stuntreel` built at `1fce643` (main) and at the change, run one after the other on a cloud session's lavapipe (4 vCPUs, 15 GB) with `--headless --software-only --report-memory --out-dir D` from the repository root: CTRY and INTRO (stisldem `VAULT/`) with `--force-open-models` at ticks 100, 700, 1100 and 300, 1350, 2500, and SZ3 (siarchive `Films/MultiFLM/SZilla/`) at ticks 100, 4000, 8000, each with `--look mode13h` and with `--look modern --scenery-detail 1`; CTRY and INTRO with their own `.ALL`, Mode 13h, `--frame-step 10`; SZ2 with SZ3's modern flags.
  The outputs were compared with `diff -r` and `sha256sum`.
- **Result**: every store and still matched byte for byte but one modern still, SZ3 tick 100, where 4 of 76,800 pixels moved by 1 to 3 levels, the same on a re-run.
  A scratch switch that builds with `Bake::All` rendered that still exactly as the change does: main's shared meshes kept the shape's `true_colour` and `smooth_normal`, which the bake (`push_prop_mesh`) clears, so a shared tree drew a little differently from a baked one; `shared_mesh` now clears them too and the identity test's fixture carries them.
  The un-baked nodes rose from 27, 8,212 and 10,367 to 196, 25,883 and 39,222 (CTRY, INTRO, SZ3), on 82, 425 and 795 shared meshes; the mesh holds 19,730, 465,972 and 1,435,994 vertices of the 181,055, 10,396,691 and 83,191,141 the `world:` line counts as baked.
  Peaks (main, then the change), MiB: CTRY Mode 13h 954.1 and 946.1, modern 1,103.2 and 1,086.8; INTRO Mode 13h 1,377.7 and 989.7, modern 1,534.3 and 1,150.8; SZ3 Mode 13h 5,423.9 and 1,598.9, modern 5,586.9 and 1,734.9; SZ2 modern 7,515.9 and 1,918.1 (120,188,482 vertices counted, 2,630,249 held); CTRY and INTRO `.ALL` 281.4 and 272.2, 348.4 and 350.0.
  Logs: [`sharing-memory.txt`](sharing-memory.txt).
- **Verdict**: adopted; SZ3's peak falls to about a third and SZ2's to about a quarter, Mode 13h and the `.ALL` path unchanged.
  The byte-identical requirement is waived for the 4 SZ3 modern pixels, which now match `Bake::All`.
- **Lives in**: [`lavapipe-render-workers.md` § 3](../../../research/render-perf/lavapipe-render-workers.md#3-memory-per-worker).

## 2026-12-10: Dropping the round trees' hidden crown faces

- **Question**: what does dropping the round-tree triangles hidden inside another clump save, and how many pixels does it move?
- **Method**: release `stuntreel` at `f50eb31` (main) and with each cut in `lowpoly_tree.rs`, cloud lavapipe, one run each, with the first entry's CTRY, INTRO and SZ3 `--force-open-models` stills in Mode 13h and modern `--scenery-detail 1`; pixels compared per still; `mise run prop-sheet` of the six round-tree ids in `data/open/props/nature.toml`.
- **Result**: the prototype's cut, a triangle whose centroid lies inside another clump shrunk by `1 - irregularity`, took a round tree from 1,776 to 966 triangles and SZ3's counted world from 83,194,705 to 52,727,365 vertices, but left thin gaps where two clumps meet on the prop sheet: the review's probe found 148 of its 810 dropped faces with a corner outside every other clump's largest jittered extent.
  The cut adopted drops a triangle only when all three corners lie inside one other clump shrunk to the ellipsoid inside its faces at the least jitter (`1 - irregularity` of the rounded icosahedron's inradius): 1,479 triangles, each of the eight variants alike, and no gap on the prop sheet.
  With it, the vertices counted fell from 181,055 to 168,581 (CTRY), 10,396,691 to 9,514,601 (INTRO) and 83,194,705 to 72,023,347 (SZ3); the mesh holds what it did (SZ3 1,435,862 on both), the cut landing in the shared meshes.
  Peaks, MiB: SZ3 modern 1,733.1 to 1,717.3 and Mode 13h 1,598.1 to 1,551.9; INTRO Mode 13h 991.9 to 987.8 and modern 1,150.9 to 1,143.6; CTRY Mode 13h 942.6 to 935.8 and modern 1,087.3 to 1,077.8.
  Of the 18 stills, 3 moved: SZ3 tick 100 by 17 (modern) and 150 (Mode 13h, the store's second-2 preview) of 76,800 pixels, and CTRY tick 1100 Mode 13h by 58.
- **Verdict**: adopted, the gap-free cut; the round tree's mesh is no longer closed, which `every_generator_is_closed` now exempts.
- **Lives in**: [`lavapipe-render-workers.md` § 3](../../../research/render-perf/lavapipe-render-workers.md#3-memory-per-worker).
