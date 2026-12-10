---
title: "fix(render): modern look panics with a wgpu buffer validation error on SZilla films"
started: 2026-12-10
issue: 2220
outcome: ""
---

# fix(render): modern look panics with a wgpu buffer validation error on SZilla films

The [plan](https://github.com/neilsh/stunt-reel/issues/2220#issuecomment-7568647752) is on the issue (approved 2026-12-09).
The first PR does steps 1 to 4: the renderer takes the world mesh instead of copying it, and the world stream's buffer stops at the device's limit, which the device requests at the adapter's own.

## Handoff

Next is step 5: count the kit island's baked world vertices per shape (`instances x vertices`, and why each bakes), then cut them, preferring shared meshes (Neil, 2026-12-09).
The measurements behind the first PR are in [`journal.md`](journal.md).
