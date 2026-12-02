---
title: "Find why the costliest prop shapes' edges sit a column left of the capture's"
started: 2026-12-02
issue: 1563
outcome: "An open column lean on props and actors (2.08, 2.38, 1.59 to 1 left on bomb, ctry, location): not the span walks, the projector column rule or timing; a masked look-direction blend switch balances it but #1573's real per-word blend leaves it, so the switch only turned the view half a 12-bit step"
---

# Find why the costliest prop shapes' edges sit a column left of the capture's

The finding is [`prop-shape-loss.md` § 5](../../../research/parity/drawing/prop-shape-loss.md#5-a-column-lean-on-props-and-actors-left-by-the-camera-blend) and the forward walk [`sod-vm-lines-spans.md` § 8.12](../../../research/playone-exe/sod-vm-lines-spans.md#812-back-faces-the-span-test); the measurements are in [`journal.md`](journal.md), their output in the `.txt` files beside it.
The scripts read the parity render stores (`mise run parity -- --films bomb,location,ctry --software-only`) and #1550's per-shape dump (`build/scratch/dump-<film>.csv`, from [`DBG_SHAPE_DUMP_FILE`](../1550_prop-loss-rerank/switches/DBG_SHAPE_DUMP_FILE.diff)); `RENDER_DIR` or a third argument points them at a variant's store.
[`switches/DBG_PERWORD.diff`](switches/DBG_PERWORD.diff) is temporary and never committed to `crates/`.
