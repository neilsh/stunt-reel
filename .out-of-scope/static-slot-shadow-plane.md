# Plane left in a static slot's record

`PLAYONE.EXE` probes the ground under a slot only when the slot has `SIF_MOVES` ([`actor-shadow.md` § 3](../research/playone-exe/actor-shadow.md#3-where-the-plane-and-height-come-from)).
A shadow-casting slot without it keeps whatever plane and height its record holds: zero in the load image, or what something left there earlier.
Our scene gives every such slot the level plane at `y = 0` ([#3845](https://github.com/neilsh/stunt-reel/issues/3845)).
Keeping the plane that was left in the record is deferred.

## Why this is out of scope

The rule is not fully known: which writer left the `0x0320` plane at `NEWFX.FLM` slot 8, which probe instant counts, and how the slot's previous drawn frame enters it.
That plane is level, so it gives no film to score the difference on.

If it is built, the owner's lean (2026-11-19, untested) is for the scene to replay the film's create timeline to find the slot's last moving occupant and probe the terrain there, which keeps seam 2 free of world-derived data, rather than a new `ActorTransform` field.

## Reconsider when

A film with an archive shows a slot without `SIF_MOVES` whose record holds a sloped or raised plane, or the `0x0320` writer at `NEWFX.FLM` slot 8 is traced.

## Prior requests

- #726: "Shadow plane for a slot without SIF_MOVES: keep the record's plane, not the terrain's (#710 item 2)"
