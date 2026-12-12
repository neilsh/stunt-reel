---
summary: "The 29 songs of MUSIC1 and MUSIC2: chunk id, length, tempo, bars, channels, notes, best-fit key and how many corpus films carry each; 8 min 17 s in all."
sidebar_label: "Music tracks"
---
# Music Tracks

The game has 29 songs: 15 in `MUSIC1` (res index `0xC0`) and 14 in `MUSIC2` (`0xC1`), each stored once per sound setting ([`sound-files.md`](sound-files.md)).
A film plays one with a `sound` cue (`.FLM` opcode `0x9C`, [`flm.md` § 3.6](../flm.md#36-audio-cue-event-dispatch)) whose chunk id is the song's id below.
What each song does musically is in [`music-analysis.md`](music-analysis.md).

## Catalogue

Figures are from the `.XMA` copy; [`xmidi.md` § 3.4](xmidi.md#34-the-four-copies) says where the other copies differ (Theme's `.XMM`, `.XMI` and `.XMP` run 33.1 s at 122 BPM).
Seconds count intervals at 120 a second ([`xmidi.md` § 3.2](xmidi.md#32-timing)) and include any silent tail; bars are 4/4 at the song's tempo, so a fraction means the song stops inside a bar.
Melodic channels exclude the drum channel; the key is a Krumhansl-Schmuckler fit over the whole song, with its correlation.
Archives counts the 264 distinct corpus `.ALL` files holding the id, in any copy.

| Id | Song | Seconds | BPM | Bars | Melodic channels | Drums | Notes | Key (r) | Archives |
|---|---|---|---|---|---|---|---|---|---|
| `0xC002` | Action #1 | 21.5 | 134 | 12.0 | 6 | yes | 422 | A minor (0.84) | 30 |
| `0xC003` | Action #2 | 22.3 | 140 | 12.98 | 8 | yes | 338 | B major (0.82) | 15 |
| `0xC004` | Action #3 | 25.7 | 160 | 17.12 | 5 | yes | 407 | E minor (0.73) | 39 |
| `0xC005` | Bump #1 | 5.1 | 140 | 2.99 | 6 | yes | 146 | F minor (0.72) | 14 |
| `0xC006` | Bump #2 | 5.3 | 140 | 3.07 | 7 | yes | 69 | D major (0.74) | 15 |
| `0xC007` | Bump #3 | 7.4 | 130 | 4.0 | 7 | yes | 108 | F# minor (0.89) | 21 |
| `0xC008` | Bump #4 | 5.3 | 134 | 2.97 | 3 | no | 43 | D minor (0.55) | 9 |
| `0xC009` | Bump #5 | 5.4 | 134 | 3.0 | 3 | no | 15 | A major (0.68) | 29 |
| `0xC00A` | Bump #6 | 8.0 | 150 | 4.99 | 2 | yes | 163 | E major (0.31) | 17 |
| `0xC00B` | Bump #7 | 6.9 | 140 | 4.03 | 6 | yes | 123 | A minor (0.7) | 5 |
| `0xC00C` | Bump #8 | 7.2 | 134 | 4.0 | 8 | no | 180 | C major (0.67) | 25 |
| `0xC00D` | Chase #1 | 21.2 | 134 | 11.83 | 5 | yes | 363 | C major (0.71) | 21 |
| `0xC00E` | Chase #2 | 18.4 | 130 | 9.97 | 6 | yes | 178 | Ab minor (0.66) | 16 |
| `0xC00F` | Chase #3 | 17.9 | 144 | 10.75 | 7 | yes | 397 | G major (0.66) | 16 |
| `0xC010` | Country | 26.3 | 146 | 16.0 | 6 | yes | 517 | E major (0.98) | 10 |
| `0xC102` | Generic #1 | 20.5 | 120 | 10.26 | 6 | yes | 330 | F minor (0.7) | 14 |
| `0xC103` | Generic #2 | 20.4 | 106 | 9.0 | 6 | no | 227 | Ab major (0.9) | 10 |
| `0xC104` | Generic #3 | 18.9 | 76 | 5.99 | 6 | yes | 339 | Ab minor (0.85) | 12 |
| `0xC105` | Generic #4 | 28.0 | 120 | 14.0 | 8 | yes | 324 | G minor (0.74) | 27 |
| `0xC106` | Generic #5 | 19.0 | 132 | 10.45 | 7 | yes | 232 | A major (0.72) | 7 |
| `0xC107` | Heroic #1 | 18.0 | 120 | 9.0 | 8 | yes | 317 | G major (0.86) | 21 |
| `0xC108` | Heroic #2 | 20.4 | 94 | 8.0 | 8 | yes | 123 | F major (0.79) | 13 |
| `0xC109` | Humor #1 | 18.9 | 120 | 9.44 | 8 | yes | 408 | D major (0.73) | 9 |
| `0xC10A` | Humor #2 | 14.6 | 130 | 7.91 | 6 | yes | 404 | A major (0.87) | 5 |
| `0xC10B` | Leave | 15.8 | 106 | 7.0 | 7 | yes | 236 | E major (0.81) | 3 |
| `0xC10C` | Suspense #1 | 23.5 | 92 | 9.0 | 8 | yes | 362 | E minor (0.9) | 26 |
| `0xC10D` | Suspense #2 | 21.8 | 132 | 12.0 | 5 | yes | 273 | B major (0.6) | 30 |
| `0xC10E` | Theme | 30.8 | 82 | 10.51 | 6 | yes | 761 | A major (0.64) | 23 |
| `0xC10F` | Win | 22.3 | 140 | 13.0 | 6 | yes | 490 | D major (0.89) | 10 |

`[Established]` for ids, seconds as ticks, tempo, channels and notes, read from every song; `[Supported Inference]` for seconds (the 120 Hz rate) and for keys, which are fits.

The songs fall in two groups by length: the eight Bumps run 5.1 to 8.0 s, stingers of 3 to 5 bars, and the other 21 run 14.6 to 30.8 s.
All are in 4/4 with one tempo and no loop markers.
Action #3 (39 archives), Action #1 and Suspense #2 (30 each) are the songs films use most; Leave (3), Bump #7 and Humor #2 (5 each) the least.

_Source: [the sound files in RES](../../../work/2026-12/2581_audio-docs/journal.md#2026-12-12-the-sound-files-in-res), [song length, and why intervals are 1/120 s](../../../work/2026-12/2581_audio-docs/journal.md#2026-12-12-song-length-and-why-intervals-are-1120-s), [which films use which song](../../../work/2026-12/2581_audio-docs/journal.md#2026-12-12-which-films-use-which-song); figures in [`songs.csv`](../../../work/2026-12/2581_audio-docs/songs.csv)._

## Ruled out

- **60 ticks to the quarter note:** read that way, 4 of the 29 songs end on a whole bar, against 20 at 120 ticks a second, and Theme runs 45 s ([song length](../../../work/2026-12/2581_audio-docs/journal.md#2026-12-12-song-length-and-why-intervals-are-1120-s)).

## Open questions

1. Does `PLAYONE.EXE` loop a song, stop it at its end, or stop it at the next cue?
2. Why the `.ESS` copies decode 1.6 to 2 times shorter than the XMIDI songs at the mixer's rate: a lower recording rate, or shortened songs?
