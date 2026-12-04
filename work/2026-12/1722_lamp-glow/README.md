---
title: "Draw modern-look lamps with a soft glow in a pass of their own"
started: 2026-12-03
issue: 1722
outcome: "adopted: a modern-look OP_DOT lamp is an opaque core with a glow over the scene that fades by the rim, where its core's centre shows; Mode 13h and diagnostic unchanged, parity store files byte-identical, +2-3% frame time on lavapipe"
---

# Draw modern-look lamps with a soft glow in a pass of their own

In the modern look an `OP_DOT` lamp's disc keeps its footprint but draws as an opaque core over its inner 0.35, the same white-mixed centre as before, with a glow round it that a pass after the scene lays over whatever lies behind the lamp, fading to nothing at the rim.
The glow reads the main pass's depth instead of testing against it, so a lamp whose core the scene hides takes no glow and leaves no ring, and the ground a runway lamp sits on does not cut its lower half.
The pictures, timings and the deviations from the issue's plan are in the [journal](journal.md); the constants (`LAMP_CORE_RADIUS`, `LAMP_GLOW`, `LAMP_GLOW_REACH`, `LAMP_CORE_PULL`, `LAMP_SEEN_SLACK`) are for Neil to tune against the pictures.
