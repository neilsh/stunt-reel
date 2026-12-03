---
title: "Modern look: draw OP_BLOCK distant squares as soft light blobs"
started: 2026-12-03
issue: 1700
outcome: "adopted: in the modern look a vivid OP_BLOCK is a round lamp the bloom takes and any other a rounded square with a fogged rim; Mode 13h and diagnostic keep the square, parity unchanged"
---

# Modern look: draw OP_BLOCK distant squares as soft light blobs

In the modern look an `OP_BLOCK` in a vivid colour is a round lamp blob whose centre takes white, and any other block is a square with rounded corners and a rim mixed toward the horizon's colour; the Mode 13h and diagnostic looks keep `0xA405`'s square.
The rules and constants are the `BLOCK_*` ones in `mode13h.wgsl`; the census and pictures behind them are in the [journal](journal.md).
