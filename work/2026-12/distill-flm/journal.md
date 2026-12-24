# Journal: distilling `flm.md`

The old slice-header reading and the answered backlog rows of [`flm.md`](../../../research/formats/flm.md) as of commit `ced1435`, moved here verbatim when the note was distilled.
Only relative link paths changed; a section number in the moved text names the note as it stood at `ced1435` (`git show ced1435:research/formats/flm.md`).
This clone's history of the note starts at `e913b07` (2026-12-16), so an entry whose text carries no date of its own is dated 2026-12-16, the earliest the note can be shown to hold it.

## 2026-12-16: the community tools' slice-header reading

From § 2.1 as it stood at `ced1435`:

> Historically, community source code (`sifilm.cpp`, `flm_extract.py`) parsed slice headers as `inctime: u8` followed by `declared_len: u16`, observing with confusion that `declared_len` was mysteriously an exact multiple of 256 in ~99% of all slices.
>
> Rigorous byte-level disassembly and cross-corpus mathematical analysis across **15,544 authentic slices** (verified with 100.000% bit-exact fidelity across 50 corpus films) established the true physical layout:

and from its list *Why the Back-Pointer Exists*:

> - **Resolution of Historical Anomaly:** Because $98.5\%$ of slices are $< 256$ bytes in length, `prev_slice_len_hi` is $0$.
>   When previous tools read Byte 0 (`prev_slice_len_lo`) and then read a 16-bit word at Bytes 1..2 (`prev_slice_len_hi | (tick_duration << 8)`), the word naturally evaluated to `tick_duration * 256`!

**Lives in** [`flm.md` § 2.1](../../../research/formats/flm.md#21-the-3-byte-slice-header) and its Ruled out.

## 2026-11-09: Q-FLM-08, raw rotation handedness, answered

From § 4 as it stood at `ced1435`; the reading is the [2026-11-09 entry](../../2026-11/274_actor-matrix-axes/journal.md#2026-11-09-the-actor-matrix-builder-0x04e5-read-statically) of `274_actor-matrix-axes`:

| ID | Topic / Investigation Area | Current Evidence & Finding | Evidentiary Tier | Recommended Handling in Engine |
| :--- | :--- | :--- | :---: | :--- |
| **Q-FLM-08** | Raw rotation handedness | Resolved: `PLAYONE.EXE`'s actor and camera matrix builder `0824:04E5` composes the slot words as $R_y(-w_2) R_x(w_1) R_z(w_0)$ on column vectors, and `quat_from_euler(w2, -w1, w0)` is that same rotation (up to its 12-bit angle lookup and Q15 rounding), so the pitch negation compensates `quat_from_euler`'s sign and is not a handedness difference ([`coordinates-and-units.md` § 3.4](../../../research/formats/concepts/coordinates-and-units.md#34-rotation-conventions--unit-quaternions-seam-2)). | `[Established]` | Keep the pitch negation and the `q_z180` map; `test_dos_rotation_matches_playone_actor_matrix_builder` pins the builder. |

**Lives in** [`flm.md` § 3.4](../../../research/formats/flm.md#34-coordinate-angle--rotation-order-conversion-i1).

## 2026-11-29: Q-FLM-01 and Q-FLM-04, the class-3 bytes and slot 56, lie after the epilogue

From § 4 as it stood at `ced1435`; the evidence is the [2026-11-29 entry](../../2026-11/1276_adversarial-unparseable/journal.md#2026-11-29-five-films-are-padded-after-their-epilogue-and-sr71flm-is-truncated) of `1276_adversarial-unparseable`:

| ID | Topic / Investigation Area | Current Evidence & Finding | Evidentiary Tier | Recommended Handling in Engine |
| :--- | :--- | :--- | :---: | :--- |
| **Q-FLM-01** | Opcode Class `0xF0` | Resolved for the corpus: `CORSAIR.FLM`'s `0xF0` (`0x42DF`), like `JASON.FLM`'s `0xCC` and `PITTS.FLM`'s `0xFD`, lies in filler after the film's `0xFF` epilogue (§ 2.3), which `flm_walk` and `FlmPlayer` do not read, and no corpus film uses one inside a slice (`flm_walk`, which rejects any class-3 tag but `0xFF`, rejects only the truncated `SR71FLM.FLM`, § 2.3); `PLAYONE.EXE`'s class-3 dispatch is not read. | `[Bounded Observation]` | Stop at the epilogue (§ 2.2); `flm_walk` defines no class-3 opcode other than `0xFF`. |
| **Q-FLM-04** | Interpolation on Non-Existent Slots | `CORSAIR.FLM`'s case (slot 56, `0x78` at `0x42DE`) is filler after its epilogue (§ 2.3), as are the uncreated slots `FilmParser` reports in `JASON.FLM` and `PITTS.FLM`; the rest of the corpus was not checked for a case inside a film. | `[Bounded Observation]` | Engine ignores update or creates stub slot without throwing fatal error. |

**Lives in** [`flm.md` § 2.3](../../../research/formats/flm.md#23-padded-and-truncated-corpus-films), its Ruled out, and § 4, which keeps the unread class-3 dispatch and the unchecked rest of the corpus open.

## 2026-12-11: Q-FLM-02, the `sound` cue's `arg1` bits, answered

From § 4 as it stood at `ced1435`; the reading is the [2026-12-11 entry](../../2026-12/2247_web-player-sound/journal.md#2026-12-11-the-0x9c-handler-the-cues-start-and-the-mixer) of `2247_web-player-sound`:

| ID | Topic / Investigation Area | Current Evidence & Finding | Evidentiary Tier | Recommended Handling in Engine |
| :--- | :--- | :--- | :---: | :--- |
| **Q-FLM-02** | `arg1` bits | Resolved: `0x80` loop, `0x10` channel, `0x0C` volume, no pan (§ 3.6). | `[Established]` | Applied. |

**Lives in** [`flm.md` § 3.6](../../../research/formats/flm.md#36-audio-cue-event-dispatch).

## 2026-12-16: Q-FLM-03, Q-FLM-05, Q-FLM-07, Q-FLM-09 and Q-FLM-10 answered

From § 4 as it stood at `ced1435`; the rows carry no date of their own, and Q-FLM-09's evidence is [`palette-fade.md`](../../../research/playone-exe/palette-fade.md):

| ID | Topic / Investigation Area | Current Evidence & Finding | Evidentiary Tier | Recommended Handling in Engine |
| :--- | :--- | :--- | :---: | :--- |
| **Q-FLM-03** | `before` Opcode Delta Table | Confirmed across 7,933 occurrences (27-film sample) to mirror prior variable states for reverse playback in the Editing Room: 7,931 (99.97%) are immediately followed by a `var_set` of the same index, and 98.46% carry the slot's previously known value. | `[Established]` | Ignored during forward playback; essential for backward scrubbing. |
| **Q-FLM-05** | Slerp Antipodal Quaternions | When $\mathbf{q}_t \cdot \mathbf{q}_{t+1} < 0.0$, slerp traverses the long path on $S^3$. | `[Established]` | Negate target quaternion prior to spherical interpolation. |
| **Q-FLM-07** | Kaitai encodability | `interp` widths depend on slot flags mutated by `create`, with 2,278,626 intra-slice dependencies and 109,185 slot flag changes across the 561 films that walked before #1303; the state cannot cross a Kaitai `repeat`. | `[Established]` | [`flm_slice.ksy`](../../../research/formats/flm_slice.ksy) plus `stunt_reel.flm_walk` masks; `SR71FLM.FLM`, truncated on disk (§ 2.3), is the one film pinned as a corpus anomaly. |
| **Q-FLM-09** | End-of-film palette fade | Resolved: the fade is authored. `CTRY.FLM` ramps film variable 14 (palette brightness) from 32768 to 0 with `var_set` keys between ticks 993 and 1333, and `PLAYONE.EXE` interpolates it per frame into the palette for entries 0–239; cursor and button-bar entries 240–255 are never rebuilt. Predicted brightness matches the measured fade level to 0.006 mean absolute error. See [`research/playone-exe/palette-fade.md`](../../../research/playone-exe/palette-fade.md). | `[Established]` | Applied: `TrajectoryRecord.palette` carries vars 13–15 and the renderer rebuilds its palette from them each frame (`PaletteControls::film_palette`). |
| **Q-FLM-10** | Film opcodes versus Editing Room handbook | "Prop slots 1 through 8 are slots that record film" and "8 possible camera shots: one from the stunt aircraft (prop slot 1), one from the spotter plane (prop slot 2), and six from other positions ... (prop slots 3 through 8)" (*handbook* pp.62, 78), which matches `view_obj` `0x90`–`0x97` = `c & 0x0F` (0–7) from bytes alone and names what slots 1 and 2 are, which the bytes cannot. | `[Supported Inference]` | `view_obj` selects the active recording slot. The "16 flags, 16 slots" reading does not follow: the handbook's flags are -128 to 127, a signed byte, while film variables are 16-bit, so mapping flags onto `nextvar[0..15]` stays `[Hypothesis]`. |

**Lives in** [`flm.md`](../../../research/formats/flm.md): Q-FLM-03 in § 3.3, Q-FLM-05 and Q-FLM-07 in § 3.4 and § 2, Q-FLM-09 in § 3.3, Q-FLM-10 in § 3.5.
