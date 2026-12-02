# Journal

## 2026-11-24: list order explains the BOMB trees, not the canyon rock

- **Question**: does painting a shape's polygons in `PLAYONE`'s display-list order, with no depth test inside the shape, explain the cover order the capture shows on `location` tick 7019 (canyon rock 1145) and `bomb` ticks 2080 and 2300 (autumn trees 542 and 545)?
- **Method**: on `main` at `19869b40` (`crates/` tree `d897adcc`), GPU render (RTX 4070), the issue's steps 1 and 2:
  1. `stuntreel sod-trace` of shapes 1145 (`LOCATION.ALL`) and 542 (`BOMB.ALL`), and `mise run re-tool -- disasm 0x9183 0x91B0` for the `SORTON` handler.
  2. A temporary switch, saved as [`switches/DBG_INSHAPE.diff`](switches/DBG_INSHAPE.diff).
     It records each `POLYZ`, `SPHERE`, queued `SORT` and `RETURN` of a shape's walk.
     During a headless render it then paints every placement of shape `DBG_INSHAPE` on the CPU into the same 320 × 185 view, in two ways:
     - *painter*: placements far to near by their origin, each shape in list order, each `SORT`'s two branches swapped when its facing flag is clear (the handler's rule, below), with each `SPHERE` drawn as a screen disc;
     - *CPU z-buffer*: the same primitives, the nearest fragment winning.
     `IFVIS` gates are applied in both, and polygons are clipped at `w = 0.05`.
     The control is the CPU z-buffer, which must reproduce our GPU render inside the shape.
  3. `DBG_INSHAPE=<shape> DBG_INSHAPE_ALL=<film>.ALL mise run frame -- --film <film> --ticks … --no-build`, then [`inshape.py`](inshape.py).
     The script takes the pixels our render's `shapes.zst` gives to the shape and the painter covers, and counts how many carry the capture's index in our render, the CPU z-buffer and the painter ([`inshape.txt`](inshape.txt)).
     Its sheets run capture, ours, ours with the painter's pixels inside the shape, and ours with the CPU z-buffer's.
- **Result**:
  - **The `SORTON` rule** (handler image `0x9183`): it pushes the stream's continuation, `operand + first`, then reads the flag byte `[w3 + 0x7C68]`.
    When the flag is set (`js`: the face points at the eye), it runs the branch after the three operands first, then the one at `operand + second`.
    When the flag is clear (`xchg cx, si`), it runs the same two branches in the other order.
    Each branch ends in a `RETURN` that resumes the next.
    Our VM runs the inline branch first whatever the flag.
  - **Shape 1145** (`stuntreel sod-trace` on `LOCATION.ALL`) is 51 flat `POLYZ` polygons (`COLOR`), each behind an `IFVIS` gate: 41 triangles, 6 quads, 2 pentagons, a hexagon and a heptagon.
    50 lie inside 12 `SORT` nodes; one quad (`0x0A16`) follows the outermost `SORT`'s continuation (`0x0A0C`).
    **Shape 542** (`sod-trace` on `BOMB.ALL`; 545 the same) is one `SPHERE` (`0x0322`), 10 trunk polygons behind `IFVIS` gates (`0x0328..0x03F7`), then 41 `SPHERE`s (`0x03FC..0x058C`), 42 in all, with no `SORT`.
  - **`location` 7019, shape 1145** ([sheet](images/location-7019-inshape.png)): it covers 49,095 of the view's pixels.
    The CPU z-buffer gives the same index as our render on 0.990 of them, and the painter shows another polygon than the z-buffer on 20.
    Capture agreement: ours 0.368, CPU z-buffer 0.373, painter 0.373.
    The painter draws the same near face across the lower left that our render draws and the capture does not.
  - **`bomb` trees** ([2080, 542](images/bomb-2080-542-inshape.png), [2300, 545](images/bomb-2300-545-inshape.png)):

    | Tick | Shape | Pixels | Ours | CPU z-buffer | Painter | CPU z-buffer = ours | Painter ≠ z-buffer polygon |
    |---|---|---|---|---|---|---|---|
    | 2080 | 542 | 3,237 | 0.669 | 0.664 | 0.875 | 0.902 | 865 px |
    | 2300 | 542 | 1,439 | 0.589 | 0.594 | 0.906 | 0.885 | 780 px |
    | 2080 | 545 | 465 | 0.613 | 0.634 | 0.849 | 0.923 | 122 px |
    | 2300 | 545 | 5,667 | 0.686 | 0.699 | 0.885 | 0.889 | 1,671 px |

    The CPU z-buffer draws the spheres as the same discs and stays within 0.022 of ours (10 of 465 pixels at 2080, shape 545), so the gain is the order, not the disc outline.
    In the sheets the painter's leaf clusters cover each other and the trunk as the capture's do.
- **Verdict**: control (diagnosis), no renderer change.
  For the trees, list order is the explanation: each later `SPHERE` covers the earlier ones and the trunk, whatever its depth.
  For the canyon rock it is a negative: in-shape order, `SORTON` swaps included, changes 20 of 49,095 pixels.
  Our near face is drawn whichever order is used, so 7019 needs another cause.
  `[Hypothesis]`, not tested here: the rock's own placement or geometry, the camera, or `PLAYONE` dropping a polygon that crosses the eye plane, since it has no near-plane clipper.
  The issue's step 3, a renderer that draws a shape's spheres in list order, scored on all seven films, is [#1066](https://github.com/neilsh/stunt-reel/issues/1066).
- **Lives in**: [`prop-shape-loss.md`](../../../research/parity/drawing/prop-shape-loss.md) § 2.3, [`render-model.md`](../../../research/parity/drawing/render-model.md) § 2, [`sod-vm-execution.md`](../../../research/playone-exe/sod-vm-execution.md) § 8.6.

## 2026-11-28: canyon rock 1145 at location 7019 was the held camera plus one-tick pairing

- **Question**: with in-shape list order ruled out (`20` of `49,095` px on `location` 7019), what made our render show a near face of canyon rock `1145` across the lower left where the capture showed farther facets, and do the remaining `#1030` candidates (`SORTON` branch choice, back-face/near-plane clipping, or LOD / cut-outs) or another defect explain `1145` or the rest of the `6700..7450` canyon run?
- **Method**: on `main` at `e86905ac92dcc3fee3cbfd2993331503501f5a4a` (`crates/` tree `d81fb59246adaae5f313a1fdae55e9da784f90dc`), RTX 4070 GPU (`NVIDIA GeForce RTX 4070 Laptop GPU`) plus score tables from `work/2026-11/1031_bomb-world-offset/sweeps/displacement-cut.toml` (`bc166452`) and canonical WSL lavapipe `work/2026-11/1207_ground-coarse-patch-split-depth/sweeps/split-depth-ground.toml` (`4488532d`, `llvmpipe (LLVM 20.1.2, 256 bits)`):
  1. [`canyon_measure.py`](canyon_measure.py) walked `LOCATION.FLM` slices across `6710..7155`, sampled `stuntreel film-slots` across `7005..7033`, rendered the `69` captured canyon `render_tick`s (`6700..7450`) plus `7012, 7013, 7019` in one `parity_pipeline.render_film` run (`72` ticks), scored them with `stuntreel parity` (recording the `69`-frame scan aggregate), evaluated [`lod.md`](../../../research/playone-exe/lod.md#11-it-is-the-sp_1node-handler-and-obj-is-a-far-stand-in) § 1.1 and § 2.2's `CX <= threshold` gate per `SP_1NODE` at `render_tick = 7020`, recorded `stuntreel sod-trace` summaries for shapes `1145` and `1167`, and wrote [`canyon-7019.txt`](canyon-7019.txt) and [`location-7019-camera-progression.png`](images/location-7019-camera-progression.png).
  2. `mise run frame -- --film location --ticks 7097 --scale 2 --no-build` drew [`location-7097-quad-0204.png`](images/location-7097-quad-0204.png), and `canyon_measure.py` clipped quad `0x0204` of shape `1167` to `PLAYONE`'s view pyramid (`-z' <= x' <= z'`, `-z' <= y' <= z'`) and traced its `0xCA5D` span bounds across rows `0..184`.
- **Result** (`[Bounded Observation]` on `location`; `[Established]` static for `SCENERY.scn`, `LOCATION.FLM`, and `MODEL_0479`/`MODEL_048F` bytecode; `[Hypothesis]` for the floating-point `0xC50E`/`0xCA5D`/`0x7571` span-skip model of quad `0x0204`):
  - **Two-stage camera cause on `location` 7019 (shape `1145`)** ([progression sheet](images/location-7019-camera-progression.png): capture `7019`, then `render_tick` `7013`, `7019`, `7020`):
    - Across `6711..7150`, `LOCATION.FLM` mostly uses `10`-tick slices (`~58.7..59.4 m`, `> 50 m`), except four `18..19`-tick slices (`6711..6730`, `6771..6790`, `6892..6910`, `7012..7030`, `104.88..116.14 m`) preceded at `6770`, `6890` and `7010` by `1..2`-tick slices under `12 m`, which explains `#989`'s pre-`#1031` steps at ticks ending in `1` plus `6772, 6892, 6893, 7012, 7013`.
    - Slice `820` (`7012..7030`, `18` ticks) advances `+104.88 m` along `+Z` (`+5.8267 m/tick`) from `film_tick = 7012` (`eye.z = -5508.6812 m` in DOS, `[-4822.8, 91.03685, -5508.681]` in `[I1]` at `render_tick = 7013`) to `film_tick = 7030` (`-5403.8008 m`).
    - In the reference capture (`slot_clock = 7019, slot_ticks = 0`), tag `7019` was drawn from `render_tick = 7020` (`eye = [-4822.8, 91.03685, -5467.8945]`), `40.79 m` ahead of the `render_tick = 7013` pose.
    - Before `#1031`, our `50 m` displacement-cut rule held a camera pose across the slice; `displacement-cut.toml` (`bc166452`) records no `render_tick` and the pre-`#1031` cut code (`e2c191d0~1`) is gone, so the held pose is not observed.
      The `render_tick = 7013` render on `e86905ac` (`film_tick = 7012`, the start of slice `7012..7030`, where `#989` saw the old render step at 7013) is a stand-in for it: `0.4184` view agreement and `34,428` diff px against capture `7019`, and `0.3644` agreement on shape `1145`'s `49,287` px with `31,326` diff px, where `displacement-cut.toml` recorded `SSIM 0.7622`, `idx 0.4244`.
      The old render's own `10`-tick grid (`7011`, `7021`) does not pin which pose it held at `7019`.
      The stand-in eye sits behind the near ridge, and no `--retime` in `-10..+12` cured the recorded frame.
    - Removing the displacement cut (`#1031`) moved `7019` to `render_tick = 7019` (`bc166452` `SSIM 0.8580`, `idx 0.8704`), `5.83 m` behind `7020`, leaving a thinner lower-left strip of that near face (on `e86905ac`, after `#1064`/`#1127`/`#1159`/`#1225`, `0.8622` view agreement, `8,158` diff; shape `1145` `47,416` px, `0.8524` agreement, `6,999` diff); `prop-shape-loss.md` § 2.1 and § 2.3 previously overstated `#1031` as removing the near face completely at `7019`.
    - Pairing tag `7019` by `slot_clock - slot_ticks + 1 = 7020` (`#1163`, PR `#1165`) removes the remaining strip (`SSIM 0.9588`, `idx 0.9781` in both `1207`'s canonical lavapipe sweep and `main` GPU at `e86905ac`): `0.9781` view agreement (`1,299` diff), shape `1145` covering `47,226` px with `0.9876` agreement (`587` diff, each one at most 1 px from a palette-index edge in capture or render; `0` strictly interior differing px).
    - The other canyon frames `#1030` named rose with `#1031` and `#1163` (`displacement-cut.toml` -> `split-depth-ground.toml`): `6722` (`0.8117 -> 0.9709 -> 0.9690`), `6755` (`0.7949 -> 0.9579 -> 0.9620`), `7317` (`0.6509 -> 0.9152 -> 0.9239`); every one of the `21` `#989` shape-`1145` frames scores `SSIM 0.9330..0.9741` (`idx 0.9652..0.9860`) on canonical lavapipe (`0.9330..0.9742` on GPU at `e86905ac`).
  - **Canyon scan (`6700..7450`, `69` captured frames)** (`69` scored frames at `e86905ac`: `mean SSIM 0.9538, IoU 0.9993, idx 0.9726`):
    - Shape `1145`'s worst mismatch over the `69` frames is `717` of `50,109` px (`0.9857` agreement) at tag `6975`.
    - Three frames exceed `800` differing pixels on a single prop shape: `6821` (`843` px on `1162`, `SSIM 0.9764`, `idx 0.9831`), `7085` (`1,024` px on `1167`, `SSIM 0.9529`, `idx 0.9718`), and `7097` (`4,206` px on `1167`, `SSIM 0.9128`, `idx 0.9141`; `1207` canonical lavapipe `SSIM 0.9128`, `idx 0.9143`).
  - **Remaining `#1030` candidates (not exercised at `7020`; not needed to explain `1145` at `7019`)**:
    - No modified-`SORTON`, modified-clipping or modified-LOD variant was run at `7020`.
    - `SORTON` branch choice: with the `7020` camera, our unmodified depth buffer agrees with the capture on `0.9876` of `1145` (`0` interior differing px).
    - Back-face or near-plane clipping of the near face: the near face belonged to the lagging `7013`/`7019` camera pose and had passed out of the lower-left view by `7020`.
    - LOD or shape cut-out: `[Established]`, static: `SCENERY.scn` places `1145` at `SP_LEAF` DOS `(4864, 0, -5376)` under four `SP_1NODE` ancestors (`16843` at `(5120, 0, -3584)`, `ext=4012`, `splitdist=3584`; `17732` at `(4608, 0, -5120)`, `ext=777`, `splitdist=1500`; `17737` at `(4608, 0, -5120)`, `ext=777`, `splitdist=1000`; `17765` at `(4864, 0, -5376)`, `ext=415`, `splitdist=375`), and `sod-trace` shows `51 POLYZ`, `12 SORT`, `4` `OP_IPG` type-4 actor buckets (`0x05FE`, `0x07F4`, `0x087C`, `0x0A04`), and no cut-out or `BZLT`.
    - At `render_tick = 7020` (`[Bounded Observation]`, default lens `8192`, `0x229C = 0x7FFF`, `0x22A4 = 0xFFFD`, `0x229E = 0`), applying [`lod.md`](../../../research/playone-exe/lod.md#11-it-is-the-sp_1node-handler-and-obj-is-a-far-stand-in) § 1.1 and § 2.2 gives halved view-axis depths `CX` of `915` (`1830.78 m`), `179` (`359.39 m`), `179` (`359.39 m`) and `57` (`114.15 m`) against thresholds `3583`, `1499`, `999` and `374` (`CX <= threshold` at every ancestor, keeping the near branch).
  - **Separate canyon defect found: `location` 7097, shape `1167` quad `0x0204`** ([sheet](images/location-7097-quad-0204.png)):
    - Our render draws `3,778` render-only pixels of index `77` (`0x4D`), `3,741` of them on shape `1167` (`x = 0..155, y = 29..179`: `3,287` over capture `72`, `384` over `79`, `70` over `76`) plus `37` on shape `1156`; capture's `2,485` index-`77` pixels lie in the upper left (`x = 0..138, y = 6..53`).
    - Shape `1167` (`MODEL_048F.SOD`, `SP_LEAF` at DOS `(4864, 0, -4864)`) has one `COLOR 004D` polygon: quad `0x0204` (`0x0370 IFVIS 0204 0012; 0x0376 COLOR 004D; 0x037A POLYZ 0004 18B4 18A8 1950 195C`), whose fourth vertex sits `30.331 m` off the plane of vertices `0..2` (`REJ` dot `-53696.9 < 0`).
    - Projected at `7097` (`(160.0, 183.7)`, `(-316.6, -126.8)`, `(-56.1, -24.9)`, `(0.5, 94.1)`), a floating-point model of `PLAYONE`'s view-pyramid clipper and `0xCA5D`/`0x7571` span walker (`[Hypothesis]`, without integer truncation or midpoint stepping) produces a `5`-vertex clipped contour with `73` rows (`y = 0..72`) off-screen left (`rx <= -9.78 < 0`) and `111` rows (`y = 73..183`) with `rx < lx` (`right < left`), giving `0` on-screen pixels, consistent with the absence of quad `0x0204`'s index-`77` pixels in the lower left of the capture (`[Bounded Observation]`).
    - Fan triangulation (`tessellate.rs` `(0, 1, 2)` and `(0, 2, 3)`) culls `(0, 2, 3)` (CCW, signed area `-13,911.5`) and keeps `(0, 1, 2)` (CW, `+32,325.2`), whose diagonal `0 -> 2` (`18B4 -> 1950`) covers the lower-left canyon floor and wall.
- **Verdict**: control (diagnosis), no renderer change for `#1030`.
  `location` 7019's canyon rock `1145` near face was the held camera (`#1031`) plus one-tick pairing (`#1163`, PR `#1165`); no shape-`1145` rendering defect is needed to explain the lower-left near face at `location` 7019.
  `#1030`'s remaining candidates (`SORTON` branch order, back-face/near-plane clipping, and LOD/cut-outs) were not exercised at `7020` because the near face had already left the view and the unmodified depth buffer agrees on `0.9876` of `1145` (worst `1145` mismatch in the `69`-frame scan is `717` px at tag `6975`).
  The remaining large canyon mismatch on `location` 7097 (shape `1167` non-planar quad `0x0204`) is filed as [#1278](https://github.com/neilsh/stunt-reel/issues/1278).
- **Lives in**: [`prop-shape-loss.md`](../../../research/parity/drawing/prop-shape-loss.md) § 2.1, § 2.3.
