# Journal

## 2026-12-27: where a lavapipe frame goes, by stage and by what is drawn

- **Question**: what takes the time of a software-rendered frame, over every stage rather than pixel shading alone (#3636).
- **Method**: `main` at `9ca0ae3`, release build, 4-vCPU cloud container, `--software-only`; the modern look at 1280x960 (`--video` to take every frame) and Mode 13h at 320x200 with 185 view rows.
  Films: `POLICE.FLM` `0..=475` at `--fps 2`, `LOCATION` `3680..=3979` and `BALLOON` `0..=299` at `--fps 4`.
  Stages: [`run.sh`](run.sh) records `perf record -e cpu-clock` on Mesa 25.2.8 rebuilt from Ubuntu's source with `buildtype=debugoptimized` and `-DPROFILE -fno-omit-frame-pointer`; [`agg.py`](agg.py) keeps the frame loop's samples and sorts them by thread and symbol.
  Skips: [`probe.patch`](probe.patch) adds `STUNT_SKIP`, run by [`ablate.sh`](ablate.sh) on the stock driver.
  The traced no-outlines run used `run.sh` with `STUNT_SKIP=world_edge,inst_edge,ground_edge,decal_edge`.
- **Result**: [`stages.csv`](stages.csv) and [`skips.csv`](skips.csv).
  The rebuilt driver's `POLICE` loop ran 9146.7 to 9854.1 ms against the stock driver's 8840.3 to 8935.7 ms (two runs each, a first run of 19902.9 ms set aside).
- **Verdict**: control; a measurement, nothing adopted.
  On `POLICE` and `LOCATION` in the modern look outlines are the largest thing drawn, which is #3600's subject.
- **Lives in**: [`research/render-perf/lavapipe-frame-breakdown.md`](../../../research/render-perf/lavapipe-frame-breakdown.md).
