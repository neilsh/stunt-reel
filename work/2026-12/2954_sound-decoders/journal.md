# Journal

## 2026-12-22: the op-5 gap count runs on across blocks

**Question.** Whether a new block starts a new gap descriptor (op 5), which the decoder needs.

**Method.** At `main` `2c27448`: `mise run re-tool -- disasm --image corpus/stuntisl/PLAYONE.EXE 0x1EE27 0x1F1E6` and `disasm ... 0x1F1E6 0x1F440` and `disasm ... 0x1E6A0 0x1E6B8`, the image under the data root.

**Result.**

- `0x1F2A6` increments the count at `cs:[bp+0x0F]` after each play and reads the next descriptor only when it wraps to 0.
- The block setup, `0x1EFB4..0x1EFF1`, does not write the count; in these ranges it is written at `0x1E6B1` (`0xFF`, at a cue's start), `0x1F2E0` (from a descriptor) and `0x1F3B5` (`0xFF`, after a last block when the sound loops or a queued one follows).
- So a descriptor still covering plays when its block ends covers the next op-5 block's first plays, and that block reads no descriptor until the count runs out.

**Verdict.** Adopted in the decoder; `[Established]` by static reading, with no chunk that holds op 5.

**Lives in:** [`sound-chunk.md` § 3.3](../../../research/formats/audio/sound-chunk.md#33-type-1-companded-blocks), [`sound.rs`](../../../crates/stunt-core/src/sound.rs).

## 2026-12-22: the decoder against the corpus

**Question.** Whether the Rust decoder gives what the #2898 walk gives.

**Method.** A throwaway script took each distinct type-1 and type-4 chunk (by id and bytes) from the `.ALL` files under the data root's `corpus/`, decoded type 1 with `decode` from [`walk_chunks.py`](../2898_sound-chunk-types/walk_chunks.py), and a throwaway binary decoded the same chunks with `stunt_core::sound::decode_sample`.
The archives were those of `mise run cloud-assets -- fetch corpus-community-films-all corpus-stisldem corpus-stuntisl`, with `corpus-patched-retail` for the type-2 items: 275 `.ALL` files, one of which (`BRIEFING.ALL`) does not read.

**Result** ([`corpus-check.txt`](corpus-check.txt)).

- 244 type-1 chunks (57 distinct): every one decodes to the walk's bytes and to the sample count of the patched build's type-2 item of its id.
- 31 type-4 chunks: 21 stubs give no sample; the ten with intervals give 21,366 samples (`0xC319`), 3,759 (`0xC31B`), 1,149 (`0xC31C`) and 1,538 (`0xC31D`), the durations of [`sound-chunk.md`](../../../research/formats/audio/sound-chunk.md) § 3.4 at 13,889 Hz.
- Not checked: the 40 type-1 items of the unpatched `RES\`, whose build no fetched archive holds.

**Verdict.** The issue's "Done when" holds for the corpus archives.

**Lives in:** [`sound.rs`](../../../crates/stunt-core/src/sound.rs), [`sound-chunk.md` § 3.3](../../../research/formats/audio/sound-chunk.md#33-type-1-companded-blocks).
