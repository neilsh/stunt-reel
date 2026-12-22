---
summary: "The 212 effect items of COMMNSND, SNDFX1 and SNDFX2: chunk id, name, length (287 s in all), category, cues by corpus film, shared recordings, and the corpus chunks no shipped item matches."
sidebar_label: "Sound effects"
---
# Sound Effects Catalogue

The game ships 212 effect items in three `RES\` files: `COMMNSND.SMP` (32, res index `0xC3`), `SNDFX1.SMP` (75, `0xC4`) and `SNDFX2.SMP` (105, `0xC5`) ([`sound-files.md`](sound-files.md)).
Nine are 1-byte stubs, the other 203 decode to 286.6 s of 8-bit mono at 13,889 Hz ([`sound-chunk.md`](sound-chunk.md)), 0.09 to 4.83 s each (the two Silence items 0.00 s), a median of 1.0 s.
The 110 spoken lines of `DIALOG.RES` are in [`sound-dialogue.md`](sound-dialogue.md).
A film cues an effect with a `0x9C` event whose operand is the chunk id ([`flm.md` § 3.6](../flm.md#36-audio-cue-event-dispatch)).
`[Established]` for ids, names, types, lengths and counts; the patched retail build's `RES\`, every non-stub item decoded, and the corpus walked as the work journal records (`_Source:` at the end of each section).

The tables are written from two files beside this page, so edit those, never the tables: a test fails when a table differs from them.
[`sounds.csv`](sounds.csv) is generated: one row per effect and dialogue item with its name, type, bytes, hash, length, levels and corpus cues, written by `mise run sound-catalogue -- --corpus DIR --out research/formats/audio/sounds.csv` from a game folder (`--table usage|other` prints the per-film and unmatched-chunk tables instead, and `--wav-dir DIR --only 0xC41A,...` writes 8-bit WAV previews for listening, refused under the current directory, the repository root under `mise run`, outside `build/`; no audio is committed).
[`sound-labels.toml`](sound-labels.toml) is edited by hand: each effect's category, waveform note, `†` mark and by-ear check.
`mise run sound-catalogue -- --pages` then rewrites the tables of this page and [`sound-dialogue.md`](sound-dialogue.md) from the two, reading no game files.
Name, length, peak, loudness, copies and cue counts are computed from the data; the committed `sounds.csv` is a run on the patched `RES\` and the corpus.

## Reading the tables

- **Id and Name:** the chunk id and the name from item 0 of the file.
  A name ending `...` is only the first words of a spoken line; `†` marks an item the unpatched build holds as type 1 (see [Banked chunks](#chunks-no-item-matches)).
- **Sec:** decoded samples / 13,889, to 0.01 s.
- **Films / cues:** distinct corpus films that cue the id, and their `0x9C` events for it, `(n loop)` counting those with `arg1` bit `0x80`, which loops the sample (the mixer also reads `0x10` for the channel and `0x0C` for the gain, Q-FLM-02).
  406 distinct films were read (400 cue something, 258 carry their own `.ALL`).
- **Category:** from the name, or corrected by ear, `[Supported Inference]`.
- **Waveform note [Hypothesis]:** what the sound is like; the column's tag does not apply to a note carrying `(heard)`.
- **Basis:** a row's name and figures are data; `(heard)` marks a note someone has listened to and confirmed (`(heard: unsure)` if still in doubt); `= 0x....` names an item with the same bytes, and `= 0xBF..` quotes the game's own dialogue text.

The `(heard)` notes were checked from WAV previews (#2907), most of them drafted first by an audio model and then approved or corrected by ear.

_Source: [the effect rows checked by ear](../../../work/2026-12/2907_sound-labels-by-ear/journal.md#2026-12-22-the-effect-rows-checked-by-ear); for the times of later blasts in `0xC409`, `0xC43F` and `0xC441`, [later blasts inside three explosions](../../../work/2026-12/2907_sound-labels-by-ear/journal.md#2026-12-22-later-blasts-inside-three-explosions)._

## Catalogue

### Common sounds

<!-- sound-catalogue COMMNSND.SMP -->

| Id | Name | Sec | Category | Films / cues | Waveform note [Hypothesis] |
|---|---|---|---|---|---|
| `0xC302` | *Prop | 1.22 | aircraft engine | 63 / 1,757 (1,752 loop) | steady, low-mid rhythmic buzzing propeller loop (heard) |
| `0xC303` | *Piston Prop 2 | 0.39 | aircraft engine | 42 / 129 (124 loop) | steady smooth buzzy low-mid prop hum, loop (heard) |
| `0xC304` | *Dual Prop | 0.41 | aircraft engine | 19 / 66 (62 loop) | steady low buzzing twin-propeller engine drone, loop (heard) |
| `0xC305` | *Piston Prop | 0.98 | aircraft engine | 32 / 72 (69 loop) | steady low buzzing piston propeller drone loop (heard) |
| `0xC306` | *Jet | 0.50 | aircraft engine | 155 / 866 (863 loop) | steady, mid short rushing jet roar loop (heard) |
| `0xC307` | *Hang Glider | 0.64 | aircraft engine | 21 / 46 (43 loop) | steady continuous rushing wind noise with no engine sound, loop (heard) |
| `0xC308` | Wait a minute... | 3.70 | voice | 1 / 1 | = `0xBF4D` "Wait a minute, back is up, up is down, left is...." |
| `0xC309` | Oh well... | 2.51 | voice | 5 / 6 | = `0xBF4E` "Oh well, any landing I can walk away from.  Gee..." |
| `0xC30A` | Guess I zigged... | 1.36 | voice | 5 / 5 | = `0xBF4F` "Guess I zigged when I should have zagged." |
| `0xC30B` | Maybe I can sneak... | 1.63 | voice | 2 / 2 | = `0xBF50` "Maybe I can sneak away before the camera crew f..." |
| `0xC30C` | Man, I'm glad... | 2.92 | voice | 3 / 3 | = `0xBF51` "Man, I'm glad my seat back and tray table were..." |
| `0xC30D` | Cut. | 0.29 | voice | 6 / 6 | = `0xBF52` "Cut!" |
| `0xC30E` | That's a wrap. | 0.46 | voice | 7 / 7 | = `0xBF53` "That's a wrap!" |
| `0xC30F` | Let's try it again. | 0.54 | voice | 2 / 2 | = `0xBF54` "Let's try it again!" |
| `0xC310` | Quiet on the set. | 0.48 | voice | 2 / 4 | = `0xBF55` "Quiet on the set ..." |
| `0xC311` | Speed. | 0.44 | voice | 6 / 8 | = `0xBF56` "Speed ..." |
| `0xC312` | And action! | 0.87 | voice | 8 / 10 | = `0xBF57` "And action!" |
| `0xC313` | Awesome! | 0.46 | voice | 18 / 19 | = `0xBF58` "Awesome!" |
| `0xC314` | You missed your... | 1.42 | voice | 1 / 1 | You missed your last mark. (heard) |
| `0xC315` | Hold, we're not... | 1.49 | voice | 3 / 3 | Hold, we're not ready yet. (heard) |
| `0xC316` | OK, we're ready. | 1.33 | voice | 5 / 5 | OK, we're ready. (heard) |
| `0xC317` | Cut! Let's try... | 1.83 | voice | 3 / 3 | Cut! Let's try it again. (heard) |
| `0xC318` | Great flying, kid! | 1.61 | voice | 15 / 17 | Great flying, kid! (heard) |
| `0xC319` | Explosion#7 | 2.23 | explosion | 53 / 166 (1 loop) | decaying, low-mid sharp blast with rumbling tail (heard); = `0xC439` |
| `0xC31A` | Crash#2 | 1.15 | crash / impact | 12 / 16 | decaying, mid sharp crunching crash with debris rattle (heard); = `0xC428` |
| `0xC31B` | M.Gun Blast | 0.19 | gunfire | 36 / 194 (188 loop) | mid rapid-fire popping with sharp transients, meant to loop (heard) |
| `0xC31C` | Clapper | 0.10 | prop / signal | 17 / 48 | single crisp dry wooden clapperboard snap with no tail (heard) |
| `0xC31D` | Beep | 0.11 | prop / signal | 22 / 93 (9 loop) | short crisp single mid-pitch electronic beep tone (heard) |
| `0xC31E` | Silence | 0.00 | silence | 178 / 870 (132 loop) | 12 bytes, 1 ms; cues replace what a mixer channel plays [Supported Inference]; = `0xC52C` |
| `0xC31F` | Missile Fire † | 0.55 | ordnance | 51 / 366 | decaying, bright, noisy hiss and whoosh of a missile firing (heard); = `0xC566` |
| `0xC320` | Audience | 3.64 | crowd | 18 / 20 (1 loop) | lively crowd applause mixed with cheers and whoops (heard) |
| `0xC321` | Clapping | 2.31 | crowd | 24 / 44 (9 loop) | steady bright crowd applause with scattered rhythmic clapping (heard) |

<!-- /sound-catalogue -->

### Sound Effects #1

<!-- sound-catalogue SNDFX1.SMP -->

| Id | Name | Sec | Category | Films / cues | Waveform note [Hypothesis] |
|---|---|---|---|---|---|
| `0xC402`-`0xC408` | (none) (7 items) | - | stub | - | 1-byte `00` stub, no sound |
| `0xC409` | Explosion #02 | 2.23 | explosion | 84 / 161 (8 loop) | rolling explosion, second boom at 0.95 s and a louder one at 1.25 s (heard) |
| `0xC40A` | Artillery(Far) | 1.25 | ordnance | 37 / 164 | soft muffled distant low boom, gentle roll, no crisp crack (heard) |
| `0xC40B` | Artillery(Near) | 1.50 | ordnance | 15 / 27 (3 loop) | loud bright cracking blast with sizzling debris decay (heard) |
| `0xC40C` | Explosion #01 | 1.12 | explosion | 45 / 98 (2 loop) | sharp low explosion boom with gritty crackling debris tail (heard) |
| `0xC40D` | Artillery | 1.52 | ordnance | 4 / 4 (2 loop) | sharp bright blast with harsh crackling debris hiss tail (heard) |
| `0xC40E` | Prop-Engine Fly-By | 2.51 | aircraft fly-by | 36 / 90 (4 loop) | buzzing prop plane roar sweeping past with a slight pitch drop and fade (heard) |
| `0xC40F` | Jet Fly-By #1 | 4.74 | aircraft fly-by | 84 / 187 (1 loop) | mid sweeping jet roar rising to a peak then decaying (heard) |
| `0xC410` | Jet Start-Up | 4.74 | aircraft engine | 41 / 55 | rising turbine whistle ramping into loud rushing jet roar (heard) |
| `0xC411` | Taxiing Jet #1 | 4.74 | aircraft engine | 34 / 102 (63 loop) | loud harsh bright rough jet roar and hiss, loop (heard) |
| `0xC412` | Taxiing Jet #2 | 4.74 | aircraft engine | 38 / 72 (3 loop) | rising turbine whine into loud roaring jet blast fading out (heard) |
| `0xC413` | Birds #1 | 4.19 | animal | 4 / 4 | busy chorus of birds chirping, warbling and trilling (heard) |
| `0xC414` | Birds #2 | 4.19 | animal | 29 / 46 (33 loop) | bright lively outdoor birdsong with overlapping chirps and trills, loop (heard) |
| `0xC415` | Boat Engine | 0.46 | vehicle / machine | 43 / 128 (122 loop) | low muffled chugging motor rumble with soft burble, loop (heard) |
| `0xC416` | Foghorn | 0.43 | prop / signal | 23 / 55 (7 loop) | short deep low brassy foghorn blast (heard) |
| `0xC417` | Boxcars #1 | 1.71 | vehicle / machine | 4 / 4 (2 loop) | heavy rhythmic railcar clatter and wheel-joint beats over tracks (heard) |
| `0xC418` | Boxcars #2 | 1.00 | vehicle / machine | 4 / 4 (2 loop) | heavy rhythmic metallic railcar clack and low-mid rumble (heard) |
| `0xC419` | Busy Freeway | 1.36 | vehicle / machine | 29 / 78 (7 loop) | short rushing whoosh swelling into one loud roar and quickly fading out (heard) |
| `0xC41A` | Jet Idle | 4.74 | aircraft engine | 92 / 382 (266 loop) | steady, mid gritty jet turbine hum and hiss loop (heard) |
| `0xC41B` | Cannon #1 | 1.16 | ordnance | 23 / 43 | deep heavy cannon boom with thunderous low rumble decay (heard) |
| `0xC41C` | Cannon #2 | 0.68 | ordnance | 33 / 87 (1 loop) | punchy deep cannon blast with hollow booming decay (heard) |
| `0xC41D` | Machine | 0.78 | vehicle / machine | 24 / 39 (29 loop) | steady low-mid mechanical chugging hum and rattle loop (heard) |
| `0xC41E` | Jet Inside #1 | 1.40 | aircraft engine | 30 / 77 (70 loop) | steady low muffled jet cockpit turbine hum loop (heard) |
| `0xC41F` | Car Skid | 0.82 | vehicle / machine | 62 / 142 (5 loop) | brief raspy gritty mid-range skid chirp (heard) |
| `0xC420` | Clock | 0.23 | prop / signal | 6 / 8 (4 loop) | very brief crisp bright metallic tick (heard) |
| `0xC421` | Air Terminal | 1.53 | ambience | 12 / 13 (9 loop) | echoing indoor crowd murmur and terminal hall bustle loop (heard) |
| `0xC422` | Jet Fly-by #2 | 3.13 | aircraft fly-by | 86 / 272 (1 loop) | decaying, low-mid roaring sweep with bright harsh peak (heard) |
| `0xC423` | Jet Fly-by #3 | 2.51 | aircraft fly-by | 46 / 75 (24 loop) | low-mid roaring jet whoosh sweeping downward in pitch (heard) |
| `0xC424` | Jet Inside #2 | 0.96 | aircraft engine | 63 / 140 (120 loop) | muffled dark low cabin jet rumble, loop (heard) |
| `0xC425` | Passing Truck #2 | 4.37 | vehicle / machine | 32 / 48 (2 loop) | heavy engine rumble approaching, loud rushing pass-by, then fading out (heard) |
| `0xC426` | Cows | 2.06 | animal | 22 / 32 (10 loop) | repeated loud nasal animal bawls or bleating calls (heard) |
| `0xC427` | Crash #1 | 3.03 | crash / impact | 42 / 85 (3 loop) | heavy crash impact followed by tumbling metallic wreckage (heard) |
| `0xC428` | Crash #2 | 1.15 | crash / impact | 34 / 50 | decaying, mid sharp crunching crash with debris rattle (heard); = `0xC31A` |
| `0xC429` | Crash #3 | 0.37 | crash / impact | 41 / 96 (1 loop) | brief sharp metallic crunching crash impact burst (heard) |
| `0xC42A` | Crowd Cheers | 2.01 | crowd | 18 / 52 (31 loop) | loud continuous crowd cheering with bright whistling, loop (heard) |
| `0xC42B` | Crowded City | 4.19 | crowd | 25 / 35 (24 loop) | sustained low-mid crowd roar and noisy city rumble loop (heard) |
| `0xC42C` | Crowd Groans | 1.12 | crowd | 16 / 17 | loud sharp vocal scream decaying abruptly (heard) |
| `0xC42D` | Crowd Boos | 1.09 | crowd | 3 / 3 | short loud unison crowd roar sounding like a cheer (heard) |
| `0xC42E` | Hatch | 0.41 | prop / signal | 30 / 61 (3 loop) | short heavy metallic clunk and resonant hatch slam (heard) |
| `0xC42F` | Door #1 | 0.40 | prop / signal | 22 / 42 | single short dull wooden door slam or heavy low thud (heard) |
| `0xC430` | Door #2 | 0.86 | prop / signal | 13 / 21 | heavy solid low-mid slam with brief hollow thud decay (heard) |
| `0xC431` | Drawbridge | 1.94 | prop / signal | 25 / 43 | rough mechanical creaking and rattling grind ending in a heavy thud (heard) |
| `0xC432` | Train Tunnel | 2.65 | vehicle / machine | 11 / 18 (4 loop) | resonant low-mid echoing metallic roar and hollow drone (heard) |
| `0xC433` | Train | 4.19 | vehicle / machine | 17 / 31 (16 loop) | steady heavy freight train rumble and rhythmic rail clatter loop (heard) |
| `0xC434` | Insect #2 | 0.50 | animal | 3 / 4 (4 loop) | steady raspy buzzing insect hum loop (heard) |
| `0xC435` | Ducks | 0.34 | animal | 7 / 19 (9 loop) | single short nasal duck quack (heard) |
| `0xC436` | Explosion #03 | 0.64 | explosion | 59 / 133 | very short dull low boom, muffled thump with little crackle (heard) |
| `0xC437` | Explosion #04 | 1.01 | explosion | 49 / 130 (1 loop) | medium punchy blast with rough crackling mid-range decay (heard) |
| `0xC438` | Explosion #05 | 1.04 | explosion | 57 / 137 (1 loop) | sharp dry pop-blast with crisp crack and brisk low-mid decay (heard) |
| `0xC439` | Explosion #06 | 2.23 | explosion | 128 / 359 (1 loop) | decaying, low-mid sharp blast with rumbling tail (heard); = `0xC319` |
| `0xC43A` | Explosion #07 | 1.12 | explosion | 36 / 77 | crisp booming explosion with crackling debris and low tail (heard) |
| `0xC43B` | Explosion #08 | 1.64 | explosion | 58 / 119 (1 loop) | crisp sharp detonation crack with gritty fizzy debris tail (heard) |
| `0xC43C` | Explosion #09 | 0.88 | explosion | 21 / 35 (2 loop) | short punchy low-mid boom with brief tail (heard) |
| `0xC43D` | Explosion #10 | 1.27 | explosion | 36 / 57 (1 loop) | single deep rumbling blast with heavy gritty crumbling tail (heard) |
| `0xC43E` | Explosion #11 | 0.67 | explosion | 31 / 65 (1 loop) | single punchy explosive boom with crisp crack and brief decay (heard) |
| `0xC43F` | Explosion #12 | 1.92 | explosion | 25 / 49 (2 loop) | heavy boom, more blasts at 0.22 s and 0.95 s, crumbling debris tail (heard) |
| `0xC440` | Explosion #13 | 1.62 | explosion | 27 / 33 (2 loop) | explosion boom with rough rolling rumble and crackly decay (heard) |
| `0xC441` | Explosion #14 | 2.25 | explosion | 26 / 38 (3 loop) | heavy blast then a stronger second boom at 1.02 s, rolling rumble tail (heard) |
| `0xC442` | Farms #1 | 2.41 | ambience | 6 / 10 (5 loop) | steady bright outdoor buzz with faint barnyard bird calls (heard) |
| `0xC443` | Truck | 1.18 | vehicle / machine | 43 / 144 (121 loop) | rough low-mid buzzy diesel drone, loop (heard) |
| `0xC444` | Grenade #1 | 1.01 | ordnance | 11 / 46 | single sharp explosive crack and boom with gritty debris decay (heard) |
| `0xC445` | Grenade #2 | 0.87 | ordnance | 18 / 38 | short sharp low-mid blast with quick decaying tail (heard) |
| `0xC446` | Truck Explode | 1.46 | sound effect | 30 / 49 | smooth rising buzzy whine sweeping upward, no blast despite the name (heard) |
| `0xC447` | Helicopter #1 | 0.80 | aircraft engine | 41 / 166 (154 loop) | deep chunky rotor chop with slow heavy thump, loop (heard) |
| `0xC448` | Helicopter #2 | 0.87 | aircraft engine | 28 / 102 (93 loop) | fast buzzy bright rotor-turbine drone, loop (heard) |
| `0xC449` | Electricity | 2.15 | sound effect | 33 / 85 (55 loop) | harsh bright sizzling electric arc crackling static loop (heard) |
| `0xC44A` | Horses | 0.81 | animal | 20 / 46 (1 loop) | single bright high-pitched horse whinny squealing upward and wavering (heard) |
| `0xC44B` | Heartbeat | 0.41 | sound effect | 26 / 54 (31 loop) | short deep muffled heartbeat thump pulse, loop (heard) |
| `0xC44C` | Insect #1 | 2.62 | animal | 6 / 8 (6 loop) | steady harsh cicada-like insect buzz loop (heard) |

<!-- /sound-catalogue -->

### Sound Effects #2

<!-- sound-catalogue SNDFX2.SMP -->

| Id | Name | Sec | Category | Films / cues | Waveform note [Hypothesis] |
|---|---|---|---|---|---|
| `0xC502` | Jet Fly-By #2 | 3.13 | aircraft fly-by | 26 / 34 (2 loop) | jet hiss starting quiet and swelling into a loud close roar (heard) |
| `0xC503` | Jet | 3.13 | aircraft engine | 36 / 76 (44 loop) | loud rushing jet turbine whine and roaring exhaust loop (heard) |
| `0xC504` | Jet Takeoff #2 | 4.42 | aircraft engine | 32 / 59 | rising jet whine surging into loud roaring afterburner blast (heard) |
| `0xC505` | Jet Start-up #2 | 3.13 | aircraft engine | 8 / 9 (2 loop) | rising high-pitched jet turbine whine with building hiss (heard) |
| `0xC506` | Jet Takeoff #3 | 4.74 | aircraft engine | 27 / 38 (1 loop) | loud jet engine roar building to a peak then fading away (heard) |
| `0xC507` | Jungle #1 | 4.21 | ambience | 3 / 5 (3 loop) | dense high-pitched insect and cricket buzzing bed loop (heard) |
| `0xC508` | Jungle #2 | 2.62 | animal | 2 / 2 | loud shrill animal shriek followed by shorter squawks (heard) |
| `0xC509` | Explosion - Big | 1.58 | explosion | 68 / 186 (1 loop) | heavy booming blast, sharp crack into full bassy rumble tail (heard) |
| `0xC50A` | Machine Gun #1 | 0.62 | gunfire | 14 / 45 (4 loop) | short rapid burst of rattling low-mid automatic gunfire (heard) |
| `0xC50B` | Machine Gun #2 | 0.79 | gunfire | 3 / 3 (1 loop) | steady rapid low-mid machine-gun burst with metallic bite (heard) |
| `0xC50C` | Machine Gun #3 | 0.60 | gunfire | 16 / 41 (5 loop) | short heavy low-pitched rapid gunfire burst (heard) |
| `0xC50D` | Machine Gun #4 | 0.55 | gunfire | 5 / 13 | very short fast stuttering gunfire burst (heard) |
| `0xC50E` | Machine Gun #5 | 1.79 | gunfire | 4 / 4 | sustained steady rapid low-mid machine-gun rattle (heard) |
| `0xC50F` | Machine Gun #6 | 1.94 | gunfire | 20 / 42 (4 loop) | sustained rapid burst of heavy rattling low-mid machine gun fire (heard) |
| `0xC510` | Machine Gun #7 | 1.05 | gunfire | 10 / 21 (3 loop) | steady rhythmic low-pitched machine-gun burst (heard) |
| `0xC511` | Machine Gun #8 | 0.46 | gunfire | 2 / 4 (1 loop) | brief decaying burst of rapid low-mid shots (heard) |
| `0xC512` | Explosion Med. | 0.84 | explosion | 40 / 93 | heavy muffled explosion boom with low rolling rumble tail (heard) |
| `0xC513` | Machine Gun #9 | 0.65 | gunfire | 11 / 35 (6 loop) | short snappy rapid gunfire burst tapering slightly (heard) |
| `0xC514` | Missile #1 | 0.28 | ordnance | 11 / 49 | short gritty low-mid ignition roar or whoosh fading quickly (heard) |
| `0xC515` | Load Mortar | 0.41 | ordnance | 23 / 43 | single short hollow low-mid metallic clunk or thud (heard) |
| `0xC516` | Fire Mortar | 0.39 | ordnance | 13 / 31 | very short hollow mid-range thump launch pop (heard) |
| `0xC517` | Mosquito | 0.69 | animal | 2 / 2 (2 loop) | thin high-pitched wavering mosquito whine loop (heard) |
| `0xC518` | Missile #2 | 1.31 | ordnance | 30 / 67 (6 loop) | crisp ignition burst into rushing noisy rocket hiss (heard) |
| `0xC519` | Missile Explosion | 1.22 | explosion | 26 / 41 | heavy crackling blast and deep low boom with rumbling debris fade (heard) |
| `0xC51A` | Air Terminal #2 | 4.83 | ambience | 8 / 11 (7 loop) | bustling terminal crowd chatter with muffled PA voice loop (heard) |
| `0xC51B` | Pigs | 1.01 | animal | 10 / 15 (1 loop) | throaty pig grunts, snorts and oinks (heard) |
| `0xC51C`-`0xC51D` | (none) (2 items) | - | stub | - | 1-byte `02` stub, no sound |
| `0xC51E` | Crickets | 0.34 | animal | 3 / 6 | short burst of rapid high-pitched cricket chirps (heard) |
| `0xC51F` | Police Siren | 3.09 | prop / signal | 47 / 115 (87 loop) | bright shrill police siren wail sweeping up and down, loop (heard) |
| `0xC520` | Prop Start-up #1 | 2.96 | aircraft engine | 20 / 25 (2 loop) | uneven cranking starter and sputtering propeller engine (heard) |
| `0xC521` | Prop Fly-by #1 | 3.13 | aircraft fly-by | 38 / 71 (3 loop) | propeller buzz rising to close peak with Doppler drop and fade (heard) |
| `0xC522` | Prop Fly-by #2 | 3.13 | aircraft fly-by | 35 / 59 (3 loop) | loud buzzing prop pass rising to peak with sharp Doppler drop (heard) |
| `0xC523` | Prop Idle #1 | 3.13 | aircraft engine | 30 / 73 (39 loop) | steady rhythmic chugging low-mid propeller engine idle loop (heard) |
| `0xC524` | Prop Idle #2 | 0.52 | aircraft engine | 10 / 12 (12 loop) | steady low-mid chugging propeller idle rumble loop (heard) |
| `0xC525` | Prop Start-up #2 | 3.30 | aircraft engine | 23 / 35 | propeller engine sputtering to life and revving up loudly (heard) |
| `0xC526` | Metal Stretch | 1.53 | sound effect | 22 / 35 | high-pitched metallic screeching groan twisting and bending (heard) |
| `0xC527` | Radio Chat | 2.09 | prop / signal | 49 / 101 (20 loop) | garbled rapid radio voice chatter through static squelch (heard) |
| `0xC528` | Radio Static | 1.10 | prop / signal | 27 / 48 (18 loop) | harsh crackly radio static with irregular popping interference (heard) |
| `0xC529` | Rocket Launch | 0.63 | ordnance | 30 / 92 | bright rushing rocket ignition hiss and roaring whoosh (heard) |
| `0xC52A` | Respirator | 0.91 | sound effect | 1 / 3 | short harsh mechanical valve hiss like a respirator exhale puff (heard) |
| `0xC52B` | City Suburbs | 1.63 | ambience | 8 / 12 (6 loop) | low distant urban hum ending with a loud muffled swell (heard) |
| `0xC52C` | Silence | 0.00 | silence | 59 / 302 (18 loop) | 12 bytes, 1 ms; cues replace what a mixer channel plays [Supported Inference]; = `0xC31E` |
| `0xC52D` | Electro Shock | 0.74 | sound effect | 9 / 19 (8 loop) | harsh rapid buzzing electrical crackle and pulsing arc hum (heard) |
| `0xC52E` | Semiauto Gun | 0.66 | gunfire | 8 / 32 (7 loop) | single sharp punchy gunshot with short decaying tail (heard) |
| `0xC52F` | Small Arms Fire | 0.38 | gunfire | 10 / 46 (2 loop) | single short muffled gunshot pop with brief crack and low-mid decay (heard) |
| `0xC530` | Train #5 | 1.32 | vehicle / machine | 1 / 1 (1 loop) | steady noisy mid-range rhythmic train chug loop (heard) |
| `0xC531` | Train #6 | 1.70 | vehicle / machine | 7 / 24 (24 loop) | steady harsh noisy mid-range train chug loop (heard) |
| `0xC532` | Train #7 | 3.12 | vehicle / machine | 0 / 0 | sustained rapid noisy mid-range rhythmic chugging and clatter (heard) |
| `0xC533` | Frwy w/Train #1 | 4.21 | vehicle / machine | 1 / 1 (1 loop) | steady, low-mid dense churning rumble, like a freeway or machinery, loop (heard); = `0xC534` |
| `0xC534` | Frwy w/Train #2 | 4.21 | vehicle / machine | 3 / 8 (7 loop) | steady, low-mid dense churning rumble, like a freeway or machinery, loop (heard); = `0xC533` |
| `0xC535` | Train #1 | 2.62 | vehicle / machine | 5 / 9 (7 loop) | fast noisy mid-range rhythmic train chug and clatter loop (heard) |
| `0xC536` | Train #2 | 2.95 | vehicle / machine | 1 / 4 | noisy mid-range rhythmic chug and rattle decaying to silence (heard) |
| `0xC537` | Train #3 | 0.75 | vehicle / machine | 3 / 5 (4 loop) | short steady noisy mid-range train chug loop (heard) |
| `0xC538` | Train #4 | 1.77 | vehicle / machine | 1 / 4 (4 loop) | steady noisy mid-range rhythmic train chug loop (heard) |
| `0xC539` | Combustion #1 | 1.07 | vehicle / machine | 10 / 14 (1 loop) | deep low combustion thump and ignition whoosh fading out (heard) |
| `0xC53A` | Combustion #2 | 1.39 | vehicle / machine | 23 / 76 (7 loop) | deep muffled combustion thump with brief decaying rumble (heard) |
| `0xC53B` | Combustion #3 | 0.57 | explosion | 21 / 49 (1 loop) | single short muffled explosion or combustion pop with quick decay (heard) |
| `0xC53C` | Tires | 1.49 | vehicle / machine | 38 / 71 | sharp high-pitched tire screech fading slightly at the end (heard) |
| `0xC53D` | Plane Landing #1 | 0.69 | sound effect | 16 / 21 | two sharp high-pitched tire screech chirps fading quickly (heard) |
| `0xC53E` | Plane Landing #2 | 0.65 | sound effect | 12 / 15 | two short heavy tire screech chirps fading quickly (heard) |
| `0xC53F` | Trash Truck | 2.41 | vehicle / machine | 13 / 14 (3 loop) | loud metallic bang and noisy tumbling rattle fading out (heard) |
| `0xC540` | Hot Engine | 0.47 | vehicle / machine | 46 / 135 (119 loop) | deep smooth warm low engine rumble, loop (heard) |
| `0xC541` | Water | 0.17 | ambience | 3 / 11 | very short quiet low muffled watery rumble (heard) |
| `0xC542` | Wind | 1.47 | ambience | 70 / 186 (167 loop) | steady airy mid-range rushing wind hiss, smooth ambience, loop (heard) |
| `0xC543` | Blizzard | 1.25 | ambience | 10 / 22 (20 loop) | steady harsh rushing wind hiss with howling whistle loop (heard) |
| `0xC544` | Insect #3 † | 0.40 | animal | 2 / 3 (2 loop) | short bright sizzling hiss and insect buzz loop (heard) |
| `0xC545` | Warning Beeps † | 0.15 | prop / signal | 24 / 51 (24 loop) | short bright pulsing electronic warning beep (heard) |
| `0xC546` | Machine #2 † | 0.83 | vehicle / machine | 7 / 13 (13 loop) | steady noisy mid-range motor whir and buzz loop (heard) |
| `0xC547` | Prop † | 0.32 | aircraft engine | 20 / 37 (33 loop) | short steady mid-pitched propeller buzz loop (heard) |
| `0xC548` | Carskid † | 0.64 | vehicle / machine | 57 / 136 (5 loop) | bright piercing high tire squeal with wavering metallic whine (heard) |
| `0xC549` | Cartoon Smash † | 0.33 | crash / impact | 22 / 33 | loud cluttered cartoon smash with rattling debris (heard) |
| `0xC54A` | Cartoon Failure † | 2.50 | sound effect | 7 / 7 | four-note descending brassy sad trombone sting ending in a low vibrato (heard) |
| `0xC54B` | Cartoon Clunk † | 0.22 | crash / impact | 18 / 27 | hollow resonant cartoon clunk impact with brief ring (heard) |
| `0xC54C` | Cartoon Bounce #1 † | 0.14 | sound effect | 6 / 15 | short bright upward-bending rubbery boing bounce blip (heard) |
| `0xC54D` | Cartoon Water † | 0.81 | sound effect | 8 / 12 (3 loop) | bright rushing spray of water with bubbling hiss tapering off (heard) |
| `0xC54E` | Cartoon Slip † | 0.16 | sound effect | 14 / 20 | fast bright high-pitched rising-then-falling slide whistle squeak (heard) |
| `0xC54F` | Cartoon Squish † | 0.19 | sound effect | 20 / 62 | short wet rubbery comic squish and squelch (heard) |
| `0xC550` | Cartoon Transporter † | 0.36 | sound effect | 14 / 18 (7 loop) | rapid shimmering warbling electronic trill sweeping like a beaming tone (heard) |
| `0xC551` | Cartoon Spring #1 † | 0.09 | sound effect | 3 / 9 | twangy metallic spring boing with a fast decaying pitch wobble (heard) |
| `0xC552` | Cartoon Exit † | 0.50 | sound effect | 8 / 9 | quick fluttering high-pitched warbling whistle zipping upward (heard) |
| `0xC553` | Cartoon Suction † | 0.17 | sound effect | 9 / 10 (1 loop) | short airy rising suction hiss ending in a crisp wet pop (heard) |
| `0xC554` | Cartoon Arrow † | 0.28 | sound effect | 8 / 18 | quick rising sharp whiz ending in a vibrating metallic twang (heard) |
| `0xC555` | Cartoon Splash † | 0.47 | sound effect | 9 / 10 | sharp watery plop into a bright fizzy splash burst that decays (heard) |
| `0xC556` | Cartoon Bong † | 0.09 | sound effect | 9 / 18 | single hollow mid-high bong knock decaying with resonant pitch (heard) |
| `0xC557` | Cartoon Spring #2 † | 0.40 | sound effect | 2 / 3 | sharp bright buzzing metallic spring twang snapping and vibrating (heard) |
| `0xC558` | Cartoon Splat † | 0.21 | crash / impact | 29 / 40 (1 loop) | short wet sloppy cartoon splat impact (heard) |
| `0xC559` | Cartoon Dash † | 0.20 | sound effect | 11 / 12 | brief bright airy swoosh zip swelling and fading quickly (heard) |
| `0xC55A` | Falling Objects † | 0.52 | crash / impact | 13 / 15 | rattling cascade of tumbling clattering impacts (heard) |
| `0xC55B` | Cartoon Bounce #2 † | 0.31 | sound effect | 12 / 15 | deep resonant rubbery upward-bending bass boing bounce (heard) |
| `0xC55C` | Breaking Glass † | 0.47 | crash / impact | 19 / 22 | sharp brittle glass shatter with tinkling shards (heard) |
| `0xC55D` | Cartoon Hit † | 0.20 | crash / impact | 19 / 33 | crisp punchy cartoon smack impact (heard) |
| `0xC55E` | Crush † | 0.37 | crash / impact | 14 / 19 | harsh crunching and crumpling crush impact (heard) |
| `0xC55F` | Water Sounds † | 0.29 | ambience | 10 / 16 (1 loop) | very short bright watery splash burst fading quickly (heard) |
| `0xC560` | Quick Feet † | 0.40 | sound effect | 6 / 9 (3 loop) | very fast bright rhythmic patter like rapid cartoon running feet (heard) |
| `0xC561` | Ufo Takeoff † | 1.44 | aircraft engine | 15 / 22 | rising sci-fi oscillating warble with quick cutoff (heard) |
| `0xC562` | High Swoosh † | 0.49 | sound effect | 47 / 146 (4 loop) | short bright high-pitched noisy whoosh swelling and fading fast (heard) |
| `0xC563` | Engine Failure † | 0.14 | vehicle / machine | 14 / 65 (29 loop) | short rough mechanical clatter and engine sputter (heard) |
| `0xC564` | Thud #1 † | 0.22 | crash / impact | 29 / 51 (1 loop) | very short dull low-mid blunt thud with quick decay (heard) |
| `0xC565` | Thud #2 † | 0.22 | crash / impact | 13 / 22 | short dull punchy thud impact (heard) |
| `0xC566` | Flash † | 0.55 | ordnance | 24 / 89 (1 loop) | decaying, bright, noisy hiss and whoosh of a missile firing (heard); = `0xC31F` |
| `0xC567` | Whistle † | 0.52 | sound effect | 27 / 74 (6 loop) | very brief high-pitched breathy chirp with airy hiss and sharp cutoff (heard) |
| `0xC568` | Falling Man † | 0.69 | voice | 51 / 94 (2 loop) | high-pitched descending male vocal falling scream (heard) |
| `0xC569` | Ricochet † | 0.35 | sound effect | 15 / 55 (1 loop) | very short high metallic ping and descending ricochet zing (heard) |
| `0xC56A` | Grunt & Groan † | 0.30 | voice | 38 / 71 (1 loop) | single short sharp male vocal grunt or yelp (heard) |

<!-- /sound-catalogue -->

## Shared recordings

`[Established]`: the item bytes are equal (the `sha256_8` column of the task).

- **Dialogue lines:** `0xC308`-`0xC313` (twelve director and pilot lines) are the same recordings as `DIALOG.RES` `0xBF4D`-`0xBF58`; `COMMNSND.SMP` names some of them only by their first words, the dialogue file gives the whole line.
  The other five `COMMNSND.SMP` voice items (`0xC314`-`0xC318`) are in no dialogue line, so their full text is unknown.
- **Effects:** `0xC319` Explosion#7 is `0xC439` Explosion #06; `0xC31A` Crash#2 is `0xC428` Crash #2; `0xC31F` Missile Fire is `0xC566` Flash; the two Silence items `0xC31E` and `0xC52C` are the same 12 bytes; `0xC533` and `0xC534` (Frwy w/Train #1 and #2) are one recording.
  Their names are numbered differently (`Explosion#7` is `Explosion #06`).

## What films do with them

`[Bounded Observation]`, the 406 distinct corpus films.

- **Cue counts by class:** `COMMNSND.SMP` ids 4,855 cues in 322 films (3,253 looping), `SNDFX1`/`SNDFX2` ids 9,300 in 321 (2,198 looping) of 170 distinct ids, user-bank ids 5,595 in 186 (436 looping) of 1,180 ids, songs 1,195 in 228 of 29 ids; no `0xBF` id.
- **Loops:** `0xC302`-`0xC307` (the six starred props, jet and hang glider) carry 2,936 cues, 2,913 of them looping, in 226 films, so films use them as continuous loops.
  They are the engine ids `STUNT.EXE`'s cockpit scripts name, cued while a plane flies ([`sound-triggers.md` § 2](sound-triggers.md#2-the-trigger-table)) `[Established]`; that the star in the name marks this is `[Hypothesis]`.
  51 effect ids are cued with the loop bit at least half the time, among them `0xC31B` M.Gun Blast, Jet Idle, Taxiing Jet #1, Train, Wind and Blizzard.
- **Silence is cued in more films than any other sound:** `0xC31E` in 178 films, 870 cues, and `0xC52C` in 59 films, 302 cues; a cue replaces what its mixer channel plays, so a Silence cue ends a sound, `[Supported Inference]` from the cue rule ([`flm.md` § 3.6](../flm.md#36-audio-cue-event-dispatch)).
- **Never cued:** one non-stub effect, `0xC532` Train #7; 120 items in all (with the 9 stubs and 110 dialogue lines) have no cue.
- **The film's own archive lacks the cued chunk** in 36 film/id pairs of 21 films (12 common-sound pairs, 7 of `SNDFX1`/`SNDFX2`, 15 user-bank, 2 songs): `ASESINO` `C302`; `BALLOON` `C307 C565`; `COL7` `C302`; `CPROMO`, `EXTREME`, `JOYRIDE`, `TW1-2`, `WOW#4` `C306`; `CTRY` `C010 C302 C319 C31E C56A` (the siarchive `NewPLAY` copy; the demo's own `CTRY.ALL` holds all but `C56A`); `DING` `C540`; `FLASH` `CB04`; `INTRUD2` `C425 C444 C445`; `PROMO` `CB35`; `RACE` `C802 C808 C809`; `REXBRUCE` `C502`; `SIFA1` `C923 C925`; `SOLDIER` `C824 C825 CC03-CC06`; `T2` `C819`; `THE` `CC02`; `WINGWLK` `C00C`; `ZERO` `C302`.
  Those cues play nothing without the sound in the viewer's own game.
- **No archive:** 146 of the 400 films with cues have no `.ALL` beside the copy read, so their cues are not checked against one.

_Source: [the effect and dialogue catalogue](../../../work/2026-12/2899_sound-effects-catalogue/journal.md#2026-12-21-the-effect-and-dialogue-catalogue)._

## Chunks no item matches

`[Bounded Observation]`: the 264 distinct `.ALL` archives under `corpus/` (by SHA-256), every chunk in `0xBF00`-`0xCFFF` that is not byte-equal to an item of any sound or music file of the patched `RES\`, grouped by id and bytes (3,860 groups; `--table other` lists them with their archives).

**User banks.** 3,798 type-2 groups sit in `0xC8__`-`0xCC__`, the five res indices of the five `Usersnd` banks `ADDSNDS.EXE` fills (`USERSND1`-`USERSND5`, strings of the unpacked `ADDSNDS.EXE`; up to 253 sounds each, [`GLOSSARY.md`](../../../GLOSSARY.md)); that fits ids and counts, `[Supported Inference]`, since no bank file was available.

| Ids | Groups | Distinct ids | Chunks in archives | Bytes |
|---|---|---|---|---|
| `0xC8__` | 943 | 240 | 1,010 | 675-65,060 |
| `0xC9__` | 603 | 192 | 760 | 277-64,706 |
| `0xCA__` | 847 | 248 | 907 | 717-65,011 |
| `0xCB__` | 511 | 248 | 562 | 744-65,382 |
| `0xCC__` | 894 | 252 | 928 | 1,094-62,699 |
| all | 3,798 | 1,180 | 4,167 | |

Three groups of 0 bytes (`0xCC1A`, `0xCCD8`, `0xCCD9`) and two odd chunks in `FLASH.ALL` (`0xC802` starts `0x20`, `0xC804` starts `0xDB`) are also in these banks.

**Banked chunks.** The 244 type-1 chunks of the corpus ([`sound-files.md`](sound-files.md)) are 57 groups, each at the id of a shipped item whose bytes differ, 240 chunks in the 264 archives:

| Where | Distinct ids | Groups | Chunks in archives | Bytes |
|---|---|---|---|---|
| songs, `0xC0__` | 15 | 15 | 66 | 17,075-78,374 |
| songs, `0xC1__` | 11 | 11 | 36 | 42,475-102,860 |
| `COMMNSND.SMP` `0xC31F` | 1 | 1 | 17 | 3,068-3,068 |
| `SNDFX2.SMP` `0xC545`-`0xC56A` | 30 | 30 | 121 | 799-13,890 |

- **Origin:** the unpatched build's `SNDFX2.SMP` and `COMMNSND.SMP` hold 40 items as type 1 where the patched build holds the same ids as type 2: `0xC31F` and `0xC544`-`0xC56A` (the `†` rows; `0xC542` is `Wind #2` there, renamed `Wind`).
  31 of the 40 unpatched items are byte-equal to a corpus chunk, so the type-1 chunks on effect ids are the unpatched game's items, `[Established]`.
- **Songs:** the 102 type-1 chunks on song ids (66 and 36) match no `.XMA`, `.XMM` or `.XMP` item; they are the original `MUSIC1`/`MUSIC2` digital copies, which Patch #3 re-encoded as type 2 (`MUSIC1.ESS`, `MUSIC2.ESS`), `[Supported Inference]`: each decodes to the length and nearly the waveform of the patched item of its id ([`sound-chunk.md` § 3.3](sound-chunk.md#33-type-1-companded-blocks)), but the unpatched `RES\` has no `.ESS` file to compare.
- **The two forms:** each of the 31 pairs decodes to the same sample count and nearly the same waveform ([`sound-chunk.md` § 3.3](sound-chunk.md#33-type-1-companded-blocks)).

_Source: [the effect and dialogue catalogue](../../../work/2026-12/2899_sound-effects-catalogue/journal.md#2026-12-21-the-effect-and-dialogue-catalogue), [type 1 is block-companded PCM](../../../work/2026-12/2898_sound-chunk-types/journal.md#2026-12-22-type-1-is-block-companded-pcm)._

## Ruled out

- **Type-1 chunks as add-on sounds or another release's recordings** ([`sound-files.md`](sound-files.md) opened that) for the effect ids: 31 of the 40 items the unpatched build holds as type 1 equal corpus chunks, so those chunks are the shipped game's own originals.
  _Source: [the effect and dialogue catalogue](../../../work/2026-12/2899_sound-effects-catalogue/journal.md#2026-12-21-the-effect-and-dialogue-catalogue)._
- **Gemini Helium's agreement with a sample name as a by-ear check:** given three wrong names, it described all three sounds as the wrong name.
  _Source: [the effect rows checked by ear](../../../work/2026-12/2907_sound-labels-by-ear/journal.md#2026-12-22-the-effect-rows-checked-by-ear)._
- **A misread item behind Truck Explode (`0xC446`) sounding like a rising whine:** the three builds hold the same bytes, which decode to their end marker as a pitch rising from 158 to 302 Hz; the decoder's rules were not tested by this.
  _Source: [Truck Explode is a rising whine](../../../work/2026-12/2907_sound-labels-by-ear/journal.md#2026-12-22-truck-explode-is-a-rising-whine)._

## Open questions

1. What a film means by a Silence cue with the loop bit (132 of `0xC31E`'s 870 cues loop).
2. What the user-bank sounds are: the 1,180 ids and their sizes are listed, their names are in no file read.
3. Why `0xC446` is named Truck Explode when it holds a rising whine.
