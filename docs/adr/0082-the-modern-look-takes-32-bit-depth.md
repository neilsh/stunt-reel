# The modern look takes 32-bit depth

## Status

accepted 2026-12-25 for [#3519](https://github.com/neilsh/stunt-reel/issues/3519).
Amends [ADR 0054](0054-depth-is-reversed-and-infinite.md): its `Depth24Plus` now holds for the Mode 13h and diagnostic looks only.

## Context

With reversed depth and a 0.1 m near plane, one step of a 24-bit fixed-point buffer is about 60 cm at 1 km (ADR 0054), so close surfaces on a distant model swap from frame to frame in the modern look.
ADR 0054 kept 24 bits because with `Depth32Float` lavapipe and the RTX 4070 disagreed on more pixels of the scored look.
The modern look is never scored.

## Decision

* **The depth format follows the look** (`depth_format`): `Depth32Float` in the modern look, `Depth24Plus` in the other two.
* **The modern look has its own `[I5]` constant**, 32 in place of 2, for both the decal pass and ADR 0080's pushed-back draw.
  In a float buffer a constant step is a fraction of the depth itself, so 2 would be about 0.1 mm at 1 km; 32 is a few millimetres there and a few hundredths of a millimetre at 10 m (worked out from the format, not measured).
  The slope term stays 2.

## Considered Options

* **32 bits in every look**: rejected for the reason ADR 0054 gives.
* **Keep the constant at 2**: on lavapipe the decal tests pass with any constant tried from 0 to 128, so they do not choose one.
  32 is what ADR 0054's float trial used, and is a margin for a graphics card that interpolates depth less evenly.

## Consequences

* A decal that is not exactly in its base's plane, and lies behind it, is forgiven by far less at distance in the modern look than before: about as little as it already was close up.
* Coplanar faces that are not decals no longer tie by falling on one step, so which one wins depends on the float depth of each pixel.
* The classic look's renders do not change.
* `Depth24Plus` promises at least 24 bits, and a backend may already give it 32-bit float; the gain is where it does not.
* Speed and a real graphics card are not measured ([#3524](https://github.com/neilsh/stunt-reel/issues/3524)).
