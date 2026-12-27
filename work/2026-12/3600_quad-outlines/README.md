---
title: "perf(render): modern-look outlines take most of the frame on a weak GPU"
started: 2026-12-27
issue: 3600
outcome: ""
---

# perf(render): modern-look outlines take most of the frame on a weak GPU

Draw each instanced prop outline segment as one quad; [journal](journal.md).
Left on the issue: the streamed ground's and world's outlines still stamp, outline pixels keep the full shader, and no GPU has been timed.
