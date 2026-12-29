---
title: "perf(render): modern-look outlines take most of the frame on a weak GPU"
started: 2026-12-27
issue: 3600
outcome: ""
---

# perf(render): modern-look outlines take most of the frame on a weak GPU

Draw each instanced prop outline segment as one quad; [journal](journal.md).
The modern look's depth-only draw of the ground outlines no longer shades its pixels ([PR 3773](https://github.com/neilsh/stunt-reel/pull/3773)).
The world's outlines, except decals', are lit at their corners ([#3818](https://github.com/neilsh/stunt-reel/issues/3818)).
Left on the issue: the streamed ground's and world's outlines still stamp, and decal outlines keep the full shader.
