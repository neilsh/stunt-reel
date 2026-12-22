---
title: "Which game events put a sound cue in a film: the run"
date: 2026-12-22
issue: 2900
---

# Which game events put a sound cue in a film: the run

## 2026-12-22: who writes a sound cue

**Question.**
Which code puts a `0x9C` cue in a film, for which game event, and with which sound and flags; does a shape program name a sound?

**Method.**
Static reading, on branch commit `0cca91c`, of the unpatched `STUNT.EXE`, `PLAYONE.EXE` and `MAKEONE.EXE` (data root `builds/unpatched/`), each unpacked by `mise run unlzexe -- <exe> build/re/<name>.img` and read with `mise run re-tool -- disasm <start> <end> --image build/re/<name>.img` (and `xref`, `callers`).
The `STUNT.EXE` image is byte-equal to the one unpacked from `corpus/stuntisl/STUNT.EXE`.
`re-tool`'s `xref` and `callers` stop below 64 KiB, so a throwaway iced-x86 script decoded image `0x0..0x14860` (all code below `DGROUP`, paragraph `0x1486`) straight on and listed:

- every byte match of the four slot addresses `0xB6BE`, `0xB6C0`, `0xB6C2`, `0xB6C4`, each assigned to its instruction;
- every store through a `+0x26`, `+0x28`, `+0x2A` or `+0x2C` displacement;
- every near `call`, `jmp` and `jcc` to the sound start `0x9FCB`, its entries `0x9FBD` and `0x9FC9`, and each writer routine, and every `mov reg, imm` of a writer's address (the form the tick queue `0x6A11` takes);
- in `PLAYONE.EXE`, every store through `+0x26`/`+0x28` below `0xD510` and every instruction naming `0x4770`, `0x4772`.

**Result.**

- **Film recorder:** the only `mov al,9Ch` below `DGROUP` are `0x97B4` and `0x97CC`.
  `0x97A0..0x97D5` writes `0x9C`, the slot's flag byte and its id for each non-zero slot, only for the film struct `0xB698` and per bit of `[0x91C7]`.
- **Stores into the slots** of `0xB698` (ids at `0xB6BE`, `0xB6C0`; flags at `0xB6C2`, `0xB6C4`), clears aside: `0x26B3` (editor), `0x398C` (engine), `0x597D` (gun start), `0x5A00` (missile), `0x5A34` (gun stop), `0x5C8D` (explosion), `0x5E56` (set rule) and the film reader `0x9386`/`0x938B`.
  The other byte matches are clears, the snapshot copy at `0x8FA8` and unrelated `mov si,` immediates.
- **Frame start** `0x64AD`: takes each slot (`xchg`), and calls `0x9FCB` when the film speed is `0x100` and flag-word bit 8 (tape only) is clear.
- **Tick queue:** `0x69AE` runs the calls queued with `0x6A11` after the tick's movement; while recording it snapshots the struct first (`0x8F75`) and writes slices right after (`0x9693`), the cues in the second, zero-duration one.
- **Engine:** `0x3D63` (called at `0x3CC6` and `0x4675`) queues `0x3978` when `[0x2FF2] & [0x33C4]` (sound on, digital type gate) differs from `[0x8E63]`, or is set while channel 0's live chunk `[0x3312]` is 0.
  `0x3978` stores `[0x3420]` with flags `0x008F`.
  `[0x3420]` is stored by the script opcode `0x22` block copy (23 words to `0x33F4`, so the last word) and by `0x595D`.
  `0x5918` (queued from `0x3AF6`) copies the plane to a free actor, clears its bit `0x20`, gives the player actor shape `0x7F08` and engine id `0xC307`.
- **Weapons:** `0x3BF5` switches on the weapon byte `[0xC7CE]` (set header `0x32`): 1 queues `0x596C` (writes `0xC31B`, `0x9F`, only while `[0x8E62]` is 0, without testing the sound gates), 2 queues `0x59FB` (`0xC31F`, `0x1F`), 3 queues `0x59B2` (no slot store); release queues `0x5A34` (`0xC31E`, `0x1F`) if the gun fires.
  `0x3B46`, on a key, cycles the weapon byte among those the plane's `[0x341E]` bits allow.
  A falling actor that reaches the ground (`0x5BC9`) queues `0x5C99`, or `0x5C7B` for shape `0x10E`; a missile that runs out (`0x5B4E`) queues `0x5C99`; neither stores a slot.
- **Explosion:** `0x53AB` (jumped to from `0x7BB5` and `0xAE1D`) hands the crash to a matching live crash rule and does not come back, even when the rule's AND clauses stop it firing; with none, on an actor with bit `0x20`, it queues `0x5C8D` (cue `0xC319`, `0x1F`, then `0x5C99`) for object 0 and `0x5C99` (no cue) for any other.
  `0x5C99` is also queued from `0x54FF`, `0x550B`, `0x5B4E`, `0x5BC9` and `0x5F85`, and calls `0x3BC6` for the player's actor, which stops live channel 0 (`0xA107`) with no slot store and, while the gun fires, calls `0x5A34`.
- **Set rule `play`** (`0x5E23`): flag-word bit 9 (pilot only) calls `0x9FCB` and stores nothing; otherwise `0x5E40` is queued, which stores the id and the word at rule `+5` into the slot bit `0x10` picks.
- **Editing room:** the command table at DS `0x2BEC` starts `0x2684`, `0x28CA`, `0x25CF`, `0x2937`, `0x2942`, `0x2AE9`, `0x2B7C`, against button labels `Audio`, `Silence`, `Credit`, `Color`, `Fade`, `Speed`, `Undo` in the string table.
  `0x2684` picks a sound (`0x26F1`), stores it at the mark-in (`0x26B3`) and rewrites up to the mark-out with `[0x91C7]` set to the other channel's bit.
  `0x2872` builds the flags from the dialog: volume `× 4`, `0x10` channel, `0x80` loop.
  `0x28CA`/`0x28EF` rewrites the marked range with the chosen channels' bits cleared in `[0x91C7]`, and stores no id.
- **`PLAYONE.EXE`'s sound start** `0x4E99` has two near calls, `0x0F15` and `0x0F30`, both in the frame's cue start (`mise run re-tool -- callers 0x4E99`).
  Our players: `SoundBank::from_all` is what the web player loads, and `Cargo.lock` names no audio output crate (`cpal`, `rodio`, `kira`, `alsa`) for the native window.
- **Direct plays, never stored:** `0x153C` (screen script opcode `0x36`), `0x28B0` (the editor's test), `0x3B92` (engine restart after pause), `0x5E30` (pilot-only rule), and `0x3367`, `0x4878`, `0x4A8E` through `0x9FC9` (screen sounds).
- **Shapes:** no near branch to the sound start lies in any other routine, so none is a display-list handler; no `.SOD` opcode in the 107-row table is named for sound.
- **`PLAYONE.EXE`:** the recorder is there (`0x41CD`, `0x41E5`, entry `0x415B`, called at `0x40D0` and `0x40E4`, gated on struct `0x474A`); its stores through `+0x26` are clears (`0x0F40`, `0x37B4`, `0x3A72`) and the film reader (`0x3DC4`), and `0x39E4`..`0x39ED` copy `0x474A`'s slots to `0x4888`.
- **`MAKEONE.EXE`:** holds the same recorder bytes (`0x420C`, `0x4224`); not read further.
- **Patch #3 `STUNT.EXE`:** holds the same five id and flag constants (byte search); not read further.

**Verdict.**
Adopted: `STUNT.EXE` originates the cues; `PLAYONE.EXE` shows no source of a new one.

**Lives in.**
[`sound-triggers.md`](../../../research/formats/audio/sound-triggers.md).

## 2026-12-22: the sound-cue census of the corpus

**Question.**
How many corpus cues carry the flight writers' flags, do their ids agree with the code, and what can the other cues be matched to?

**Method.**
[`cue_census.py`](cue_census.py) over the data root's `corpus/` (archives `corpus-stuntisl`, `corpus-stisldem`, `corpus-community-films-all`, `corpus-community-sets`), with `PLANES.RES` from `builds/patched/RES/` (byte-equal to the unpatched one):
`mise exec -- uv run python work/2026-12/2900_sound-triggers/cue_census.py --corpus $STUNT_DATA_ROOT/corpus --planes $STUNT_DATA_ROOT/builds/patched/RES/PLANES.RES`.
`.FLM`, `.TKE` and `.SET` files are each deduplicated by SHA-256; films are walked with `flm_walk`.
The raw output is [`census.txt`](census.txt).

**Result.**

- **Films:** 407 distinct `.FLM`, 406 parsed (`SR71FLM.FLM` is cut short), 20,945 cues in 400.
  3,074 cues in 188 films have flag bits 0 and 1 both set, none with only one of them, and every one is on one of the five (flags, id) rows.
- **Rows** (cues / films): engine `0x8F` 2,444 / 165, gun start 177 / 31, gun stop 191 / 35, missile 257 / 24, explosion 5 / 5.
- **Engine ids:** of 55 cockpit scripts the last word is `0xC302` in 11, `0xC303` 7, `0xC304` 4, `0xC305` 3, `0xC306` 27, `0xC307` 3.
  Where slot 0 holds a plane model at the cue, the cue's id is that plane's word in 415 of 423; the other 2,021 engine cues have slot 0 never drawn (1,649) or holding another shape (372).
  `FLIP.FLM` alone holds 1,505 engine cues.
  All 5 engine cues with slot 0 at `0x7F08` are `0xC307`.
- **Gun:** after 177 gun starts the next channel-1 cue is the `0x1F` Silence in 146, another gun start in 7, another cue in 24.
- **Raw takes:** 14 distinct `.TKE`, 93 cues, 48 with the two bits set, all on the rows (engine 37, gun start 5, gun stop 6); engine ids agree in 35 of 35 testable.
- **Ticks:** the share of cues whose slice also holds a `create` is 95.6% for the flagged cues, 92.6% for unflagged stock effects and 96.5% for user-bank cues, against 40.8% of all slices, so it does not separate the flight's cues from the others.
- **Sets:** 128 distinct, 60 with `play` actions, 419 over 90 ids; flag bits 0 and 1 are clear in all 419; the switch byte is 0 in 280, 1 (tape only) in 57, 2 (pilot only) in 82.
  In 24 pairs of a film and a set of the same name (both with something to compare), 176 of 387 unflagged cues equal the (id, flags) of an action of that set that records; `CTRY` 4 of 4.
  An equal pair does not show the cue came from that rule.

**Verdict.**
Adopted: the corpus agrees with the code on the five rows' flags and, where testable, on the engine id (8 disagreements unexplained).

**Lives in.**
[`sound-triggers.md`](../../../research/formats/audio/sound-triggers.md).
