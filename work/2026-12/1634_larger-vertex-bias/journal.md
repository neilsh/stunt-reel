# Journal: a larger up-and-left vertex bias (#1634)

## 2026-12-02: the bias sweep on lavapipe

- **Question**: is a uniform up-and-left vertex bias larger than #1241's `4/256` pixel a fidelity lever on the canonical lavapipe ([`lavapipe-pixel-centres.md`](../../../research/parity/lavapipe/lavapipe-pixel-centres.md) open question 3), now that the outline cull reads each polygon's own projections?
- **Method**: `main` `b7c2039` (crates tree `34ce858f`) with a temporary switch, [`switches/DBG_BIAS.diff`](switches/DBG_BIAS.diff) (uncommitted): `DBG_BIAS=<n>` replaces the pixel centre `0.5` in `playone_vertex` and `snap_edges` by `0.5 - n/256` on both coordinates, so every vertex those two place moves `n/256` pixel up and left (`snap_disc` and the unplaced paths keep theirs); `0` leaves `mode13h.wgsl` as on `main`.
  Canonical lavapipe in a cloud container, every reference film:
  `mise run sweep -- --var DBG_BIAS=0,8,16,32,64 --track heuristic --record work/2026-12/1634_larger-vertex-bias --topic "larger vertex bias" --keep-best`.
  - **Track**: heuristic; `PLAYONE`'s filler includes every side of a polygon ([`sod-vm-spans.md`](../../../research/playone-exe/sod-vm-spans.md#polygon-spans-include-both-ends)), so no rule read out of `PLAYONE.EXE` backs a uniform shift.
  - **Target**: none; a global lever has no defect frames, and picking frames after the sweep would be circular.
  - **Values**: one sixty-fourth (#1241's) is already swept, so 1/32, 1/16 (the open question's point), 1/8 and 1/4 pixel; the bias alone, without x-major diagonals, as the open question measured it.
- **Result** ([`sweeps/larger-vertex-bias.toml`](sweeps/larger-vertex-bias.toml); `mise run judge -- --recheck` prints the same winner line):
  - `winner: none adopts (best DBG_BIAS=8: film means short of +0.002 each or +0.004 on one)`.
  - The baseline reproduces `expected/lavapipe.toml`'s pins (CTRY 0.9722, LAND 0.9624, LOCATION 0.9480).
  - SSIM change per film against the baseline:

    | Bias | CTRY | INTRO | LAND | BALLOON | TRAINTNL | BOMB | LOCATION | Frames down >0.005 | Worst frame |
    |---|---|---|---|---|---|---|---|---|---|
    | 8/256 | -0.0010 | -0.0005 | +0.0003 | +0.0001 | +0.0005 | -0.0003 | +0.0002 | 15 | -0.0127 |
    | 16/256 | -0.0021 | -0.0013 | -0.0006 | -0.0005 | +0.0000 | -0.0014 | -0.0010 | 101 | -0.0127 |
    | 32/256 | -0.0050 | -0.0039 | -0.0037 | -0.0024 | -0.0021 | -0.0042 | -0.0043 | 643 | -0.0268 |
    | 64/256 | -0.0116 | -0.0108 | -0.0087 | -0.0079 | -0.0086 | -0.0109 | -0.0132 | 1232 | -0.0656 |

  - No film rises by 0.002 at any bias; at 16/256 every film but TRAINTNL (+0.0000) falls, and CTRY's fall at 16/256 (-0.0021) and every film's at 32/256 and 64/256 fail the film-mean guard.
  - 8/256's 15 listed falls: LAND 266, 375, 628, 870 and 948, BOMB 3312, 3422, 3433, 3455, 3466 and 3477 (3455 to 3477 are frames #1241's bias lost too), LOCATION 584, 2696, 5578 and 6326.
    At LAND 266, the worst (-0.0127), terrain mismatch rises from 367 pixels to 565 at 8/256 and 460 at 16/256 along the hills' upper edges, while prop and actor pixels hardly move ([still](images/land-266-larger-vertex-bias-guard.png); capture, then `DBG_BIAS=0`, 8 and 16, renders from `b7c2039` under the switch).
    `[Hypothesis]`, not traced: a shift up and left moves edges that run through pixel centres to the other side of them, and `PLAYONE`'s filler, which includes every side, keeps them.
  - Open question 3's `(-16, -16)/256` rise (+0.0001 to +0.0016 per film) was measured on `main` `27fab8c5`, and at `b7c2039` the same bias loses 0.0000 to 0.0021 per film; the sign changed across everything between the two trees (the baselines moved too, CTRY 0.9477 to 0.9722), of which #1241's outline cull on each polygon's own projections is one part, not isolated.
  - **Class agreement** was not measured: only a bias that adopts on lavapipe goes to the GPU ([ADR 0055](../../../docs/adr/0055-fidelity-pins-on-lavapipe-and-agreement-is-measured-apart.md)).
- **Verdict**: rejected; none of the four biases adopts on lavapipe, and SSIM falls further the larger the bias (mask IoU moves by 0.0006 at most in the sweep's four-place table; index agreement was not read).
- **Lives in**: [`lavapipe-pixel-centres.md`](../../../research/parity/lavapipe/lavapipe-pixel-centres.md) Ruled out.
