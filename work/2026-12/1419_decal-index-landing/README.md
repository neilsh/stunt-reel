---
title: "perf(core): land the plane-indexed decal pass with bounds bucketing and the A/B gate"
started: 2026-12-01
issue: 1419
outcome: ""
---

# perf(core): land the plane-indexed decal pass with bounds bucketing and the A/B gate

PR 1 of #1419 lands the prototype `neilsh/1326-decal-index-prototype` (the plane index, `8281518`) on `main`, with its doc fix (`dbbab33`) and its assert (`ecb8c74a`).
PR 2 (bounds bucketing and the line index) is not in this folder's scope yet.

## What ran, on which commits

Base: `origin/main` at `90bc8bd`.
The three prototype commits were cherry-picked onto the branch `claude/project-thread-t0c0m9` with their messages kept, each with a Conventional Commit subject.

- `c4a5bff` perf(core): index the coplanar-decal pass by plane (#1326) (from `8281518`)
- `5cfb282` docs(core): name the offset bound in Facet::loose (#1326) (from `dbbab33`)
- `4f49007` refactor(core): assert finite-or-infinite decal tolerances (#1326) (from `ecb8c74`)

Conflicts resolved as the plan says.
`decal_tests.rs` keeps `main`'s `spheres_are_never_decals` and the prototype's all-pairs reference and `indexed_decal_pass_matches_the_all_pairs_reference`, with the prototype's `use` import.
The `work/2026-11/1326_decal-pass-cost/` paths take `main`'s files, so `work/` is unchanged from `origin/main` there.
`decal.rs` auto-merged and keeps `main`'s `front_normal` (with `|| poly.sphere`) and `main`'s doc comment.

## Gates

- `mise run check-rust` (fmt, check matrix, lint, doc, test-rust) passed on `HEAD` (`4f49007`), 5 of 5 steps.
  `sod::decal_tests::indexed_decal_pass_matches_the_all_pairs_reference` and `sod::decal_tests::spheres_are_never_decals` both `ok`.
- Release binaries: `build/old/stuntreel` from `origin/main` (`90bc8bd`, `mise run build-at`), `build/new/stuntreel` from `HEAD` (`4f49007`).
  Both are gitignored build outputs, not committed.
- `mise run icount-suite` on the three standard spans, baseline `build/old/stuntreel`, new `build/new/stuntreel`, 3 repeats per span.
  Exit 0.
  Store hashes are the same on every span (`stores: same` in each span's section).
  Its per-span verdicts, printed to the console and not kept in a file, were all "moved down"; recomputed from the CSVs, all three still read "moved down".
  Each span's figures are in [location-3680-summary.md](location-3680-summary.md), [intro-2500-summary.md](intro-2500-summary.md) and [intro-1350-summary.md](intro-1350-summary.md), with CSVs beside each.
- `mise run ab` on lavapipe, span `3680..=3979` (the `LOCATION` cell), `--rounds 3`, `--icd /opt/lavapipe/lvp_icd.json` (the cloud image's lavapipe; the data root has no `tools/mesa-25.2.8`), output in [main-vs-head.csv](main-vs-head.csv) and [main-vs-head-summary.md](main-vs-head-summary.md).
  The first attempt failed at the default ICD path and wrote nothing; it was rerun with the explicit path and no other change.

## Results

### icount-suite (Cachegrind instruction counts, medians of 3 repeats)

| Span | Whole run, base to new | Outside glibc's allocator, base to new | Stores |
|---|---|---|---|
| LOCATION 3680..=3709 | 19,661,155,503 to 19,664,577,558 (+0.017%) | 18,378,606,275 to 18,354,279,602 (-0.132%) | same |
| INTRO 2500..=2529 | 12,207,931,955 to 12,199,998,273 (-0.065%) | 11,348,676,803 to 11,333,432,550 (-0.134%) | same |
| INTRO 1350..=1379 | 10,599,974,423 to 10,595,082,348 (-0.046%) | 9,840,980,870 to 9,828,289,970 (-0.129%) | same |

The change outside the allocator is about a tenth of a percent of each whole run; this run does not split the decal pass out of the whole run, so how much of the standard spans is decode is not measured here.
The whole-run change on LOCATION (+3.4 M instructions) is inside the baseline's repeat range (`0.4x` it), so no regression is claimed there.
On INTRO 2500 and INTRO 1350 the whole run fell by more than the baseline's range (`1.9x` and `5.9x` it).

### ab (lavapipe, LOCATION span, 3 rounds, interleaved)

- Output hashes: `frames`, `layers`, `palettes` and `shapes` SHA-256 are equal between `main` and `head` on all three rounds, and every row's stores column reads `same`.
- Loop ms, `main`: 2157.1, 2420.9, 2141.3 (median 2157.1).
- Loop ms, `head`: 2338.2, 2191.2, 2306.8 (median 2306.8, `+6.9%` on the median).
- The ranges overlap (`main` 2141 to 2421, `head` 2191 to 2338), and three rounds are too few to tell a change from noise.
  The timing does not show a speed-up on this span, and this run does not claim one or a loss.
  Other load was at most 1% per row.

### Corpus probe (identity and timing on the shapes this cloud session has)

- `IDENTITY checked=420 mismatches=0 decals=2822 unique_shapes=420`, from [probe-pr1.txt](probe-pr1.txt).
- Shapes checked: 420 unique shapes from the archives this cloud session has, not the 3432-shape corpus that the 1326 note used.
  The full-corpus identity check (3432 shapes, 90347 decals in the 1326 note) is left for a machine with all 290 archives.
- The timed rows are the 8 largest of those 420 shapes (by bytes), best of 3 on `HEAD`.
  The largest here is 22126 bytes and 277 polygons, so none is the 25427-polygon shape that the 230 ms figure in the plan came from, and these timings are not that figure.
  Identify plus ties was 0.7 to 1.2 ms per shape on the largest eight; no all-pairs baseline timing was run in this PR's gate, so no before-and-after figure is claimed from the probe.
- The probe is `work/2026-12/1419_decal-index-landing/corpus-probe.rs.txt`, changed only to read `STUNT_DATA_ROOT/corpus`; the temporary `pub(crate) mod all;` and the appended probe were reverted before commit.

## What is not claimed

- No speed-up claim for the standard spans or for the 25k-polygon shape: the icount change is a fraction of a percent, and the ab timing is inside noise.
- The corpus-wide identity result (3432 shapes) is not run here.
- PR 2's bucketing and line index are not measured here.
