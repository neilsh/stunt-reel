---
title: "Find why the costliest prop shapes' edges sit a column left of the capture's"
started: 2026-12-02
issue: 1563
outcome: "The column lean is the camera between slice keyframes: PLAYONE clears the blended angle words' low 4 bits and our look-at lerp does not; a switch clearing them balances prop and actor edges (2.08, 2.38, 1.59 to 1 left down to 1.01, 1.21, 1.01) but is no fix (#1556); span walks and projector column rule ruled out"
---

# Find why the costliest prop shapes' edges sit a column left of the capture's

The finding is [`prop-shape-loss.md` § 5](../../../research/parity/prop-shape-loss.md#5-the-column-bias-is-the-blended-view-angles-low-bits) and the forward walk [`sod-vm-lines-spans.md` § 8.12](../../../research/playone-exe/sod-vm-lines-spans.md#812-back-faces-the-span-test); the measurements are in [`journal.md`](journal.md), their output in the `.txt` files beside it.
The scripts read the parity render stores (`mise run parity -- --films bomb,location,ctry --software-only`) and #1550's per-shape dump (`build/scratch/dump-<film>.csv`, from [`DBG_SHAPE_DUMP_FILE`](../1550_prop-loss-rerank/switches/DBG_SHAPE_DUMP_FILE.diff)); `RENDER_DIR` or a third argument points them at a variant's store.
[`switches/DBG_PERWORD.diff`](switches/DBG_PERWORD.diff) is temporary and never committed to `crates/`.
