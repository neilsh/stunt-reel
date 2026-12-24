# Journal: MAKEONE archive builds that never finish

## 2026-12-10: custom shape ids crash MAKEONE, and a film with no end marker never ends

- **Question**: why did `make-all` (the batch survey's `archive` stage) run to its timeout on `ufoact2-briefing`, `ufoact2-part01d`, `twars2-t` and `twars2-u` in a cloud session, and on `flmonly-mammoth`, `flmonly-mammoth2`, `flmonly-sr71flm`, `flmonly-warghost` and `return-return` on Legion?
  The cloud run had fetched `corpus-community-films` (`.FLM` files only); Legion's reports are from the Legion capture thread, not re-measured here.
- **Method**: at `9e828d8` in a cloud session (dosbox-automation 0.85.1, the Patch #3 build from `mise run game-builds`), with `corpus-community-films`, then `corpus-community-films-all`, fetched.
  [`makeone_run.py`](makeone_run.py) runs `makeone.make_all` once with a chosen `[cpu]` core and cycles; while a run waited, the guest screen was saved with `timeout_evidence.save` and `GET /api/v1/cpu/state` read, through the run's own port and token.
  [`restock.py`](restock.py) rewrote every drawn `create`'s shape id at or above `0x1000` in `TWars2/X.FLM` to the stock `0x0105` (28 of 28 ids), and a copy of `MAMMOTH.FLM` had its last byte, the end marker, set from `0x00` to `0xFF`.
  [`runs.csv`](runs.csv) lists every run.
  [`refusal_survey.py`](refusal_survey.py) then ran the new `makeone.refusal` on all 435 `.FLM` files under the data root's `corpus/` against the Patch #3 `RES`, and compared `flm_walk.created_shape_ids` with `stuntreel film-shapes`: [`refusals.csv`](refusals.csv).
- **Result**:
  - `UFOAct2/BRIEFING.FLM` (2,508 ticks, eight custom shape ids) never left the Load File requester after Enter: the screen held the requester with the film's name filled in, the CPU state read `CS:IP` values that changed between reads with `SS` 0, and the log showed `DYNX86:Can't run code in this page!`.
    A second run on the same core stopped the emulator 18 s in with `ABORT: DYNX86: illegal option in dyn_mov_seg_ev`; on the normal core it sat at the requester executing at `0000:041E`, inside the interrupt table.
  - `TWars2/X.FLM` (4 shape ids, 3 of them custom) did the same; its copy with the ids rewritten to `0x0105` built a 5,260-byte archive in 20 s.
  - `FLMOnly/SR71FLM.FLM` (truncated, [`flm.md`](../../../research/formats/flm.md) § 2.3) played and then froze: two screen grabs 30 s apart were identical, the film clock at `03:54:34`.
  - `FLMOnly/MAMMOTH.FLM` as shipped ran to the 900 s timeout and wrote no archive; the screen at the timeout showed its closing credits with the film clock at `05:12.66`.
    Its copy with the `0xFF` end marker, run beside it, built a 971,094-byte archive in 102 s.
  - `WARGHOST` and `RETURN` built here (296,183 bytes in 32 s and 1,212,617 bytes in 68 s, side by side), and three `WARGHOST` runs at once each built the same 296,183 bytes in 38 s, so their Legion timeouts were not reproduced.
  - Of the 435 films, `refusal` refuses 102 for custom shape ids, every one with a sibling `.ALL` in the corpus, and 3 as never ending (`MAMMOTH` and `MAMMOTH2`, end marker `0x00`; `SR71FLM`, which does not walk); it passes 330.
    `created_shape_ids` equals `stuntreel film-shapes` on the 434 films that walk.
  - The batch survey's `archive` stage skips a film with a sibling `.ALL` (`batch_stages.run_archive`), so a corpus fetched with `corpus-community-films-all` never sends the 102 films to `MAKEONE`; with `corpus-community-films` alone it sent each one, and every `MakeOneError` was retried on the unpatched build, doubling the wait.
- **Verdict**: adopted: `makeone.make_all` refuses such a film before it stages it (`FilmRefused`, no unpatched retry); on this commit's code `make-all` refused `BRIEFING`, `MAMMOTH` and `SR71FLM` in under a second each and still built `WARGHOST` (296,183 bytes in 32.4 s).
- **Lives in**: [`driving.md`](../../../research/makeone-exe/driving.md) § 11.
