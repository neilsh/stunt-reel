# Journal: rim darkening and per-point sun-shadow receive on OP_SPHERE crowns

## 2026-12-03: limb darkening and shadow lookups on the sphere

- **Question**: does darkening a lit sphere toward its limb make CTRY's crowns read as round, and does each crown fragment testing the sun maps at its own point on the sphere let a shadow edge cross a crown, with Mode 13h unchanged?
- **Method**: `stuntreel --headless --software-only --look modern [--sun-shadows] --width 960 --height 600 --viewport-rows 555 --tick-range T..=T -o` on `CTRY.FLM` 300, 700 and 1100, at `main` `aea6cb7` (`mise run build-at`) and at the branch, canonical lavapipe in a cloud session; the same at `--look mode13h` for tick 1100; `mise run parity`; the GPU tests `a_modern_sphere_darkens_toward_its_limb` and `a_sun_shadow_edge_crosses_a_modern_sphere` in `crates/stunt-render/tests/gpu/sphere.rs`.
- **Result**: `main` beside the branch at tick 1100, without and with `--sun-shadows`, each with a 2x crop of the crowns: [`images/ctry-1100-modern-sphere-rim.png`](images/ctry-1100-modern-sphere-rim.png).
  Ticks 300 and 700 show no crown and their modern stills are byte-identical; at 1100, 11,873 pixels change without the flag and 11,450 with it, inside the box (68, 200) to (890, 388); the changes visible in the picture are on the crowns.
  The Mode 13h still of tick 1100 is byte-identical, and `mise run parity` reports an SSIM and IoU delta of 0 to the seventh decimal against `expected/lavapipe.toml` for all seven reference films (`ctry`, `intro`, `land`, `balloon`, `traintnl`, `bomb`, `location`).
  The limb test fails with `SPHERE_RIM` at 0, and the shadow test fails when the lookup takes the centre (the unshaded half's pixel then reads RGB 131, 128, 128 against 142, 139, 139 without sun shadows).
- **Notes**: CTRY's sun stands 89.8 degrees up and crowns cast nothing (`vs_sun_depth`), so no shadow edge crosses a crown in these stills: the darker lower halves under `--sun-shadows`, on `main` too, are the terminator (`direct` falls below a lambert of 0.25), not a cast shadow.
  The edge stays a `discard` softened by FXAA, as the plan accepted.
