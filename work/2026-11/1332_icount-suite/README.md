---
title: "CPU-side perf changes have no standard multi-span instruction-count check"
started: 2026-11-29
issue: 1332
outcome: "mise run icount-suite counts three standard spans on two builds in parallel; the first runs and their spreads are in lavapipe-instruction-counts.md section 7"
---

# CPU-side perf changes have no standard multi-span instruction-count check

Both six-run sets are in [`lavapipe-instruction-counts.md` § 7](../../../research/render-perf/lavapipe-instruction-counts.md#7-the-standard-suite)'s table: the spike's in `spike/`, the suite's own in this folder's CSVs and summaries.
The suite ran base and new as one binary, so each span's change is noise only.

## Provenance

* `spike/`: the three CSVs of set 1, run on 2026-11-29 (UTC) with `mise run icount` span by span (two labels of one binary, `target/release/stuntreel` built from `e8e4284`, 3 repeats each, three spans at once, `LP_NUM_THREADS=1`, 4-vCPU cloud container).
* `location-3680.csv`, `intro-2500.csv`, `intro-1350.csv` and their summaries: set 2, `mise run icount-suite` on that same binary as baseline and new.
* `view-ops.txt`: the `mise run flm-events` read of the seven films' view switches and slot creates.
