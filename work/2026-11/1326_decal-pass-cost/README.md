---
title: "Does the decal pass's per-pair normal and bounds recomputation dominate large shapes?"
started: 2026-11-30
issue: 1326
outcome: "Go: the decal pass is 99% of decode on the two large shapes timed, and a plane index cuts the largest 19x with identical output; landing it is #1419."
---

# Does the decal pass's per-pair normal and bounds recomputation dominate large shapes?

## Verdict

Go.
On the two timed shapes with thousands of polygons (ranks 0 and 7; the 4841-polygon shape at rank 288 was not timed), the coplanar-decal pass (`identify_coplanar_decals` + `decal_ties`) is about 99% of decode time.
A plane-indexed prototype cuts decode time about 19x on the largest shape and about 3x on a 4017-polygon shape, with identical flags and ties.
The prototype does not land here: it is on branch `neilsh/1326-decal-index-prototype` at `ecb8c74a`, and [#1419](https://github.com/neilsh/stunt-reel/issues/1419) lands it behind the `type:perf` A/B gate, with the bounds bucketing noted below.

## Question

Does recomputing each polygon's normal and bounds per pair in the coplanar-decal pass (`[I5]`) dominate decode time on large shapes, and can a precomputed facet index remove that cost while keeping output identical?

## Method

- Premise: wall-clock timing per shape, not instruction counts.
  `mise run icount` needs Valgrind, which this Windows machine lacks, so #1419 carries the icount and `mise run ab` runs.
- Corpus: 3432 unique binary shapes from 290 `.ALL` archives under the data root (`MODEL_xxxx.SOD` chunks, payload from 0x000C).
  The `corpus/siarchive` SOD files are text and unusable.
- Probe: [corpus-probe.rs.txt](corpus-probe.rs.txt), appended to `crates/stunt-core/src/sod/decal_tests.rs` with a temporary `pub(crate) mod all;` in `vfs/mod.rs`, neither committed.
  For each of the `PROBE_N` largest shapes by byte size, which does not track polygon count, it keeps the best of 3 repeats of each phase (VM, identify, ties) and, separately, the best of 3 full decodes.
  So the decal share, (identify + ties) / decode, compares minima from different repeats and can exceed 100%.
- Baseline: the probe run on base commit `b96b3e6` with [baseline-shim.rs.txt](baseline-shim.rs.txt) prepended, which points the probe's all-pairs reference at the code under test.
  Raw output: [baseline-rerun.txt](baseline-rerun.txt).
- Prototype: the probe run on `ecb8c74a` (branch `neilsh/1326-decal-index-prototype`), whose all-pairs reference is the pre-index code, copied into `decal_tests.rs`.
  Raw output: [indexed-probe.txt](indexed-probe.txt).
- Run: `PROBE_N=8 mise exec -- cargo test --release -p stunt-core corpus_probe -- --ignored --nocapture`, both on 2026-11-30.
- An earlier baseline, [baseline-probe.txt](baseline-probe.txt), came from a different probe, `sod::decal_probe_tmp::decal_probe`, whose source was not kept.
  Its rank-0 row reads `sum_ok=false`: identify plus ties (5562 ms) exceeds its decode (5464 ms), the best-of-3 artefact above.
  The table uses the rerun from the kept probe instead.
- Identity: the prototype's flags and ties are compared with the all-pairs reference over the 3432 corpus shapes and over 300 synthetic streams × 4 tolerance pairs (`indexed_decal_pass_matches_the_all_pairs_reference`, a permanent test on the prototype branch).

## Results (ms, best of 3; rank = shapes sorted by byte size, rank 0 largest)

| Shape | Polys | Version | identify | ties | decode | decal share |
|---|---|---|---|---|---|---|
| rank 0 | 25427 | baseline | 1253.7 | 4354.6 | 5663.3 | 99.0% |
| rank 0 | 25427 | indexed  | 230.1  | 62.2   | 296.3  | 98.7% |
| rank 7 | 4017  | baseline | 16.7   | 64.4   | 81.9   | 98.9% |
| rank 7 | 4017  | indexed  | 19.9   | 5.9    | 26.9   | 95.7% |

Identity on the prototype: `IDENTITY checked=3432 mismatches=0 decals=90347`.

Rank 0's decode is about 19x faster (5663 → 296 ms); rank 7's about 3x (81.9 → 26.9 ms), with identify slightly slower (16.7 → 19.9 ms).
Ranks 1–6 have 241–455 polygons and decode in 0.9–3.4 ms either way; the timings come from one Windows machine, so differences of that size are not read as findings.

## Ruled out

- Icount as the premise check: not run, since Valgrind is missing here (not a finding about the code).

## Open questions

- Bounds bucketing is not implemented.
  Rank 0's identify still takes 230 ms: its same-plane buckets are large, and the line branch scans all earlier output linearly.
  Both are in #1419.
- The A/B gate (`mise run ab`, and `mise run icount` on Linux) runs in #1419 before the prototype lands.
- Lives in: branch `neilsh/1326-decal-index-prototype`, `crates/stunt-core/src/sod/decal.rs` (`PlaneIndex`, `identify_coplanar_decals`, `decal_ties`), identity test in `crates/stunt-core/src/sod/decal_tests.rs`.
