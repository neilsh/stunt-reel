---
summary: "Index of surprising behaviour in the original Stunt Island programs, one line each, linking to the note that holds the evidence."
---

# Quirks of the Original Game

Surprising, inconsistent or bug-like behaviour of the original programs, gathered from the research notes.
This page is a selection, not a full census.
The linked section holds the evidence and its limits, and wins where a line here disagrees.
Each line ends with the section's [evidentiary tier](../docs/SPEC.md#24-evidentiary-tiers--contract-anchor-system): E is Established, SI Supported Inference, BO Bounded Observation, H Hypothesis.

A new quirk goes to the note for its subject first ([routing rule](README.md#routing-rule)), then gets a line here.

## Drawing and shading

- A rotated actor is lit as if it were turned the opposite way: `PLAYONE` lights it with `R · L`, not the transpose ([light § 1.3](playone-exe/light.md#13-a-rotated-actor-is-lit-by-r--l)). E for the arithmetic.
- The Gouraud span step divides by the span's width, not the width less one, so the right end's shade is never reached ([terrain shade § 6](playone-exe/terrain-shade.md#6-the-filler-writes-an-index-ramp)). E.
- On the clipped flat fallback, `GVPOLY` loads the first corner's shade offset but never reads the shade, so it shifts whatever the edge builder left in `AX` ([terrain shade § 5](playone-exe/terrain-shade.md#5-index-composition)). E.
- The routines read compute no normal, cross product or signed area to cull a back face: the two edge walks leave most of its rows empty, though it can still draw some, such as at an apex or across a thin part ([facing](playone-exe/sod-vm-facing.md#back-faces-the-span-test)). E for the walks and the row test, H for which rows still draw.
- A two-vertex polygon has no facing test, so a line draws whatever its vertex order ([two-vertex polygons](playone-exe/sod-vm-lines.md#polygons-of-two-vertices)). SI.
- The polygon clipper has no near plane and cuts at the eye itself ([spans](playone-exe/sod-vm-spans.md#the-clip-volume-has-no-near-plane)). E for the instructions, SI for the clip volume.
- A sphere's screen radius is truncated, not rounded ([`OP_SPHERE`](playone-exe/sod-vm-screen-shapes.md#op_sphere-the-screen-disc)). E.
- The actor painter's depth comparison is not transitive across scale bytes ([actor walk § 2](playone-exe/scene-walk-actors.md#2-how-each-node-passes-it-on)). E.
- Film actors get no shape lift, although scenery placements do ([prop height](formats/auxiliary/scenery.md#33-prop-height)). SI.
- A film that never sets variable 14 plays with its scene colours black ([palette fade § 6](playone-exe/palette-fade.md#6-open-points)). SI.
- A film's fade of variable 14 never reaches the cursor and button-bar palette entries 240–255 ([`.FLM` opcodes](formats/flm.md#33-master-opcode-dispatch-table--fmt-flm-opcodes)). E.
- In one `CTRY.FLM` fade under dosbox-automation, the screen lagged the working palette by one frame for entries 0–127 and two frames for 128–255 ([palette fade § 5.2](playone-exe/palette-fade.md#52-the-dac-lags-the-working-palette)). BO.

## Loading and memory

- An `.ALL` id index of 9,992 to 10,000 bytes leaves no cache nodes, and the free-list loop then runs 65,536 times through the segment ([id index limit § 1](playone-exe/id-index-limit.md#1-what-playone-did)). E for the code.
- The chunk cache's node count depends on how much room the id index leaves in a shared 10,000-byte region, not on the chunk count ([film load § 2](playone-exe/film-load.md#2-the-chunk-cache)). E.
- `PLAYONE` ignores file paths and switches on its command line, and acts only on a leading `?` ([startup § 2](playone-exe/startup.md#2-command-line-argument-parsing)). No tier stated.

## Sound

- In Patch #3, under a sound device that starts the mixer, a type-1 sound cue reaches a bare `ret` with a saved `ES` still on the stack, which it takes as its return address ([sound § 2](playone-exe/sound.md#2-from-cue-to-start)). E for the table and stack, SI for the stall or crash.
- A music cue on the other slot leaves the first slot still marked as playing music, so the next cue on that first slot stops the new song ([sound § 4.2](playone-exe/sound.md#42-a-songs-life)). E.
- `STUNT.EXE` writes no sound cue of its own for a prop's crash, a collision between actors, the `explode` action, a bomb's landing or a missile's end, though a `.SET` rule or the editing room can add one ([trigger table](formats/audio/sound-triggers.md#2-the-trigger-table)). E for the writers read.

## Films, sets and sprites

- `PLAYONE` accepts the film opcodes `0xA0`–`0xAF` but hits `int3` on the rest of the documented `0xA0`–`0xBF` range ([`.FLM` opcodes](formats/flm.md#33-master-opcode-dispatch-table--fmt-flm-opcodes)). E.
- The last two bytes of a 64-byte `.SET` prop record belong to the next slot ([prop records § 1](formats/auxiliary/set-props.md#1-prop-record-table-exact-64-byte-stride-0x40)). E for the loader's and saver's reads.
- A stored prop method of 7 is copied unchanged by the loader, and the mover has no handler for it ([set events § 1](formats/auxiliary/set-events.md#1-file-layout-the-event-table-at-0x54)). E.
- A one-shot rule switches itself off by rewriting its own IF type to `never` ([set events § 1](formats/auxiliary/set-events.md#1-file-layout-the-event-table-at-0x54)). E.
- `STUNT.EXE` reads a THEN-slot count of 0 as 4 and an event count of 0 as 16 ([rule formatter](stunt-exe/sets.md#4-the-rule-formatter)). E.
- A placed Follow prop's Y is clamped to 0 or below, so a positive result is stored as 0 ([prop methods](stunt-exe/sets.md#71-the-prop-method-handlers)). E for the write, BO for the clamp holding.
- None of the four shadow-flag writers found in `STUNT.EXE` compares a height, and drawn shapes more than 100 m up keep the flag in 262 of 529 distinct corpus films ([shadow § 2](stunt-exe/shadow.md#2-who-sets-the-shadow-flag)). E for those writers, SI that there are no others, BO for the film count.
- The unscaled sprite draw copies colour 0 instead of treating it as transparent, unlike the scaled one ([`.SPR` § 3.2](formats/auxiliary/spr.md#32-color-index-0-transparency-key)). E in part.

## `MAKEONE`

- Films with no end marker did not finish linking in the runs made, and one built once its marker byte was changed from `0x00` to `0xFF` ([films it cannot finish](makeone-exe/driving.md#11-films-makeone-cannot-finish)). BO.
- Two films that create shape ids no `RES\` file holds crashed `MAKEONE` ([films it cannot finish](makeone-exe/driving.md#11-films-makeone-cannot-finish)). BO.
