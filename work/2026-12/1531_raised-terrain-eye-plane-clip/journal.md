# Journal

## 2026-12-01: count the base and decal triangles crossing the eye plane

- **Question**: on which films do raised terrain in the world's base slice and the world's decals have triangles crossing `w = near_clip` in the Mode 13h look, which #1496's ground-only cut leaves to pivot?
- **Method**: on `d2687bb`, a temporary `DBG_EYE_COUNT` switch (not committed) ran `EyeClip`'s test on the world draw's base and decal lists too and wrote, per rendered frame, how many flat-coloured triangles it would cut, crossing the plane or wholly behind it, while drawing as `main` does; `DBG_COUNT_TERRAIN=1` counted only scenery class 2 in those two lists. Run through `mise run parity -- --software-only` on lavapipe, every tick of each film's range rendered. Figures: [`eye-plane-crossings.csv`](eye-plane-crossings.csv).
- **Result**: class-2 base triangles cross the plane on every film, on 65% (`bomb`, 2,400 of 3,719 frames) to 100% (`balloon`) of rendered frames: from 4,322 crossings on `land` to 127,178 on `intro`.
  No class-2 triangle of the decal list crosses on any film; the decal list's crossings are other classes, 51 on `bomb` (26 frames) and 1,122 on `location` (327 frames).
  The base list's other classes add 300 crossings on `ctry`, 111 on `traintnl` and 3,320 on `location`.
  `PLAYONE` clips in view coordinates before it projects (`sod-vm-lines-spans.md` §§ 8.13, 8.14), so any such crossing can pivot under our order of snap then clip.
- **Verdict**: control; the count is far from zero, so the next entry cuts them and scores it.
- **Lives in**: [`truncated-vertices.md` § 2](../../../research/parity/truncated-vertices.md#2-the-slide-plane).

## 2026-12-01: cut the world's base and decals at the eye plane too

- **Question**: does cutting the base and decal lists at `w = near` before the snap, as #1496 cuts the ground, move any pixel, and should the cut take class-2 terrain only or every flat-coloured triangle?
- **Method**: a temporary `DBG_RAISED_CLIP` on `d2687bb`: `0` cuts the ground only (`main`), `1` also cuts the class-2 triangles of the world draw's base and decal lists, `2` every flat-coloured triangle of both. Track: evidence (as #1496: `PLAYONE` clips before it projects). No `--target`, since no recorded frame shows the pivot: `mise run sweep -- --var DBG_RAISED_CLIP=0,1,2 --track evidence --record work/2026-12/1531_raised-terrain-eye-plane-clip --topic raised-eye-plane-clip --jobs 4`.
- **Result**: the sweep ([`sweeps/raised-eye-plane-clip.toml`](sweeps/raised-eye-plane-clip.toml)): film means for `2` against `0` are level on six films to four places and `traintnl` 0.9222 to 0.9224 (+0.00015); no frame falls by more than 0.005.
  Under `2`, the SSIM of 102 of 1,687 scored frames moves: `location` 55, `traintnl` 30, `intro` 12, `ctry` 3, `bomb` 1, `balloon` 1, `land` none; the largest rises are `traintnl` 1189 and 1233 (+0.0023 each) and `location` 4126 (+0.0014), the largest fall `ctry` 848 (−0.0012).
  `1` moves 99, but its worst is `ctry` 848 at −0.0035; `ctry`'s decal list crosses nowhere, so cutting the base list's other classes too is what brings that frame to −0.0012.
  Pictures, the capture, `0` and `2` (the switch's `1` in `mise run frame -- --var DBG_RAISED_CLIP=0,1` on the branch, where it gated the base and decal cut): [`traintnl` 1189](images/traintnl-1189-raised-eye-plane-clip.png), where the terrain mismatch falls from 322 to 289 pixels and the ocean's from 33 to 0 at the view's bottom left; [`intro` 2432](images/intro-2432-raised-eye-plane-clip.png), terrain 247 to 207; and [`ctry` 848](images/ctry-848-raised-eye-plane-clip-guard.png), the worst frame, where the props' mismatch falls from 620 to 591 pixels while SSIM falls by 0.0012.
  On `land` the cut cost no measurable render time: the film rendered whole in 6.07 s and 5.98 s under `0`, 5.80 s and 5.96 s under `2`.
- **Verdict**: `2` adopts: "DBG_RAISED_CLIP=2 adopts (evidence, film means) (noise floor +/-0.002; winner is ~within noise)". The renderer cuts every flat-coloured triangle and outline edge of the world draw's ground, base and decal lists; the props a walk step draws after a sprite are not cut, as in the sweep.
- **Lives in**: [`truncated-vertices.md` § 2](../../../research/parity/truncated-vertices.md#2-the-slide-plane), [ADR 0063](../../../docs/adr/0063-the-ground-is-cut-at-the-eye-plane-before-it-is-snapped.md).
