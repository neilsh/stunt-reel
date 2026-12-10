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
