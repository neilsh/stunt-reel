---
title: "Modern look: cross-fade a sprite's cels on the film tick"
started: 2026-12-04
issue: 1718
outcome: "adopted: in the modern look a sprite cross-fades its drawn cel with the neighbouring frame near a switch, half and half at the switch; Mode 13h parity stores byte-identical"
---

# Modern look: cross-fade a sprite's cels on the film tick

In the modern look an `OP_ANIMATE` sprite fades its drawn cel with the neighbouring frame by how far its bank word has gone through the frame, half and half at a frame switch, so an explosion's cels change smoothly instead of stepping ([`render-the-modern-look.md`](../../../docs/howto/render-the-modern-look.md#geometry)).
Only the modern look sets the fade (the other looks have no sprite atlas), and the Mode 13h parity stores are byte-identical to `main`'s; the evidence and clips are in the [journal](journal.md).
