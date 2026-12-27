# Journal

## 2026-12-26: The cap is clipped at 0.1 m, not misordered

- **Question**: why does `egalloc-egalloc5` draw shape `0x3B14`'s cap (film slot 11, compacted draw slot 4) with its lighter red `S I` band and white letters at ticks 7404 to 7646 and 7911, where the capture draws a wide dark red peak?
- **Method**: compared `0x3B14` (and `0x3B02`, `0x3B18`, `0x3B25`) between `EGALLOC5.ALL` and `ACTORS.RES`; disassembled `0x3B14`'s bytecode; sampled `stuntreel film-slots` at ticks 7404, 7547, 7646 and 7911; ran a temporary `DBG_CAP` dump and `DBG_NEAR` override on `CameraController::near_clip` on `main` at `27e5cf6`, lavapipe (`llvmpipe`, `VK_DRIVER_FILES=/usr/share/vulkan/icd.d/lvp_icd.json`, `--software-only`), rows 0 to 184, paired against `captures/egalloc-egalloc5` by `film_tick`.
- **Result**:
  - `EGALLOC5.ALL`'s four `0x3Bxx` entries are byte-identical to `ACTORS.RES` (`0x3B14` is 5,680 bytes in both, header `scale_index = 14`, `ground_y_offset = 5978`).
  - `SORT` at `0x0CC6` (`cont=0x13EC`, `b2=0x13B6`, `flag=72`) puts the front band (`0x1364`, index 25) and white `S I` strokes (`0x1370..0x13B0`, index 62) in its inline branch and the cap peak (`0x13C0` top index 22, `0x13DA` underside index 19) in `b2`.
  - At tick 7911, `flag 72` evaluates `true` (so the peak paints over the band), and `flag 74` keeps `0x13DA` visible.
  - Film ticks 7404, 7547, 7646 and 7911 share one eye (`[-0.20001220703125, -0.6999969482421875, 1.0]`), target (`[-225.14370727539062, 34.57416534423828, -972.7332153320312]`) and slot 11 position (`[-0.20001220703125, -0.5, 0.79998779296875]` in DOS axes).
  - Camera-space `w` ranges of `0x3B14` at tick 7911: index 19 `[0.0409 .. 0.2018]` m, index 22 `[0.0409 .. 0.1145]` m, index 25 `[0.1007 .. 0.1228]` m.
  - At `near = 0.1` m, `EyeClip` and the GPU clip the peak at `0.1` m (`cut = true`), exposing the band behind it; at `near = 0.05` m, rows 0 to 6 are still clipped (`idx 19` 7,397 px against the capture's 9,055 in rows 0 to 59); at `near = 0.04` m, `0.02` m, `0.01` m and `0.005` m, tick 7911 rises from `0.85120` to `0.94483` equal palette indices (`idx 19` 8,979 px, IoU `0.98853`, bbox `x=[0..211] y=[0..51]`, zero pixels of indices 25 and 62).
  - Across the 24 captured pages in ticks 7404 to 7646 plus 7911, `DBG_NEAR=0.04` raises equal palette indices from `0.85642` to `0.95007` (`+0.09365`, 24 up, 0 down, range `+0.09311` to `+0.09437`).
- **Verdict**: root cause is `DEFAULT_NEAR_CLIP = 0.1` m clipping `0x13DA` before `PLAYONE`'s depth-0 clip volume does; archive entry, `SORT` order and `REJ` verdict are ruled out.
- **Lives in**: [`truncated-vertices.md` § 2](../../../research/parity/drawing/truncated-vertices.md#2-the-slide-plane).

## 2026-12-26: Global near plane 0.04 m swept and ruled out

- **Question**: does lowering `DEFAULT_NEAR_CLIP` globally from `0.1` m to `0.04` m pass the reference films without losing `Depth24Plus` precision?
- **Method**: temporary `DBG_NEAR=0.1,0.04` on `27e5cf6`, lavapipe (`VK_DRIVER_FILES=/usr/share/vulkan/icd.d/lvp_icd.json`): `egalloc5` ticks 7150 to 7920 (70 captured pages, paired on `film_tick`) and `mise run sweep -- --var DBG_NEAR=0.1,0.04 --no-build --jobs 2`.
- **Result**:
  - `egalloc5` 7150 to 7920: `0.91196` to `0.94407` (`+0.03211`), 24 cap pages `+0.09365`, 46 non-cap pages `+0.000000` (`min +0.00000`, `max +0.00000`).
  - Reference sweep: baseline `DBG_NEAR=0.1` matched `expected/lavapipe.toml` to four decimals on every film (`ctry 0.9766`, `intro 0.9702`, `land 0.9750`, `balloon 0.9640`, `traintnl 0.9679`, `bomb 0.9710`, `location 0.9536`, mean `0.9683`).
  - `DBG_NEAR=0.04`: `ctry 0.9764` (`-0.0002`), `intro 0.9697` (`-0.0005`), `land 0.9747` (`-0.0003`), `balloon 0.9636` (`-0.0004`), `traintnl 0.9679` (`0.0000`), `bomb 0.9710` (`0.0000`), `location 0.9530` (`-0.0006`), mean `0.9680` (`-0.0003`).
  - IoU was unchanged on every film.
  - 18 frames fell more than `0.005` SSIM: `land:266 -0.0126`, `land:859 -0.0101`, `intro:2157 -0.0091`, `intro:871 -0.0090`, `land:948 -0.0089`, `location:4203 -0.0069`, `location:4214 -0.0066`, `location:6139 -0.0065`, `location:4170 -0.0065`, `location:4192 -0.0063`, `balloon:991 -0.0060`, `location:6128 -0.0059`, `location:4236 -0.0058`, `location:7569 -0.0057`, `location:4159 -0.0056`, `location:4225 -0.0056`, `location:6150 -0.0054`, `location:2312 -0.0050`.
  - Sweep winner line: `winner: DBG_NEAR=0.1 (mean SSIM 0.9683) (noise floor +/-0.002; winner is ~within noise)`.
- **Verdict**: ruled out globally; no reference film rose, five fell, and 18 frames dropped over `0.005`, confirming #955's precision concern.
- **Lives in**: [`truncated-vertices.md` § Ruled out](../../../research/parity/drawing/truncated-vertices.md#ruled-out).

## 2026-12-26: Per-frame near plane lowered for close visible game actors

- **Question**: can the parity look keep `DEFAULT_NEAR_CLIP = 0.1` m on normal frames and lower `near_clip` per frame (floored at `MIN_CLOSE_NEAR_CLIP = 0.02` m, `0.9` margin) when a visible game actor has a referenced vertex in `(0, near_clip)` inside `EyeClip`'s four side planes?
- **Method**: first scanned all 1,875 captured frames across the seven reference films (`ctry` 121, `intro` 347, `land` 103, `balloon` 108, `traintnl` 112, `bomb` 339, `location` 745) and `egalloc5` ticks 7150 to 7920 (70 pages) with a temporary `DBG_CLOSE=1` probe.
  Then implemented `closest_inside_near`, `close_near` and `SceneRenderer::close_actor_near` on branch `fix/close-actor-near-clip`, ran `cargo test --locked -p stunt-render eye_clip::tests` and `cargo test --locked -p stunt-render --test gpu eye_clip`, re-rendered `egalloc5` ticks 7150 to 7920 with `stuntreel --software-only` (paired on `film_tick`), and ran `mise run parity -- --software-only --no-build` on lavapipe.
- **Result**:
  - `DBG_CLOSE=1` scan: `0` of the 1,875 captured reference frames had a vertex in `(0, 0.1)` m inside `EyeClip`'s side planes (`intro` 12, `balloon` 3, `traintnl` 10 and `location` 18 had vertices in `(0, 0.1)` m outside the side planes).
  - On `egalloc5` ticks 7150 to 7920, the 24 cap pages triggered on `0x3B14` (`behind=0` with `w <= 0`, `in_band=17`, `min_in_band_w=0.0409` m) and the 46 non-cap pages had `0` hits.
  - Branch render of `egalloc5` 7150 to 7920: mean equal palette indices rose from `0.91196` to `0.94408` (`+0.03212`); the 24 cap pages rose from `0.85642` to `0.95010` (`+0.09368`, 24 up); the 46 non-cap pages were byte-identical (`46/46`, `max_abs_delta = 0.000000`).
  - At tick 7911, equal palette indices rose from `0.85120` to `0.94444` (`+0.09324`), rows 0 to 59 `idx 19` from `3,408` to `8,979` px (capture `9,055`, IoU `0.98853`, `both=8,965`, `only_cap=90`, `only_after=14`), `idx 25` `1,833` to `0`, `idx 62` `99` to `0`: [`images/egalloc-egalloc5-7911-close-near.png`](images/egalloc-egalloc5-7911-close-near.png) (original game, `main` at `near 0.1` m, this change).
    The `0.00039` difference from the earlier single-tick `DBG_NEAR=0.04` run (`0.94483`) is 23 blue-band pixels (`232` vs `227`) in `x=[191..319] y=[7..51]`.
  - `mise run parity -- --software-only --no-build`: `ctry 0.9766`, `intro 0.9702`, `land 0.9750`, `balloon 0.9640`, `traintnl 0.9679`, `bomb 0.9710`, `location 0.9536`, `delta +0.0000000` on every film.
  - `eye_clip` unit tests 4/4 passed; GPU tests 4/4 passed (including `a_close_actor_inside_the_default_near_plane_is_drawn`).
- **Verdict**: adopted; restores `egalloc5`'s cap without lowering `Depth24Plus` precision on the 46 non-cap `egalloc5` pages or any of the 1,875 pinned reference frames.
- **Lives in**: [`truncated-vertices.md` § 2](../../../research/parity/drawing/truncated-vertices.md#2-the-slide-plane) and [`sod-vm-spans.md`](../../../research/playone-exe/sod-vm-spans.md#the-clip-volume-has-no-near-plane).

## 2026-12-26: Review: cut triangles at the side planes, and read the posed actor

- **Question**: does the vertex test of the entry above miss close actor parts the view holds?
- **Method**: PR 3718's review drew synthetic actors through the renderer on lavapipe; the fix is pinned by three GPU tests in `tests/gpu/eye_clip.rs`, each failing with the near plane left at 0.1 m.
  `mise run parity -- --software-only` and `mise run parity-residue` against the entry above's code, and `batch-parity --films egalloc-egalloc5`.
- **Result**:
  - A 40 cm square 5 cm ahead, every corner outside the side planes, drew nothing; an actor whose turned part was 5 cm ahead but whose rest box was not close drew nothing.
  - The earlier GPU test put the scale index in header word 4, not 3, so it drew a 328 m square 820 m ahead and passed without the fix.
  - `closest_inside_near` now cuts each triangle at the side planes, and a banked actor skips the rest-pose box test.
  - Reference film scores are unchanged. Six films' stores are byte-identical; 8 of `location`'s 8,252 ticks (716 to 757, none captured) differ, by at most 89 pixels on edges.
  - `egalloc5`: 10 of 1,040 pages differ (ticks 1376 to 1717), the report's `mean_index_agreement_scored` (overlay pixels left out) unchanged at 0.98216; ticks 7150 to 7920 are unchanged.
- **Verdict**: adopted.
- **Lives in**: [`truncated-vertices.md` § 2](../../../research/parity/drawing/truncated-vertices.md#2-the-slide-plane).
