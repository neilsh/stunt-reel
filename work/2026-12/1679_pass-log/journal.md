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

## 2026-12-03: forced-arm labels name the arm on most observable pages

- **Question**: Neil chose the label route over a stage 2 hook (decision card, 2026-12-03): relabel the 9 `TRAINTNL` and 8 `INTRO` pages #1679 lists, whose labels were an SSIM proxy, label `LOCATION`'s pinned pages, key the table to the capture, and say what drawing the labelled arm would score.
- **Method**: `main` at `aea6cb7`, canonical lavapipe (`llvmpipe (LLVM 20.1.2, 256 bits)`) in a cloud session, `--software-only`.
  A temporary switch `DBG_ROTOR_ARM` in `Vm::bvgt` takes `BVGT`'s branch on operand `0x12` at 1 (line arm) and never at 2 (solid), saved as [`switches/DBG_ROTOR_ARM.diff`](switches/DBG_ROTOR_ARM.diff); `mise run parity -- --films location,traintnl,intro --software-only` without it and at 1 and 2, each store then scored with `--reuse`.
  [`label_arms.py`](label_arms.py) labels each pinned page from its capture and the two forced renders at its paired render tick: a per-pixel count of the differing pixels the capture shows in each render's index, and a template check on the grown box, the label kept where the two do not disagree (its docstring has the thresholds).
  #1167's count read the rotor's two blade indices; the per-pixel count is used here because the propellers' blades take other indices.
  The tables, [`labels-location.csv`](labels-location.csv), [`labels-traintnl.csv`](labels-traintnl.csv) and [`labels-intro.csv`](labels-intro.csv), carry each capture's pinned `sha256` (`11d14308…`, `c805ec79…`, `afd88f97…`) and its archive's `all_sha256`, so a recapture shows them stale.
  [`label_gain.py`](label_gain.py) sets each labelled scored page to its labelled arm's per-page SSIM.
- **Result**:
  - *Labels.* `LOCATION` 745 pinned pages: 88 solid, 76 line, 8 unclear, 573 unobservable (under 10 pixels differ between the forced renders); `TRAINTNL` 112: 7 solid, 27 line, 1 unclear, 77 unobservable; `INTRO` 347: 64 solid, 65 line, 17 unclear, 201 unobservable.
    Where both tests decide they agree on every page; every unclear page is one the count leaves unclear.
  - *Against #1167.* On the 145 `LOCATION` pinned pages both tables label, they agree on 140; 232, 243, 320, 1266 and 7580 differ (#1167 tried four render ticks around the pairing, this table only the paired one).
  - *The listed pages.* All 17 confirm the proxy: `TRAINTNL` 628, 650, 661, 705, 1156 and 1233 solid, 683, 694 and 716 line; `INTRO` 1321, 3092, 3114, 3125, 3136, 3158, 3169 and 3334 line, the labelled arm taking 92 to 539 of the differing pixels and the other at most 47.
  - *Against today's render.* Our render draws the other arm on 32 of `LOCATION`'s 164 labelled pages (28 it draws solid that show line), on all 27 line pages of `TRAINTNL` and all 65 of `INTRO`, where it draws solid throughout.
  - *What the labels would score* (`mean_ssim_scored`, per-page SSIM of the forced renders): `LOCATION` 0.9511626 to 0.9527075 (+0.0015449; 31 pages up, 7580 down by 0.0108, the largest gain +0.0787); on every labelled page `TRAINTNL` +0.0008277 and `INTRO` +0.0016768, none falling by 0.005; on the 17 listed pages alone `TRAINTNL` +0.0001828 and `INTRO` +0.0004920.
  - Pictures, capture then forced solid then forced line: `LOCATION` 1178 (line), 7580, `TRAINTNL` 683 and `INTRO` 3092, in the project's files (`1679-arm-labels/`), not committed.
- **Verdict**: the label route is recorded; the render does not take the labels yet.
  Drawing a page's labelled arm needs the table carried into the capture or the render's inputs and a repin, the separate step #1679's plan names.
- **Lives in**: [`angle-bank.md`](../../../research/playone-exe/angle-bank.md) § 4.1.
