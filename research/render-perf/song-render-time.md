---
summary: "Time the web player's worker takes to render a song in wasm (#2920): 234 to 245 ms for songs of 27 to 32 s at 48 kHz, in headless Chromium on a 4-core cloud container."
sidebar_label: "Song render time"
---
# Render Perf: Rendering a Song in the Web Player

* **Scope**: `stunt_audio::render_song` as wasm, which the web player's song worker runs once for each song and volume a film cues.
* **Evidence tier**: `[Bounded Observation]`: two songs, one machine and one browser.

## 1. What a song costs

Headless Chromium 159 on a 4-core cloud container, each song in a fresh worker, rendered at 48,000 Hz and 81 percent.

| Song | Length rendered | First render | Median of the next five |
|---|---|---|---|
| `0xC010` (`MUSIC1`, Country) | 26.98 s | 257 ms | 234 ms |
| `0xC10E` (`MUSIC2`) | 32.02 s | 251 ms | 245 ms |

So each of these two songs, either side of 30 s, takes about a quarter of a second.
Both renders have as many samples as `stuntreel music-wav`'s, none differing from them by more than one 16-bit step.
_Source: [the song render time in wasm](../../work/2026-12/2920_song-playback/journal.md#2026-12-22-the-song-render-time-in-wasm)._

In the built page, the film with the most songs under `corpus/` (`TERROR.FLM`, 17) had the 17th rendered 994 ms and 1,111 ms after the Sound press in two runs, where the press took 12 ms and 3 ms of the page's thread, with no long task after it.
_Source: [the web player by hand](../../work/2026-12/2920_song-playback/journal.md#2026-12-22-the-web-player-by-hand)._

## Ruled out

None yet.

## Open questions

1. The time on a phone or a slow laptop, and in Firefox: not measured.
