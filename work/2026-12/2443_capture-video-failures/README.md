---
title: "capture-video fails on a quarter of community films (tick log steps back, script timeouts)"
started: 2026-12-12
issue: 2443
outcome: "capture-video records films past one script in segments and accepts the end's clock settle (PR pending)"
---

# capture-video fails on a quarter of community films (tick log steps back, script timeouts)

Five of twenty #2133 sample films failed `capture-video`: three on a film clock that falls at the very end, two on the Lua instruction budget.
The capture document now allows the end's settle back onto a tick the film already showed, and long films record in segments of fresh emulator runs joined into one AVI and log.

- Journal: [`journal.md`](journal.md).
- Finding: [`research/playone-exe/video-capture.md`](../../../research/playone-exe/video-capture.md).
- Tools: [`count_lua.py`](count_lua.py) counts the recording script's Lua instructions offline; [`junction_check.py`](junction_check.py) matches a segmented recording against its pinned pages on each side of the join.
