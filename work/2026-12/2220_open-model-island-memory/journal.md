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

## 2026-12-10: Cutting a stream past the buffer limit

- **Question**: does #2220's panic still happen on `main`, and if not, what does a frame past the device's buffer limit do now?
- **Method**: release `stuntreel` at `3eb4035` (main) and with the change, cloud lavapipe (4 vCPUs, 15 GB; `max_buffer_size` 2,147,483,647 B), one run each, from the repository root with `--headless --force-open-models --look modern --report-memory --out-dir D`: SZ3 and SZ2 (siarchive `Films/MultiFLM/SZilla/`) at the issue's sweep ticks (`100..9850` step 150), at `--scenery-detail 1` and the default 32; SZ3 and SZ2 Mode 13h at tick 100.
  Stills compared with `cmp` between the builds, and, for ticks the change's runs did not reach, by mean colour difference against the `--scenery-detail 1` still of the same tick.
  For the cut itself, a scratch build capped the limit at 16 MiB and rendered SZ3 at ticks `100..9850` step 300 in Mode 13h, diagnostic and modern (`--scenery-detail 1`), compared with `cmp` against the uncapped build.
- **Result**: no panic and no validation error on any run.
  On `3eb4035`, every run finished (SZ3 and SZ2 at `--scenery-detail 32` peaked at 8,794.1 and 11,234.7 MiB), but the default-detail runs printed "world stream of 2448830008 B (SZ2: 2219555664 B) passes the device's 2147483647 B buffer limit" (once a run, for its first such frame): 3 SZ3 stills (ticks 5500, 5950, 6100) and 5 SZ2 stills (4450 to 4900, 5350) differed from the change's and drew no terrain, scenery or props, only the sky, fog and actors; 4 more (SZ3 8650, 8800; SZ2 5800, 5950), which the change's runs did not reach, looked the same by colour difference.
  Such a frame streams about 36 million vertices and 72 million outline indices from about 24,000 slice lists (the probes at SZ3 ticks 5950 and 6100): 2,884,265,560 B at 68 B a vertex and its apex and 4 B an index, against the 2,448,830,008 B of the first frame past the limit that the once-a-run message names.
  With the change, SZ3 tick 5950 draws its world at a 10,336.0 and a 10,352.9 MiB peak in two runs (13,006.8 MiB in a first version whose buffers also kept a CPU copy of what they held for the 4 KiB skip); in that version's scratch RSS probes RSS rose 2,764 MiB in the first frame's restage and 2,751 MiB in its write, and the second frame's write 5,687 MiB with nothing freed between (that the first frame's staging was still held is inferred, not isolated), and the 66-tick default-detail sweeps were killed by the container's limit after 52 (SZ3) and 38 (SZ2) stills, on the version without the CPU copy and again on the final build.
  At `--scenery-detail 1` (streams of 0.15 to 0.7 million vertices at SZ3's ticks 100, 4000 and 8000, by a scratch print) both sweeps were byte-identical to `3eb4035`, peaking 2,582.6 and 2,613.5 MiB.
  Logs: [`stream-cut-memory.txt`](stream-cut-memory.txt); the before-and-after stills are in the PR.
  With the 16 MiB cap, 16 of SZ3's 33 frames were cut into 2 to 7 buffers, none left a slice out, and every still matched the uncapped build in all three looks.
- **Verdict**: adopted; the panic no longer reproduces, the frames compared that had an undrawn world in its place now draw it, and a stream that fits one buffer draws byte-identically.
  The memory of a 36-million-vertex frame is what the stream costs; drawing repeated open models once each is #2263's.
- **Lives in**: [`lavapipe-render-workers.md` § 3](../../../research/render-perf/lavapipe-render-workers.md#3-memory-per-worker) and [ADR 0060's amendment](../../../docs/adr/0060-the-static-world-is-streamed-each-frame-not-uploaded.md#amendment-2026-12-10-a-stream-past-the-buffer-limit-is-cut-between-slices).
