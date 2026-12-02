---
title: "Find whether PLAYONE's explosion cel lags its sprite square by a tick"
started: 2026-12-02
issue: 1566
outcome: "No lag: PLAYONE's cel word and view eye share one slot clock, and its size truncates ours. The square sits up to about 2 px left and up mainly because PLAYONE's view angles differ from ours as its 12-bit lookup does (#1553), then the point truncates toward the centre; the integer square is #1569."
---

# Find whether PLAYONE's explosion cel lags its sprite square by a tick

[#1566](https://github.com/neilsh/stunt-reel/issues/1566) asked why `INTRO`'s explosion square at pages 2740 and 1508 is larger and further left in the capture than ours at the paired tick: a cel word a tick behind the slot's position, or `0x8073`'s rounding and size formula.
The [journal](journal.md) traces `OP_ANIMATE`'s draws on DOSBox-X ([`intro-explosion-blit.toml`](../../../tools/dosbox-x/plans/intro-explosion-blit.toml)) and compares each with our camera and sprite at the same slot clock ([`trace.py`](trace.py), [`switches/DBG_DUMP.diff`](switches/DBG_DUMP.diff)).

Findings live in [`sod-animate.md`](../../../research/playone-exe/sod-animate.md) § 2 to § 4, Ruled out and Open questions; the follow-ups are [#1553](https://github.com/neilsh/stunt-reel/issues/1553) (the view's 12-bit angles) and [#1569](https://github.com/neilsh/stunt-reel/issues/1569) (the integer square).
