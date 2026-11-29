---
title: "CPU-side perf changes have no standard multi-span instruction-count check"
started: 2026-11-29
issue: 1332
outcome: "mise run icount-suite counts three standard spans on two builds in parallel; the first runs and their spreads are in lavapipe-instruction-counts.md section 7"
---

# CPU-side perf changes have no standard multi-span instruction-count check

The spike's 6-run set is the first table of [`lavapipe-instruction-counts.md` § 7](../../../research/parity/lavapipe-instruction-counts.md#7-the-standard-suite); this folder's CSVs and summaries are the second.
The suite ran base and new as one binary, so each span's change is noise only.
