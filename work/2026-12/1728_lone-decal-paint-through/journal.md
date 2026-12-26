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

## 2026-12-24: a pushed-back depth draw before the decal pass

- **Question**: does drawing every decal's depth alone, pushed away from the eye by the decal bias, before the decal pass fix the frames above without losing a mark?
- **Method**: `main` `85895cc` plus the change of [ADR 0080](../../../docs/adr/0080-decals-write-a-pushed-back-depth-before-the-decal-pass.md), behind a scratch switch, lavapipe.
  The classic look was swept on the heuristic track (targets `ctry:890-1010`, `location:3560-3800`, `location:6600-6700`; figures [`sweeps/decal-depth.toml`](sweeps/decal-depth.toml)).
  The Modern look was rendered on the seven films at 640 × 480 with `--no-cel`, every tenth tick.
  The frames named below were also rendered with cel shading at their own ticks, and `traintnl` 630 and 942 and `location` 3580 at 1920 × 1440.
  The plan's trial of the same draw looked at about 20 changed frames of a `--no-cel` render closely ([plan](https://github.com/neilsh/stunt-reel/issues/1728#issuecomment-8026143333)).
- **Result**:
  - Capture, `main` and the change, classic look, at the frames the pull request shows: [`ctry` 914](images/ctry-914-before-after.png), [`intro` 3225](images/intro-3225-before-after.png), [`land` 276](images/land-276-before-after.png), [`traintnl` 430](images/traintnl-430-before-after.png), [`bomb` 2675](images/bomb-2675-before-after.png), [`location` 3785](images/location-3785-before-after.png) and [`location` 2223](images/location-2223-before-after.png).
  - Sweep: `winner: none adopts`, target index agreement +0.0007 against a bar of +0.010.
    No film mean falls by more than 0.00001, no frame falls by more than 0.005 (worst −0.0021), and `ctry` 914 rises by 0.0048.
    Pictures: [`ctry` 948](images/ctry-948-decal-depth.png), [`location` 6678](images/location-6678-decal-depth.png).
  - Modern look: the frames of the first entry change as it describes, the fin no longer shows at `traintnl` 1189, and `traintnl` 630 to 660 and `bomb` 1915 do not change.
    The plan's trial saw no mark lost in the frames it looked at.
  - Of the plan's named frames, `location` 5640 is fixed by eye, both crosses keep their black at `traintnl` 942 at 640 × 480 and at 1920 × 1440, and `location` 3580 at 1920 × 1440 loses see-through ink lines and no wall outline seen.
  - Lines needed a rule of their own.
    Tried and set aside: the depth draw at the bias toward the eye (the white edging of the triplane's crosses hid their black at `traintnl` 942), filled faces only (a wing seen edge-on at `intro` 2730 is mostly outline), and a 32 times steeper slope for outlines (the crosses were painted over).
  - An outline corner takes the farthest depth of its triangle.
    A synthetic wing seen at a graze then showed one row of an earlier decal's far edge through a later decal that reached farther.
    In the same synthetic runs a later decal's outline can lose part of its width to an earlier decal's fill.
    Pushing the corner a further triangle's depth closed that row, but on `traintnl` 880 the rotor blur then showed through the far edge of the middle wing, so it was set aside.
  - Cel shading's ink depth pass is still needed: without it `traintnl` 740 to 800 show a second line inside a wing's edge.
  - Speed, `main` against the change on lavapipe in the classic look: `intro` 2380-2440 −2.9% ([summary](ab-intro-13h-summary.md)), `location` 3500-3620 +10.2% in four rounds ([summary](ab-location-13h-summary.md)) and +1.4% in ten ([summary](ab-location-13h-again-summary.md)).
    `mise run ab` renders into the render store, which holds the classic look only, so in the Modern look six alternated runs of every second tick were timed by wall clock with loading: `location` +0.4%, `intro` −2.6%, both inside the spread of the runs.
  - Web player, Modern look, headless Chromium on the software adapter with Mesa's shader cache off, ten alternated visits each of `main` and the change: the median `firstMovingFrame` mark is 293 ms on `main` and 291 ms with the change.
    That mark does not wait for the GPU process; waiting for the first submitted work to finish took 21 to 60 s on both sides (13 visits), which hides any difference of the size of a pipeline compile.
- **Verdict**: adopted in all three looks, in the classic look by the owner's choice of 2026-12-24 against the adoption rule.
  `[Bounded Observation]`: lavapipe, seven films; the Diagnostic look was checked by the synthetic GPU tests and not on the films; no GPU was timed.
- **Lives in**: [ADR 0080](../../../docs/adr/0080-decals-write-a-pushed-back-depth-before-the-decal-pass.md) and [`render-model.md`](../../../research/parity/drawing/render-model.md) section 3.
