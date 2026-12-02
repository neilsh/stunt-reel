# Journal: distilling `hero-shadow.md`

The dated rounds, superseded readings and answered open questions of [`hero-shadow.md`](../../../research/parity/aircraft/hero-shadow.md) as of commit `0105751`, moved here verbatim when the note was distilled to our residual.
Only relative link paths changed; a section or question number in the moved text names the note as it stood at `0105751` (`git show 0105751:research/parity/hero-shadow.md`), and a link to [`sod-vm-frame.md` § 9.1](../../../research/playone-exe/actor-shadow.md#1-the-scene-walk-queues-a-shadow) now reaches a pointer to [`actor-shadow.md`](../../../research/playone-exe/actor-shadow.md).

## 2026-10-22: a black copy flattened at a constant height

From the note's Ruled out section, as it stood at `0105751`, which read every score as `mean_ssim_scored`, CTRY / INTRO unless a single film is named:

Baselines moved between rounds (0.771 / 0.676 on 2026-10-22, 0.7708 / 0.6762 at `d90a047`, 0.7732 / 0.6799 after page timing); each sweep is read against its own baseline.
Nothing below was adopted.

**Ground shadow at a constant height** (2026-10-22).
A black copy of each actor flattened onto a horizontal plane (swept at -1, 0, 0.5, 1, 1.5, 2, 3, 6 and 10 m, layer and palette index 0) lowered CTRY `mean_ssim_scored` from 0.769 to between 0.762 and 0.766 at every height: the capture's shadow is not a flat copy at a guessed ground height.

**Lives in** [`hero-shadow.md`](../../../research/parity/aircraft/hero-shadow.md) Ruled out.

## 2026-10-23: the actor sheared onto the ground along sun directions

From the note's Ruled out section, as it stood at `0105751`:

**Ground shadow as a flattened copy** (decal bias correct, 2026-10-23).
The actor geometry sheared onto the ground along five sun directions (0.3,0.9,0.3 and sign variants, plus straight down), forced to index 0 and lifted 0.1 m: off 0.7713 / 0.6775; presets 0.7648 / 0.6727, 0.7663 / 0.6712, 0.7677 / 0.6715, 0.7665 / 0.6691, 0.7677 / 0.6716.
Every direction loses on both films.
An earlier flat black shadow at several ground heights also lost 0.003 ([log](../../2026-10/parity-log/log.md)).

_Found 2026-10-22 and 2026-10-23 at `d90a047`; see the [parity log](../../2026-10/parity-log/log.md)._

**Lives in** [`hero-shadow.md`](../../../research/parity/aircraft/hero-shadow.md) Ruled out.

## 2026-11-02: the capture's index-0 pixels near our actor

From section 1 of the note, as it stood at `0105751`:

* **Ground shadow.**
  The capture draws a black monoplane-shaped silhouette on the ground below the aircraft (the aircraft is a biplane; only one actor draw exists at tick 448). 65,982 black pixels over the 114 scored frames (up to 1,588 in one, present in 83), offset from the actor centroid by median dx -29, dy +41 px.
  Nothing in our renderer drew it until [#206](https://github.com/neilsh/stunt-reel/issues/206) (**Ground shadow: drawn**, below); the measurements in this bullet predate that.
  Its source is narrowed in the next bullet: the shape does not contain it; the engine draws it.
  A flattened copy at a guessed constant height or along a sun direction does not reproduce it (see Ruled out).
  Re-measured 2026-11-02 on the current reference capture (`vault-ctry` 004): capture index 0 covers 64,596 scene pixels over the 114 scored frames (peak 1,596), present in every frame because index 0 also draws distant detail; within our actor's bounding box widened 60 px each side and extended 100 rows down, and outside our actor, 54,685 pixels, 20 or more on 72 frames, centroid offset from our actor's centroid median dx -10, dy +57.
  These are upper bounds: the window is not a shadow mask, so any distant index-0 detail inside it is counted too, and it can pull the centroid.
  The offset moved with our aircraft (now 8 rows higher and no longer left), not with the shadow.
  After #132 (`793895e`), same window and the same caveat: 54,663 pixels, 20 or more on 71 frames, median offset dx -9, dy +59.
  The readout grades `shadow-missing` 2 or more on 6 of 12 CTRY sheets and 5 of 12 INTRO sheets, graded before the shadow was drawn ([#99](https://github.com/neilsh/stunt-reel/issues/99)).
  _Source: [the 2026-11-02 readout](../../2026-11/distill-attribution/journal.md#2026-11-02-loss-by-class-after-47-48-and-132)._

**Lives in** [`hero-shadow.md`](../../../research/parity/aircraft/hero-shadow.md) § 1, What the capture shows.

## 2026-11-05: the shadow's source, narrowed statically

From section 1 of the note, as it stood at `0105751`; the full static reading now lives in [`actor-shadow.md`](../../../research/playone-exe/actor-shadow.md):

* **Ground shadow: the source, narrowed** (2026-11-05, static, [#99](https://github.com/neilsh/stunt-reel/issues/99); full reading in [`sod-vm-frame.md` § 9.1](../../../research/playone-exe/actor-shadow.md#1-the-scene-walk-queues-a-shadow)).
  `[Bounded Observation]` that the hero shape holds no shadow: `CTRY.ALL` chunk `0x7F37` (7,604 bytes; the `stisldem/VAULT` copy, the other copy gives the same) has no `0x0171` (`OP_AIRBRUSH`) word at any even offset, so no airbrush op sits in it, reachable or not.
  `[Established]` (disassembled, not run) for the instruction sequences below, in the load image `build/re/playone.img` (`mise run unlzexe`): the actor loop at `0x1E07..0x1E3A` tests each slot's flag byte `[si+1]` for bits 1, 0 and 2 in that order.
  These are `SIF_DRAW`, `SIF_EXISTS` and `SIF_SHADOW` ([`flm.md`](../../../research/formats/flm.md#32-object-type-flags-type_flags-u8)): the create handler `0x3CF2` stores the create's `type_flags` byte verbatim at `[si+1]` (`0x3CFD`, `[Established]`, static, question 11).
  The loop draws the actor with `0x1A90` (skipped for the slot equal to `[0x22DE]`, the view camera's, at `0x1E26`; the skip leaves the shadow test, but the view slots read live on `INTRO.FLM`, 1 and 4, have flags `0x19` and shape 0 and reach neither, `[Bounded Observation]`, question 10), and when bit 2 is set calls `0x19FC` at `0x1E35`.
  `0x19FC` finds the ground plane under the actor's x and z, or takes the height at `+0x20/+0x22` when `+0x22` is nonzero (question 7) (a null pointer at slot `+0x1E` gives y = 0, `0x1A12`, and `0x1C4B` zeroes the Y row, so the shadow lies flat on y = 0) and queues a second draw of the **same shape** (`[si+2]`) at that point, without the `0x80` flag the actor's queue entry carries (`0x1AD6`; the shadow entry's bit is then byte 9 of the shape header, so clear is `[Supported Inference]`).
  `0x1C00` draws such an entry through `0x1C0D`: it builds the object's matrix, replaces its Y row (the second triple, `work:0x80D8..0x80DC`) with `-(a*row0 + c*row2) / b` from the plane's coefficients, so the model's height no longer lifts points off the plane, and runs the normal display-list draw with the byte `work:0x806C` set to `0xFF`.
  In that mode the polygon gateways `0x8010` and `0x8040` draw with `CX = 0` (palette index 0, black) instead of the polygon colour `work:0x41E8`, `GVPOLY` and `GVPOLY16` (`0x995C`, `0x9A24`) take their flat path and skip their shade words, and `OP_ANIMATE` (`0x1F8`, `0xA9DC`) and the other readers listed in [`sod-vm-frame.md` § 9.1](../../../research/playone-exe/actor-shadow.md#1-the-scene-walk-queues-a-shadow) draw in index 0, go flat or skip their work.
  `[Hypothesis]` when written (no live check and no render scored against the capture yet; since scored, see **Ground shadow: drawn** below) for the reading that follows: the capture's black silhouette is the aircraft itself, flattened straight down onto the terrain plane beneath it and filled flat in index 0.
  That also explains the shape: seen from above, a biplane's two wings overlap into the "monoplane" outline, and the ground offset (dy +41 to +59 below the actor) is the aircraft's height.
  For a slot with `SIF_MOVES`, the plane is the ground leaf polygon containing the slot's integer x and z (the last such leaf in walk order), written to slot `+0x1E` by the probe `0x240A` (`0x2631`, `0x26BE`); a slot over no leaf, or never probed, keeps 0 and draws on `y = 0` (`[Established]`, static, question 6); the draw order is worked out in question 9.
  Nothing was run; the draw was read, not observed.
  **What it licenses.**
  `[Hypothesis]` when written, superseded: the rule built and scored (next bullet) flattens onto one plane under the actor's origin, not the terrain under each vertex.
  The proposal was to carry `casts_shadow` (slot create flag `0x04`) on `ActorTransform` and the scene-frame actor; for each such actor, draw its shape a second time in [`scene_renderer.rs`](../../../crates/stunt-render/src/scene_renderer.rs)'s actor loop with every vertex's world Y replaced by the terrain height at its own x and z (the engine's plane is one terrain polygon, so a tile-wise height query is the nearest equivalent), every polygon flat in palette index 0 with no shade and no `OP_ANIMATE` image, as an `[I5]` decal so it does not z-fight the ground.
  The earlier sweeps (Ruled out) flattened to one constant height or sheared along a sun direction, which this rule is neither of: it projects along the vertical onto the sloping terrain.
  Expected gain stays small, about 0.005 to 0.01 SSIM on `CTRY.FLM`.
  **It waited on** what the static read then left open: where the ground plane at slot `+0x1E` comes from, what the `+0x20/+0x22` override is, and whether slot byte `+1` is `type_flags` (questions 6, 7 and 11, answered 2026-11-14), and the handbook's altitude cutoff, which `0x19FC` does not show (question 8, still open).

**Lives in** [`hero-shadow.md`](../../../research/parity/aircraft/hero-shadow.md) § 2, Our draw, and [`actor-shadow.md`](../../../research/playone-exe/actor-shadow.md).

## 2026-11-05: no shadow in the hero shape

From the note's Ruled out section, as it stood at `0105751`:

**Shadow as geometry or an airbrush op inside the hero shape** (2026-11-05, `[Bounded Observation]`).
`CTRY.ALL` chunk `0x7F37` has no `0x0171` word; the shadow is drawn by the engine from the slot flag (section 1), not by the shape.
`OP_ANIMATE` is skipped, not used, in shadow mode.

**Lives in** [`hero-shadow.md`](../../../research/parity/aircraft/hero-shadow.md) Ruled out.

## 2026-11-05: the ground shadow drawn

From section 1 of the note, as it stood at `0105751`:

* **Ground shadow: drawn** (2026-11-05, [#206](https://github.com/neilsh/stunt-reel/issues/206), adopted, evidence-backed).
  `casts_shadow` (create flag `SIF_SHADOW`) rides on `ActorTransform`; the scene frame gives each such actor a shadow matrix, the actor matrix flattened straight down onto the plane of the terrain triangle under its origin (`y = 0` off the map, as for a null plane) and lifted the `[I5]` 1 mm, and the renderer draws the shape again through it, every polygon index 0, in the decal pass.
  Its facing gates (`REJ`, `0x9567`) test the face as flattened, not the real face against the real eye (2026-11-22, `[Supported Inference]`; question 10 and [`sod-vm-execution.md` § 8.6](../../../research/playone-exe/sod-vm-facing.md#facing-flags-op_rej-and-op_ifvis)).
  One plane under the origin, not the terrain under each vertex, because that is what `0x1C0D` does (it rewrites the matrix once).
  Scores (`mean_ssim_scored`): CTRY 0.8642 -> 0.8722, INTRO 0.8166 -> 0.8217, IoU unchanged.
  At CTRY tick 444 the shadow matches the capture's in shape and place.
  What the sweep settled and left open: the terrain plane and the level plane `y = 0` give the same mean scores on both films, and every sampled actor position (CTRY ticks 100, 444, 895; INTRO 48, 1009, 3306) is over a level terrain triangle at `y = 0`, so this sweep does not tell the plane source apart; no per-frame comparison was made (question 6, since answered statically).
  An altitude cutoff of 3, 8, 15 or 30 m above the plane scores the same as none, and 0.01 m (no shadow) gives back the old scores, so all of the gain comes from an actor within 3 m of the ground; the score cannot place the handbook's cutoff (question 8).
  Raising the lift to 1, 3 or 10 cm: CTRY 0.8738 / 0.8739 / 0.8667, INTRO 0.8214 / 0.8187 / 0.8144; 1 cm is within the noise floor and was not adopted.
  INTRO tick 1009 (a triplane on the ground, eye near the ground) first showed the shadow broken into specks where the capture's is solid.
  That was back-face culling, not the depth test: the shadow went through the actor pipeline, which culls by screen winding, and a face flattened onto the ground keeps its winding, so every face wound downward (the wings' undersides here) was dropped.
  Drawing the shadow through a pipeline that culls nothing makes it solid and matches the capture's outline at that tick: CTRY 0.8722 -> 0.8725, INTRO 0.8217 -> 0.8273, IoU unchanged (adopted, heuristic track; no image offset says how PLAYONE's shadow draw treats screen winding; the capture is the evidence).

_Found 2026-10-22 and 2026-10-23 at `d90a047`; see the [parity log](../../2026-10/parity-log/log.md)._

**Lives in** [`hero-shadow.md`](../../../research/parity/aircraft/hero-shadow.md) § 2, Our draw, and § 3, Scores.

## 2026-11-11: the shadow entry sorts before the actor

Open question 9 of the note, as it stood at `0105751`:

9. ~~Whether the shadow entry sorts behind the actor~~ Settled 2026-11-05, direction read 2026-11-11 ([#400](https://github.com/neilsh/stunt-reel/issues/400)): the sort at `0x1B88` paints every shadow before every actor provided the shadow entry's `0x80` bit is clear: the sort and walk are `[Established]` (disassembled, not run), the bit is `[Supported Inference]` (untraced byte 9 of the shape header) ([`sod-vm-frame.md` § 9.1](../../../research/playone-exe/actor-shadow.md#1-the-scene-walk-queues-a-shadow)); our depth test keeps the actor in front of its shadow.

**Lives in** [`hero-shadow.md`](../../../research/parity/aircraft/hero-shadow.md) § 2, Our draw, and [`actor-shadow.md` § 1](../../../research/playone-exe/actor-shadow.md#1-the-scene-walk-queues-a-shadow).

## 2026-11-14: the plane and height writer and the slot flag byte

Open questions 6, 7 and 11 of the note, as they stood at `0105751`:

6. The ground plane for the shadow (the score cannot settle it: under every sampled actor on both films the terrain is level at `y = 0`, so the terrain plane and a null plane draw the same; [#206](https://github.com/neilsh/stunt-reel/issues/206)): `0x19FC` reads three coefficients through the pointer at slot `+0x1E` (`a`, `b`, `c` at `+0`, `+2`, `+4` of the target and a 32-bit constant `D` at `+6`) and solves `y = (D - a*x - c*z) / b` at the actor's x and z.
   Who writes slot `+0x1E`, and whether it is the terrain leaf polygon the ground draw uses, is untraced ([#99](https://github.com/neilsh/stunt-reel/issues/99)).
   Answered 2026-11-14 (`[Established]`, static): the probe `0x240A` stores the plane of the ground leaf whose polygon contains the slot's `x`, `z`, for slots with `SIF_MOVES` only; a slot over no leaf, or never probed, keeps 0 ([`sod-vm-frame.md` § 9.1](../../../research/playone-exe/actor-shadow.md#1-the-scene-walk-queues-a-shadow)).
   Whether to follow it in the renderer: [#499](https://github.com/neilsh/stunt-reel/issues/499).
   _Source: [the #478 static read](../../2026-11/478_shadow-plane/journal.md#2026-11-14-the-shadow-plane-writer-the-view-slot-and-the-0x806c-readers-read-statically)._
7. Slot `+0x20/+0x22` is a precomputed shadow height that `0x19FC` uses when `+0x22` is nonzero.
   Its writer and when it is set (an object resting on a surface?) are untraced.
   Answered 2026-11-14 (`[Established]`, static): the same probe stores the top of an object's collision box with code 8 that the slot overlaps ([`sod-vm-frame.md` § 9.1](../../../research/playone-exe/actor-shadow.md#1-the-scene-walk-queues-a-shadow), [#499](https://github.com/neilsh/stunt-reel/issues/499)).
11. ~~Whether slot byte `[si+1]` is the create `type_flags`~~ Answered 2026-11-14 (`[Established]`, static): the create handler `0x3CF2` stores the byte verbatim (`0x3CFD`) ([`sod-vm-frame.md` § 9.1](../../../research/playone-exe/actor-shadow.md#1-the-scene-walk-queues-a-shadow)).

**Lives in** [`hero-shadow.md`](../../../research/parity/aircraft/hero-shadow.md) [`actor-shadow.md` § 3](../../../research/playone-exe/actor-shadow.md#3-where-the-plane-and-height-come-from); our side in § 2, Our draw.

## 2026-11-20: the altitude cutoff, narrowed to the view cull

Open question 8 of the note, as it stood at `0105751`, holding its rounds of 2026-11-05, 2026-11-14, 2026-11-16 and 2026-11-20:

8. The handbook says an airborne object's shadow appears only when it is close to the ground.
   `0x19FC` shows no altitude test; the cutoff may be in the cull `0x1B0C` or the ground-plane lookup.
   Narrowed 2026-11-05: on both films a cutoff anywhere from 3 to 30 m scores the same as none ([#206](https://github.com/neilsh/stunt-reel/issues/206)), so the score cannot place it; a live probe of a high-altitude `INTRO.FLM` frame would settle it.
   Narrowed 2026-11-14: the shadow draw's setup, `0x1E2F` to `0x1D5F`'s, reads no actor height (`[Established]`, static; the display-list run inside `0x1D5F` was not reread), though the probe's tree walk does, so a high actor can get the `y = 0` plane instead of the ground leaf's, untested over raised ground; the films' `SIF_SHADOW` flips follow no one height (`[Bounded Observation]`).
   _Source: [the #478 static read](../../2026-11/478_shadow-plane/journal.md#2026-11-14-the-shadow-plane-writer-the-view-slot-and-the-0x806c-readers-read-statically)._ Narrowed 2026-11-16: no height compare in the display-list run or in `STUNT.EXE`'s shadow draw; in the frames sampled live (`CTRY.FLM` slot 0 at about 10.5 m, `FLIP.FLM` slots 8 and 29 at 222 to 383.5 m, all over level ground) the shadow keeps its plane and the view cull `0x1B0C` drops it because its ground point is out of view, so in those frames the cutoff is the framing, not a height (`[Bounded Observation]`, [`sod-vm-frame.md` § 9.1](../../../research/playone-exe/actor-shadow.md#1-the-scene-walk-queues-a-shadow)). That a renderer clipping to the view matches it, and that a height cutoff such as those scored above has no counterpart in PLAYONE, is `[Hypothesis]`: no height compare was found in the draw path, but no frame was found with a high actor whose ground point is in view, or over raised ground. _Source: [the #512 breaks](../../2026-11/512_altitude-cutoff/journal.md#2026-11-16-the-shadows-cull-the-display-list-run-and-stuntexes-shadow-draw)._ Narrowed 2026-11-16, correcting the 2026-11-14 reading above: the probe's ground plane does not depend on height, since no ground leaf lies below a cube node (`[Established]`, static), so a high actor does not fall to the `y = 0` plane by altitude; and in `THE.FLM` shadows of actors 129 to 270 m above raised ground kept their leaf's plane and, with the ground point in view at ticks 884 and 885, reached the shadow draw `0x1C0D` (`[Bounded Observation]`, [`sod-vm-frame.md` § 9.1](../../../research/playone-exe/actor-shadow.md#1-the-scene-walk-queues-a-shadow)). So no height test was seen hiding a shadow. _Source: [the #512 raised-ground breaks](../../2026-11/shadow-raised-ground/journal.md#2026-11-16-raised-ground-and-a-high-actors-shadow-in-view)._ Narrowed 2026-11-20 ([#628](https://github.com/neilsh/stunt-reel/issues/628)): the `THE.FLM` capture shows those shadows as a black index-0 mark of 23 to 41 pixels on a hillside from tick 837 to 892, with no helicopter of the formation in the view, and a copy of `PLAYONE.EXE` that never calls the shadow queue draws the same frames without it. That control removes every slot's shadow, including slots 0 and 34, whose shadows were not placed, so the mark is given to slots 3 to 16 by position, where their breakpoint view points project. So in the films and heights observed the view cull is the whole cutoff, and a height cutoff in our renderer would hide shadows PLAYONE draws and shows (`[Bounded Observation]`: one film for the in-view case, seen at ticks 837 to 892, with the actors' 181 to 270 m read by breakpoint at ticks 884 and 885; [`sod-vm-frame.md` § 9.1](../../../research/playone-exe/actor-shadow.md#1-the-scene-walk-queues-a-shadow)). _Source: [THE.FLM's high shadows in the captured pixels](../../2026-11/628_high-actor-shadow-pixels/journal.md#2026-11-20-theflms-high-shadows-in-the-captured-pixels)._

**Lives in** [`hero-shadow.md`](../../../research/parity/aircraft/hero-shadow.md) [`actor-shadow.md` § 7](../../../research/playone-exe/actor-shadow.md#7-the-altitude-cutoff-is-the-view-cull); our side in § 3, Scores.

## 2026-11-22: the near plane is not the view slot's missing footprint

From the note's Ruled out section, as it stood at `0105751`:

**The near plane as the view slot's missing footprint** (2026-11-20 and 2026-11-22, `[Bounded Observation]`, `BRETT.FLM`).
A 0.05 m near plane (2026-11-20) and the 0.1 m one now in the renderer (2026-11-22) fill the bottom rows with the road but leave the view slot's shadow at 22 index-0 pixels on 19 of 20 frames and 3,327 on one (the capture holds 4,856 on each); the cause was the shadow draw's facing gates (question 10), not the clip.
_Source: [the GPU judge and `BRETT.FLM` comparison](../../2026-11/499_view-slot-shadow-gpu/journal.md#2026-11-20-the-gpu-judge-and-the-view-slots-shadow-against-brettflms-capture) (the 0.05 m figures); [the shadow draw's facing gates](../../2026-11/840_brett-view-slot-shadow/journal.md#2026-11-22-the-shadow-draws-facing-gates-test-the-flattened-face) (the 0.1 m plane and the cause)._

**Lives in** [`hero-shadow.md`](../../../research/parity/aircraft/hero-shadow.md) Ruled out.

## 2026-11-22: the view slot's shadow, from the slot record to the facing gates

Open question 10 of the note, as it stood at `0105751`, holding its rounds of 2026-11-06, 2026-11-14, 2026-11-16, 2026-11-20 and 2026-11-22:

10. ~~What `[0x22DE]` holds, and whether its slot's shadow is drawn~~.
    The loop skips the actor draw for that slot (`0x1E26`) but not its shadow test.
    Answered 2026-11-06: the view camera's slot record, `[0x4888 + 2 × view_obj + 0x2E]`, stored by the view setup at `0x1206` and read live on `INTRO.FLM` ([`memory-map.md`](../../../research/playone-exe/memory-map.md) § 1).
    The skip at `0x1E26` is of the actor draw only, so the slot reaches the shadow call at `0x1E35` only with draw, exists and shadow flags set and a nonzero shape `[si+2]`.
    `[Bounded Observation]`: the two view slots read live (slot 1 at ticks 2678-2766, slot 4 at 2801) had flag byte `0x19` (bits 1 and 2 clear) and shape 0, so neither reaches the shadow queue; no live frame yet shows a `[0x22DE]` slot that does.
    Whether our renderer should draw one stays open.
    Narrowed 2026-11-14 (`[Supported Inference]`): 160 corpus films, none a reference film, view from a slot (slot 0 in 144 of 223 film, slot and flags cases) with flags `0x1F` or `0x17` and a shape, which reaches the shadow queue; our player then dropped the view slot, shadow included, until [#710](https://github.com/neilsh/stunt-reel/issues/710) ([#499](https://github.com/neilsh/stunt-reel/issues/499)).
    Answered 2026-11-16 (`[Bounded Observation]`, by breakpoint and capture, [#510](https://github.com/neilsh/stunt-reel/issues/510)): `PLAYONE` queues the view slot's shadow and the cull keeps or drops its ground point, straight below the eye; in the three slots read it was `BRETT.FLM` ticks 633 to 648 and `NEWFX.FLM` ticks 1831 to 1855, view slot 0 in each, drawn; `TERMIN.FLM` ticks 840 to 897, view slot 2, culled, its ground point below the frame.
    In `BRETT.FLM`'s capture (`corpus/siarchive/Films/OldPLAY/Vault/`, a community film, so not a parity reference) the view car's shadow is a black band across the bottom of the view on 20 of 130 captured frames (frame ticks 409 to 452 and 606 to 761, inside the stream's view-slot spans, which open at the slices starting at ticks 400 and 595 and last to 455 and 766; breaks cover only the second span), which our render lacks; the film has no drawn, shadowed slot without `SIF_MOVES` (#499 item 2) and, in one whole-film break run, no shadow on a code-8 box height (item 3) ([`sod-vm-frame.md` § 9.1](../../../research/playone-exe/actor-shadow.md#1-the-scene-walk-queues-a-shadow)).
    Our renderer draws it since [#710](https://github.com/neilsh/stunt-reel/issues/710): the player lists a view slot with `SIF_DRAW`, `SIF_SHADOW` and a nonzero shape as an actor marked `view`, and the scene gives it a draw of its shadow alone (`ActorDraw::shadow_only`).
    _Source: [the view slot's shadow, live](../../2026-11/510_view-slot-shadow/journal.md#2026-11-16-the-view-slots-shadow-live-and-a-reference-film-for-it)._
    Compared 2026-11-20 (`[Bounded Observation]`, GPU, [#499](https://github.com/neilsh/stunt-reel/issues/499)): the band is 4,856 index-0 pixels in rows 150 to 184 on each of those 20 frames; our view-slot shadow draws 257 of them on tick 716 (SSIM 0.8061 to 0.8375) and none on the other 19, where the eye, at the three ticks printed (430, 638 and 715 of the film's stream), is at the slot's own position 0.15 m above the ground and our rows 170 to 184 are the ocean (layer 1, index 208; `[Supported Inference]`: the ground nearer than the 0.5 m near plane is clipped); a 0.05 m near plane fills those rows with the road (layer 3) but still draws no band on 19 frames and lowers `BRETT.FLM`'s `mean_ssim_scored`.
    The seven reference films are unchanged by the view slot's shadow on the GPU.
    Answered 2026-11-22 (`[Bounded Observation]`, GPU for the pixel count, scores also on lavapipe, [#840](https://github.com/neilsh/stunt-reel/issues/840)): the slot's flags `0x1F` include `SIF_MOVES`, so `PLAYONE` probes its plane (the static-slot rule does not apply), and the footprint was missing because the shadow draw's facing gates tested the unflattened faces against the real eye, which is inside the car: the roof, hood and floor groups were culled, and the groups drawn on tick 639 were walls, which flatten to nothing.
    `PLAYONE`'s `REJ` tests the faces its flattening matrix produced ([`sod-vm-execution.md` § 8.6](../../../research/playone-exe/sod-vm-facing.md#facing-flags-op_rej-and-op_ifvis), `[Supported Inference]`); with the gate tested that way our render holds 4,809 index-0 pixels in rows 150 to 184 on every one of the 20 frames, against 4,856, and the seven reference films' scores rise or hold (ctry 0.9377 to 0.9385, intro 0.8825 to 0.8833, no frame down more than 0.005).
    Not tested, the footprint being explained without them: the cull `0x1B0C` (it passes this slot by break), a near-plane clip of the shadow polygon at `0x1C0D`, the winding from inside and the 1 mm lift at near depths.
    _Source: [the shadow draw's facing gates](../../2026-11/840_brett-view-slot-shadow/journal.md#2026-11-22-the-shadow-draws-facing-gates-test-the-flattened-face)._
    _Source: [the GPU judge and `BRETT.FLM` comparison](../../2026-11/499_view-slot-shadow-gpu/journal.md#2026-11-20-the-gpu-judge-and-the-view-slots-shadow-against-brettflms-capture)._

**Lives in** [`hero-shadow.md`](../../../research/parity/aircraft/hero-shadow.md) § 1, § 2 and § 3, and [`actor-shadow.md` § 6](../../../research/playone-exe/actor-shadow.md#6-the-view-slots-shadow).
