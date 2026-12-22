---
summary: "Router to the format specs, concept notes and `.ksy` schemas: catalog of each format's magic, role, tier, spec and schema, the runtime asset graph, and community provenance."
---
# Stunt Island Format Index

Router to the format specifications, shared concept notes and Kaitai schemas for *Stunt Island* (1992).
Byte layouts live only in the `.ksy` schemas; the specifications give meaning, evidence and parser policy.
Invariants `[I1]`-`[I8]` are defined in [`docs/SPEC.md`](../../docs/SPEC.md#2-system-architectural-invariants--guardrails); [`docs/ARCHITECTURE.md`](../../docs/ARCHITECTURE.md) routes code paths to documents; fixtures are described in [`tests/fixtures/README.md`](../../tests/fixtures/README.md).

---

## 1. Format Catalog

| Format | Magic | Role | Tier | Spec | Schema |
| :--- | :--- | :--- | :---: | :--- | :--- |
| `.RES` | `b"RS"` at `0x0000` | Global static archive in `res\`: models, sprites, UI, dialogue, scenery | `[Established]` | [`res.md`](res.md) | [`res.ksy`](res.ksy) |
| `.ALL` | none (`u16` item count) | Per-scene bundle from `MAKEONE.EXE`: models, palettes, `.VOC` clips, paired `.FLM` | `[Established]` | [`all.md`](all.md) | [`all.ksy`](all.ksy) |
| `.SOD` | `0x000C` (`OP_ID`) at `0x0000` | 3D model display-list bytecode run by the real-mode VM | `[Established]` | [`sod.md`](sod.md), [`sod-opcodes.md`](sod-opcodes.md), [`sod-opcode-coverage.md`](sod-opcode-coverage.md) | [`sod.ksy`](sod.ksy) |
| `.FLM` | `b"FILM"` at `0x0000` | 50 Hz choreography: actor and camera trajectories, cuts, credits, sound cues | `[Established]` | [`flm.md`](flm.md) | [`flm_slice.ksy`](flm_slice.ksy) (one slice, given slot masks) |
| `.SET` | none (30-byte stunt name; `0x08`, the THEN slot count, at `0x52`) | Set Designer stage: environment, props, actor starts, event triggers | `[Established]` | [`auxiliary/set.md`](auxiliary/set.md) | [`set.ksy`](auxiliary/set.ksy) |
| `.SPR` | none (`width: u16`, `height: u16`, `encoding: u16`) | 8-bit image, raw or span-coded rows from byte 6, colour 0 keyed transparent by the scaled `OP_ANIMATE` blit, copied by the unscaled draw | `[Established]` | [`auxiliary/spr.md`](auxiliary/spr.md) | [`spr.ksy`](auxiliary/spr.ksy) |
| `.SIO` | `53 64 73 01 00 00 00 00` | SLICE modeller project; the tool that compiles it to `.SOD` is unidentified | `[Established]` | [`auxiliary/sio.md`](auxiliary/sio.md) | [`sio.ksy`](auxiliary/sio.ksy) |
| `ANCHORPT.DAT` | none (exactly 28,672 bytes) | Island anchor points: terrain corners and `OP_TAP` operands | `[Established]` | [`auxiliary/anchorpt.md`](auxiliary/anchorpt.md) | [`anchorpt.dat.ksy`](auxiliary/anchorpt.dat.ksy) |
| `MAP.BIN` | none (list-head word, then 30-byte records) | `SD.EXE`'s terrain patch pool, compiled into the scenery tree | `[Established]` | [`auxiliary/map.md`](auxiliary/map.md) | [`map.bin.ksy`](auxiliary/map.bin.ksy) |
| `REGIONS.BIN` | none (head word, then 12-byte records) | `SD.EXE`'s block tree, the slope nodes above the ground patches | `[Established]` | [`auxiliary/map.md` § 2.4](auxiliary/map.md#24-regionsbin-memory-layout) | none (layout in the spec) |
| `SCENERY.BIN`, `SQUISHED.BIN` | none (64-byte blocks; block 0 a header) | `SD.EXE`'s prop graph of object and link records, the source of the tree's prop half; `SQUISHED.BIN` is its compacted copy | `[Established]` | [`auxiliary/scenery-bin.md`](auxiliary/scenery-bin.md) | [`scenery.bin.ksy`](auxiliary/scenery.bin.ksy) |
| `SCENERY.scn` | none (leading `0` word) | BSP scenery tree: props and ground, widened from `PLAYONE.EXE`'s copy | `[Established]` | [`auxiliary/scenery.md`](auxiliary/scenery.md) | [`scenery.scn.ksy`](auxiliary/scenery.scn.ksy) |
| `PFONT.BIN` | none (exactly 1,152 bytes) | Proportional bitmap font: credits text and UI dialogs | `[Established]` | [`auxiliary/pfont.md`](auxiliary/pfont.md) | [`pfont.bin.ksy`](auxiliary/pfont.bin.ksy) |
| Sound chunk | none (type byte `0x00`-`0x04`) | One sound item, in a `RES\` sound file or a `.ALL` (`0xC000`-`0xCFFF`): PCM, delta-coded PCM, music or PC-speaker data | `[Established]` | [`audio/sound-chunk.md`](audio/sound-chunk.md) | [`sound_chunk.ksy`](audio/sound_chunk.ksy) |
| XMIDI | `b"FORM"`, then `XDIR` | A song: the Miles XMIDI in a type-3 sound chunk | `[Established]` | [`audio/xmidi.md`](audio/xmidi.md) | [`xmidi.ksy`](audio/xmidi.ksy) |
| `VDATA.BIN` | none (6-byte directory entries from byte 0) | AdLib timbre library: the instruments `DRIVER3.BIN` plays | `[Established]` | [`audio/timbre-bank.md`](audio/timbre-bank.md) | [`vdata.bin.ksy`](audio/vdata.bin.ksy) |
| `DRIVER*.BIN` | none (`Copyright` at `0x0002`) | Miles AIL music driver for one card: function table, description record, the code that plays the songs | `[Established]` | [`audio/music-driver.md`](audio/music-driver.md) | none (layout in the spec) |

Byte layouts kept in Markdown because no schema covers them: the `.SOD` operand tables ([`sod-opcodes.md`](sod-opcodes.md)), the `.FLM` slice header and epilogue ([`flm.md` § 2](flm.md#2-header--memory-layout)), and the `.SET` prop field map, whose schema owns only the 64-byte stride ([`auxiliary/set-props.md` § 1](auxiliary/set-props.md#1-prop-record-table-exact-64-byte-stride-0x40)), and `REGIONS.BIN` ([`auxiliary/map.md` § 2.4](auxiliary/map.md#24-regionsbin-memory-layout)).
Every specification follows the five-section template checked by `python/scripts/verify_formats_docs.py`, which also compiles the schemas against the synthetic fixtures; `mise run verify-corpus` runs them over the retail corpus.
Evidentiary tiers are defined in [`docs/SPEC.md`](../../docs/SPEC.md); open questions sit in section 4 of each specification.

---

## 2. Runtime Asset Graph

Which format feeds which subsystem.
Resolution is by 16-bit compound key `(res_index << 8) | item_index` ([`res.md` § 3.2](res.md#32-direct-16-bit-compound-key-resource-addressing), [`all.md` § 3.1](all.md#31-resource-id-partitioning)).

```mermaid
flowchart TD
    RES["*.RES archives"] --> VFS["VFS (Seam 1, I8)"]
    ALL["*.ALL scene bundle"] --> VFS
    FLM["*.FLM choreography"] --> TL["Film timeline (Seam 2, I4)"]
    SET["*.SET stage"] --> TL
    TERRAIN["ANCHORPT.DAT / MAP.BIN / SCENERY.scn"] --> TL
    VFS --> SOD["SOD display-list VM (Seam 3)"]
    VFS --> PAL["Palettes 0x8042 / 0x801E (I3)"]
    VFS --> AUDIO["Sound chunks 0xC000..0xCFFF"]
    AUDIO -->|"types 0-2"| MIX["Mixer (PCM)"]
    AUDIO -->|"type 3"| MUS["Music driver (XMIDI)"]
    GTL["VDATA.BIN timbres"] --> MUS
    SIO["*.SIO"] -->|"compiler unidentified"| SOD
    SPR["*.SPR"] -->|MAKERES| RES
    TL -->|poses| SOD
    TL -->|0x9C cues| AUDIO
    TL -->|camera| R["Render and parity (Seam 4, I6)"]
    SOD --> R
    PAL --> R
```

---

## 3. Concepts and Auxiliary Notes

| Note | One line |
| :--- | :--- |
| [`concepts/coordinates-and-units.md`](concepts/coordinates-and-units.md) | `[I1]` basis, fixed-point and BAM units, `sod_scale_table`, FOV, vertex welding |
| [`concepts/palette-and-shading.md`](concepts/palette-and-shading.md) | `[I3]`, `[I5]`, `[I6]`: Mode 13h DAC, shading ramps, LUT sampling, decals, SSIM |
| [`concepts/timeline-and-ticks.md`](concepts/timeline-and-ticks.md) | `[I4]` 50 Hz clock, slice timing, sub-tick interpolation, cut suppression |
| [`concepts/compression.md`](concepts/compression.md) | DOS memory limits, storage tiers, `[I8]` path rules, asset isolation |
| [`memory/kaitai-memory-spike.md`](memory/kaitai-memory-spike.md) | Whether runtime memory records fit `.ksy` schemas; includes [`actor_record.ksy`](memory/actor_record.ksy) |
| [`sod-opcodes.md`](sod-opcodes.md) | Authoritative `.SOD` opcode table |
| [`sod-opcode-coverage.md`](sod-opcode-coverage.md) | Corpus coverage queue for `.SOD` opcodes |
| [`stock-shapes.md`](stock-shapes.md) | Which stock shapes fill the vault films' screens: coverage ranking, polygon kinds, colour families |
| [`shape-groups.md`](shape-groups.md) | How the game groups shapes: archive id ranges and title strings, no type field; which categories are ours |
| [`audio/sound-files.md`](audio/sound-files.md) | Every `RES\` sound and music file, its res index, item types and sound setting; what corpus films carry and cue, chunks no item matches |
| [`audio/music-tracks.md`](audio/music-tracks.md) | The 29 songs: chunk id, length, tempo, bars, key, corpus use |
| [`audio/sound-effects.md`](audio/sound-effects.md) | The 212 effect items: chunk id, name, length, category, what it sounds like, corpus cues, shared recordings |
| [`audio/sound-dialogue.md`](audio/sound-dialogue.md) | The 110 spoken lines of `DIALOG.RES`: id, text, length, how they group |
| [`audio/sound-triggers.md`](audio/sound-triggers.md) | Which game events and editor commands write a film's sound cue, with which sound and flags |
| [`audio/music-analysis.md`](audio/music-analysis.md) | Each song's chords, form, instruments and a reading of its mood |

Runtime memory offsets are in [`research/playone-exe/memory-map.md`](../playone-exe/memory-map.md); how the player plays sound is [`../playone-exe/sound.md`](../playone-exe/sound.md).

---

## 4. Provenance

Community sources: Adrian Stephens (original engine), Chris Phillips (`.RES`, `.SOD` and terrain decoding), Dave Palmowski (SpriteMaker, SLICE, ResMaker), Doug Armknecht (`.FLM` corpus analysis), Neil Halelamien (`.SET` notes).
The archive they come from is `corpus/siarchive/` ([`corpus/README.md`](../../corpus/README.md)); each specification's section 5 carries its own attribution and reference paths.
