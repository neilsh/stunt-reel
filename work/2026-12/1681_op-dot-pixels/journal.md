# Journal: OP_DOT lamps as one pixel

## 2026-12-03: OP_DOT drawn as PLAYONE's one pixel

- **Question**: does drawing each `OP_DOT` as the one pixel `PLAYONE` plots, instead of a 3 cm octahedron, bring back the colour-218 lamps on `location`'s bridge and `land`'s runway?
- **Method**: static read of the unpatched image with `mise run re-tool` (`vm-handler 0x02D0`, `disasm`): the handler is image `0xA3CD`, the driver slot it reaches is `0x7561`.
  Track `evidence` (image `0xA3CD`).
  The switch `DBG_DOT=1` draws a `DOT` as a line polygon of two coincident endpoints, which the vertex shader widens to the one pixel holding the point.
  Targets, quoted before the sweep: `--target location:1431-1585 --target land:12-199`.
  `mise run sweep -- --var DBG_DOT=0,1 --track evidence --record work/2026-12/1681_op-dot-pixels --topic op-dot-pixel --target location:1431-1585 --target land:12-199 --images work/2026-12/1681_op-dot-pixels/images`, on `main` `3d87bd9` plus the switch, canonical lavapipe in a cloud session.
  The switch is [`switches/DBG_DOT.diff`](switches/DBG_DOT.diff), the whole change against `3d87bd9` with the old octahedron kept under `DBG_DOT=0`.
- **Result**: the figures are [`sweeps/op-dot-pixel.toml`](sweeps/op-dot-pixel.toml).
  Whole-film SSIM, baseline to dots: `land` 0.9656 to 0.9702, `location` 0.9495 to 0.9505, `traintnl` 0.9615 to 0.9612, the other four unchanged to four decimals.
  No frame of any film falls by more than 0.005; the worst is -0.0032, and the worst target frame -0.0002 (`location` 1508).
  The pooled target mean rises by +0.0094 in SSIM and +0.0014 in index agreement.
  Outside the targets 24 `land` and 41 `location` frames move by more than 0.005, all up.
  The octahedron's half-width 0.03 m projects to `0.03 · 256 / z` pixels (the projector's `x' · 256 / z'`), under one pixel beyond about 7.7 m, so past that it could miss every pixel centre.
  The pictures, capture, baseline and dots left to right, are under [`images/`](images/) (`*-op-dot-pixel.png`); on `land` 133 the runway's edge lights show as yellow pixels the baseline drew none of.
- **Verdict**: adopted, `winner: DBG_DOT=1 adopts (evidence, film means; target idx +0.0014 attribution; worst target frame -0.0002 location:1508)`.
- **Lives in**: [`sod-vm-lines.md` § Dots](../../../research/playone-exe/sod-vm-lines.md#dots-dot), [`sod-opcodes.md` § 2.6](../../../research/formats/sod-opcodes.md#26-op_moveto--op_zlineto--op_linecol--op_dot-in-the-reconstruction).
