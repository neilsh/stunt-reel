---
title: "Find which explosion cel PLAYONE draws at INTRO 2740"
started: 2026-12-02
issue: 1548
outcome: "The paired render draws the capture's cel (0x1F08) at INTRO 2740, and 0x1F09 at 1508; the worst-frame sheet showed the render at the tag. What is left is the sprite square, about a tick later in the capture than its cel."
---

# Find which explosion cel PLAYONE draws at INTRO 2740

[#1548](https://github.com/neilsh/stunt-reel/issues/1548) asked which `OP_ANIMATE` cel `PLAYONE` draws at `INTRO` page 2740, where the worst-frame sheet showed ours as a different, brighter cel.
The [journal](journal.md) fits every cel of the explosion's table to the capture and to our render around the page, and to page 1508 as well.

Findings live in [`sod-animate.md`](../../../research/playone-exe/sod-animate.md) § 2 and its Open questions; the follow-up is [#1566](https://github.com/neilsh/stunt-reel/issues/1566).
