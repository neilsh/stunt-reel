# Journal: tree crowns as `PLAYONE`'s sphere discs

## 2026-11-30: `0x9DB5` read and the crowns at `location` 1717

- **Question**: what integer arithmetic and depth guard `OP_SPHERE` (`0x9DB5`) applies, and whether a screen disc drawn by that rule gives `LOCATION`'s crowns the capture's size where the icosahedron did not.
- **Method**: `mise run re-tool -- disasm 0x9DB5 0x9E2A` on the unpatched image.
  Then, on `main` at `06f55f06` plus this branch's uncommitted change behind a temporary `DBG_SPHERE_DISC` switch (`0` the 20-face icosahedron, `1` the disc), `mise run frame -- --film location --ticks 1717 --software-only --var DBG_SPHERE_DISC=0,1` on mesa-dist-win 25.2.8's lavapipe, which writes `build/scratch/frame/location/location_1717.png` and the stores `store_0_0` and `store_1_1` beside it.
  These paths are local scratch, not committed: the sheet and stores read below are in the T3 worktree that ran it (`t3-68be33a1-57e5458385da5509`), and the command below runs from that worktree.
  The frame-wide figures are that sheet's legend: `INDEX MISMATCH` is the share of the view's pixels outside the readout mask (the scorer's overlay mask and the HUD timer, `readout_mask` in `python/stunt_reel/bench/mismatch.py`) whose index differs from the capture's, and its `prop` row counts those pixels where the render drew a prop.
  [`crowns.py`](crowns.py) gives the regions (`mise exec -- uv run python work/2026-11/1166_sphere-disc/crowns.py 1717 build/scratch/frame/location/store_0_0 build/scratch/frame/location/store_1_1`): it takes the eight largest same-index regions of the capture at that tick, over 150 px from row 40 down and not touching the view's sides or bottom, and measures the region of the same index under each region's centre in both renders.
  The first disc render drew every crown as a dot: the shader took the focal length from `rotation_proj[0][0]`, which carries the view's heading as well as the projection's scale, so it shrank to near 0 wherever the camera did not look along −z; it now takes the length of the projection's x row, and a GPU test seen from three headings pins that.
- **Result**: `0x9DB5` skips when the register's flag byte `+0x0A` (its clip outcode) is set, with no other depth test; forms `radius · work:0x8070` by a signed `imul`, shifts the product right 8 with byte moves and `cbw`, and divides by `z + work:0x8088` with an unsigned `div`, so `r` is truncated; calls `0xCF39` then `0x8010` for `r ≥ 1`, and for `r = 0` plots the point with `0x7FFB` when it lies within `0x41C0..0x41C6`.
  Index mismatch outside the readout mask fell from 18.2 % (icosahedron) to 2.1 % (disc), and mismatched pixels where the render drew a prop from 10,092 to 576.
  The regions, `(x0, y0, x1, y1)` and size, capture / icosahedron / disc:

  | Capture | Icosahedron | Disc |
  |---|---|---|
  | `(185, 62, 288, 137)` 104 × 76, index 173 | `(192, 68, 285, 134)` 94 × 67 | `(185, 62, 288, 135)` 104 × 74 |
  | `(1, 103, 59, 160)` 59 × 58, index 179 | `(2, 106, 54, 159)` 53 × 54 | `(1, 103, 59, 160)` 59 × 58 |
  | `(92, 46, 172, 115)` 81 × 70, index 175 | `(98, 74, 167, 120)` 70 × 47 | `(92, 68, 172, 115)` 81 × 48 |
  | `(60, 86, 94, 137)` 35 × 52, index 179 | `(62, 89, 99, 136)` 38 × 48 | `(60, 87, 94, 137)` 35 × 51 |
  | `(245, 52, 279, 81)` 35 × 30, index 179 | `(244, 54, 282, 90)` 39 × 37 | `(245, 52, 282, 85)` 38 × 34 |
  | `(137, 53, 174, 72)` 38 × 20, index 178 | `(138, 54, 174, 71)` 37 × 18 | `(137, 53, 174, 72)` 38 × 20 |

  A region is one index's pixels, often several overlapping crowns or a crown cut by a nearer one, so a size compares the drawn outline, not one sphere.
  Two of the eight regions are left out: under their centre the disc render, or both, draw another index.
  Of the six, the disc's region matches the capture's on all four sides in two (the second and last rows), on three sides in two more (the first and fourth, one or two rows off at the top or bottom), and is off at its top by 22 rows in the third and at its right and bottom by 3 px and 4 rows in the fifth, where a crown drawn over another covers a different part of it.
  The icosahedron's regions differ from the capture's by up to 11 px in width and 23 rows in height.
- **Verdict**: none here; [the sweep](#2026-11-30-the-sphere-disc-swept-over-the-seven-films) judges it.
  Its flags, quoted before it ran: `mise run sweep -- --var DBG_SPHERE_DISC=0,1 --track evidence --record work/2026-11/1166_sphere-disc --topic sphere-disc --images work/2026-11/1166_sphere-disc/images --target location:1651-1772 --target bomb:2070-2179 --target bomb:2289-2388`.
  Evidence-backed: `0x9DB5` and `0xCF39`, read at their image offsets.
- **Lives in**: [`sod-vm-generators.md` § 8.8](../../../research/playone-exe/sod-vm-generators.md#88-model-frame-the-other-generators).

## 2026-11-30: the sphere disc swept over the seven films

- **Question**: whether drawing `OP_SPHERE` as `0xCF39`'s disc adopts on the evidence track against the 20-face icosahedron.
- **Method**: the sweep quoted in the entry above, on `main` at `06f55f06` plus this branch's uncommitted change behind `DBG_SPHERE_DISC` (`0` the icosahedron, `1` the disc), GPU renders, the seven reference films.
  Figures: [`sweeps/sphere-disc.toml`](sweeps/sphere-disc.toml); `mise run judge -- --recheck` on it gives the same winner line.
- **Result**: film SSIM, icosahedron then disc:

  | Film | Icosahedron | Disc |
  |---|---|---|
  | `ctry` | 0.9478 | 0.9504 |
  | `intro` | 0.9250 | 0.9262 |
  | `land` | 0.9425 | 0.9431 |
  | `balloon` | 0.9094 | 0.9103 |
  | `traintnl` | 0.9221 | 0.9221 |
  | `bomb` | 0.9224 | 0.9298 |
  | `location` | 0.9208 | 0.9241 |

  Over the targets (`location:1651-1772`, `bomb:2070-2179`, `bomb:2289-2388`) SSIM rose 0.0672 and index match 0.0549; the worst target frame rose 0.0114 (`bomb:2135`), and the worst frame of any film fell 0.0008.
  No frame fell more than 0.005.
  Outside the targets 212 frames rose more than 0.005: `ctry` 23, `intro` 23, `land` 2, `balloon` 2, `bomb` 111, `location` 51, `traintnl` none.
  [`location-1717-sphere-disc.png`](images/location-1717-sphere-disc.png) and [`bomb-2135-sphere-disc.png`](images/bomb-2135-sphere-disc.png) set the capture beside both renders.
- **Verdict**: `winner: DBG_SPHERE_DISC=1 adopts (evidence, film means; target idx +0.0549 attribution; worst target frame +0.0114 bomb:2135)`.
  Evidence-backed: `0x9DB5` and `0xCF39`, read at their image offsets (entry above).
  The disc is now the only path; the switch is gone.
- **Lives in**: [`sod-vm-generators.md` § 8.8](../../../research/playone-exe/sod-vm-generators.md#88-model-frame-the-other-generators).

## 2026-11-30: the disc's cost on `CTRY`, lavapipe and the GPU

- **Question**: what drawing each sphere as a discarded-outside screen square costs against the icosahedron; reported, not gated (the revised plan's acceptance).
- **Method**: `mise run ab -- --out work/2026-11/1166_sphere-disc --name ctry-discard --variant "icosahedron binary=build/scratch/base-stuntreel.exe" --variant "disc binary=build/scratch/disc-stuntreel.exe" --film builds/patch3/VAULT/CTRY.FLM --all captures/vault-ctry/archives/CTRY.ALL --span 0..=399 --adapter lavapipe --adapter gpu --rounds 6 --order alternate --max-load 0.2`, with `icosahedron` the release `stunt-cli` of `main` at `d1e73e5d` and `disc` this branch merged with it, so the binaries differ by this change alone; mesa-dist-win 25.2.8's lavapipe and an RTX 4070 Laptop GPU, one machine.
  The default 10 % load bar stopped the first try after one round (10 % other load), so this run takes 20 %; it stopped after its last timed run, the GPU's sixth `icosahedron`, at 37 %, which is kept below.
  Rows: [`ctry-discard.csv`](ctry-discard.csv); `mise run ab -- --summarize` on it gives the table.
- **Result**: loop medians over the six rounds:

  | Adapter | Icosahedron | Disc | Change | Disc faster |
  |---|---|---|---|---|
  | lavapipe | 1074.7 ms (1062.6..1111.1) | 1223.8 ms (1214.2..1244.7) | +13.9 % | 0 of 6 |
  | GPU | 505.5 ms (489.5..515.0) | 518.3 ms (505.1..526.0) | +2.5 % | 0 of 6 |

  On lavapipe the two ranges do not overlap; on the GPU they overlap, and no A/A has measured the GPU's spread for this span.
- **Verdict**: none; the plan reports the cost and sets no bar.
  `[Bounded Observation]`: one machine, one span of one film, six rounds.
- **Lives in**: here only; no research note quotes it.

## 2026-12-01: the modern look's round, lit crowns

- **Question**: can the modern look draw an `OP_SPHERE` as a smooth lit sphere from the parity disc's geometry, leaving the Mode 13h and diagnostic output byte-identical (the revised plan's step 2)?
- **Change**: the `disc` varying widens to a `vec4`, its `w` the projected radius unfloored (`focal · R / w`, negative for a shadow's or a pre-shaded colour's disc), so no new inter-stage slot is taken (`TerrainVertexOutput` holds 14 of the downlevel limit's 15).
  The modern fragments keep the pixels within that radius of the middle of the parity disc's box (`modern_disc`): the centre pixel's column middle and top edge, since `0xCF39`'s rows run `-r` to `r - 1`, or that pixel's inscribed disc at a radius of 0.
  The disc stays on the pixel grid the rest of the modern frame snaps to (`playone_vertex`), so a crown keeps its place on its trunk.
  A lit disc is shaded with the normal of a sphere seen along the view axis (`modern_light_normal`): the disc offset along the camera's right and up axes, the rest toward the eye.
  Pre-shaded spheres and shadows keep their flat colour; `OP_BLOCK` keeps its parity square.
- **Method**: GPU tests in `crates/stunt-render/tests/gpu/sphere.rs` (round disc at 4× for radii 0, 7 and 23, an actor's and a world prop's; top brighter than bottom under the default sky).
  Stills of `location` ticks 1700 and 1717 and `bomb` ticks 2080 and 2300, `stuntreel --headless --software-only --look <look> --width 320 --height 200 --viewport-rows 185 -o`, built at `3e01fc7` and with this change, on the same lavapipe.
- **Result**: the Mode 13h and diagnostic stills are byte-identical before and after for all four ticks; the modern stills differ.
  [`modern-crowns-flat-vs-lit.png`](images/modern-crowns-flat-vs-lit.png) sets the modern look before (left) and after (right) at 960x600: `location` 1717, `bomb` 2080 and `bomb` 2300.
- **Verdict**: adopted; the modern look has no parity bar.
- **Lives in**: [`render-a-film.md`](../../../docs/howto/render-a-film.md) and the modern section of `mode13h.wgsl`.
