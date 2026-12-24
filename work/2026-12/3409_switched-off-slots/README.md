---
title: "Objects a film has switched off are still drawn"
started: 2026-12-24
issue: 3409
outcome: "Only the slots PLAYONE's walk draws are listed: below max_obj and holding SIF_DRAW"
---

# Objects a film has switched off are still drawn

Part A of [#3350's plan](https://github.com/neilsh/stunt-reel/issues/3350#issuecomment-8022370700).
The evaluator now lists a slot only when the scene walk would draw it; every slot stays a camera.
The measurements and pictures are in [`journal.md`](journal.md), and the rule is in [`actor-shadow.md` § 1](../../../research/playone-exe/actor-shadow.md#1-the-scene-walk-queues-a-shadow).
