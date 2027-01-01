---
title: "fix(render): light coplanar ZLINETO marks with their host face in the modern look"
started: 2027-01-01
issue: 3918
outcome: "fixed on lavapipe: a ZLINETO on a lit face takes its light, on actors and world props; no GPU run"
---

# fix(render): light coplanar ZLINETO marks with their host face in the modern look

In the modern look a `ZLINETO` drawn on a face stayed unlit while the face darkened, so it faded into the face or came out lighter than it.
The decoder now gives such a line its face's normal; see [`journal.md`](journal.md).
