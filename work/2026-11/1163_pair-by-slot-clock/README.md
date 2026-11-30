---
title: "Pair each captured page with the tick PLAYONE drew it at"
started: 2026-11-27
issue: 1163
outcome: "Closed as completed on 2026-11-27: #1165 (Part of #1163) pairs each capture page with render tick `slot_clock - slot_ticks + 1`, and `film_tick` stays the tag."
---

# Pair each captured page with the tick PLAYONE drew it at

The question: which render does a captured page belong to?
The headline pairs it with the state at `film_tick - 1`; [#1163](https://github.com/neilsh/stunt-reel/issues/1163) found that the slot pass's clock and ticks word date the page better.
[`journal.md`](journal.md) holds the build and the re-pin.
[`pairs.csv`](pairs.csv) holds each reference page's words and the tick it is now scored at.
