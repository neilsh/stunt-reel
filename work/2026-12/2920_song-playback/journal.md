# The web player's songs

## 2026-12-22: the music level against the effects

- **Question:** what gain sets our rendered song against the effects, which keep their own loudness, as the original sets them under Sound Blaster with AdLib music.
- **Method:** a DOSBox-X v2026.10.01 recording of `siarchive/Films/OldPLAY/Vault/FARMWAR.FLM` and its `.ALL` on Patch #3 (`DX-CAPTURE /O /A PLAYONE.EXE`, `cycles=30000`, `sbtype=sb16`, the shipped `GAME.CFG`), with `stunt_reel.dbx.boot` as the planning script `record_dosbox_x.py` drives it.
  The WAV's header lengths stay unwritten when DOSBox-X is stopped, so [`level.py`](level.py) reads to the file's end.
  Film time 0 falls at 4.44 s of it: the effect starts at 7.07 s (cued at 2.64 s) and the song at about 11.24 s (cued at 6.80 s).
  Then `stuntreel music-wav --game <patch3> --song 0xC004 --volume 81` on `main` at `44acf94` (the film's chunks `0xC004` and `0xC306` are byte for byte `MUSIC1.XMA`'s item 3 and `COMMNSND.SMP`'s item 5, counting the name list as item 0) and `level.py --film-start 4.44 --gain 6.3`.
- **Result:** [`level.txt`](level.txt).
  Recording: song RMS 0.01655 (-35.62 dBFS), effect 0.02461 (-32.18 dBFS), ratio -3.44 dB.
  Ours at gain 6.3: song 0.06970 (-23.14 dBFS), effect 0.10345 (-19.71 dBFS), ratio -3.43 dB, 0.01 dB off.
  The matching gain is 6.29; with film time 0 taken at 4.40 or 4.48 s it is 6.40 or 6.41.
  Our effect is the unquartered sample, and the recording's is 0.238 of it; the recording's song is 1.50 times our render.
- **Verdict:** adopted: `MUSIC_GAIN` is 6.3, inside the 2 dB the plan asks.
  The balance is DOSBox-X's; a real card's was not measured.
- **Lives in:** [`sound.md` § 4.4](../../../research/playone-exe/sound.md#44-the-level-against-the-effects).

## 2026-12-22: the mix passes full scale

- **Question:** does music at that gain beside effects at full loudness clip, and what keeps it from clipping without changing the ratio.
- **Method:** [`mix_probe.rs`](mix_probe.rs) mixes every film under `corpus/` whose `.ALL` holds a playable song, at 48 kHz, with `stunt-audio`'s own playback rules, render and `MUSIC_GAIN`; [`limit.cjs`](limit.cjs) runs four of those mixes through the page's `limiter` in Chromium's `OfflineAudioContext`.
- **Result:** [`mix.txt`](mix.txt) and [`limit.txt`](limit.txt).
  Of 45 films, 40 mixes pass full scale, 34 of them by more samples than the effects alone; the median extra share among those is 0.037 percent of samples.
  9 of the 69 renders pass 1.0 by themselves after the gain, the loudest at 3.22.
  `FARMWAR` has 6,223 samples over 1.0 (3 with effects alone), peak 1.447; `JOYRIDE`, the worst, 271,383, peak 3.749.
  With the limiter (a `DynamicsCompressorNode`: threshold -2 dB, ratio 20, no attack time, its make-up gain taken back) the four films have 0, 0, 0 and 8 samples over 1.0.
  `FARMWAR`'s two windows keep their levels (effect -19.70 to -19.69 dBFS, song -23.12 to -23.10).
  Over a whole film the limiter takes 1.1 to 3.5 dB off the mix's RMS, and off the effects alone 0.8 to 1.4 dB.
  Also tried, by editing `LIMIT_DB` and the attack time in the built `music.js`: threshold -1 dB left 102 and 1,063 samples over 1.0 in `DRUGLORD` and `JOYRIDE`; -3 dB left none but took up to 2.2 dB off effects alone.
  A soft knee on the song alone was ruled out: it is the sum of the voices that passes full scale.
- **Verdict:** adopted: a film with a song plays through the limiter, and one without plays as before.
  The alternative, quieter effects, was not taken, since the plan keeps their loudness.
  Firefox's compressor was not measured.
- **Lives in:** [`sound.md` § 4.4](../../../research/playone-exe/sound.md#44-the-level-against-the-effects) and `limiter` in `site/src/player/music.ts`.

## 2026-12-22: the song render time in wasm

- **Question:** how long the page's worker takes to render a song of about 30 s.
- **Method:** `mise run wasm-player`, then [`render-time.cjs`](render-time.cjs) with the chunks `0xC010` and `0xC10E` of the Patch #3 build's `MUSIC1.XMA` and `MUSIC2.XMA`, its `VDATA.BIN`, and `music-wav`'s WAV of each at 81 percent: headless Chromium 159 on a 4-core cloud container (Xeon, 2.30 GHz).
- **Result:** [`render-time.csv`](render-time.csv): 257 ms then 234 ms for the 26.98 s song, 251 ms then 245 ms for the 32.02 s one; no sample more than one 16-bit step from `music-wav`'s.
- **Verdict:** control: nothing to decide; the render is off the page's thread.
- **Lives in:** [`song-render-time.md`](../../../research/render-perf/song-render-time.md).

## 2026-12-22: the web player by hand

- **Question:** the plan's by-hand checks of the built page.
- **Method:** `mise run site`, `mise run site-preview`, and Playwright's Chromium (`--use-angle=vulkan --disable-vulkan-surface`; its two other WebGPU set-ups failed in `createBuffer` before any sound) with a hook on `AudioBufferSourceNode.prototype.start`; the scripts were not kept.
- **Result:** on `CTRY`, no `AudioContext`, song worker or source before the Sound press.
  A press at tick 252 took 58 ms, and Country started once rendered, at tick 270 and offset 4.48 s.
  A seek while paused to tick 500 started it at 9.08 s with the context suspended, and a step to 501 at 9.10 s.
  At 2x, a seek to 700 started it at 13.20 s, the first frame after the seek being some ticks on.
  A look change, Sound off and on, and the film's wrap each started it at the film's place, with no second render.
  `TERROR.FLM` (17 songs): the press took 12 ms, no long task followed, the 17th was rendered 994 ms after it, and the page's thread ran 50 ms longer over 8 s than over 8 s before the press.
  Those figures are from a build without the limiter.
  Run again on the final build, with the limiter and on `main` at `aec5e0e`: the same behaviour, Country starting at offset 4.42 s (tick 267; the tick logged, 268, was read a frame later) after a 45 ms press, and for `TERROR.FLM` a 3 ms press, the 17th render 1,111 ms after it, no long task, and the thread 29 ms shorter than before the press.
  This machine draws on a software GPU: frames past 0.25 s restarted the song at the film's place a few times a film.
- **Verdict:** control: the checks pass.
- **Lives in:** the tests in `crates/stunt-audio/tests/playback.rs` and `site/src/player/music.test.ts` hold the rules.
