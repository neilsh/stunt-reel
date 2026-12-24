---
title: "Objects a film has switched off are still drawn"
started: 2026-12-24
issue: 3409
outcome: "A slot is listed only below max_obj and with SIF_DRAW, as PLAYONE's scene walk requires"
---

# Objects a film has switched off are still drawn

Part A of [#3350's plan](https://github.com/neilsh/stunt-reel/issues/3350#issuecomment-8022370700).
The evaluator now lists a slot only below `max_obj` and with `SIF_DRAW`, as the scene walk requires; camera slots are unchanged.
The measurements and pictures are in [`journal.md`](journal.md), and the rule is in [`actor-shadow.md` § 1](../../../research/playone-exe/actor-shadow.md#1-the-scene-walk-queues-a-shadow).
