# Journal: BALLOON 749, the canopy end wall's column 226

## 2026-12-08: the wall's top corners sit 0.03 to 0.21 px right of column 226's edge in `PLAYONE`'s registers

- **Question**: does coverage keep our `0x7F08` right end wall (ordinals 166 to 170) out of column 226 at `balloon` 749, and if so, is it the span rule or the vertices?
- **Track**: measurement only; no sweep ran.
- **Method**, on `main` `5260783`, canonical lavapipe (llvmpipe), with the throwaway switches in [`switches/DBG_TAPE_DUMP-and-PAINT_ONLY.diff`](switches/DBG_TAPE_DUMP-and-PAINT_ONLY.diff):
  - `DBG_PAINT_ONLY=<lo>-<hi>` paints only an actor's places in that range: `mise run frame -- --film balloon --ticks 749 --software-only --crop 210,55,240,128 --scale 6 --var DBG_PAINT_ONLY=0-99999,161-170,166-170,0-165`.
  - `DBG_TAPE_DUMP=<file>` logs each `REJ` face's three register points, origin added, from the draw's integer register replay (`RegisterTape::replay`): `mise run frame -- --film balloon --ticks 749 --software-only --var DBG_TAPE_DUMP=<file>`.
    The canopy draw's log is [`tape-749-canopy.txt`](tape-749-canopy.txt); [`wall_corners.py`](wall_corners.py) projects each point as the register projector `0x9CF1` does, `trunc(256 · x' / z') + 160` ([`sod-vm-spans.md`](../../../research/playone-exe/sod-vm-spans.md)), and lists the faces with a corner near the wall.
- **Result**:
  - Painted alone, the wall draws one column, 225, in rows 60 to 99, stepping right below (`[Bounded Observation]`, one frame).
    Our outline already gives a polygon both end columns of each row ([`outline.rs`](../../../crates/stunt-render/src/outline.rs)), so the span rule is not what drops column 226.
  - In the integer registers the canopy's top-surface corners on the wall's side project to columns 226.03 to 226.21 in rows 62 to 97 (faces 1, 2, 4 and 148; below row 97 they step right to 227 and 228), and its under-surface corners to 225.61 to 225.94 (faces 15 to 18, 24, 25 and 146): truncated, 226 and 225.
    The wall joins the two, so `PLAYONE`'s inclusive spans fill columns 225 and 226 on those rows, the two columns the capture shows in rows 60 to 99 (`[Supported Inference]`: the wall's own corners are those registers, read from the faces that share them, and the spans from the static read).
  - Ours puts both edges in column 225, so its top corners fall left of 226.0: our float vertices with the mean floor bias land left of the column edge, within a fraction of a pixel of where the registers put them (at least 0.03 px off) (`[Supported Inference]`: inferred from the painted-alone wall, our vertex positions were not read out).
- **Verdict**: coverage, from the vertices, not the span rule.
  A fix places a painted actor's vertices on its replayed integer registers rather than on float positions with a bias; the tape models only the registers up to the last `REJ`, so that is a renderer change of its own, filed as a follow-up.
- **Lives in**: [`balloon-mask-iou.md`](../../../research/parity/film-scenes/balloon-mask-iou.md).
