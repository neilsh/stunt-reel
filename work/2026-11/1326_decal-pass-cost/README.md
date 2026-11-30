---
title: "Does the decal pass's per-pair normal and bounds recomputation dominate large shapes?"
started: 2026-11-30
issue: 1326
outcome: ""
---

# Does the decal pass's per-pair normal and bounds recomputation dominate large shapes?

## Verdict

Go. On the corpus, the coplanar-decal pass (`identify_coplanar_decals` + `decal_ties`) is most of
decode time on large shapes. A plane-indexed prototype cuts decode time about 20x on the largest
shape and about 3x on a 4k-polygon shape, with byte-identical flags and ties. Open a follow-up
`type:perf` issue for the A/B run and the bounds bucketing noted below.

## Question

Does recomputing each polygon's normal and bounds per pair in the coplanar-decal pass (`[I5]`)
dominate decode time on large shapes, and can a precomputed facet index remove that cost while
keeping output identical?

## Method

- Premise: wall-clock timing per shape, not instruction counts. icount needs Valgrind, which is
  unavailable on Windows, so the A/B gate is left to CI or a Linux machine (follow-up).
- Corpus: 3432 unique binary shapes from 290 `.ALL` archives under the data root
  (`MODEL_xxxx.SOD` chunks, payload from 0x000C). The `corpus/siarchive` SOD files are text and
  unusable. The probe source is kept in [corpus-probe.rs.txt](corpus-probe.rs.txt); it needs a
  temporary `pub(crate) mod all;` in `vfs/mod.rs`, which was not committed.
- Run: `mise exec -- cargo test --release -p stunt-core corpus_probe -- --ignored --nocapture`
  (probe source as in corpus-probe.rs.txt). Baseline is the original code; indexed is the prototype.
- Identity: the prototype's flags and ties are compared with an all-pairs reference
  (the original code) over the 3432 corpus shapes and 300 synthetic streams × 4 tolerance pairs
  (`indexed_decal_pass_matches_the_all_pairs_reference`).

## Results (ms, rank = shapes sorted by size, rank 0 largest)

| Shape | Polys | Version | decal (identify) | ties | decode |
|---|---|---|---|---|---|
| rank 0 | 25427 | baseline | 1257.7 | 4305.0 | 5464.1 |
| rank 0 | 25427 | indexed  | 212.1  | 53.5   | 277.0  |
| rank 7 | 4017  | baseline | 16.1   | 62.3   | 80.5   |
| rank 7 | 4017  | indexed  | 19.1   | 5.7    | 26.5   |

Raw outputs: [baseline-probe.txt](baseline-probe.txt), [indexed-probe.txt](indexed-probe.txt).
Identity: `IDENTITY checked=3432 mismatches=0`.

Rank 0 is about 20x faster in decode; rank 7 is about 3x faster, with identify slightly slower
(16 → 19 ms, single run, Windows). Small shapes (under about 500 polys) are within noise.

## Ruled out

- Icount as the premise check: not run, Valgrind unavailable on Windows (not a finding about the
  code).

## Open questions

- Bounds bucketing is not implemented. Rank 0 identify is still 212 ms: its same-plane buckets are
  large and the line branch scans all earlier output linearly.
- icount A/B on Linux CI before any merge claim beyond wall-clock.
- Lives in: `crates/stunt-core/src/sod/decal.rs` (`PlaneIndex`, `identify_coplanar_decals`,
  `decal_ties`); identity test in `crates/stunt-core/src/sod/decal_tests.rs`.
