# Journal: lone decals in the reference films (#1728)

## 2026-12-24: the reference films, rendered with and without lone decals writing depth

- **Question**: does any reference film show, in the Modern look, something painting through a lone decal (a filled decal that shares no area with an earlier coplanar polygon)?
- **Method**: `main` `379710b` plus [`switches/DBG_LONE_DEPTH.diff`](switches/DBG_LONE_DEPTH.diff) (never merged), lavapipe.
  The switch computes lone decals in f64 with a 1e-10 floor and, after each decal triangle, redraws a lone one depth only, biased away from the viewer by the decal bias, so coplanar decals and lines still pass over it.
  The base render is the same patched build with the switch unset, which still welds a lone decal's vertices only to each other.
  Each of the seven films was rendered twice at 640 × 480 with `--look modern`, the game's shapes (`--all` from the capture's archive, FreeFlight `SIDATA`), every other 50 Hz tick, and the pairs compared: a pixel counts when a channel differs by more than 12, a frame when such pixels form a cluster of four or more.
- **Result**:

  The figures are [`frames.csv`](frames.csv).

  | Film | Frames compared | Frames that differ |
  |---|---|---|
  | `ctry` | 672 | 392 |
  | `intro` | 1912 | 629 |
  | `land` | 569 | 198 |
  | `balloon` | 597 | 4 |
  | `traintnl` | 623 | 465 |
  | `bomb` | 1866 | 761 |
  | `location` | 4134 | 1666 |

  `balloon`'s largest cluster is 8 pixels.
  Only the largest differences of the other films were looked at; `land`'s was a dark patch shrinking, and what paints it was not identified, so the counts are not counts of faults.
  Five cases are pictured, each a crop with the base render left of the switched one:
  - `ctry` 914 ([picture](images/ctry-914-lone-decal-paint-through.png), with the `vault-ctry` `PLAYONE` capture at 18.28 s first): the barn, shape `0x0262`.
    The far gable's lower side piece (list ordinal 15) paints over the near gable's upper pentagon (ordinal 14, lone), a triangle of 743 pixels.
    The capture shows the barn front there.
    Restricting the switch to ordinal 14 removes the triangle, as does leaving ordinal 15 undrawn.
    The Mode 13h look draws the triangle too: the barn is world scenery, which the actor painter of [ADR 0066](../../../docs/adr/0066-actor-shapes-are-painted-in-list-order-in-the-parity-look.md) does not draw.
  - `location` 6678 ([picture](images/location-6678-lone-decal-paint-through.png)): the road, its markings and a lamp show through a bridge tower.
  - `location` 3784 ([picture](images/location-3784-lone-decal-paint-through.png)): a light ledge behind a tower shows through its wall.
  - `traintnl` 942 ([picture](images/traintnl-942-lone-decal-paint-through.png)): the propeller blur darkens the upper wing, which is nearer the eye.
  - `bomb` 3360 ([picture](images/bomb-3360-lone-decal-paint-through.png)): smoke behind a car covers the upper part of its side (the smoke on the lower part was not judged).
  - `intro` 2730, not in the picture: a fireball behind a biplane's wing covers the wing.
- **Verdict**: found.
  A lone decal writes no depth, so whatever is drawn later and lies behind it passes the depth test: later decals, as [ADR 0046](../../../docs/adr/0046-coplanar-decals-are-drawn-in-an-ordered-pass.md) says, and also the Modern look's smoke and rotor blur.
  `[Bounded Observation]`: lavapipe, seven films, the frames named; only `ctry` 914 was checked against a capture.
  The switch is not a fix as it stands: it was not scored, a decal the original's painter means to cover would now hide what covers it, and a partial overhang is left.
- **Lives in**: [`render-model.md`](../../../research/parity/drawing/render-model.md) section 3.
