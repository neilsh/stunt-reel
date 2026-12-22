---
summary: "How PLAYONE.EXE plays a film's `sound` cue: GAME.CFG's devices and gates, two cue slots, the mixer; the music driver plays one song once, loops it on the cue's bit, stops it on a speed change."
sidebar_label: "Sound playback"
---
# `PLAYONE.EXE`: Sound Playback

How the player turns a `.FLM` `sound` cue ([`flm.md` § 3.6](../formats/flm.md#36-audio-cue-event-dispatch)) into sound.
What the chunks hold is in [`sound-chunk.md`](../formats/audio/sound-chunk.md) and [`xmidi.md`](../formats/audio/xmidi.md), the driver files in [`music-driver.md`](../formats/audio/music-driver.md); the offsets are in [`memory-map.md`](memory-map.md#1-dgroup-memory-reference-table) and [`memory-map-main.md`](memory-map-main.md).
Static reading of both builds' load images (unpatched `corpus/stuntisl/PLAYONE.EXE` and the patched build), `[Established]` unless marked; the two builds differ where § 1, § 2 (the type-1 entry too) and § 4.2 say, and § 5 reads the PC-speaker path of both.

_Source: [the 0x9C handler, the cue's start and the mixer](../../work/2026-12/2247_web-player-sound/journal.md#2026-12-11-the-0x9c-handler-the-cues-start-and-the-mixer), [how the player picks its devices](../../work/2026-12/2897_music-driver/journal.md#2026-12-21-how-the-player-picks-its-devices)._

## 1. The Devices

At start-up the player reads `GAME.CFG`, which `INSTALL.EXE` writes:

| Byte | Into | Meaning |
|---|---|---|
| 0 | `DS:0x2263` | Display mode |
| 1 | `0x2264` | Sound device |
| 2-5 | `0x2266`, `0x2268` | Present only when the sound device is 3 or less: port and IRQ words (`0x0220`, 7 in the shipped files) |
| last | `0x2265` | Music device |

It sets up the music device first, then the sound device:

| Value | Sound device | What the player does | Music device | What the player does |
|---|---|---|---|---|
| 0 | Roland MT-32/LAPC-1 | No handler (word 0, open question 3) | Roland MT-32/LAPC-1 | Loads `DRIVER1.BIN` |
| 1 | Sound Blaster | Mixer, port and IRQ; with music device 1, the mixer's gains quartered | AdLib/Sound Blaster | Loads `DRIVER3.BIN` and the timbres of `VDATA.BIN` |
| 2 | AdLib | No handler (word 0) | Tandy 3-Voice | No handler (word 0) |
| 3 | The Sound Source | Mixer, port (Patch #3: port and IRQ) | PC Speaker | Loads `DRIVER2.BIN` |
| 4 | Tandy 3-Voice | No handler (word 0) | No Music | No driver; its own 50 Hz INT 8 handler |
| 5 | Tandy Sound (DAC) | Mixer (unpatched build only) | Use Sound Device | `DRIVER2.BIN` under sound device 7; else no driver |
| 6 | PS/1 Audio Card | Mixer (unpatched build only) | | |
| 7 | PC Speaker | The PC-speaker path, its own INT 8 handler | | |
| 8 | No Sound | Nothing | | |

The names are `[Supported Inference]`: `INSTALL.EXE`'s two menus in order, which match the three shipped `GAME.CFG` files and `INSTALL`'s defaults ([`patch3.md` § 1.1](patch3.md#11-gamecfg)).
Each music setting also names a music file (`res\*.xmm`, `.xma`, `.xmp`, `.ess` for Use Sound Device with a digital sound device), but the player's file-pattern routine `0x4C0D` is a bare `clc; ret`: the songs come from the film's `.ALL`.
`MAKEONE.EXE` has the same table and does open those files, so a film's music copy follows the music device `MAKEONE` ran under ([`sound-files.md`](../formats/audio/sound-files.md)).

**The gates.**
`byte DS:0x0718` (any sound) is byte 8 of `GAME.VAR`, loaded at start-up with the file's 28 bytes and written back by `0x45B9`; no player code changes it, and it is `0xFF` in both trees' `GAME.VAR`.
The type gates are set once, at start-up: `DS:0x0C8C` by every sound device that starts the mixer, `0x0C8D` by every music setting that loads a driver, `0x0C8E` by the PC-speaker sound device; each starts at 0.
So under Use Sound Device with a digital card, or No Music, the player drops a film's XMIDI songs; a film whose `.ALL` holds `.ESS` copies (type 2) plays them through the mixer under any music device, whenever the sound device started the mixer.

**The quartered gains.**
When the sound device and the music device are both 1 (Sound Blaster with AdLib music, the shipped `GAME.CFG`), the sound set-up rescales the mixer's four volume tables (`0x1DEA:0x2087`, 1,024 bytes) about their centre to a quarter, so each gain of § 3 is a quarter as large: `0x4E51..0x4E75`, patched `0x5023..0x5047`.

_Source: [how the player picks its devices](../../work/2026-12/2897_music-driver/journal.md#2026-12-21-how-the-player-picks-its-devices)._

## 2. From Cue to Start

1. **The cue** (`0x9C`, handler `0x3DAC`) stores its chunk id and flag byte in one of two cue slots, picked by flag bit `0x10`; nothing is stored while `byte DS:0x2274` is `0xFF`.
   A later cue on the same slot in the same frame replaces the earlier one.
2. **The frame's start** (`0x0EFD..0x0F30`) takes each slot's id and, when the film speed word `[bx + 0x14]` is `0x100` (normal speed), calls `0x4E99`; its one caller, `0x4A35`, passes `bx = 0x4888`, the film, so the word is `DS:0x489C`.
   _Source: [the speed word the cue start tests](../../work/2026-12/2897_music-driver/journal.md#2026-12-21-review-corrections)._
   So no sound starts while the film is paused, fast or reversed.
3. **`0x4E99`** returns at once unless `byte DS:0x0718` is set (Patch #3 then calls the mixer at `0x1CD5:0x0B67` with `AX = 0x100`, not followed), stops whatever the cue's slot plays, loads the chunk, and dispatches on its type byte through the table at `DS:0x0BFE`, each type gated by its flag (§ 1: `0x0C8C` for types 0-2, `0x0C8D` for 3, `0x0C8E` for 4 and up).

| Type | Path |
|---|---|
| 0 | Mixer mode 0, length `len - 1` |
| 1 | Mixer mode 1, sound 0 of the chunk's index; Patch #3: none (below) |
| 2 | Mixer mode 5, length `len - 1` |
| 3 | The music driver (§ 4), with the cue's flag byte |
| 4 | Stored at `cs:0x53A6..0x53AE` for the PC-speaker path (§ 5) |

**Patch #3 has no type-1 path.**
Its table (`DS:0x0C72`) gives type 1 a bare `ret` (`0x50F3`), reached by a jump while the `ES` saved at `0x5087`, before the chunk load, is still on the stack, so the `ret` takes that segment value as its return offset.
`[Established]` for the table and the stack; type 1 gets there only under a sound device that starts the mixer.
That the player then stalls or crashes is `[Supported Inference]`: `TOD.FLM`'s shipped archive stalls near tick 200 and its one type-1 chunk is cued at tick 201; [`patch3.md` § 3](patch3.md#3-which-build-each-film-needs) has the other films, on weaker evidence.

_Source: [Patch #3 has no type-1 player](../../work/2026-12/2898_sound-chunk-types/journal.md#2026-12-22-patch-3-has-no-type-1-player)._

## 3. The Mixer

- **Channels:** two voices, mixed into one 8-bit mono output (Sound Blaster DSP command `0x14`); flag bit `0x10` picks the voice, not a side.
  A cue writes its voice's block directly, so it replaces whatever that voice was playing, a looping sample included.
- **Loop:** flag bit `0x80` sets the voice's loop flag; at the end of the sample it restarts from its start.
- **Volume:** flag bits `0x0C` pick one of four 256-byte tables (`cs:0x2087 + 256 * (3 - volume)`), gains 0.22, 0.36, 0.6 and 1.0, or a quarter of those under Sound Blaster with AdLib music (§ 1).
- **Rate:** one rate for every sample, the DSP time constant: `0xB8`, 13,889 Hz, in the unpatched build; `0xB9`, 14,085 Hz, in Patch #3's; no resampling.
  Mode 0 plays one byte per output sample; mode 5 decodes one output sample per 4-bit code.
- **Mode 1:** plays a banked chunk's blocks, one output sample per code, through a level table and then the volume table ([`sound-chunk.md` § 3.3](../formats/audio/sound-chunk.md#33-type-1-companded-blocks)).
- **Queued samples:** each voice has a second block for a queued next sample, copied over the live one at its end; a film cue never queues one.

## 4. Music

Type-3 songs play through a Miles AIL music driver: the AIL routines linked into the player at segment `0x20F6` (patched `0x1DC7`) and one of the three driver files, whose layout and entry points are in [`music-driver.md`](../formats/audio/music-driver.md).

### 4.1 Loading the Driver

For a music device with a driver, `0x51D2` sets `0x0C8D`, starts the AIL timer service with the player's own 50 Hz handler `0x43A5`, reads the driver file whole, registers it, and initialises it with the port, IRQ, DMA and DRQ defaults of its description record; the driver's handle is `DS:0x0C1C` and its state table segment `0x0C20`.
For the AdLib driver, `0x527B` then installs timbres from `VDATA.BIN`: every bank-0 timbre and the rhythm bank's (bank 127) patches 35-75, no other bank's.
The MT-32 and PC-speaker drivers get no timbres from the player.

_Source: [how the player picks its devices](../../work/2026-12/2897_music-driver/journal.md#2026-12-21-how-the-player-picks-its-devices), [the DRIVER files and the AIL calls](../../work/2026-12/2897_music-driver/journal.md#2026-12-21-the-driver-files-and-the-ail-calls)._

### 4.2 A Song's Life

- **One song at a time.** The player holds one sequence handle (`DS:0x0C1E`); a type-3 cue first stops and releases any song playing, from either slot, then registers the chunk's XMIDI (`ES:3`) as sequence 0, starts it and sets its volume.
- **Volume:** the driver's relative volume is `((flags & 0x0F) + 1) * 100 >> 4` percent, applied at once; unlike the mixer, it reads the flag byte's low two bits too.
  `[Bounded Observation]` for the corpus films: no music cue sets those bits, so their four volume settings give 6, 31, 56 and 81 percent (1,057 of 1,198 music cues use 81).
- **The end:** at the song's end event (`0x2F`) the driver silences it and marks it done; nothing in the driver restarts it, and no song carries the XMIDI loop controllers ([`xmidi.md` § 3.3](../formats/audio/xmidi.md#33-what-the-songs-use)).
  So a song plays once and stops at its end.
- **The loop:** the per-pass poll `0x5057` asks the driver for the song's state; once the song is no longer playing, a cue whose flag bit `0x80` was set has it started again from its beginning at the same volume, and otherwise the slot is freed.
  `[Bounded Observation]`: 186 of the corpus films' 1,198 music cues set the bit.
- **Stops:** a song stops at the next cue on its slot, whatever that cue's type (the stop comes before the chunk is loaded or gated), and at any later music cue.
  A later music cue on the other slot leaves the first slot marked as playing music, so a cue on that slot then stops the new song; the second slot then polls the released handle `0xFFFF`, for which `DRIVER3` answers `0xFFFF` (bit 0 set), so it stays busy until its next cue or a stop of both slots.
- **Film speed:** every transport routine that stores the film speed word `DS:0x489C` stops both slots first, the song included (a store of `0x100` over `0x100` excepted), and in the unpatched build the per-frame call also stops them on every frame while the speed is 0 (Patch #3 dropped that test); a resumed film starts no song until its next music cue.
  The film load, its start-up and the 50 Hz handler (reverse reaching clock 0) also store the speed, without stopping the slots.
  The stored speeds are 0, `0x100`, `0x300`, `0xFF00` and `0xFD00`, besides the one-tick steps: `[Supported Inference]` that these are stop, play, fast forward, reverse and fast reverse.

_Source: [a song's start, end, loop and stop](../../work/2026-12/2897_music-driver/journal.md#2026-12-21-a-songs-start-end-loop-and-stop), [review corrections](../../work/2026-12/2897_music-driver/journal.md#2026-12-21-review-corrections), [the music cues in the corpus films](../../work/2026-12/2897_music-driver/journal.md#2026-12-21-the-music-cues-in-the-corpus-films)._

### 4.3 Timing

The AIL routines run each driver's service function at the rate its description record asks, 120 Hz in all three drivers, beside the player's 50 Hz handler.
The AIL timer interrupt (`0x20F6:0x0412`) runs the PIT at the fastest rate asked, 120 Hz, adds the tick's period to each timer's accumulator and calls a timer when its own period is reached, so the player's handler runs 50 times a second on average but on 120 Hz ticks, where under No Music its own INT 8 handler runs at an even 50 Hz.
Each call advances every playing song by one XMIDI interval while its relative tempo is 100, which the player never changes: an interval is 1/120 s, whatever the song's tempo event says.

_Source: [the DRIVER files and the AIL calls](../../work/2026-12/2897_music-driver/journal.md#2026-12-21-the-driver-files-and-the-ail-calls), [review corrections](../../work/2026-12/2897_music-driver/journal.md#2026-12-21-review-corrections)._

### 4.4 The Level Against the Effects

`[Bounded Observation]`, one DOSBox-X v2026.10.01 recording (`sbtype=sb16`, its mixer as it starts) of `FARMWAR.FLM` on Patch #3 under the shipped `GAME.CFG`.
With each mean removed, the RMS of the song `0xC004` at 81 percent alone (film 6.9-9.8 s) is 3.44 dB below that of the effect `0xC306` alone (2.8-6.7 s, gain 1.0, quartered).
Of that, the effect measures 0.238 of its level unquartered (the quartering is 0.25), and the song 1.50 times `stunt-audio`'s render of it, which is DOSBox-X's mixing of the chip and need not be a real card's.
The web player keeps the effects at full loudness and so plays a song at 6.3 times its render, with a limiter on the mix, which takes 0.8 to 1.4 dB off the effects-alone RMS over a whole film (four films measured).

_Source: [the music level against the effects](../../work/2026-12/2920_song-playback/journal.md#2026-12-22-the-music-level-against-the-effects)._

---

## 5. PC Speaker

The PC Speaker sound device (7) installs its own INT 8 handler at `0x5325` (Patch #3 `0x551C`, the same instructions with operands moved).
A type-4 cue stores the chunk's segment, the offset of its first data byte, its length and the cue's flag byte at `cs:0x53A6..0x53AE`; the path makes no AIL call, so `DRIVER2.BIN` does not play it.

- Each interrupt, while bytes remain, takes one byte, loads PIT channel 0 (control word `0x36`, `0x3704`) with its interval and, for a nonzero byte, flips the speaker ([`sound-chunk.md` § 3.4](../formats/audio/sound-chunk.md#34-type-4-pc-speaker-intervals)).
- At the last byte, flag bit `0x80` restarts the sound; else the handler falls idle.
- Idle, the timer runs at `cs:0x4E41` (`0x5D38`, about 20 ms, or the rate the AIL set-up returned), and the old handler is chained at that rate.
- The cue's volume is not used, and one sound is stored: a new type-4 cue replaces it.
- Bit 0 of port `0x61`, the timer 2 gate, is not set by this path; its state was not traced.

_Source: [type 4 is a list of speaker edge times](../../work/2026-12/2898_sound-chunk-types/journal.md#2026-12-22-type-4-is-a-list-of-speaker-edge-times)._

## Ruled out

- **A stereo pan from bit `0x10`:** the output is mono; the bit picks a voice ([the mixer](../../work/2026-12/2247_web-player-sound/journal.md#2026-12-11-the-0x9c-handler-the-cues-start-and-the-mixer)).
- **The player reading `.XMI`:** no setting of `PLAYONE.EXE` or `MAKEONE.EXE` names it, and the one music device without an entry is Tandy 3-Voice ([how the player picks its devices](../../work/2026-12/2897_music-driver/journal.md#2026-12-21-how-the-player-picks-its-devices)).
- **The player looping a song by itself:** the driver ends a song for good and the player restarts one only for a cue with bit `0x80` ([a song's start, end, loop and stop](../../work/2026-12/2897_music-driver/journal.md#2026-12-21-a-songs-start-end-loop-and-stop)).

## Open questions

1. Whether the type-1 chunk is what stalls Patch #3: play `TOD.FLM` with only that chunk of its `TOD.ALL` stubbed and the other sounds kept.
2. Which program writes `GAME.VAR`'s byte 8, the sound switch (`STUNT.EXE` loads the same file).
3. What `INSTALL.EXE` writes for a sound device with no entry (MT-32, AdLib, Tandy 3-Voice): a call through such an entry would land at image 0.
4. The balance of music and effects on a real Sound Blaster: § 4.4's is DOSBox-X's.
