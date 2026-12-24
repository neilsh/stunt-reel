---
title: "Find the sub-pixel horizontal offset behind the props' and actors' column lean"
started: 2026-12-02
issue: 1577
outcome: "The column lean is not the fill (PLAYONE's span rule on our corners keeps the actors' lean), not a whole-picture offset (a -0.1 px column shift centres it on bomb and location but lowers their SSIM after #1573) and not the view angle on the traced BOMB hero shots (within 0.3 BAM of 0x80C0 on 37 frames); a per-point placement term is left open, untested"
---

# Find the sub-pixel horizontal offset behind the props' and actors' column lean

The finding is [`prop-shape-loss.md` § 5](../../../research/parity/drawing/prop-shape-loss.md#5-a-column-lean-on-props-and-actors-left-by-the-camera-blend), its Ruled out and open question 1; the measurements are in [`journal.md`](journal.md), their output in `raw/`.
The stores lived under `build/scratch/1577/` (not committed).
[`fbsum.py`](fbsum.py) sums #1563's [`frame_bias.py`](../1563_prop-edge-columns/frame_bias.py) output; [`hero_cols.py`](hero_cols.py) runs beside #1532's [`split.py`](../1532_bomb-hero-projection/split.py) (from that folder, with the `DBG_DUMP` dump directory).
[`switches/DBG_COLX.diff`](switches/DBG_COLX.diff) is temporary and never committed to `crates/`.
