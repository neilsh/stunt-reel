---
title: "Modern look: corners and ground contacts are not darkened"
started: 2026-12-24
issue: 3153
outcome: "Merged as `--ambient-occlusion`, off by default, occlusion found at half size; it misses the 2 ms Chrome bar (+3.2 and +2.5 ms on an RTX 4070 at 1920x1080), accepted by the owner"
---

# Modern look: corners and ground contacts are not darkened

Ambient occlusion in the modern look, behind `--ambient-occlusion`, off by default ([#3153](https://github.com/neilsh/stunt-reel/issues/3153), whose comments hold the plan).
The owner chose on 2026-12-24 to build it at strength 0.6 and a 3 m radius.

- [`journal.md`](journal.md): what was measured.
- [Ambient occlusion](../../../docs/modern-look-finishes.md#ambient-occlusion): what it does.
