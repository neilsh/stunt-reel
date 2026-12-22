---
summary: "`STUNT.EXE` puts the `0x9C` cues in films: engine, gun, missile and player crash, `.SET` rules and the editing room, with their ids and flags; `PLAYONE` plays them."
sidebar_label: "Sound triggers"
---
# What Puts a Sound Cue in a Film

A `0x9C` event says which chunk starts at which tick ([`flm.md` § 3.6](../flm.md#36-audio-cue-event-dispatch)).
This note says what writes one: which game event, which sound, which flags.
Addresses are image offsets into the unpatched `STUNT.EXE`; names of effects are from [`sound-effects.md`](sound-effects.md).

## 1. Who writes `0x9C`

`STUNT.EXE` does, while it flies a stunt and from its editing room.
`[Established]`, read statically.

- **Two slots.**
  The film struct at DS `0xB698` holds two pending cues, an id (`0xB6BE`, `0xB6C0`) and a flag word (`0xB6C2`, `0xB6C4`) each; flag bit `0x10` picks the slot, which is the mixer channel.
  A later store in the same tick replaces the earlier one.
- **The recorder** (`0x97A0`) writes `0x9C`, the flag byte and the id for each filled slot, while a flight is recorded or a tape rewritten.
- **The frame start** (`0x64AD`) empties both slots and plays them, at normal speed and unless the cue is `tape only`.
- **Game events are queued** and run at the end of their tick, followed at once by a film slice, so a flight's cue lies in a second, zero-duration slice with the actor changes those queued events made, after the slice that holds the tick's movement.

The stores into the slots are the five fixed writers of § 2, the `.SET` rule action, the editing room's command and the film reader, which reloads a tape's own cues when it is rewritten; the rest clear them.
Every byte match of the four addresses and every `+0x26`..`+0x2C` store was read; a store through another pointer would not show.

`PLAYONE.EXE` carries the same recorder (`0x41CD` in its image), but its stores into a slot are clears, its film reader and a copy between its two film structs, so no new cue starts there.
`[Supported Inference]` from that search of its stores.

_Source: [who writes a sound cue](../../../work/2026-12/2900_sound-triggers/journal.md#2026-12-22-who-writes-a-sound-cue)._

## 2. The trigger table

The flags name loop (`0x80`), channel (`0x10`) and volume (`0x0C`, step 4 of 4 in every fixed row); the mixer reads no other bit.

| Event | Writer | Sound | Flags | Films / cues | Raw takes (`.TKE`) |
|---|---|---|---|---|---|
| Engine running | `0x3978` | the plane's engine id, `0xC302`-`0xC307` | `0x8F` loop, channel 0 | 165 / 2,444 | 13 / 37 |
| Machine gun starts firing | `0x596C` | `0xC31B` M.Gun Blast | `0x9F` loop, channel 1 | 31 / 177 | 3 / 5 |
| Machine gun stops | `0x5A34` | `0xC31E` Silence | `0x1F` channel 1 | 35 / 191 | 3 / 6 |
| Missile launch | `0x59FB` | `0xC31F` Missile Fire | `0x1F` channel 1 | 24 / 257 | none |
| The player's plane blows up in a crash | `0x5C8D` | `0xC319` Explosion#7 | `0x1F` channel 1 | 5 / 5 | none |
| A `.SET` rule's `play` | `0x5E23` | the rule's | the rule's | not separable | not separable |
| The editing room's `Audio` command | `0x2684` | the one picked | the dialog's, bits `0x03` clear | not separable | not separable |

Films / cues counts the 406 distinct corpus films; 14 raw takes were counted apart.
The five fixed rows are `[Established]`: read in the code, and the corpus cues carry their flags.
The rule and editing-room rows are `[Supported Inference]`: read in the code, but the corpus does not separate their cues.

- **Engine.**
  The id is the last of the 23 words of the plane's [cockpit script](../../stunt-exe/cockpit-scripts.md): over the 55 planes, `0xC302` for 11, `0xC303` 7, `0xC304` 4, `0xC305` 3, `0xC306` 27 and `0xC307` 3.
  The cue is written at a flight's first tick with sound on and a digital device, and again whenever channel 0 is found idle, as after a one-shot sound on it ends; with either off, none is written (`[Supported Inference]` for what the two gate bytes mean).
  Bailing out (`[Supported Inference]` for the name) turns the plane into the Paraglider (`0x7F08`) and writes `0xC307`.
  In the films, the id equals the engine word of slot 0's plane in 415 of the 423 cues where slot 0 holds one (8 unexplained), and in 35 of 35 in the raw takes; the other 2,021 film cues cannot be tested, 1,505 of all 2,444 being in one film, `FLIP.FLM`.
- **Gun and missile.**
  The weapon is the set's `weapon_type` ([`set.md`](../auxiliary/set.md)), which a key cycles in flight.
  The gun cues once per burst, the missile once per launch.
  Bombs (type 3) write no cue, at release or where they land.
- **Player crash.**
  The cue needs the stunt plane (slot 0) to crash into the ground or a structure (the calls at `0x7BB5` and `0xAE1D`), its Explosion switch set ([`set-props.md` § 2](../auxiliary/set-props.md)) and no live crash rule naming slot 0, which takes the crash instead, even when its AND clauses then stop it firing.
  A crash with the gun firing writes the gun's Silence over it on the same slot.
- **No cue for other explosions:** a prop's crash, a collision between actors, the `explode` action, a bomb's landing and a missile's end explode in silence.
- **No cue when the engine stops.**
  The player's explosion stops the live engine sound and records nothing, so a film's engine loop would go on until another channel 0 cue or a speed change.
  `[Supported Inference]`; not watched on playback.
- **Set rules.**
  The rule's byte `+5` is the cue's flag byte ([`set-events.md`](../auxiliary/set-events.md)).
  A `pilot only` sound is played and never recorded; a `tape only` sound is recorded and not played during the flight.
  Over 128 distinct sets, 60 have `play` actions, 419 of them over 90 ids.
- **Editing room.**
  `Audio` puts the picked sound at the mark-in and drops other cues of its channel up to the mark-out; `Silence` removes the chosen channels' cues between the marks and writes none.
  The button names are `[Supported Inference]`, matched by their order.
- **Songs** are cues too, on the song ids ([`music-tracks.md`](music-tracks.md)); no flight writer uses one, so a recorded song cue comes from a rule or the editing room.

_Source: [who writes a sound cue](../../../work/2026-12/2900_sound-triggers/journal.md#2026-12-22-who-writes-a-sound-cue), [the sound-cue census](../../../work/2026-12/2900_sound-triggers/journal.md#2026-12-22-the-sound-cue-census-of-the-corpus)._

## 3. Telling a film's cues apart

The five fixed writers set flag bits `0x01` and `0x02`, which the mixer ignores.
In the 406 films, 3,074 of 20,945 cues (188 films) have them set, and every one is on a fixed row above.
That they were all written in flight is `[Supported Inference]`: the editing room's dialog cannot set the bits, and none of the 419 rule actions does.

The other 17,871 came from rules or the editing room, which the flags do not tell apart.
In 24 pairs of a film and a set of the same name, 176 of 387 such cues equal the id and flags of a recording rule of that set (`CTRY` 4 of 4), which does not prove the rule wrote them.
Sharing a slice with a `create` does not separate the classes either: 95.6% of flagged cues, 92.6% of unflagged stock effects and 96.5% of user-bank cues do, against 40.8% of all slices.

_Source: [the sound-cue census](../../../work/2026-12/2900_sound-triggers/journal.md#2026-12-22-the-sound-cue-census-of-the-corpus)._

## 4. Shape and prop sounds

No shape program was found to name or start a sound.
Each near call or jump to `STUNT.EXE`'s sound start lies in screen code, the editing room, the pause resume, a `pilot only` rule or the frame start; none of the 107 [`.SOD` opcodes](../sod-opcodes.md) is named for sound; and both calls to `PLAYONE`'s sound start are the frame's start, one per slot ([`sound.md` § 2](../../playone-exe/sound.md#2-from-cue-to-start)).
`[Supported Inference]`: an indirect call was not excluded.

So a siren or a hum on a prop is a set rule or an editing-room cue.
Of the ids a film can record, those found stored in game data are a rule's (the word at its action's `+3`) and a plane's engine word; the menu screens' scripts play their own, which no film records.

_Source: [who writes a sound cue](../../../work/2026-12/2900_sound-triggers/journal.md#2026-12-22-who-writes-a-sound-cue)._

## 5. Events a film does not cue

No sound of the original was found for them on playback: `PLAYONE` starts a film's sounds from its cues (§ 4), and the opcode table lists no event for a collision, a crash or a splash ([`flm.md` § 3.3](../flm.md#33-master-opcode-dispatch-table--fmt-flm-opcodes)) `[Supported Inference]`.

So our players play a film's cues, and a sound for anything else is our own addition, not fidelity.
To add one, a player would need:

- to detect the event itself, from the actors or the set, since the film names none;
- an id to play: the original ties an id to an event in the fixed rows of § 2 and in a set's rules, so an impact with neither, such as a prop hitting the ground, has none;
- the sample: our players decode the film's own `.ALL`, which need not hold an id the film never cues (the native window, for a film with no `.ALL`, reads the ids the film cues from the `--game` folder).

## Ruled out

- *`PLAYONE.EXE` as the source of recorded cues*: its recorder has no new sound to write (§ 1).
  _Source: [who writes a sound cue](../../../work/2026-12/2900_sound-triggers/journal.md#2026-12-22-who-writes-a-sound-cue)._
- *Cue ticks as the sign of an event cue*: most cues of every class share their slice with a `create` (§ 3).
  _Source: [the sound-cue census](../../../work/2026-12/2900_sound-triggers/journal.md#2026-12-22-the-sound-cue-census-of-the-corpus)._
- *The editing room's `Silence` as a cue of the Silence chunk*: it removes cues (§ 2).
  _Source: [who writes a sound cue](../../../work/2026-12/2900_sound-triggers/journal.md#2026-12-22-who-writes-a-sound-cue)._

## Open questions

1. Whether a recorded crash leaves the engine looping on playback, as the code says it should.
2. Which of the game's two kinds of hit, a crash or a collision, a given impact with a structure takes, and so whether it sounds.
3. The 8 engine cues whose id differs from slot 0's plane.
4. Patch #3's `STUNT.EXE` was not read beyond holding the same five ids and flags.
