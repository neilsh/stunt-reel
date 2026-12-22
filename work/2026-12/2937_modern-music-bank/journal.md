# Journal

## 2026-12-22: which instruments the songs' program numbers mean

- **Question:** can a General MIDI bank play the songs' program numbers as they stand?
- **Method:** on `4c2edc9`, `envelopes.py` over the Patch #3 build's `VDATA.BIN`, the bank the AdLib driver plays `.XMA` on, at seven programs whose Roland MT-32 and General MIDI instruments differ in whether a note held keeps sounding.
  The MT-32's power-on patches for parts 1-8 are taken from a web search's summary of the MT-32 owner's manual; the manual itself could not be opened from the cloud session.
- **Result:** [`envelopes.csv`](envelopes.csv).
  Programs 59, 60, 61 and 65 (MT-32: two guitars, an electric guitar, an acoustic bass; General MIDI: muted trumpet, French horn, brass section, alto sax) have no sustain bit, so a held note dies away.
  Program 24 (MT-32: synth brass; General MIDI: nylon guitar) sustains at level 1.
  Program 16 (MT-32: harpsichord; General MIDI: drawbar organ) sets the sustain bit at level 15, so it dies away; 8 (MT-32: organ; General MIDI: celesta) sustains with no decay.
  All seven follow the MT-32 reading.
  The programs the driver gives channels 1-8, 68, 48, 95, 78, 41, 3, 110 and 122, are those the summary gives as the MT-32's power-on patches: Slap Bass 1, Str Sect 1, Brs Sect 1, Sax 1, Ice Rain, Elec Piano 1, Bottle Blow, Orche Hit.
- **Verdict:** adopted: the numbers are read in MT-32 order, and `cut_bank.py` picks a General MIDI instrument for each by the MT-32 name.
  Not checked by ear.
- **Lives in:** [`xmidi.md` § 3.5](../../../research/formats/audio/xmidi.md#35-program-numbers).

## 2026-12-22: the size of the cut bank

- **Question:** is FluidR3_GM, cut to the presets and drum keys the songs use, at most 15 MB?
- **Method:** `fluid-soundfont-gm` 3.1-5.3 from Ubuntu noble universe (`.deb` sha256 `eadee8a07697a15789c16c542b355cdf5bc01f97f7c19d1ac8ae237c7d73fce4`), its `FluidR3_GM.sf2` 148,398,306 bytes (sha256 `74594e8f4250680adf590507a306655a299935343583256f3b722c48a1bc1cb0`).
  The package's `copyright` file gives the bank's licence as MIT (Frank Wen), and GPL-2+ for the Debian packaging only.
  Then, on `4c2edc9`:
  `cut_bank.py --sf2 FluidR3_GM.sf2 --game <data root>/builds/patch3 --films <data root>/corpus --out <bank>`, and `sizes.py` with the same three inputs.
  The songs are the two `.XMA` files' and every distinct copy in the corpus `.ALL` files, 59 in all; one archive, `UFOAct2/BRIEFING.ALL`, is cut short and was skipped.
- **Result:** the bank is **78,668,176 bytes (78.7 MB)**, sha256 `7b83a8db94766ee03a6f86f559ee6b20976aa124f0cb51dd61058d5bb5eca11f`: 70 melodic programs, drum keys 35, 36, 37, 38, 42, 43, 47, 49 and 50, 64 instruments, 676 samples.
  [`sizes.csv`](sizes.csv) estimates sample data alone for tighter cuts; the written bank's other tables add about 0.1 MB (78.67 written, 78.59 estimated).
  The estimate has one sample fewer than the bank: the bank also carries program 41, a channel's default that no note of these songs plays.

  | Cut, all song copies | Own rate | 22,050 Hz | 16,000 Hz |
  |---|---|---|---|
  | Presets and drum keys (what is written) | 78.6 MB | 55.2 MB | 40.6 MB |
  | Only the zones a note of these songs selects | 46.4 MB | 31.6 MB | 23.0 MB |
  | The same, one side of each stereo pair | 29.8 MB | 20.5 MB | 14.9 MB |

  With the `.XMA` songs alone the first column is 74.1, 40.1 and 25.5 MB.
  The second row drops only zones that `rustysynth`, choosing by key and velocity as written, never picks for these songs; it is not checked by rendering.
  The third row and the resampled columns change the sound.
  A throwaway `rustysynth` 1.3.8 program rendered each of the 4,798 distinct (program, key, velocity) notes of the songs for half a second at 48 kHz from the source bank and the cut one: none differs.
  31 are silent in both, 26 of them on key 1 or 127, which the AdLib driver folds into its range by octaves (`pitch` in `crates/stunt-audio/src/driver.rs`), so a sampled backend would need the same fold.
  The first cut kept drum instruments with no zones left, which `rustysynth` refuses (`InvalidInstrument`); `cut_bank.py` now drops them.
- **Verdict:** over the plan's 15 MB (D1), so the work stops here for Neil.
  Separately, a Cloudflare Pages site takes no file over 25 MiB ([Pages limits](https://developers.cloudflare.com/pages/platform/limits/), read through a web search), which the plan's hosting step uses.
- **Lives in:** this entry.
