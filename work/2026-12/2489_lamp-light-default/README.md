---
title: "Lamps light nothing around them"
started: 2026-12-25
issue: 2489
outcome: "#3509 makes summed lamp light the modern look's night default in both players, with `--no-lamp-lights` and a web checkbox to go back to the pools; on a laptop it adds about 1 ms or less a frame on an RTX 4070, and single readings on a Radeon 610M put it up to 17 ms higher at night."
---

# Lamps light nothing around them

#3496 gave lamp light its curve, and #3509 makes it the modern look's night default, with `--no-lamp-lights` and the web player's Lamp light box to go back to the pools.
The speed figures taken before the merge are in the [journal](journal.md).
