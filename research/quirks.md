---
summary: "Index of surprising behaviour in the original Stunt Island programs, one line each, linking to the note that holds the evidence."
---

# Quirks of the Original Game

Surprising, inconsistent or bug-like behaviour of the 1992 programs, gathered from the research notes.
This page is a selection, not a full census.
The linked section holds the evidence and its limits, and wins where a line here disagrees.
Each line ends with the section's [evidentiary tier](../docs/SPEC.md#24-evidentiary-tiers--contract-anchor-system): E is Established, SI Supported Inference, BO Bounded Observation, H Hypothesis.

A new quirk goes to the note for its subject first ([routing rule](README.md#routing-rule)), then gets a line here.

## Drawing and shading

- A rotated actor is lit as if it were turned the opposite way: `PLAYONE` lights it with `R · L`, not the transpose ([light § 1.3](playone-exe/light.md#13-a-rotated-actor-is-lit-by-r--l)). E for the arithmetic.
- The Gouraud span step divides by the span's width, not the width less one, so the right end's shade is never reached ([terrain shade § 6](playone-exe/terrain-shade.md#6-the-filler-writes-an-index-ramp)). E.
- On the clipped flat fallback, `GVPOLY` loads the first corner's shade offset but never reads the shade, so it shifts whatever the edge builder left in `AX` ([terrain shade § 5](playone-exe/terrain-shade.md#5-index-composition)). E.
- Back faces are culled with no normal, cross product or signed area in the routines read: the two edge walks leave a back face's rows empty ([facing](playone-exe/sod-vm-facing.md#back-faces-the-span-test)). E.
- A two-vertex polygon has no facing test, so a line draws whatever its vertex order ([facing](playone-exe/sod-vm-facing.md#back-faces-the-span-test)). E.
- The polygon clipper has no near plane and cuts at the eye itself ([spans](playone-exe/sod-vm-spans.md#the-clip-volume-has-no-near-plane)). E for the instructions, SI for the clip volume.
- A sphere's screen radius is truncated, not rounded ([`OP_SPHERE`](playone-exe/sod-vm-screen-shapes.md#op_sphere-the-screen-disc)). E.
- The actor painter's depth comparison is not transitive across scale bytes ([actor walk § 2](playone-exe/scene-walk-actors.md#2-how-each-node-passes-it-on)). E.
- Film actors get no shape lift, although scenery placements do ([prop height](formats/auxiliary/scenery.md#33-prop-height)). SI.
- A film that never sets variable 14 plays with its scene colours black ([palette fade § 6](playone-exe/palette-fade.md#6-open-points)). SI.
- A film's fade of variable 14 never reaches the cursor and button-bar palette entries 240–255 ([`.FLM` opcodes](formats/flm.md#33-master-opcode-dispatch-table--fmt-flm-opcodes)). E.
- A new palette reaches the screen one frame late for entries 0–127 and two frames late for 128–255 ([palette fade § 5.2](playone-exe/palette-fade.md#52-the-dac-lags-the-working-palette)). BO.

## Loading and memory

- An `.ALL` id index of 9,992 to 10,000 bytes leaves no cache nodes, and the free-list loop then runs 65,536 times through the segment ([id index limit § 1](playone-exe/id-index-limit.md#1-what-playone-did)). E for the code.
- The chunk cache's node count depends on how much room the id index leaves in a shared 10,000-byte region, not on the chunk count ([film load § 2](playone-exe/film-load.md#2-the-chunk-cache)). E.
- Before a film starts, the loader passes every chunk of the archive through the cache ([film load § 1](playone-exe/film-load.md#1-the-load-0x4b04)). E.
- `PLAYONE` ignores file paths and switches on its command line, apart from a literal `?` ([startup § 2](playone-exe/startup.md#2-command-line-argument-parsing)). No tier stated.

## Sound

- In Patch #3, a type-1 sound cue reaches a bare `ret` with a saved `ES` still on the stack, which it takes as its return address ([sound § 2](playone-exe/sound.md#2-from-cue-to-start)). E for the table and stack, SI for the stall or crash.
- A song plays once and stops unless its cue sets flag bit `0x80` ([sound § 4.2](playone-exe/sound.md#42-a-songs-life)). E.
- A prop's crash, a collision between actors, the `explode` action, a bomb's landing and a missile's end write no sound cue ([trigger table](formats/audio/sound-triggers.md#2-the-trigger-table)). No tier stated.

## Films, sets and sprites

- `PLAYONE` accepts the film opcodes `0xA0`–`0xAF` but hits `int3` on the rest of the documented `0xA0`–`0xBF` range ([`.FLM` opcodes](formats/flm.md#33-master-opcode-dispatch-table--fmt-flm-opcodes)). E.
- The last two bytes of a 64-byte `.SET` prop record belong to the next slot ([prop records § 1](formats/auxiliary/set-props.md#1-prop-record-table-exact-64-byte-stride-0x40)). E for the loader's and saver's reads.
- A stored prop method of 7 is copied unchanged by the loader, and the mover has no handler for it ([set events § 1](formats/auxiliary/set-events.md#1-file-layout-the-event-table-at-0x54)). No tier stated.
- A one-shot rule switches itself off by rewriting its own IF type to `never` ([set events § 1](formats/auxiliary/set-events.md#1-file-layout-the-event-table-at-0x54)). E.
- `STUNT.EXE` reads a THEN-slot count of 0 as 4 and an event count of 0 as 16 ([rule formatter](stunt-exe/sets.md#4-the-rule-formatter)). E.
- A placed Follow prop's Y is clamped to 0 or below, so a positive result is stored as 0 ([prop methods](stunt-exe/sets.md#71-the-prop-method-handlers)). E for the write, BO for the clamp holding.
- Nothing that sets the shadow flag compares a height, so shapes more than 100 m up keep it in many corpus films ([shadow § 2](stunt-exe/shadow.md#2-who-sets-the-shadow-flag)). SI that the writers listed are all.
- The unscaled sprite draw copies colour 0 instead of treating it as transparent, unlike the scaled one ([`.SPR` § 3.2](formats/auxiliary/spr.md#32-color-index-0-transparency-key)). E in part.
- Sprites written by the `PCX2SPR` tool lack the encoding word, so the game would draw them two pixels to the left ([`.SPR` § 2.3](formats/auxiliary/spr.md#23-pcx2spr-output)). H.

## `MAKEONE`

- Films with no end marker did not finish linking in the runs made, and one built once its marker byte was changed from `0x00` to `0xFF` ([films it cannot finish](makeone-exe/driving.md#11-films-makeone-cannot-finish)). BO.
- Two films that create shape ids no `RES\` file holds crashed `MAKEONE` ([films it cannot finish](makeone-exe/driving.md#11-films-makeone-cannot-finish)). BO.
