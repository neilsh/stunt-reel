# Journal: the Gouraud walk's corners take the shape floors (#1595)

## 2026-12-02: the walk's corners drawn with the shape floors

- **Question**: does placing each walked Gouraud corner on its floored point (#1587's, landed by #1598, `SodVertex::floor_bias`), as its fan vertex already is, put the aircraft corners that sit a row below or a column right of `PLAYONE`'s ([`aircraft-shading.md` § 1](../../../research/parity/aircraft/aircraft-shading.md#1-what-the-differing-pixels-are), open question 2) where `PLAYONE` puts them, and does it raise the films?
- **Method**: since #1598 each shape vertex is drawn moved by its expected floors (`floored` in `mode13h.wgsl`), but `gouraud_index` projected the walk's corners from the unmoved points, so a walked polygon's coverage moved and its shade steps did not.
  `PLAYONE`'s column pass and shade pass walk one corner table, `work:0x4250`, which `0xC9D4` fills from each vertex's `(row, column)` and `0x99C1` overwrites with its 8.8 shade ([`terrain-shade.md` § 6](../../../research/playone-exe/terrain-shade.md#6-the-filler-writes-an-index-ramp)), so a polygon's shade walk starts from the corners its coverage does.
  The change stores each corner's `floor_bias` in `GpuCorner.position.w` and moves the corner by it (`floor_moved`) before `playone_pixel`.
  Track: evidence-backed, the shared table at `0xC9D4`/`0x99C1`; the floors' sizes stay #1587's `[Supported Inference]`.
  Switch `DBG_WALK_FLOOR=0` (the walk unfloored, as on `main` `fba47fa`; [`DBG_WALK_FLOOR.diff`](switches/DBG_WALK_FLOOR.diff), never committed), cloud lavapipe, swept with
  `mise run sweep -- --var DBG_WALK_FLOOR=0,1 --track evidence --record work/2026-12/1595_walk-corner-floors --topic 'walk floors' --target bomb:958-958 --target bomb:1904-1904 --target bomb:2850-2850 --target bomb:3158-3158 --target location:134-134 --target land:12-12 --images work/2026-12/1595_walk-corner-floors/images`,
  the targets being #1552's six paired shading frames.
- **Result** ([`sweeps/walk-floors.toml`](sweeps/walk-floors.toml)):
  - `balloon` 0.9440 to 0.9444 and `intro` 0.9568 to 0.9569; `ctry`, `land`, `traintnl`, `bomb` and `location` unchanged at four places; mean 0.9585 to 0.9586.
  - Targets: SSIM +0.0000, index agreement +0.0006 pooled over the six frames (attribution); worst target frame `bomb` 1904 -0.0001.
  - No frame falls by more than 0.005; the worst frame anywhere falls 0.0023.
  - Pictures, capture, baseline and the change from `f384c1d`'s tree with the switch: [`images/bomb-958-walk-floors.png`](images/bomb-958-walk-floors.png), [`images/bomb-1904-walk-floors.png`](images/bomb-1904-walk-floors.png), [`images/bomb-2850-walk-floors.png`](images/bomb-2850-walk-floors.png), [`images/bomb-3158-walk-floors.png`](images/bomb-3158-walk-floors.png), [`images/location-134-walk-floors.png`](images/location-134-walk-floors.png), [`images/land-12-walk-floors.png`](images/land-12-walk-floors.png).
  - The two films the sweep did not picture, at their most-raised frames, drawn by `mise run frame -- --film <film> --ticks <t> --var DBG_WALK_FLOOR=0,1 --software-only` on the same tree: [`images/balloon-617-walk-floors.png`](images/balloon-617-walk-floors.png) (+0.0048; the balloon's actor mismatches 2,836 to 2,073) and [`images/intro-3235-walk-floors.png`](images/intro-3235-walk-floors.png) (+0.0016).
  - The sweep's winner line: `winner: DBG_WALK_FLOOR=1 adopts (evidence, film means; target idx +0.0006 attribution; worst target frame -0.0001 bomb:1904)`.
- **Verdict**: adopted on the evidence-backed track; the gain is under the 0.002 noise floor, so the corners below are its evidence, not the scores.
- **Lives in**: [`aircraft-shading.md` § 1](../../../research/parity/aircraft/aircraft-shading.md#1-what-the-differing-pixels-are).

## 2026-12-02: with the floored walk, corners off PLAYONE's fall from 63 to 45

- **Question**: on #1552's six paired frames, how many of our walked corners sit off `PLAYONE`'s traced ones with the walk's floors and without, and which way?
- **Method**: [`render.sh`](render.sh) `<tag>` with [`switches/DBG_CORNER.diff`](switches/DBG_CORNER.diff) (#1552's switch rebased on `main` `fba47fa`, never committed) applied over the change, run with `DBG_WALK_FLOOR=0` (tag `base`) and without (tag `floor`), into `build/scratch/1595/` (not committed).
  [`moved.py`](moved.py) compares the two tags' corners ([`raw/moved.txt`](raw/moved.txt)).
  `PLAYONE`'s side was traced again in this cloud session by [`trace.sh`](trace.sh) `<film> <tick>` (#1552's plan and windows, the corpus `.FLM` beside the reference capture's `.ALL`, Patch #3, DOSBox-X 2026.10.01); LAND 12's run, with no stop tick, was stopped after 1,365 `GVPOLY` hits, its last line dropped, and BOMB 2850 traced twice, its first trace pairing at 83.1%.
  [`each.sh`](each.sh) `<tag>` runs #1552's `compare.py` on each frame against all its traces, pooled, and #1552's `summary.py` sums them: [`raw/compare-base.txt`](raw/compare-base.txt), [`raw/summary-base.txt`](raw/summary-base.txt), [`raw/compare-floor.txt`](raw/compare-floor.txt), [`raw/summary-floor.txt`](raw/summary-floor.txt).
- **Result**:
  - The six frames pair as in #1552, 92.5% to 99.0% (LAND 12 at traced frame 84, where #1552's run paired at 52).
  - Over the ten frames the floors move 43 of our 813 walked corners a row up and 22 a column left, none down or right.
  - On the six, without the walk's floors (`main` `fba47fa`, with #1598's floored coverage): 122 of our 123 walked faces match, of 452 corners 389 agree, 30 sit a row off (22 below `PLAYONE`'s, 8 above) and 33 a column off (27 right, 6 left); #1552 counted 66 of 460 before #1598.
  - With them: 407 agree, 22 a row off (4 below, 18 above) and 23 a column off (13 right, 10 left); 40 faces have a corner off, against 48.
  - Ramp-phase pixels on the six fall from 691 to 548 and shade-choice pixels from 342 to 276; the corners left still explain 256 of the 548 (408 of the 691 before) and 112 of the 276 (185 before).
- **Verdict**: control, answering the note's open question 2 in part: the floors `PLAYONE`'s integer registers lose, which our walk did not take, put 32 of the 63 corners off on `PLAYONE`'s (18 rows, 14 columns) and 14 that agreed off it (10 rows above, 4 columns left), as they only move a corner up or left and every offset is one, and take the below-and-right lean; with them 45 stay off, the columns no longer leaning (13 right, 10 left) and the rows now leaning up (18 above, 4 below), as if the expected floor (a quarter unit per `INTV`) overshoots some corners' own registers' floors (`[Hypothesis]`, no register traced per corner).
  `[Bounded Observation]`: six frames on three films, Patch #3, lavapipe.
- **Lives in**: [`aircraft-shading.md` § 1](../../../research/parity/aircraft/aircraft-shading.md#1-what-the-differing-pixels-are) and open question 2.
