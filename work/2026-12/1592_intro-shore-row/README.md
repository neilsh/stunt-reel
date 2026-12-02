---
title: "intro's flat ground draws a row high along the shore since terrain outlines take their patch's depth"
started: 2026-12-02
issue: 1592
outcome: "negative: on intro 1090 the shore row is a hill foot line held over a flat prop's outline; no hold form adopts; open question 1 now asks the tree order"
---

# intro's flat ground draws a row high along the shore since terrain outlines take their patch's depth

Since #1584, `intro`'s shore (1090 and four more frames) shows a hill a row lower than the capture: at 1090 (read in two columns) and 2366 (by the outline-alone split) the row is the hill's foot line, held in front of the ground plane, over a flat prop's outline, not the flat ground's own outline; 1079, 2278 and 2377 were not read.
Two heuristic sweeps ([journal](journal.md)) found no adoptable form: dropping the hold loses every film, and drawing flat props (or their outline alone) in front of the hold helps `intro` and costs `bomb`.

## Handoff

The next lever is reading `PLAYONE`'s tree order between the flat props and the hill beside them along `intro`'s shore, and between the flat patch and the hill on `land` 266 ([`terrain-loss.md`](../../../research/parity/drawing/terrain-loss.md#open-questions) open question 1; [`world-scene-ground-pass.md`](../../../research/playone-exe/world-scene-ground-pass.md#open-questions) open question 1).
The switch is [`switches/DBG_EDGE_HOLD.diff`](switches/DBG_EDGE_HOLD.diff).
