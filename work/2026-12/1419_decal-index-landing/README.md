---
title: "perf(core): land the plane-indexed decal pass with bounds bucketing and the A/B gate"
started: 2026-12-01
issue: 1419
outcome: "Landed in #1470 and #1492: the decal pass indexes by plane, bounds and lines with a fixed hasher; identity holds on all 3432 corpus shapes, the 25427-polygon shape decodes in 110 ms against 268 ms, and the standard spans count 2.6 to 4.6% fewer instructions"
---

# perf(core): land the plane-indexed decal pass with bounds bucketing and the A/B gate

PR 1 of #1419 lands the prototype `neilsh/1326-decal-index-prototype` (the plane index, `8281518`) on `main`, with its doc fix (`dbbab33`) and its assert (`ecb8c74a`).
PR 2 (zero-normal facets, bounds bucketing inside plane cells and the line index) is recorded under [PR 2](#pr-2).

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

## PR 2

### What ran, on which commits

Base: `origin/main` at `ad98288` (PR 1's squash).
Branch `local/1419-pr2-opus`, four commits:

- `ca11599` perf(core): index zero-normal facets and line decals in the decal pass (design steps 1 and 3; cherry-picked from an earlier attempt's `95d9ffe`, reviewed line by line).
- `44c7d1c` perf(core): search large plane cells by bounds in the decal pass (design step 2, and two review fixes to `ca11599`).
- `1f5e78b` perf(core): keep small plane cells as plain lists in the decal pass.
- `7e0b2f8` perf(core): box a plane cell's bounds index in the decal pass.

The two review fixes in `44c7d1c`:

- The all-pairs scan reads an earlier polygon's `is_decal` on the output, which keeps an input that arrives already flagged; `ca11599`'s line index inserted only polygons the pass itself flagged, so it missed a line on a pre-flagged decal.
  It now inserts by the output flag, and `a_line_on_a_pre_flagged_decal_is_a_decal` fails without the fix.
- A NaN `normal_tol` passes `coplanar`'s normal test for every pair, while the plane cells were sized as for a tolerance of 0, guarded only by a `debug_assert`.
  A NaN tolerance now hands every query all earlier facets, and the reference tests run a `(NaN, 1e-4)` pair.

Step 2's design: a plane cell is a list of indices until it passes 64 members, then moves them into the same `BoundsIndex` the line lookup uses (a uniform grid keyed by each member's bounds widened by `plane_tol`, the expressions `bounds_overlap` compares against; cell width the members' median widest extent, at least `4 * plane_tol`; a cover cap of 64 cells, past which a member goes to a `wide` list and a query scans the cell; non-finite bounds go to `wide` or scan).
A grid entry carries the lowest cell of its member's cover, and a query reports a member only from the lowest cell both covers share, so no candidate is returned twice.
The exact `coplanar`, `overlaps_in_plane` and line arithmetic is unchanged; the line check reads the stored `Facet` normal, offset and bounds, which `Facet::of` computes with the expressions of `line_lies_on_facet`, kept as the tests' oracle.

### Gates

- `cargo test -p stunt-core --lib decal`: 25 tests pass on `7e0b2f8`, including the reference-identity tests on six tolerance pairs and a 500-facet stream (12 seeds) whose plane cells pass the grid threshold.
  Mutations checked by hand: querying a plane cell's grid with a point box, inserting members unwidened, dropping the NaN scan and reverting the pre-flagged fix each fail at least one test.
- `mise run check` passed on the branch before the `docs(work)` commit that adds this section.
- Release binaries by `mise run build-at`: `build/old/stuntreel` from `ad98288`, `build/step13` from `ca11599`, `build/final` from `7e0b2f8`; gitignored, not committed.

### Corpus probe

From [probe-pr2.txt](probe-pr2.txt): the probe as committed, plus counters of candidates in `identify_coplanar_decals`' identity call, run on `ad98288` and on `7e0b2f8` back to back.
The counter patch was not kept, so the candidate columns are a record of that run and cannot be rerun from this folder.

| Code | Identity | Plane queries | Plane candidates | Line queries | Line candidates |
|---|---|---|---|---|---|
| `ad98288` | `checked=420 mismatches=0 decals=2456` | 9231 | 110861 (12.0 per query) | 1528 | 59619 earlier polygons scanned (39.0 per line) |
| `7e0b2f8` | `checked=420 mismatches=0 decals=2456` | 9231 | 15857 (1.7 per query) | 1528 | 12835 (8.4 per line) |

The 2456 decals match on both commits.
PR 1's probe counted 2822 at `90bc8bd`; the commits since include #1468, which changed block geometry, and which change moved the count is not checked here.
The plane candidates fell by 95004, the `loose` list entries that step 1 removes.
On the eight largest of these shapes (277 polygons at most), identify plus ties took 0.30 to 0.78 ms on `ad98288` and 0.08 to 0.26 ms on `7e0b2f8`, best of 3 on one run each; none is the 25427-polygon shape behind the 230 ms figure.

### icount-suite (`ad98288` against `7e0b2f8`, medians of 3 repeats)

Exit 0, stores the same on every span; each span's summary and CSV are in [pr2/](pr2/).

| Span | Whole run, base to new | Outside glibc's allocator, base to new | Stores |
|---|---|---|---|
| LOCATION 3680..=3709 | 20,222,886,456 to 19,286,638,369 (-4.6296%, 120.0x the baseline's range) | 18,881,806,172 to 17,941,517,453 (-4.9799%, 526.9x) | same |
| INTRO 2500..=2529 | 12,824,178,897 to 12,494,197,548 (-2.5731%, 205.9x) | 11,926,093,865 to 11,596,122,227 (-2.7668%, 119.5x) | same |
| INTRO 1350..=1379 | 11,052,415,683 to 10,752,359,253 (-2.7148%, 95.6x) | 10,265,474,558 to 9,968,032,558 (-2.8975%, 96.2x) | same |

On LOCATION the two largest per-function falls against the base are SipHash's `DefaultHasher::write` (1,464,611,708 to 829,992,413) and `PlaneIndex::candidates` (441,489,810 to 146,924,324), from repeat 0 of [location-3680-summary.md](pr2/location-3680-summary.md).
The hasher fall comes with the plane map's switch to the fixed multiply-rotate hasher; how much of the remaining SipHash count belongs to which caller is not split here.

### ab (lavapipe, LOCATION span `3680..=3979`, 3 rounds, `ad98288` against `7e0b2f8`)

Run as PR 1's was, with `--icd /opt/lavapipe/lvp_icd.json`; output in [pr2-main-vs-head.csv](pr2/pr2-main-vs-head.csv) and [pr2-main-vs-head-summary.md](pr2/pr2-main-vs-head-summary.md).

- Output hashes: `frames`, `layers`, `palettes` and `shapes` SHA-256 are equal between the two builds on all three rounds.
- Loop ms, `main`: 2279.9, 2605.1, 2463.2 (median 2463.2); `head`: 2311.9, 2468.6, 2427.5 (median 2427.5, `-1.4%`).
- The ranges overlap, and three rounds are too few to tell a change from noise, so no loop-time claim is made; the decal pass runs at decode, outside the loop.
- Other load was at most 3% per row.

### Step 2 on its own (LOCATION, 2 repeats, baseline `ca11599`)

From [location-3680-step2-summary.md](pr2/location-3680-step2-summary.md); the baseline's range is 641,034 whole run and 60,814 outside the allocator.

| Build | Whole run against `ca11599` | Outside the allocator |
|---|---|---|
| `1f5e78b` (unboxed cell) | +5,269,928 (+0.0273%, 8.2x) | +4,517,371 (+0.0252%, 74.3x) |
| `7e0b2f8` (boxed cell) | -2,859,876 (-0.0148%, 4.5x) | -2,418,312 (-0.0135%, 39.8x) |

`44c7d1c`, which gave every plane cell a `BoundsIndex` inline, counted more than `ca11599` in an earlier three-variant run; that run was superseded, and its figures are not kept.
So on this span step 2 as landed is a small fall against steps 1 and 3; its purpose is the large same-plane cells of shapes this session does not have.

## What PR 2 does not claim

- No speed figure for a shape the probe did not time.
- No candidate counts on the full corpus: the run below used the probe as committed, without counters.

## PR 2: the full corpus on Neil's machine

The probe as committed ran on Neil's machine against its full data root, on `ad98288` and then on `30464c0` (PR 2's head before this section; its code is `7e0b2f8`'s), back to back with nothing else heavy running, each timing the best of 3 on one run.
Its stdout, transcribed from that run's report: [probe-pr2-full-base.txt](probe-pr2-full-base.txt) and [probe-pr2-full-head.txt](probe-pr2-full-head.txt).

- Identity on both: `checked=3432 mismatches=0 decals=89230 unique_shapes=3432`.
  The 1326 note counted 90347 decals on `b96b3e6`; which commit since moved the count is not checked here.
- The 25427-polygon shape: identify 204.795 to 61.195 ms, ties 50.922 to 41.560 ms, full decode 268.206 to 109.988 ms.
  The plan's target was the 1326 note's 230.1 ms identify for this shape on the prototype `ecb8c74a`, a run on another day; this run's 61.195 ms is about a quarter of it.
- The 4017-polygon shape: identify 18.457 to 9.775 ms, ties 5.258 to 8.919 ms, full decode 24.739 to 20.138 ms.
  `decal_ties` queries the `PlaneIndex` that PR 2 changed, so the rise may come from that change; one run each is too few to tell it from noise.
- The six other timed shapes (241 to 455 polygons): identify fell from 0.363–0.679 ms to 0.068–0.188 ms.
- On the 25427-polygon shape ties are now 41.560 of 109.988 ms of decode, so the tie loop (the plan's design step 4, not built here) is the next cost on that shape; it and the 4017-polygon rise are #1493.
