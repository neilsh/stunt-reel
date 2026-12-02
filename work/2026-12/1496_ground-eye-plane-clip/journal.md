# Journal

## 2026-12-01: spike, which vertex moves the shore

- **Question**: does the slide's change of clip `w` pivot `location`'s left shore (the first plan's hypothesis), or the snap itself?
- **Method**: a throwaway `DBG_SHORE` switch on `1f885c4`, on lavapipe in a cloud session: `1` draws the Mode 13h ground pass through `vs_terrain` and `fs_terrain` (true `w`, plane depth per fragment); `2` leaves every class-2 ground vertex unsnapped; `3` and `4` leave unsnapped only those whose clip `w` is above or at most 30, 100, 300 or 1000 m. [`scripts/shore.py`](scripts/shore.py) reads the lowest non-ocean row in columns 40 and 80.
- **Result**: `1` changed 0 pixels at 6469, 6480, 6524, 6535 and 6546. `2`, and `3` at 300 m, put the shore within 1 to 2 rows of the capture; `4` changed nothing at 30, 100 and 300 m, and at 1000 m fixed only 6546. The culprit vertex lies beyond 1 km at 6469 to 6535 and between 300 m and 1 km at 6546. Unsnapping far vertices is no fix: at 6535 the terrain mismatch falls from 1,564 pixels to 214 but the ocean's rises from 567 to 680, and § 2's ties are lost. The table: [#1496's spike comment](https://github.com/neilsh/stunt-reel/issues/1496#issuecomment-7322854311).
- **Verdict**: the first plan's hypothesis is rejected. The cause is a far vertex's sub-pixel x/y snap on an edge whose other end is behind the eye: the GPU clips the snapped segment, which pivots about the far pixel.

## 2026-12-01: clip the ground at the eye plane before the snap

- **Question**: does cutting the ground list's triangles at `w = near` on the CPU, before the shader snaps their vertices, bring the shore to the capture's, and should the cut take every flat-coloured ground triangle or terrain only?
- **Method**: `EyeClip` in `world_stream.rs`, applied to the world draw's ground list in the Mode 13h look; a temporary `DBG_GROUND_CLIP` (`0` main, `1` every flat-coloured ground triangle and outline edge, `2` terrain only). Track: evidence (`PLAYONE` clips a polygon in view coordinates before it projects and truncates, `sod-vm-lines-spans.md` § 8.13, `0xC50E` and `0xC6AF`, and § 8.14). Quoted before the run: `mise run sweep -- --var DBG_GROUND_CLIP=0,1,2 --track evidence --target location:6469-6546 --record work/2026-12/1496_ground-eye-plane-clip --topic ground-eye-plane-clip --images work/2026-12/1496_ground-eye-plane-clip/images`.
- **Result**: the shore, on lavapipe, `DBG_GROUND_CLIP=0,1,2` through `mise run frame -- --film location --ticks 6469,6480,6524,6535,6546 --software-only` and [`scripts/shore.py`](scripts/shore.py):

  | tick | capture | `0` (main) | `1` | `2` |
  |---|---|---|---|---|
  | 6469 | 101, 69 | 114, 81 | 100, 70 | 100, 70 |
  | 6480 | 96, 69 | 105, 75 | 96, 69 | 96, 69 |
  | 6524 | 95, 68 | 105, 75 | 95, 68 | 95, 68 |
  | 6535 | 94, 68 | 108, 77 | 95, 69 | 95, 69 |
  | 6546 | 95, 69 | 108, 77 | 95, 69 | 95, 69 |

  Both cut forms land within one row of the capture in all ten readings, closer than every vertex unsnapped (the spike: within two).
  The sweep ([`sweeps/ground-eye-plane-clip.toml`](sweeps/ground-eye-plane-clip.toml)): film means for `1` against `0` are `ctry` level (0.9505), `intro` 0.9267 to 0.9270, `land` 0.9439 to 0.9443, `balloon` level (0.9146), `traintnl` 0.9221 to 0.9222, `bomb` 0.9333 to 0.9334 and `location` 0.9243 to 0.9249; `2` scores the same or 0.0001 to 0.0003 lower on each.
  The target (`location` 6469 to 6546) rises by +0.0124 SSIM and +0.0167 index agreement under both, its worst frame +0.0017 (`location` 6502).
  One frame falls by more than 0.005 under `1`: `intro` 2608 (−0.0051), where the props' mismatch grows from 1,046 to 1,211 pixels (the legend of the [picture](images/intro-2608-ground-eye-plane-clip-guard.png)) along the near edge of the sand strip under the biplane, at the view's bottom right; `2` leaves the frame unchanged, so `[Hypothesis]`: that strip is a flat prop of the ground list whose edge reaches behind the eye; neither the prop nor the capture's edge there was traced.
  Pictures of the winner: [6469](images/location-6469-ground-eye-plane-clip.png), [6502](images/location-6502-ground-eye-plane-clip.png), [6546](images/location-6546-ground-eye-plane-clip.png).
- **Verdict**: `1` adopts: "DBG_GROUND_CLIP=1 adopts (evidence, film means; target idx +0.0167 attribution; worst target frame +0.0017 location:6502; 1 frames down >0.005, listed) (noise floor +/-0.002; winner is ~within noise)". By the owner's decision 1 the sweep chose the scope, so the renderer cuts every flat-coloured ground triangle and outline edge, the ocean's and flat props' included.
- **Lives in**: [`truncated-vertices.md` § 2](../../../research/parity/drawing/truncated-vertices.md#2-the-slide-plane), [ADR 0063](../../../docs/adr/0063-the-ground-is-cut-at-the-eye-plane-before-it-is-snapped.md).
