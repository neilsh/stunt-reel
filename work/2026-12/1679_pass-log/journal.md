# Journal: which slot pass draws the rotor's arm (#1679)

## 2026-12-03: each call writes the bank once and copies its own page

- **Question**: stage 1 of #1679's plan: how many bank writes fall between two `A000` copies, and does a copy show the page composed in the same call or the call before (ADR 0057's question)?
- **Method**: `main` at `db9feda`.
  Static: `mise run re-tool -- disasm 0x738C 0x7420` and `mise run re-tool -- xref 0x22CA` on the unpatched image.
  Live: [`bank-copy-location.toml`](../../../tools/dosbox-x/plans/bank-copy-location.toml) on `LOCATION.FLM` with the reference capture's own `LOCATION.ALL` (`captures/vault-location/archives/`), Patch #3, DOSBox-X 2026.10.01 built from source in a cloud session, ticks 820..1010, once at the plan's 8,000 cycles and once with `cycles = 45000` added to `[run]` (a scratch copy, not committed).
  The pairing only estimates the six sites on Patch #3, so the plan names each by `patched_at`, found by the instructions around it (`mov bx,420Eh; cmp word [bx+2],0` at `0x4B47`, the swap `1e 8b16521c a1501c` at `0x65B2`).
  [`calls.py`](calls.py) groups each run's hits into calls and checks the order against the captured words, not the order the hits arrived in.
- **Result**:
  - *Static.* `0x738C` exchanges the page words `DS:0x22CA` and `0x22CC`, then compares the page that was `0x22CA` with the one that was `0x22CC` (on screen) and copies the differing runs of the former to `A000`; the drawing routines `xref` lists address the page through `[22CAh]`.
    So the copy shows the page the same call drew, and after it `0x22CC` names the page on screen.
    `0x7417` sets `DS:0x227E` to `0xFF`; its only clear is `0x44AF`, in a far routine (`retf` at `0x44B4`); the byte was not used here.
  - *Live.* Every call ran in one order: film step (`0x4A07`), slot words (`0x4A1A`), bank writer's `ret` (`0x1DD4`), `0x4A4F`, copy entry, copy end, with no other transition (8,000 cycles: 61 whole calls, ticks 862..1005; 45,000: 355, ticks 857..1009).
    Each bank write saw its own call's slot clock, and each copy exchanged the page words (61 of 61, 355 of 355).
    The `0x4A05` branch, a copy without a film step, never ran: `0x4A4F` was hit once more than `0x4A07` in each run, the extra hit being the call armed in mid-flight.
    The ticks word was 2 or 3 at 8,000 cycles and 0 (202) or 1 (153) at 45,000, where word `0x12` was 0 on every 0-ticks call and on 1 of the 153 1-tick calls.
  - So between two copies there is exactly one bank write, and the picture on screen is the last finished copy's, drawn with that call's word `0x12`.
    A harness read between a call's bank write and its copy logs that call's words over the previous call's picture; a read after the copy logs the picture's own.
    The rows do not record which, nor how many calls ran between two reads, and these runs cannot say for the capture: each stop slows the guest, so the calls fall at other ticks than the recording's (2.3 calls a tick at 45,000 cycles here).
- **Verdict**: stage 1 settles the order within a call; which call's picture a captured page shows still needs a record of the calls on the capture's own timing (stage 2) or a label from the page's pixels.
- **Lives in**: [`angle-bank.md`](../../../research/playone-exe/angle-bank.md) § 4.1 and Open question 3, [`page-timing.md`](../../../research/playone-exe/page-timing.md) § 3.
