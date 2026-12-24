# Journal: the hidden contest sets

## 2026-12-05: the contest scenes in SCENES.RES

**Question**: where the 32 Stunt Pilot of the Year contest sets live, given the handbook's "the contest sets use different files that you do not have access to" (printed handbook p.82, as quoted in [#1799](https://github.com/neilsh/stunt-reel/issues/1799)).

**Method**: on commit `1eb1fa1`, with `corpus-stuntisl` fetched by `mise run cloud-assets -- fetch corpus-stuntisl corpus-patches`.
A Python scan read every file under `corpus/stuntisl/` outside `SETS\` for the first 20 bytes of each of the 36 `SETS\*.SET` titles, and for a 20-character printable run whose byte `0x52` is 8 (`then_slot_count`).
`corpus/stuntisl/NEV_001/STUNT.EXE` was unpacked with `python python/scripts/unlzexe.py` to `build/re/stunt.img` (248,460 bytes) and scanned the same way, and `strings` was searched for `scene`, `contest` and `.res`.
`SCENES.RES` was split at its offset table and each region compared with the replicas; `test_corpus_contest_scenes_are_the_replicas` in `crates/stunt-core/tests/it/set_codec_test.rs` repeats the check through `res_regions` and `SetFile::from_bytes` (`STUNT_CORPUS=<data root>/corpus cargo test -p stunt-core --test it contest_scenes -- --ignored`).

**Result**:

Only `RES/SCENES.RES` (99,063 bytes, `res_index` `0x90`, `item_count` 33) holds replica titles; the signature scan's one other hit, at `0x7C71` of `RES/COMMNSND.SMP`, is sample data, and the unpacked `STUNT.EXE` has none.
Its region 0 is 4 bytes (`1a 00 de 00`), not a name table; regions 1–32 are the 32 contest scenes and no region follows.
Each scene is:

| Bytes | Content |
|---|---|
| 1 | A byte 0–3: 0 in 7 scenes, 1 in 7, 2 in 7, 3 in 11 |
| to the first `00 00` | NUL-separated text: `Scene N: <title>`, then the briefing in lines of at most 41 bytes |
| next | A `.SET`, byte-identical to one `SETS\` replica |
| last | `0xFF` |

All 32 sets parse with `SetFile::from_bytes` and write back unchanged, and each equals a replica; the four replicas with no scene are `CTRY`, `LAND`, `PLANES` and `TOD`.
Scene order runs `TAKEOFF`, `LNDBRDGE`, `BARNSTRM`, `ALCATRAZ`, `BLNCTCH`, `CASTLE`, `BURGER`, `FORMATN`, `MIDAIR`, `METEOR`, `STOPJEEP`, `DUCK`, `LANDBLD`, `SAVEUN`, `HIGHWAY`, `TRAINTNL`, `STOPARMR`, `AQUEDUCT`, `BILLBRD`, `JENNYFB`, `GOALPOST`, `TOWERBLL`, `TRAIN`, `UN`, `JUNGLE`, `BALLOON`, `STALL`, `OBSTACLE`, `FASTBRDG`, `CITYRDAR`, `PULLOUT`, `FASTTURN`.
The unpacked `STUNT.EXE` names `res\*.res` (`0x17715`) and `Scene #` (`0x151C2`) but no `SCENES` name string was found.

**Ruled out**: contest sets that differ from their replicas: every scene's set matches one byte for byte.
Contest sets in `STUNT.EXE` or another install file: no other title or signature hit is a set (the one `COMMNSND.SMP` hit is sample data).

**Open**: what the leading byte means (a difficulty or a prize tier would fit four values); no `STUNT.EXE` reader of it was traced.
