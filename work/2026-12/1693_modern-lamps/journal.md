# Journal: OP_DOT lamps glow in the modern look

## 2026-12-03: lamps as glowing discs

- **Question**: do `OP_DOT` lamps drawn as discs pushed toward white read as lights in the modern look with `--bloom`, with the Mode 13h look's pixels untouched?
- **Method**: `stuntreel --headless --look modern --bloom --width 1280 --height 960 --tick-range T..=T -o` on `land` 133 and `location` 1475, once on `main` `c141b4f` and once on the branch, canonical lavapipe in a cloud session; `mise run parity` on the branch.
- **Result**: the runway lamps (`land`) and the bridge lamps (`location`) draw as round discs with a white core and a faint halo: [`images/land-133-lamps-bloom.png`](images/land-133-lamps-bloom.png), [`images/location-1475-lamps-bloom.png`](images/location-1475-lamps-bloom.png), before above and after below.
  `mise run parity` gives every reference film's SSIM and IoU a delta of 0 against `expected/lavapipe.toml`.
- **Notes**: the world's props, the bridge's lamps among them, draw through `vs_terrain`, not `vs_modern`, so the widening sits in both; and `TerrainVertexOutput` has no free location (15 in use), so a lamp rides in `disc` (`z` `NO_SPHERE`, `w` one plus its phase) rather than a varying of its own.
  A first version with a `linear` lamp varying turned `location`'s ocean black: lavapipe interpolated the zero varying to NaN across the ocean's quad, as `fragment_index` notes for `shade`.
