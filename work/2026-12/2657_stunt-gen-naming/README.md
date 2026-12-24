---
title: "stunt-gen and pack schema overload \"part\" and stutter on [[template]]"
started: 2026-12-14
issue: 2657
outcome: "Renamed the pack, row schema, builder trait and mesh joints; gate, Python and site tests pass; no prop draws differently."
---

# stunt-gen and pack schema overload "part" and stutter on [[template]]

Specification and file-by-file migration map for resolving overloaded `part` / `parts` and `[[template]]` naming across [`crates/stunt-gen/`](../../../crates/stunt-gen/README.md) and the open-model pack schema.
Tracked in [GitHub issue #2657](https://github.com/neilsh/stunt-reel/issues/2657) under [#2627](https://github.com/neilsh/stunt-reel/issues/2627); see [spec.md](spec.md) for the settled `Recipe` convention, `sand3d` alignment and deviations, worth-borrowing notes, code mapping, compatibility plan, and settled decisions.
