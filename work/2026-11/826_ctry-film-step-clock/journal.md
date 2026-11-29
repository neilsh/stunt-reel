# Journal: date CTRY's padded-archive viewpoint pages by the film step's clock

## 2026-11-28: the slot words put the two arms a tick apart on all 23 viewpoint pages and on no other

- **Question**: dated by the slot words the capture harness now logs (ADR 0057: the page shows the state at `slot_clock - slot_ticks`), are the own and padded captures' scenes a tick apart on CTRY's 23 viewpoint pages, the 6 undecided and 3 near-flat ones of the [2026-11-24 fit](../826_ctry-padded-viewpoint/journal.md#2026-11-24-on-12-viewpoint-pages-the-two-arms-scenes-are-one-tick-apart) included, and how far does each page's scene sit from its tag?
- **Method**: two fresh unpatched captures at `c3f8edb1`, as on 2026-11-24 but with the slot words: `mise run capture-ref -- --film corpus/stuntisl/VAULT/CTRY.FLM --game-root <data root>/builds/unpatched --archive <own | padded> --out <data root>/scratch/826/cap/<own | padding>-2`, the archives #1057 rebuilt (`all_sha256` `cb0e26a8…` own, `aaa1cbd2…` padded, sound stubbed by the harness).
  [`slot_dates.py`](slot_dates.py) checks each recapture against the 2026-11-24 capture of its arm (rows 0..184), takes each page's state tick `slot_clock - slot_ticks`, and puts the arms' difference `d = padding - own` beside the 2026-11-24 shift ([`page-offsets.csv`](../826_ctry-padded-viewpoint/page-offsets.csv)); output [`slot-dates.csv`](slot-dates.csv), printed in [`slot-dates.txt`](slot-dates.txt).
  `d = +1` means the padded page shows the state a tick later, the sign of the 2026-11-24 shift.
- **Result**:
  - The recaptures have the same tags as the 2026-11-24 captures and equal pages at all of them: own 121 of 121, padded 122 of 122.
  - Tag minus state tick: own 0 on 13 pages, 1 on 107, 2 on 1; padded 0 on 16, 1 on 105, 2 on 1.
  - At the 111 shared tags: `d = 0` on all 59 tags whose pages are equal outside the HUD clock (42 of them identical in rows 0..184) and on all 29 other differing pages (28 at the propeller, and 837); `d = ±1` on all 23 viewpoint pages (+1 on 13, -1 on 10), and never 2.
  - On the 15 viewpoint pages whose shift the 2026-11-24 fit decided, `d` equals that shift on all 15: the 12 peaked (+1 on 7, -1 on 5) and the 3 near-flat (1145 and 1212 +1, 1189 -1).
  - The 6 undecided: `d` equals the fit's best shift on 4 (67, 507 and 980 -1; 991 +1) and differs on 2 (804: best 0, `d = +1`; 1167: best -2, `d = +1`); the 2 unscored: 1267 +1, 1311 -1.
  - On each viewpoint pair one arm's state is its tag's `t - 1` and the other's is one tick off it (own off on 10, padded off on 13); 15 of the 23 have an equal HUD clock in the 2026-11-24 captures (`page-offsets.csv`; the recaptures' HUD rows were not compared, `slot_dates.py` comparing rows 0..184).
- **Verdict**: control.
  The page's state tick by its slot words separates CTRY's pages exactly: every viewpoint pair is one tick apart and every other shared tag is zero apart, so the viewpoint differences fall where the tick the scene was composed at differs (the next entry leaves a residual on 804 and 1167).
  Under the tag pairing `t - 1`, one page of each of the 23 viewpoint pairs, and 14 own and 17 padded pages in all, is paired a tick off its state.
- **Lives in**: [`film-load.md`](../../../research/playone-exe/film-load.md) § 5; [`capture-dosbox-automation.md`](../../../research/playone-exe/capture-dosbox-automation.md) open question 15.

## 2026-11-28: paired by their slot words, the two arms' curves agree at shift 0

- **Question**: scored with ADR 0057's `render_tick` (the pairing parity uses today), does each viewpoint page peak at offset 0, and do the two arms' agreement curves now fit shift 0?
- **Method**: one render of `main` at `c3f8edb1` (`mise run parity -- --films ctry`, crates tree `58942c37`, RTX 4070 Laptop GPU, CTRY ssim 0.9477 on its reference), relabelled with `parity_probe.py retime --ours build/parity/ours/ctry_current --reference <capture> --by N --allow-missing` for N in -3..+2 per arm, which moves each page's `render_tick`, and scored with `stuntreel parity --reference <capture> --waive-archive-conflict`.
  Offset N compares a page with the state at `slot_clock - slot_ticks + N`.
  [`slot_offsets.py`](slot_offsets.py) fits the curve shift as `page_offsets.py` did (k in -2..+2, decided at a 3× ratio); output [`slot-offsets.csv`](slot-offsets.csv), printed in [`slot-offsets.txt`](slot-offsets.txt).
- **Result**:
  - Film mean SSIM by offset, own / padded: -3 0.907 / 0.907, -2 0.918 / 0.919, -1 0.936 / 0.936, 0 0.950 / 0.950, +1 0.935 / 0.935, +2 0.919 / 0.920.
  - The 29 other differing pages: shift 0 decided on all 29.
  - The 21 scored viewpoint pages: shift 0 decided on 10 (265, 320, 551, 815, 903, 914, 958, 969, 1014, 1047) and best but undecided on 7 (67, 287, 309, 980, 991, 1189, 1212); undecided at another shift on 4 (507 +1, 804 -1, 1145 -1, 1167 -2); no page decides a shift other than 0.
    Of the 12 peaked pages decided at one tick on 2026-11-24, 10 now decide 0 and 2 (287, 309) are best at 0, undecided.
  - Best offset per page and arm: 36 of the 42 viewpoint page-arms at 0 (3 at -1, 2 at +1, 1 at +2: 507 own -1, 980 padded +1, 1145 padded -1, 1189 own -1, 1212 own +2 and padded +1).
  - 804 peaks at 0 in both arms and the arms part at +1 and +2 only (own 0.9494, 0.8458; padded 0.8676, 0.7552), where the curves fall steeply; 1167 peaks at 0 in both arms, the padded curve about 27 thousandths above the own one at every offset.
- **Verdict**: control.
  The curves the 2026-11-24 fit found a tick apart line up once each arm is paired by its own slot words, on every page it decides; on the near-flat pages (1145, 1189, 1212) the score still cannot decide one tick, which the slot words do instead.
  804 and 1167 keep a residual the tick does not account for: 804's arms part by 82 and 91 thousandths at +1 and +2, and 1167's padded curve sits above the own one, where the waived archive conflict would lower it.
- **Lives in**: [`film-load.md`](../../../research/playone-exe/film-load.md) § 5.

## 2026-11-28: the slot pass's clock word is the film step's reading on every drawn frame

- **Question**: the capture's `slot_clock` is `DS:0x489A`, which the slot pass stores from its own reading of the clock (`0x1370`); is that the film step's reading (`0x3A88`), the one that sets the slots' fraction `0x22E0`, so that the slot words date a page by the film step's clock?
- **Method**: `mise run debug-x -- --plan tools/dosbox-x/plans/slot-clock.toml --film <data root>/scratch/826/stage/<own | padding>/CTRY.FLM --build unpatched --out <data root>/scratch/826/runs-slot/<own | padding>` at `c3f8edb1`, once per archive, the stages #1057 made (own `975553da…`, padded `1cf18af1…`, sound stubbed).
  The plan breaks at `0x3A88` (the clock as the film step reads it, `BX = 0x4888`) and at `0x4A1A`, after the slot pass's call (`0x489A`, `0x22DC`, the clock).
  [`live_slot.py`](live_slot.py) pairs each frame's `0x3A88` hits with its `0x4A1A` hit; printed output with each run's SHA-256 in [`live-slot.txt`](live-slot.txt).
  The runs are `<data root>/scratch/826/runs-slot/<arm>/CTRY/slot-clock-unpatched-*.jsonl` (not committed).
- **Result**:
  - Own: 398 frames, film-step ticks 50 to 1338; padded: 419 frames, 0 to 1337.
  - The film step reads `0x3A88` once on 276 (own) and 290 (padded) frames, twice on 114 and 118 and three times on 8 and 11, looping back from `0x3ACF` or `0x3B29` as it moves on a slice (the plan breaks only at `0x3A88`, so it does not tell them apart); within a frame every reading is equal.
  - `0x489A` equals the film step's reading on 398 of 398 frames and 419 of 419; the clock at `0x4A1A` is one tick later on 4 and 5 of them, a tick that fell after the slot pass's read.
  - `0x22DC` is `0x489A` less the previous frame's on 397 of 397 and 418 of 418 frame pairs, so `0x489A - 0x22DC` is the previous frame's film-step reading on every pair.
  - The ticks word is 2 to 5 (own 49, 219, 114, 16 frames), as the 2026-11-24 runs' frame gaps were; the padded run's first frame reads 0.
- **Verdict**: control.
  In these runs the slot words carry the film step's own clock: `slot_clock` is the reading that placed this frame's slots and `slot_clock - slot_ticks` the one that placed the previous frame's, so ADR 0057's pairing dates each captured page by the film step's clock of the frame that drew it.
  These are DOSBox-X's frames at 8,000 cycles; the identity rests on no timer tick falling between `0x3A88` and `0x1370`, which held on all 817 frames, while the captures run at 45,000 cycles, where that stretch takes less emulated time.
  While `DS:0x2281` is set the step calls `0x136F` itself (`0x3B6E`, `0x3BAD`, `SI = BX = 0x4888`) on a substituted clock (`0x3B48` `xchg`, `0x3B5E` `add [0x4896]`, restored at `0x3BB4`, read with `disasm 0x3AFC 0x3BC0`), rewriting `0x489A` and `0x22DC`; the ticks word's identity on every pair says that path did not run here (inference).
- **Lives in**: [`film-load.md`](../../../research/playone-exe/film-load.md) § 5.

## 2026-11-28: the frame's far, word-table and register calls read no other clock

- **Question**: do the 78 far, word-table and register call sites the 2026-11-24 descent left unread reach another reading of the clock, and can the angle bank's word `0x10`, the render step's later clock reading (`0x1DCA`), move what the viewpoint pages show?
- **Method**: static, unpatched `PLAYONE.EXE` at `c3f8edb1`.
  [`descent.py`](descent.py) (recursive descent over direct near calls and jumps, listing far, memory-indirect and register sites and every `0x4896`, `0x22DC`, `0x22E0` operand and `+0x0E` displacement) from `0x3A72`, `0x4FCD`, `0x13EA`, `0x1151`, `0x11F8` and `0x0EE9`: `mise exec -- uv run python work/2026-11/826_ctry-film-step-clock/descent.py 0x3A72,0x4FCD,0x13EA,0x1151,0x11F8,0x0EE9` ([`descent-main.txt`](descent-main.txt)).
  The word tables and far targets were resolved with `mise run re-tool -- disasm` and `xref` on each table address, and [`extended.py`](extended.py) descends again from the six roots, every resolved table entry, the 108 display-list handlers, `OP_IPG`'s subtypes at `work:0x1954` and the VM's pointer words, following far calls: `mise exec -- uv run python work/2026-11/826_ctry-film-step-clock/extended.py iter2` ([`descent-extended.txt`](descent-extended.txt)).
  Bank readers: `mise run re-tool -- xref 0x810E --code-end 0xFFFF` ([`bank-xref.txt`](bank-xref.txt)), each read placed in its handler with `vm-handler`; the view setup and the slot pass: [`view_bank.py`](view_bank.py) ([`view-bank.txt`](view-bank.txt)); operand `0x10`: `mise run sod-census -- --rot` and [`bank_operands.py`](bank_operands.py), a raw scan of the three CTRY archives (the reference's `cb58d95b…`, own `975553da…`, padded `1cf18af1…`) listing the bank word each candidate of the seven opcodes names, `OP_ANIMATE` by its third operand ([`bank-operands.txt`](bank-operands.txt)).
- **Result**:
  - The descent covers 3,900 instructions and meets 78 sites: 26 far calls, 50 through a word in memory and 2 through a register.
  - Far: 24 into segment `0x0824` (11 targets, image `0x8635` to `0xCF23`), each starting `push ds; mov <reg>,15D4h; mov ds,<reg>`, so they run with `DS` on the work segment, where `0x4896` is not the clock; 2 into `0x1DEA` (`0x1E39E`, `0x1E451`).
  - Word tables: the `DS:0x2240` block (17 words, 0 in the image, filled once by `0x47E9`'s `rep movsw` from `DS:0x10A4`, called from `0x0DF5`): `[0x2242]` `0x738C`, `[0x2244]` `0x7511` (9 sites), `[0x224C]` `0x79C3`, `[0x224E]` `0x7AE1`, `[0x2252]` `0x7B70`, `[0x2256]` `0x7B8F`, `[0x2258]` `0x7BED`, `[0x225A]` `0x741D` (4 sites); `[0x0D7A]`/`[0x0D7C]`, rewritten at run time by `0x49ED`, `0x574C`, `0x5752` and others; `[0x0552]` `0x588F`; and the static tables `[bx+0x554]`, `[bx+0x584]`, `[bx+0x9FC]` and `[bx+0xBFE]`; 15 calls through an object's words (`[0x0D40]`, `[0x0D44]`, `[si+8]`) were not resolved.
  - Register: `0x140F` `call ax` runs the deferred-call queue at `0x2368`, whose one writer `0x144A` has no caller found; `0x1447` `jmp ax` goes through `[si+0x30]`, which only the film-start fill writes (to 0).
  - The extended descent covers 15,786 instructions (7,226 in segment 0, 7,893 in `0x0824`, 620 in `0x1DEA`, 47 in `0x20F6`) and finds no other read of the clock: `DS:0x4896` directly only at `0x3B37` and `0x4A38`, `0x22E0` only at `0x1381`, `0x3E76` and `0x3F03..0x3F0D`, `0x22DC` only written; `0x489A` has no direct operand (it is `[si+0x12]`); its new `+0x0E` reads in segment 0 load their base from a list, a scene-tree link on `SS`, an `ES` override or a temporary record, none from `0x4888`, and those in `0x0824` run with `DS = 0x15D4`.
  - The `[bp + 0x0E]` reads reached (`0824:245F..2582`, `0824:30CF..31BC`, `1DEA:06C6`) address `SS`: `bp` indexes vertex records beside `[bp+2]`, `[bp+4]` and `[bp+10h]`, or a stack frame (`1DEA`, after `mov bp,sp`).
  - Not resolved: the `[0x0D40]` object calls, the queue's handlers, `jmp ax` at `0x7739` and `0x7EE6`, `jmp bx` at `0x766F`, `call far [0x221C]` (the XMS driver), and the seven `call ax` sites in segment `0x0824` (`0824:0F23`, `0F3B`, `0F64`, `0F69`, `150F`, `242F`, `2970`); in `0x0824` `descent-extended.txt` lists 126 register sites, 119 of them the `jmp ax` dispatch, covered by rooting all 108 handlers, and 13 memory sites, calls through `[0x807E]`, `[0x8080]`, `[0x8082]` and `[bx+0x1954]` whose targets (`0x3994`, `0x3943`, `0x4794`, `0x1AB1`, `0x1AFA`, the `0x1954` subtypes) `extended.py iter2` roots.
  - `xref 0x810E` finds seven reads of `[reg - 0x7EF2]` (`work:0x810E + operand`), each in a display-list handler: `OP_BVLT` (`0x9C0F`), `OP_BVGT` (`0x9C29`), `OP_ROTZ` (`0xA80B`), `OP_ROTX` (`0xA8F7`), `OP_ROTY` (`0xA90B`), `OP_SCALEIT` (`0xA941`, in the handler at `0xA93D`; first operand) and `OP_ANIMATE` (`0xAA13`, third).
    `--rot` over the corpus finds only operands `0x14`, `0x18` and `0x1A`; in each of the three CTRY archives the raw scan finds no candidate naming word `0x10`: `BVGT 0x12` (1), `ROTZ 0x14` (1) and `OP_ANIMATE` on `0x12` (4) and `0x16` (1), counted at every byte offset, so a superset of the real instances.
  - The view setup `0x11FC` (227 instructions, far calls only to `0824:04E5` and `0824:0681`), `0x1151` and `0x11F8`, and the slot pass `0x13EA` following far calls (5,055 instructions) reach no bank read (`view-bank.txt`); the camera object's position and angles are written by the interpolation `0x3E6A..0x3F13` from `0x22E0`.
- **Verdict**: control (static reading).
  Over the code these descents reach, the slots and the camera are placed from the film step's reading alone, and no bank-reading candidate in CTRY names word `0x10`, so the angle bank's later reading does not move the viewpoint pages; a clock read through the unresolved object, queue and register calls is not excluded.
- **Lives in**: [`film-load.md`](../../../research/playone-exe/film-load.md) § 5; [`angle-bank.md`](../../../research/playone-exe/angle-bank.md) § 5.
