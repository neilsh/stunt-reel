# Journal: distill `film-load.md`

Text cut from [`film-load.md`](../../../research/playone-exe/film-load.md) by [#1340](https://github.com/neilsh/stunt-reel/issues/1340), verbatim except relative link paths and, in the 2026-11-19 entry, "the conclusion below" made "the conclusion in the note".
Each entry's **From** line links the journal entries that hold its measurements.

## 2026-11-19: the probe's sweep changes nothing in CTRY.FLM

* **In `CTRY.FLM` the sweep changes nothing (`[Bounded Observation]`, DOSBox-X's debugger, unpatched build, the own and #348's padded `CTRY.ALL`, one run each, 2026-11-19).**
  A break at `0x1492`, just before `0x1463` calls the probe, saw one probed slot (`DS:0x393A`) up to tick 850 and none after; on 141 of 182 (own) and 164 of 207 (padded) consecutive hits its `+0x24..+0x2F` was the previous hit's `+0x04..+0x0F`, and every other pair was 4 or more ticks apart, a frame unhit between.
  Its `+0x1C`, `+0x1E`, `+0x20` and `+0x22` read 0, `0x033C`, 0 and 0 at every hit (own: ticks 52 to 849; padded: 5 to 850, its tick-0 hit, before any probe, reading 0 in all four): one ground leaf's plane and no box, whatever the previous frame.
  These are DOSBox-X's frames, not the captures' (hits mostly 3 ticks apart, up to 24), so they cannot be paired with the captures' pages; the conclusion in the note rests on the results being constant and on the pages' classification.

- **From**: [the probe's results held at every probed frame](../779_carried-draw-state/journal.md#2026-11-19-the-probes-results-held-at-every-probed-frame-pages-differ-at-the-propeller-and-the-viewpoint).
- **Lives in**: [`film-load.md`](../../../research/playone-exe/film-load.md) § 5.

## 2026-11-24: the slot reads and the HUD clock come from different readings

* **The slots and the HUD clock come from different readings of the clock (`[Established]` for the readings named, read statically, [#826](https://github.com/neilsh/stunt-reel/issues/826)).**
  Between the film step's call (`0x4A07`) and the HUD's read, the direct-call trace found four reads of the clock `DS:0x4896` as `[reg + 0x0E]` with the register holding `0x4888`:
  - the film step at `0x3A88`, which moves the slice and sets the fraction `0x22E0` (`0x3AE4..0x3AF7`), which the slot pass `0x136F` (`0x1381`) and the interpolation `0x3E6C` (`0x3E76`) read;
  - the slot pass at `0x1370` (`0x13EA` with `SI = 0x4888`), which stores only the ticks since its previous run (`0x22DC`, no reader by address) and the clock at `DS:0x489A` (field `+0x12`); the clock minus the ticks word is the previous slot pass's clock, and a page kept at the next frame scores best, on a film's mean, against the state at that clock ([`capture.md` § 4](../../2026-12/1504_dosbox-x-notes/capture.md#4-observed-results), `[Bounded Observation]`);
  - the angle bank's fill at `0x1DCA` (`0x1D96`, from `0x0F77` in the render step `0x0EE9`), which writes bank word `0x10` as `clock << 12` ([`angle-bank.md`](../../../research/playone-exe/angle-bank.md)), an operand no bank-reading opcode candidate names in CTRY's three archives (a raw scan, `OP_ANIMATE`'s third operand included) and that the view setup does not read over the calls resolved, so it does not move the viewpoint there (angle-bank.md § 5);
  - `0x40C5`, in `0x40AC`, which stores a clock delta through `[0x4888]` and is reached from the slot pass at `0x141F` when the deferred-call queue is not empty and byte `0x2276` is set, and from the film step at `0x3BB0`.
  The film step also reads `[0x4896]` directly at `0x3B37` on its zero-length-slice path.
  After `0x0EE9`, `0x4A38` reads the clock again and passes it to the HUD clock's draw `0x33C3`.
  The recursive descent followed direct near calls and jumps from the film step and from `0x4FCD`, `0x13EA`, `0x1151`, `0x11F8` and `0x0EE9` (3,806 instructions on 2026-11-24; 3,900 in the committed rerun, which gives the site counts below).
  It checked `0x4896` operands and `+0x0E` displacements.
  The other `+0x0E` reads it found sit beside `+0x04`, `+0x08` and `+0x0C` reads of a 32-bit position.
  It met 78 far, word-table and register calls (26, 50 and 2).
  A second descent from their resolved targets, the 108 display-list handlers and the far calls (15,786 instructions) found no other reading: the 24 far calls into segment `0x0824` set `DS` to the work segment `0x15D4` on entry, where `0x4896` is not the clock; the `[bp + 0x0E]` reads it reached (`0824:245F..2582`, `0824:30CF..31BC`, `1DEA:06C6`) address `SS`, through `bp` on vertex records or a stack frame; and the other `+0x0E` reads take their base from a list, a scene-tree link on `SS`, an `ES` override or a temporary record, not from `0x4888`.
  Not resolved, so a reader through them is not excluded: calls through an object's words (`[0x0D40]`, `[0x0D44]`, `[si+8]`), the deferred-call queue's handlers (`0x140F`), the XMS driver (`call far [0x221C]`), `jmp ax` at `0x7739` and `0x7EE6`, `jmp bx` at `0x766F`, and the seven `call ax` sites in segment `0x0824` (`0824:0F23`, `0F3B`, `0F64`, `0F69`, `150F`, `242F`, `2970`); its other 119 register sites there are the `jmp ax` dispatch, covered by rooting all 108 handlers, and its 13 memory sites call through `[0x807E]`, `[0x8080]`, `[0x8082]` and `[bx+0x1954]`, whose targets the extended descent roots.
  So a drawn frame's slots, the camera's object among them, are placed by the fraction from the film step's reading; the angle bank's word `0x10` is a later reading within the render; and the HUD shows the clock after the render, later by the timer interrupts that fell while the frame was composed.

- **From**: [the film step reads the clock before the render](../826_ctry-padded-viewpoint/journal.md#2026-11-24-the-film-step-reads-the-clock-before-the-render-and-the-hud-reads-it-after); [the frame's far, word-table and register calls read no other clock](../826_ctry-film-step-clock/journal.md#2026-11-28-the-frames-far-word-table-and-register-calls-read-no-other-clock).
- **Lives in**: [`film-load.md`](../../../research/playone-exe/film-load.md) § 5.

## 2026-11-24: the gap varies per frame, and the camera's record carried no state

* **That gap varies per frame, and the camera's eye and angles carried no state between frames (`[Bounded Observation]`, DOSBox-X's debugger, unpatched build, the own and #348's padded `CTRY.ALL`, sound stubbed, one run each, 2026-11-24).**
  The HUD's tick less the film step's was 2, 3 or 4 on 112, 212 and 72 of the own run's 396 drawn frames, and 1 to 5 on the padded run's 418 (139, 196 and 79 of them 2, 3 and 4).
  The camera's 24-byte record at `0x1251` (eye and angles) was equal in both runs at all 195 film-step ticks both drew, about half of each run's frames, and at 56 of the 201 HUD ticks both drew the two runs' film-step ticks were one apart.
  These are DOSBox-X's frames, drawn 2 to 5 ticks apart, and they do not pair with the captures' pages ([`capture-dosbox-automation.md`](../../../research/playone-exe/capture-dosbox-automation.md) § 2 has the captures' HUD 0 to 3 ticks behind the live tick).

- **From**: [HUD minus scene tick varies](../826_ctry-padded-viewpoint/journal.md#2026-11-24-hud-minus-scene-tick-varies-from-frame-to-frame-under-dosbox-x).
- **Lives in**: [`film-load.md`](../../../research/playone-exe/film-load.md) § 5.

## 2026-11-24: score curves first fit 12 of 23 viewpoint pages a tick apart

* **Score curves first fit 12 of the 23 viewpoint pages a tick apart (`[Bounded Observation]`, fresh unpatched captures of the own and the padded archive, sound stubbed, one each, which reproduce #348's 111 shared ticks and 42 identical pages and #779's 52 differing ones, 2026-11-24).**
  Each capture was scored against one render of the own archive relabelled to offsets -3 to +2 (`--waive-archive-conflict`), and the padded page's index-agreement curve matched to the own page's at shifts of -2 to +2: 28 of the 29 other differing pages fit shift 0, 12 viewpoint pages fit one tick on peaked curves (padded later on 7, earlier on 5) and 3 (1145, 1189, 1212) on near-flat ones, where a level offset from the waived archive conflict can pass for a shift; 6 were undecided and 2 unscored.
  The fits are relative; the slot words below date each page, and agree with every shift the fit decided.

- **From**: [the arms' scenes are one tick apart](../826_ctry-padded-viewpoint/journal.md#2026-11-24-on-12-viewpoint-pages-the-two-arms-scenes-are-one-tick-apart).
- **Lives in**: [`film-load.md`](../../../research/playone-exe/film-load.md) § 5.

## 2026-11-28: the slot pass's clock word is the film step's reading

* **The slot pass's clock word is the film step's reading (`[Bounded Observation]`, DOSBox-X's debugger, unpatched build, the own and #348's padded `CTRY.ALL`, sound stubbed, one run each, 2026-11-28).**
  `DS:0x489A`, which the capture harness logs as `slot_clock`, equalled the film step's reading at `0x3A88` on all 398 and 419 drawn frames, and `0x22DC` (`slot_ticks`) was `0x489A` less the previous frame's on every pair, so `slot_clock - slot_ticks` was the previous frame's film-step reading.
  The step read `0x3A88` up to three times a frame, looping back from `0x3ACF` or `0x3B29` as it moved on a slice (the plan does not tell the two apart), each read equal; the clock had moved on by `0x4A1A` on 4 and 5 frames, after the slot pass's read.
  So ADR 0057's pairing, which scores a page against the state at `slot_clock - slot_ticks` ([`capture.md` § 4](../../2026-12/1504_dosbox-x-notes/capture.md#4-observed-results)), dates it by the film step's clock of the frame that drew it, as far as no timer tick falls between `0x3A88` and `0x1370`; these runs drew at 8,000 cycles, the captures at 45,000.
  The step's other path, while `DS:0x2281` is set, calls `0x136F` itself (`0x3B6E`, `0x3BAD`, `SI = BX = 0x4888`) on a substituted clock (`0x3B48` `xchg`, `0x3B5E` `add [0x4896]`, restored at `0x3BB4`), rewriting `0x489A` and `0x22DC`; the ticks word's identity held on every frame pair, which that path would break, so it did not run on these 817 frames (`[Supported Inference]`).

- **From**: [the slot pass's clock word is the film step's reading](../826_ctry-film-step-clock/journal.md#2026-11-28-the-slot-passs-clock-word-is-the-film-steps-reading-on-every-drawn-frame).
- **Lives in**: [`film-load.md`](../../../research/playone-exe/film-load.md) § 5.

## 2026-11-28: the slot words part the viewpoint pages by one tick

* **The slot words part CTRY's viewpoint pages by one tick (`[Bounded Observation]`, unpatched recaptures of the own and #348's padded archive, sound stubbed, one each, index-identical in rows 0..184 to the 2026-11-24 captures on every page, 2026-11-28).**
  Dated by its slot words, each page shows the state 0, 1 or 2 ticks before its tag (own 13, 107 and 1 of 121 pages; padded 16, 105 and 1 of 122).
  At the 111 shared tags the two captures' states are one tick apart on all 23 viewpoint pages and equal at all 88 other tags, the 28 propeller pages and 837 among them; no pair is two apart.
  The difference has the sign of the curve fit above on all 15 pages it decided (the 12 peaked and the 3 near-flat), and on 4 of the 6 undecided (67, 507, 980, 991; not 804 or 1167).
  Scored at each arm's own `render_tick`, the two arms' curves fit shift 0 on every page the fit decides (10 viewpoint pages and all 29 others) and no page decides another shift; of the 42 curves of the 21 scored viewpoint pages (two arms each), 36 peak at offset 0.
  Two scored pages keep a residual the tick does not account for: on 804 the arms part at offsets +1 and +2 (82 and 91 thousandths), and on 1167 the padded curve sits about 27 thousandths above the own one at every offset, where the waived archive conflict would lower it.
  So the viewpoint differences fall exactly where the film step's clock, lagging the tag by a varying amount, differs between the arms, and the HUD clock does not show that lag (15 of the 23 pairs have an equal HUD clock in the 2026-11-24 captures; the recaptures' HUD rows were not compared).
  The tag pairing `t - 1` paired one page of each of the 23 pairs, and 14 own and 17 padded pages in all, with a render one tick off its scene; the `render_tick` pairing pairs each with the film-step tick its slot words name.

- **From**: [the slot words put the arms a tick apart on all 23 viewpoint pages](../826_ctry-film-step-clock/journal.md#2026-11-28-the-slot-words-put-the-two-arms-a-tick-apart-on-all-23-viewpoint-pages-and-on-no-other); [paired by their slot words, the curves agree at shift 0](../826_ctry-film-step-clock/journal.md#2026-11-28-paired-by-their-slot-words-the-two-arms-curves-agree-at-shift-0).
- **Lives in**: [`film-load.md`](../../../research/playone-exe/film-load.md) § 5.
