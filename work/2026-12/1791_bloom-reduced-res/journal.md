# Journal: modern bloom at reduced resolution

## 2026-12-05: A quarter-resolution first bloom level

- **Question**: which cut to the bloom chain (`renderer/post.rs`) about halves what bloom adds to the lavapipe loop under `--look modern`, keeping the halo's look?
- **Method**: on `main` `0402b19d`, a temporary switch set the first level's divisor (`DBG_BLOOM_FIRST`, 2 or 4) and the last level's row bound (`DBG_BLOOM_ROWS`, 32 or 64).
  Each run: `stuntreel --headless --look modern --software-only --width 320 --height 200 --viewport-rows 185 --fps 50 --video <file>.mkv --report-timing` on `INTRO 2500..=2559` and `CTRY 840..=899` ([`t.sh`](t.sh)), the `loop` phase taken.
  Variants interleaved, 4 rounds ([`rounds.sh`](rounds.sh), [`variant-rounds.txt`](variant-rounds.txt)); then the `main` build against the branch, bloom on and `--no-bloom`, 14 rounds ([`ab.sh`](ab.sh), [`main-vs-branch-rounds.txt`](main-vs-branch-rounds.txt)).
  Other agents' GPU test runs held the 4-vCPU cloud machine at a load average of 22 to 37 throughout.
  Cachegrind instruction counts of 20 ticks, one run per cell, whole process ([`instruction-counts.txt`](instruction-counts.txt)).
  Stills: `-o` at INTRO 2700 (an explosion) and CTRY 100 (near-white wing facets), cropped and scaled 3x.
- **Result**:
  - *Variants* (bloom's added loop ms over 60 frames, median less the `--no-bloom` median): main's chain INTRO 214.8, CTRY 190.5; first level a quarter 96.9 and 66.5; last level at most 64 rows 235.5 and 186.7; both 41.4 and -37.4.
    `main`'s chain less the quarter first level is positive in 4 of 4 rounds on both films; the bloom-on ranges are disjoint on CTRY (1,449.8 to 1,585.3 against 1,356.2 to 1,407.9 ms) and overlap on INTRO (1,666.5 to 1,738.3 against 1,417.3 to 1,732.7 ms).
  - *Main against the branch* (the quarter first level), 14 rounds: INTRO 253.4 to 104.4 ms, CTRY 290.2 to 220.4 ms; paired by round, the added cost is lower on the branch in 11 of 14 rounds on INTRO and 8 of 14 on CTRY, and each variant's rounds spread 357.1 to 1,135.0 ms with the bloom-on ranges overlapping on both films, so neither film's cut resolves in this run.
  - *Instruction counts*: INTRO bloom added 1,433 M on `main` and 555 M on the branch; CTRY's `--no-bloom` counts on `main` and the branch, whose no-bloom paths match, differ by 782 M, and by that floor `main`'s INTRO cost resolves and the branch's 555 M does not; `main`'s 878 M excess over the branch clears the floor by only 96 M, on one run per cell, and no CTRY cost resolves.
  - *Look*: at 320x200 the quarter first level keeps the halo's reach (the chain still ends at 40x25) and its pictures are hard to tell from `main`'s; ending at one 80x50 level tightens the halo.
    ![INTRO 2700: no bloom, main, this branch, one level](images/intro-2700-bloom.png)
    ![CTRY 100: no bloom, main, this branch, one level](images/ctry-100-bloom.png)
  - Raising the row bound to 64 alone saved nothing that resolves: it drops the smallest level, whose passes are cheap.
- **Decision**: `BLOOM_FIRST_DIVISOR = 4`, row bound kept at 32.
  The branch's stills are byte-identical to the `DBG_BLOOM_FIRST=4` ones.
- **Open**: a timing on a quiet machine, to confirm the cut on both films.
