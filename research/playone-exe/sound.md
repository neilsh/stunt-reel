---
summary: "How PLAYONE.EXE plays a film's `sound` cue: two cue slots, starts only at normal speed, dispatch on the chunk's type to the mixer, music driver or PC speaker; mixer rate, channels, gains, loop."
sidebar_label: "Sound playback"
---
# `PLAYONE.EXE`: Sound Playback

How the player turns a `.FLM` `sound` cue ([`flm.md` § 3.6](../formats/flm.md#36-audio-cue-event-dispatch)) into sound.
What the chunks hold is in [`sound-chunk.md`](../formats/audio/sound-chunk.md) and [`xmidi.md`](../formats/audio/xmidi.md); the offsets are in [`memory-map-main.md`](memory-map-main.md).
Static reading of both builds' load images (unpatched `corpus/stuntisl/PLAYONE.EXE` and the patched build), `[Established]` unless marked.

_Source: [the 0x9C handler, the cue's start and the mixer](../../work/2026-12/2247_web-player-sound/journal.md#2026-12-11-the-0x9c-handler-the-cues-start-and-the-mixer)._

## 1. From Cue to Start

1. **The cue** (`0x9C`, handler `0x3DAC`) stores its chunk id and flag byte in one of two cue slots, picked by flag bit `0x10`; nothing is stored while `byte DS:0x2274` is `0xFF`.
   A later cue on the same slot in the same frame replaces the earlier one.
2. **The frame's start** (`0x0EFD..0x0F30`) takes each slot's id and, when the film speed word `DS:0x475E` is `0x100` (normal speed), calls `0x4E99`.
   So no sound starts while the film is paused, fast or reversed.
3. **`0x4E99`** returns at once unless `byte DS:0x718` is set, loads the chunk, and dispatches on its type byte through the table at `DS:0x0BFE`, each type also gated by a flag (`DS:0x0C8C` for types 0-2, `0x0C8D` for 3, `0x0C8E` for 4 and up; their writers were not traced).

| Type | Path |
|---|---|
| 0 | Mixer mode 0, length `len - 1` |
| 1 | Mixer mode 1, length 0 (its own table gives the lengths) |
| 2 | Mixer mode 5, length `len - 1` |
| 3 | The music driver at segment `0x20F6`, with the cue's volume bits |
| 4 | Stored at `cs:0x53A6..0x53AE` for the PC-speaker path |

## 2. The Mixer

- **Channels:** two voices, mixed into one 8-bit mono output (Sound Blaster DSP command `0x14`); flag bit `0x10` picks the voice, not a side.
  A cue writes its voice's block directly, so it replaces whatever that voice was playing, a looping sample included.
- **Loop:** flag bit `0x80` sets the voice's loop flag; at the end of the sample it restarts from its start.
- **Volume:** flag bits `0x0C` pick one of four 256-byte tables (`cs:0x2087 + 256 * (3 - volume)`), gains 0.22, 0.36, 0.6 and 1.0.
- **Rate:** one rate for every sample, the DSP time constant: `0xB8`, 13,889 Hz, in the unpatched build; `0xB9`, 14,085 Hz, in Patch #3's; no resampling.
  Mode 0 plays one byte per output sample; mode 5 decodes one output sample per 4-bit code.
- **Queued samples:** each voice has a second block for a queued next sample, copied over the live one at its end; a film cue never queues one.

## 3. Music and PC Speaker

Type-3 music goes to a separate driver, which plays XMIDI through the configured card; which `DRIVER*.BIN` it loads, and how it ends or loops a song, were not read (`[Unknown]`).
Type-4 data waits at `cs:0x53A6` for the PC-speaker path, not followed further.
A film's archive holds the copies of the sound setting `MAKEONE` ran under ([`sound-files.md`](../formats/audio/sound-files.md)), so a film archived for one setting can play without music under another, as the community's `Films/Playing_Films.txt` notes ([`linking.md` § 5](../makeone-exe/linking.md#5-the-sound-setting)).

## Ruled out

- **A stereo pan from bit `0x10`:** the output is mono; the bit picks a voice ([the mixer](../../work/2026-12/2247_web-player-sound/journal.md#2026-12-11-the-0x9c-handler-the-cues-start-and-the-mixer)).

## Open questions

1. Which `DRIVER*.BIN` the music driver loads for each `GAME.CFG` setting, and which music file it reads.
2. Who sets the flags `DS:0x0718` and `DS:0x0C8C..0x0C8E`.
3. Whether a song loops, stops at its end, or stops at the next cue (Q-XMI-04 in [`xmidi.md`](../formats/audio/xmidi.md#4-open-questions--analysis-backlog)).
