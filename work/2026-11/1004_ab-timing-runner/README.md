---
title: "Each render-time measurement writes its own interleaved A/B timing runner"
started: 2026-11-23
issue: 1004
outcome: "Landed as `mise run ab` in #1016 (Part of #1004). Its first A/A missed the ±1% median bar (-9.4%); #1018's re-run (#1097) missed it at -1.07%, and on 2026-11-26 the owner accepted that result as an exception, not a pass, and freed #1001."
---

# Each render-time measurement writes its own interleaved A/B timing runner

Issue #1004: `mise run ab`, a shared interleaved A/B timing runner for headless renders ([`ab.py`](../../../python/scripts/ab.py), [`ab_timing.py`](../../../python/stunt_reel/ab_timing.py), [how to use it](../../../docs/howto/time-a-headless-render.md#3-time-variants-against-each-other)).

The owner's A/A check, one binary on both sides of Span B on lavapipe in 4 alternating pairs, missed its first condition: a median loop change of `-9.4%` against `±1%`; the second, neither side faster in all 4 pairs, held (`b` won 2 of 4).
Per the owner's ruling it was not re-run, the tool shipped as `Part of #1004`, and the issue goes to `status:ready-for-human`; `#1001` does not time with the tool until the owner has seen the figures ([`journal.md`](journal.md), raw rows [`aa-span-b.csv`](aa-span-b.csv)).
