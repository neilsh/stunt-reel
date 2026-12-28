# Journal

## 2026-12-28: the ground kept on the device (#3745)

- **Question**: does keeping seen ground on the device at least halve restage plus stream write on #3739's six spans, with the same pages, and how full does a 64 MiB cache get.
- **Method**: the branch against `main` at `f9eea69`, release builds in one 4-vCPU cloud container.
  *Timing*: [`probe.py`](probe.py) patches a scratch build of either tree with wgpu's noop backend and one timer around restage, ground placing and stream write; its build also needs `features = ["noop"]` on `stunt-render`'s `wgpu`.
  [`time.py`](time.py) runs five interleaved rounds at 1280x960, `--look modern --force-open-models`, and divides the time after the first restaged frame by the restaged frames after it.
  A frame that reuses the last one's world (#3746) restages nothing and is not counted.
  *Stills*: unpatched builds on lavapipe at 640x480, at Standard on POLICE, CTRY, LOCATION and SZ3 ticks and with `--sun-shadows --ambient-occlusion --clouds` on POLICE, CTRY and LOCATION ticks; 50 POLICE ticks (`0:500:10`) at 1280x960.
  *Mode 13h*: `mise run icount -- --suite`.
  *Whole films*: the timing build played LOCATION ticks 0–6500 and SZ3 ticks 0–9800 one by one at 640x480 and printed `Renderer::ground_cache_stats`.
  *Frame time*: five interleaved wall-clock runs of the unpatched builds over POLICE `0:500:10` at 1280x960 on lavapipe.
- **Result**:
  - Restage plus write ([`spans.csv`](spans.csv)) fell by 64–95%.
    SZ3 `5500:5600:4` and `400:500:4` restaged only one frame after the first, so those two rows are one sample a round.
  - Stills: every pair matched byte for byte, the 50 POLICE ticks included.
  - Mode 13h: the four store hashes matched in all three spans, and each instruction count moved inside its threshold ([`location-3680-summary.md`](location-3680-summary.md), [`intro-2500-summary.md`](intro-2500-summary.md), [`intro-1350-summary.md`](intro-1350-summary.md)).
  - Whole films: each cache allocated 67,108,856 (LOCATION) and 67,108,824 (SZ3) bytes; LOCATION filled at most 66,855,416 and reset once, SZ3 at most 60,864,216 with no reset, and neither streamed a frame's ground for passing the budget.
  - Frame time: `main` took a median 24.04 s (23.97–24.27), the branch 24.15 s (23.78–25.61).
  - The in-place `append` against the old one, both with the cache ([`append.csv`](append.csv), five rounds, ms per tick): POLICE and LOCATION within the runs' spread, SZ3 6180 0.18 against 0.14.
  - Reference films ([`reference-stores.txt`](reference-stores.txt)): `--look mode13h` whole stores of `ctry`, `intro`, `land`, `balloon`, `traintnl`, `bomb` and `location`, each with its captured `.ALL`, `--software-only --workers 4`, against `main`: `frames.zst`, `layers.zst`, `palettes.zst` and `shapes.zst` matched byte for byte.
- **Verdict**: adopted; restage plus write fell by more than half on each span, and the pages did not change.
  The in-place `append` is kept for the SZ3 gain.
  The web player and a real GPU were not timed.
- **Lives in**: [`modern-cpu-frame.md`](../../../research/render-perf/modern-cpu-frame.md) and [ADR 0060](../../../docs/adr/0060-the-static-world-is-streamed-each-frame-not-uploaded.md).
