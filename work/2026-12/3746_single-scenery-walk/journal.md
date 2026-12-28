# Journal

## 2026-12-27: single-pass WalkPlan and unchanged-frame world cache (#3746)

- **Question**: how much CPU time does replacing the two-pass `VisibleWalk::split` with a flat forward-DFS pre-order `WalkPlan` (plus hoisted `Frustum` classification and a two-stage `CachedWorldStream` on `StreamedWorld`) save on moving and unchanged modern-look frames, and do stills and store hashes remain identical?
- **Method**: baseline `a9eb5af` against `e4181d3` on a 2-vCPU Antigravity cloud VM (`llvmpipe (LLVM 20.1.2, 256 bits)`).
  - *Instruction counts and Mode 13h store hashes*: `mise run icount -- --suite --out work/2026-12/3746_single-scenery-walk --baseline build/stuntreel-base --new build/stuntreel-new` (using `captures-f9644d05c118` from Drive, which differs from manifest pin `a172b8ea8ad2`, so hashes compare `base` against `new` rather than `expected/lavapipe.toml`).
    The wrapper command exited `-1` on the 10-minute notification timeout, after all three spans finished all 3 repeats of both `base` and `new` and wrote their `*-summary.md` files.
  - *Modern-look wall time*: scratch `STUNT_NOOP=1` build with `Instant::now()` timers around `prepare_view` and `collect_world_meshes` plus `STUNT_HOLD` and a cache-hit counter (removed before commit; verified distinct binary sha256s `16502f01...` for `base` and `df0e8e7f...` for `new`, and asserted `hits == 0` on every `base` run).
    Three interleaved rounds at 1280x960, `--look modern --force-open-models --player builds/patch3/PLAYONE.EXE`, dropping the first warm-up frame.
    Cases: `LOCATION` `1300:1400:4`, `LOCATION` `2350:2450:4`, `INTRO` `2500:2530:1`, `STUNT_HOLD=1300` (30 ticks), and `STUNT_HOLD=2350` (30 ticks).
    `POLICE` and `SZ3` community archives were not mounted in this VM.
  - *Modern-look PNG equivalence*: unmodified release builds `a9eb5af` vs `e4181d3` at 320x240, `--at-ticks 1300,1300,1320,2350,2350`, comparing SHA-256 of `tick_01300.png`, `tick_01320.png`, and `tick_02350.png`.
- **Result**:
  - *Modern-look `STUNT_NOOP=1` medians* ([`noop-ab.csv`](noop-ab.csv)):
    - `loc1300_move`: walk `12.486` → `1.383 ms/f` (**−88.9%**, 9.0× faster); `prepare` `25.105` → `12.548 ms/f` (**−50.0%**); 24 walks, 0 hits.
    - `loc2350_move`: walk `6.426` → `1.144 ms/f` (**−82.2%**, 5.6× faster); `prepare` `17.208` → `12.097 ms/f` (**−29.7%**); 24 walks, 0 hits.
    - `intro2500_move`: walk `1.049` → `0.203 ms/f` (**−80.6%**, 5.2× faster); `prepare` `7.074` → `5.958 ms/f` (**−15.8%**); 29 walks, 0 hits.
    - `loc1300_hold`: walk `12.554` → `0.000 ms/f` (**−100.0%**); `prepare` `21.512` → `0.986 ms/f` (**−95.4%**); 0 walks, 29 hits.
    - `loc2350_hold`: walk `6.161` → `0.000 ms/f` (**−100.0%**); `prepare` `15.373` → `0.096 ms/f` (**−99.4%**); 0 walks, 29 hits.
  - *Mode 13h `icount` (3 repeats each)* ([`location-3680-summary.md`](location-3680-summary.md), [`intro-2500-summary.md`](intro-2500-summary.md), [`intro-1350-summary.md`](intro-1350-summary.md)):
    - All four store hashes (`frames`, `layers`, `palettes`, `shapes`) matched identically across all 6 rows of every span.
    - Outside glibc's `malloc.c` and `memmove` (`???` llvmpipe JIT is ~47–53% of each run):
      - `location-3680`: `33,471,254,239` → `33,497,674,934` (`+26,420,695`, `+0.0789%`, `5.9x` baseline range), driven by the one-time `<WalkPlan>::push_subtree` build (`+31,472,330`), while the per-frame walk dropped from `VisibleWalk::collect_world` `11,882,647` to `GpuModel::collect_world_meshes` `2,279,882` (5.2× fewer instructions on repeat 0).
      - `intro-2500`: `41,819,407,816` → `41,817,396,274` (`-2,011,542`, `-0.0048%`, `0.7x` baseline range — within noise).
      - `intro-1350`: `32,120,151,310` → `32,119,780,907` (`-370,403`, `-0.0012%`, `0.1x` baseline range — within noise).
  - *Modern-look PNGs*: all 3 files matched byte-for-byte (`tick_01300.png` `49afad5ce46e`, `tick_01320.png` `fbad0e768bcc`, `tick_02350.png` `240316642c5a`), including the repeated cached draws of `1300` and `2350`.
- **Verdict**: adopted.
  Moving-frame walk fell by 80.6–88.9% on the three spans timed (well past the 50% target, so the `LodBranch` sibling-cache contingency was not taken for these spans), unchanged frames skipped 100% of world walks and reduced `prepare` by 95.4–99.4%, and all tested stills and store hashes matched identically.
  `POLICE`, `SZ3` and the web player were not measured here.
- **Lives in**: [`modern-cpu-frame.md`](../../../research/render-perf/modern-cpu-frame.md).
