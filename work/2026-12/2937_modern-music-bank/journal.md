# Journal

## 2026-12-22: which instruments the songs' program numbers mean

- **Question:** can a General MIDI bank play the songs' program numbers as they stand?
- **Method:** on `e9116eb` with this folder's scripts.
  `envelopes.py` over the Patch #3 build's `VDATA.BIN`, the bank the AdLib driver plays `.XMA` on, all 128 melodic programs.
  `registers.py` over the `.XMA` songs and the film copies that play an `.XMA` song's notes under other program numbers (nine).
  The MT-32 preset names and power-on instruments are read from ScummVM at `aa0b844`: [`map-mt32-to-gm.h`](https://github.com/scummvm/scummvm/blob/aa0b8442f5ff7f91248a131ebfe3eee933bdc637/engines/sci/sound/drivers/map-mt32-to-gm.h) (`Mt32PresetTimbreMaps`) and [`mt32gm.cpp`](https://github.com/scummvm/scummvm/blob/aa0b8442f5ff7f91248a131ebfe3eee933bdc637/audio/mt32gm.cpp) (`MT32_DEFAULT_INSTRUMENTS`).
  They stand in for Roland's manual, which was not read.
  No code is copied from either.
- **Result:** [`envelopes.csv`](envelopes.csv).
  The two readings, classed by instrument name, differ in whether a held note keeps sounding at 40 programs; synths and effects the names do not settle are left out.
  The timbres agree with the MT-32 at 32 and with General MIDI at 8: 62 and 64 and 66-71, which the MT-32 names an electric guitar and basses, hold.
  [`registers.csv`](registers.csv): programs 64-68 play in the bass in `.XMA` (median key per part 33 to 48), and 68 at 42 in the one film copy that plays it (one part, 96 notes).
  The programs the driver gives channels 1-8, 68, 48, 95, 78, 41, 3, 110 and 122, are ScummVM's eight power-on instruments: Slap Bass 1, Str Sect 1, Brs Sect 1, Sax 1, Ice Rain, Elec Piano 1, Bottle Blow, Orche Hit.
  The `.XMM` files were not on this machine.
- **Verdict:** adopted: the numbers are read in MT-32 order, on the count of envelopes, the registers and the driver's defaults together, and `cut_bank.py` picks a General MIDI instrument for each by the MT-32 name.
  Not checked by ear.
- **Lives in:** [`xmidi.md` § 3.5](../../../research/formats/audio/xmidi.md#35-program-numbers).

## 2026-12-22: the size of the cut bank

- **Question:** is FluidR3_GM, cut to the presets and drum keys the songs use, at most 15 MB?
- **Method:** `fluid-soundfont-gm` 3.1-5.3 from Ubuntu noble universe (`.deb` sha256 `eadee8a07697a15789c16c542b355cdf5bc01f97f7c19d1ac8ae237c7d73fce4`), its `FluidR3_GM.sf2` 148,398,306 bytes (sha256 `74594e8f4250680adf590507a306655a299935343583256f3b722c48a1bc1cb0`).
  The package's `copyright` file gives the bank's licence as MIT (Frank Wen), and GPL-2+ for the Debian packaging only.
  Then, on `e9116eb` with this folder's scripts:
  `cut_bank.py --sf2 FluidR3_GM.sf2 --game <data root>/builds/patch3 --films <data root>/corpus --out <bank>`, and `sizes.py` with the same three inputs.
  The songs are the two `.XMA` files' and every distinct copy in the corpus `.ALL` files, 59 in all; one archive, `UFOAct2/BRIEFING.ALL`, is cut short and was skipped.
  `notes.py` lists the songs' 4,798 distinct (program, key, velocity) notes, and `render_check.rs`, on `rustysynth` 1.3.8, renders each for half a second at 48 kHz from the source bank and the cut one.
- **Result:** the bank is **72,664,678 bytes (72.7 MB)**, sha256 `94d332f2f44735933fc61f963c2c78786c880059c8780ee77e366b65878287a9`: 70 melodic programs, drum keys 35, 36, 37, 38, 42, 43, 47, 49 and 50, 63 instruments, 642 samples.
  [`sizes.csv`](sizes.csv) estimates sample data alone for tighter cuts; the written bank's other tables add about 0.1 MB (72.66 written, 72.59 estimated).
  The estimate has one sample fewer than the bank: the bank also carries program 41, a channel's default that no note of these songs plays.

  | Cut, all song copies | Own rate | 22,050 Hz | 16,000 Hz |
  |---|---|---|---|
  | Presets and drum keys (what is written) | 72.6 MB | 51.0 MB | 37.6 MB |
  | Only the zones a note of these songs selects | 46.1 MB | 31.4 MB | 22.8 MB |
  | The same, one side of each stereo pair | 29.7 MB | 20.4 MB | 14.8 MB |

  With the `.XMA` songs alone the first column is 68.0, 39.9 and 25.4 MB.
  The second row drops only zones that `rustysynth`, choosing by key and velocity as written, never picks for these songs; it is not checked by rendering.
  The third row and the resampled columns change the sound.
  No note renders differently from the two banks.
  [`silent_notes.csv`](silent_notes.csv) lists the 20 that are silent from both:
  - 15 of program 49 at velocity 1.
  - One each of programs 49 and 95 at key 98, and one of program 50 at key 103: the stand-ins, Slow Strings and Brass Section, have no zone there.
  - Two of program 69, at keys 87 and 91: Pop Bass's zones end at key 84.

  The AdLib driver moves only keys above 107 or below 12 by an octave (`pitch` in `crates/stunt-audio/src/driver.rs`), so it sounds keys 87 to 103 as written.
- **Program 81:** its name's match, General MIDI's baritone sax (67), which ScummVM's map also gives, has no zone above key 72 in FluidR3_GM.
  On it, the bank was 78,668,176 bytes and 36 of the 44 notes program 81 plays in Win were silent.
  It now takes the soprano sax (64), whose zones reach key 96 and which the bank already holds for program 78.
- **Gaps left:** programs 49, 50, 69 and 95 keep the stand-in their name gives.
  Of the five notes with no zone, program 49's one at key 98 is in an `.XMA` song (Bump #2); the others are in one-channel film copies.
- **Verdict:** over the plan's 15 MB (D1), so the work stops here for Neil.
  Separately, a Cloudflare Pages site, which the plan's hosting step uses, takes no file over 25 MiB ([Pages limits](https://developers.cloudflare.com/pages/platform/limits/), read in [its source](https://github.com/cloudflare/cloudflare-docs/blob/80108da805c802436ca192e6907748ddf2f309ea/src/content/docs/pages/platform/limits.mdx)).
- **Lives in:** this entry.

## 2026-12-22: is a sampled bank worth shipping

- **Question:** should the players offer sampled music beside the AdLib synth?
- **Method:** an unmerged `rustysynth` 1.3.8 backend rendered three songs from the 72.7 MB cut bank, each beside its AdLib render: Country, Action #3 and Generic #4.
  The clips' loudness was not matched song by song.
  They are not in the repository.
- **Result:** Neil listened and chose to drop sampled music.
- **Verdict:** rejected: the OPL2 synth stays the only one for XMIDI songs, and #2923, #2938 and #2939 are closed.
  Found on the way, should anyone try `rustysynth` again: it can panic on a damaged bank, and on a high note whose step jumps past its whole sample loop in one output sample, which the cut FluidR3 bank allows.
- **Lives in:** this entry.
