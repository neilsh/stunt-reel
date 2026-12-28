# The modern look takes 32-bit depth

## Status

accepted 2026-12-25 for [#3519](https://github.com/neilsh/stunt-reel/issues/3519).
Amended 2026-12-28 for [#3757](https://github.com/neilsh/stunt-reel/issues/3757): the modern look's near plane (below).
Amends [ADR 0054](0054-depth-is-reversed-and-infinite.md): its `Depth24Plus` and 0.1 m near plane now hold for the Mode 13h and diagnostic looks only.
Amends [ADR 0080](0080-decals-write-a-pushed-back-depth-before-the-decal-pass.md): the constant of its pushed-back draw is -32 in the modern look.

## Context

With reversed depth and a 0.1 m near plane, one step of a 24-bit fixed-point buffer is about 60 cm at 1 km (ADR 0054), so close surfaces on a distant model cannot be told apart, and [#3519](https://github.com/neilsh/stunt-reel/issues/3519) reports them swapping from frame to frame in the modern look.
ADR 0054 kept 24 bits because with `Depth32Float` lavapipe and the RTX 4070 disagreed on more pixels of the scored look.
The modern look is never scored.

## Decision

* **The depth format follows the look** (`depth_format`): `Depth32Float` in the modern look, `Depth24Plus` in the other two.
* **The modern look has its own `[I5]` constant**, 32 in place of 2, for both the decal pass and ADR 0080's pushed-back draw.
  In a float buffer a constant step is `2^(e - 23)` of the triangle's largest depth, so for a triangle lying wholly at 1 km, 2 would be about 0.15 mm and 32 a few millimetres, and at 10 m 32 is a few hundredths of a millimetre (worked out from the format, not measured).
  The slope term stays 2.

## Considered Options

* **32 bits in every look**: rejected for the reason ADR 0054 gives.
* **Keep the constant at 2**: on lavapipe the decal tests pass with any constant tried from 0 to 128, so they do not choose one.
  32 is what ADR 0054's float trial used, set from a rounding bound: that trial drew the same index planes on the RTX 4070 with 2, 16 and 64 on the ticks it sampled, under the parity look and a 0.5 m near plane ([journal](../../work/2026-11/637_reversed-z/journal.md#2026-11-16-the-decal-bias-constant-on-single-ticks)).

## Consequences

* Seen face-on, a decal that lies behind its base is forgiven by far less at distance in the modern look than before (a few millimetres at 1 km, not about 1.2 m); on a tilted face the slope term, unchanged, forgives more.
* Coplanar faces that are not decals no longer tie by falling on one step, where the draw order settled them, so which one wins depends on the float depth of each pixel.
  The game's own shapes and scenery flicker or change colour in places in the modern look, most likely on such faces: on LAND, a hangar's back wall breaks into stripes around tick 400 to 408 and turns dark green at 419, and a fighter's underside shows a toothed edge (stills on lavapipe, 960x720, 2026-12-25).
  The owner accepted this; [#3532](https://github.com/neilsh/stunt-reel/issues/3532) tracks it (the amendment below settles the wall; the fighter's edge is another fault, [#3573](https://github.com/neilsh/stunt-reel/issues/3573)).
  Elsewhere in the same stills some edges come out cleaner; 71 of 84 stills differ, none by more than 0.31 % of pixels.
* The classic look's renders do not change: the planes of all seven reference films are byte-identical.
* `Depth24Plus` promises at least 24 bits, and a backend may already give it 32-bit float; the gain is where it does not.
* Speed and a real graphics card are not measured ([#3524](https://github.com/neilsh/stunt-reel/issues/3524)).

## Amendment 2026-12-25: ties between placements are settled by a push

The stripes on LAND's hangar come from two placements, not two faces of one shape: two back-to-back hangars, shape `0x0745`, put one's green inside wall and the other's brown outside wall at `z = 6846`, facing the same way ([plan](https://github.com/neilsh/stunt-reel/issues/3532#issuecomment-8059301223)).
No decal rule reaches such a pair, since `identify_coplanar_decals` works inside one shape.
The LAND capture shows the green wall at ticks 288, 298, 309, 397 and 408.

* **Which face wins:** the one whose own placement lies on the side the face looks towards, as far-to-near painting draws it.
* **How it wins:** when a world is planned, the losing un-baked prop takes a rank (`coplanar.rs`), and the two instanced vertex shaders push each of its vertices back by `rank * 2^-18` of its own distance, about 4 mm a rank at 1 km.
  On nine LAND frames on lavapipe, `3.0e-8` did nothing, `1.2e-7` and `2.4e-7` worked in part, and every value from `4.8e-7` to `1.2e-4` gave identical frames ([plan](https://github.com/neilsh/stunt-reel/issues/3532#issuecomment-8059301223)).
  A tie is two faces of different placements and colours, neither a decal, facing the same way, at most 0.25 mm apart, overlapping by at least 10 cm², and not behind opposite branches of one level-of-detail switch.
* **Level pairs**, whose placements lie within 5 cm of each other along the normal, have no face on the visible side: their ranks only make the choice steady, and it can differ between two web detail windows that hold different neighbours.

Considered: going back to 24-bit depth (undoes #3519, and draws the wrong wall), rounding depth in the fragment shader (faces still split at each step), marking the winner a decal (changes the classic look) and depth-bias pipeline variants (more pipelines for the same result).

Limits:

* Only instanced props are pushed: a loser drawn through the stream, one after a placed sprite among them, still ties.
* A mutual pair, two nodes each winning on a different plane, cannot be ordered by one rank a node; the smaller pair is dropped.
* Baked world geometry is not searched, and a decal on a losing wall is not pushed; the plan found no tie with baked geometry in the seven films.
* The plan found no tie between actors, or between an actor and the world, at the ticks it checked on `ctry`, `land`, `intro`, `balloon` and `traintnl`; `bomb` and `location` actors, community films and `--open-models` worlds are not surveyed.
* A toothed edge on a fighter's underside is a different fault, an outline tying with the next face's fill ([#3573](https://github.com/neilsh/stunt-reel/issues/3573)).
* The classic look draws the brown wall at LAND 408, where the game shows green ([#3574](https://github.com/neilsh/stunt-reel/issues/3574)).

The classic and diagnostic looks draw nothing instanced, so no push reaches them.
The search runs whenever a world is planned in the modern look or for a detail window or web flight, whatever that flight's look: in a cloud container it added roughly 0.1 to 0.3 s to the renderer's open on LOCATION and INTRO (three runs each, noisy), and 0.09 s and 0.27 s to the plans of the two LOCATION detail windows measured (one run each).
Corrected 2026-12-25 by [#3574](https://github.com/neilsh/stunt-reel/issues/3574) ([PR 3603](https://github.com/neilsh/stunt-reel/pull/3603)): the search now runs for every planned world, and the classic and diagnostic looks draw the winner first within one draw list, so LAND 408 shows the green wall.

## Amendment 2026-12-28: the modern look's near plane is 0.0125 m

The 0.1 m near plane cut open the head of an open-model character close to the camera ([#3757](https://github.com/neilsh/stunt-reel/issues/3757)).
A perspective view in the modern look now takes `MODERN_NEAR_CLIP`, an eighth of `DEFAULT_NEAR_CLIP`.
The other two looks' near plane is unchanged: 0.1 m by default, less on a parity frame a close actor lowers.
This amends [ADR 0054](0054-depth-is-reversed-and-infinite.md)'s 0.1 m for the modern look.

* **A power of two** divides every unclipped vertex's reversed float depth, `near / w`, exactly, so those lose no precision.
* **Rule:** an absolute depth constant of the modern look, or one that assumes the near distance, scales with the near plane.
  `INK_NEAR`, the ink's two depth floors, `NEAR_W`, `LAMP_SEEN_FLOOR` and `LIGHT_FLAT_STEPS` are written at this value, and the rank step and rank-sphere floor (ADR 0056) are scaled in the shader (`near_scale`).

A camera inside a mesh still sees its inside.
