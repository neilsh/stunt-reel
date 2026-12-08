# Journal: distilling `angle-bank.md`

The dated rounds, superseded results and answered open question of [`angle-bank.md`](../../../research/playone-exe/angle-bank.md) as of commit `595a74d`, moved here verbatim when the note was distilled to current truth.
Only relative link paths changed; a section number in the moved text names the note as it stood at `595a74d` (`git show 595a74d:research/playone-exe/angle-bank.md`).

## 2026-11-18: frame spacing under the capture profile

From section 2 of the note, as it stood at `595a74d` ([#693's journal](../../2026-11/693_frame-spacing/journal.md#2026-11-18-drawn-frames-are-mostly-0-or-1-tick-apart-under-the-capture-profile)):

  Read from bank word `0x12` after every emulated frame.
  A frame counts when the var-10 value it was drawn with shows in the trace at no more than two consecutive film ticks, so var 10 was moving there; one whose word `0x12` is 0 counts as 0 ticks, and any other is placed by mapping both its var-10 value and the previous frame's to the ticks that showed them:

  | Window | Measured | 0 ticks | 1 tick | 2 ticks |
  |---|---|---|---|---|
  | `LOCATION` 836–901 | 91 | 81.3% | 18.7% | 0 |
  | `LOCATION` 1–1000 | 1,189 | 70.3% | 27.0% | 2.7% |
  | `INTRO` 1337–1452 | 96 | 58.3% | 31.2% | 10.4% |
  | `INTRO` 2804–2840 | 44 | 40.9% | 59.1% | 0 |
  | `INTRO` 1–3822 | 1,531 | 37.6% | 43.5% | 18.9% |

  No counted frame was 3 ticks or more, but the table leaves out frames whose change of var 10 maps to no tick (665 in `INTRO` 1–3822, 38 in `LOCATION` 1–1000) or is saturated at `0xFF00` (10 in `INTRO`), so larger gaps, at cuts or elsewhere, are not excluded.
  The spacing varies frame to frame and its mix varies by film and scene, so no constant reproduces every frame.
  A tick is mapped from each var-10 value, which can be one tick off where a sample reads var 10 before the bank call after it.
  The run was headless in a cloud session, while the reference captures were made locally before cloud sessions ran the emulator (2026-11-09); its film clock matched theirs at all 431 kept pages it covered (84 `vault-location`, 347 `vault-intro`), and at a fixed `cpu_cycles` the emulated machine, not the host, paces the guest (`[Supported Inference]`).

**Lives in** [`angle-bank.md`](../../../research/playone-exe/angle-bank.md) section 2.

## 2026-11-29: the rotor's arm against #1167's labelled pictures

From section 4.1 of the note, as it stood at `595a74d`; the figures are [#1167](https://github.com/neilsh/stunt-reel/issues/1167)'s, Windows lavapipe ([its journal](../../2026-11/1167_rotor-arm/journal.md#2026-11-29-the-rotors-arm-follows-the-pass-that-composed-the-picture-which-the-film-tick-does-not-name)):

* **The table.**
  Each non-held picture of the recording in ticks 0..1430 and 7560..8266 is labelled by its index-0 and index-23 pixel count where the two forced renders differ, checked against which forced render it matches; a picture where the two disagree, or with no blade pixels the count can tell apart, is unclear.

  | Ticks | Pictures | Solid | Line | Unclear | Unobservable |
  |---|---|---|---|---|---|
  | 0..709 | 958 | 709 | 141 | 108 | 0 |
  | 710..906 | 271 | 69 | 26 | 176 | 0 |
  | 907..1430 | 696 | 276 | 311 | 91 | 18 |
  | 7560..8266 | 978 | 559 | 293 | 122 | 4 |

  The count and the forced-render check decide alike on 2,334 of the 2,377 pictures where both decide (150 of 153 pinned pages), and on 134 of the 141 labelled pinned pages whose whole-frame SSIM differs between the forced arms the labelled arm scores higher.
* **The rule.**
  The arm follows the bank word of section 1 for the slot pass that composed the picture: of 787 labelled pictures where var 10 moved by under 16 over the tick before that pass's clock, 759 are solid, and the other 28, where var 10 moves 14 or 15 a tick, fit ADR 0057's pass falling two ticks after its predecessor.
  Where var 10 moves faster (1,597 labelled, 854 solid), the arm turns on which pass composed the picture and how far it fell from the pass before it, which no word of the film names: [ADR 0057](../../../docs/adr/0057-a-captured-page-is-paired-by-the-slot-pass-before-the-one-that-drew-it.md)'s pass gives the arm on rows where two or more passes ran since the previous read, the last two at one clock (515 line of 569 with both rows' ticks words 0) and on one-pass rows after a 0-ticks row (288 solid of 299), the pass a row's words name gives it on stale rows (183 of 189) and on most one-pass rows with ticks word 0 after one with 1 (234 of 302), and one-pass rows with ticks word 1 after another with 1 split 108 solid to 103 line.
  So a rule on the row's class against the previous emulated frame's words (solid on a one-pass or stale row, line otherwise) agrees on 83.2% of the moving pictures (82.7% of the 110 pinned pages among them), and no rule on the row's class and the two ticks words can pass 84.7% of them; the page's own ticks word alone (solid at 1 or more) agrees on 62.9% (76.4%).
  Candidates that take the film tick alone do worse than that: word `0x12` taken one tick back 46.5% (53.6% on the pinned pages), a 70.086 Hz pass cadence from the film's start frame, which needs the emulated frame, 60.1% (63.6%), against 53.5% (46.4%) for the constant solid arm our render drew before #1353.
  That the read falling before or after a pass's copy to `A000` ([`page-timing.md` § 3](../../../research/playone-exe/page-timing.md#3-a-read-after-its-own-passs-copy)) decides between the two passes is `[Supported Inference]` (below); the calls between two reads are not logged.
* **What a per-page arm would score.**
  Each pinned page taking the arm the previous-frame rule names raises `LOCATION`'s `mean_ssim_scored` by +0.0028745 with no page falling by more than 0.025; the page's own ticks word, +0.0022701 with 11 pages falling by more; word `0x12` one tick back, +0.0012414 with 35; each page's labelled arm (#1167), +0.0034669 (Windows lavapipe, forced-arm SSIM).

**Lives in** [`angle-bank.md`](../../../research/playone-exe/angle-bank.md) section 4.1.

## 2026-11-29: rules for the arm ruled out on LOCATION

From the note's Ruled out section, as it stood at `595a74d` ([#1167's journal](../../2026-11/1167_rotor-arm/journal.md#2026-11-29-what-each-arm-rule-would-score-on-locations-pinned-pages)):

* **Word `0x12` taken from var 10 one tick back, the film-only rule tried for LOCATION's rotor arm** (section 4.1, [#1167](https://github.com/neilsh/stunt-reel/issues/1167)): on LOCATION's pinned pages (Windows lavapipe) it gains +0.0012414, under the one-film bar, and six pages in #1167's target ranges (815, 837, 881, 1013, 1068, 1090) fall by more than the 0.025 per-frame guard, so a sweep could only reject it and it was not run; it beats the constant solid arm on agreement there (53.6% against 46.4% of the moving pinned pages), while on the moving pictures it is the constant line arm by definition. [Journal](../../2026-11/1167_rotor-arm/journal.md#2026-11-29-what-each-arm-rule-would-score-on-locations-pinned-pages).
* **The ticks word alone as the change of var 10 the picture's arm reads** (`v10(slot_clock) - v10(slot_clock - slot_ticks)`, section 4.1): 36.9% of moving pictures. [Journal](../../2026-11/1167_rotor-arm/journal.md#2026-11-29-the-rotors-arm-follows-the-pass-that-composed-the-picture-which-the-film-tick-does-not-name).
* **ADR 0057's pass alone** (the previous non-held picture's `slot_clock - slot_ticks` as the earlier pass, 72.7%; the ticks word of the latest earlier row at that clock, 64.5%), **or a one-pass-per-emulated-frame cadence** (60.1%), as the arm rule: each falls short of the row-class rule's 83.2% (section 4.1). [Journal](../../2026-11/1167_rotor-arm/journal.md#2026-11-29-the-rotors-arm-follows-the-pass-that-composed-the-picture-which-the-film-tick-does-not-name).

**Lives in** [`angle-bank.md`](../../../research/playone-exe/angle-bank.md) Ruled out.

## 2026-11-29: LOCATION drawn with the arm its words name (#1353)

From section 4.1 and Open questions of the note, as it stood at `595a74d` ([#1353's journal](../../2026-11/1353_rotor-arm-per-page/journal.md#2026-11-29-location-drawn-with-the-arm-its-words-name-rises-by-00028714)):

  On LOCATION's promoted capture 164 of 745 pages take span 1 and no render tick is needed at both spans; the recorded words give #1167's rule on the 174 scored pages its arm table covers, its 55 line pages being the moving span-1 pages there.
  Rendered so, `LOCATION` rises by +0.0028714 on Windows lavapipe, no scored frame falling by more than 0.025; the four that fall by more than 0.005 (507, 452, 551, 496) are line pages the table labels solid.

Open question 4:

4. Closed 2026-11-29: a page's render takes its arm from the capture's words (section 4.1), amending ADR 0057's pairing and the render store's key ([#1353](https://github.com/neilsh/stunt-reel/issues/1353)).

**Lives in** [`angle-bank.md`](../../../research/playone-exe/angle-bank.md) section 4.1.

## 2026-12-02: the propellers' pages stay at span 0 (#1641)

From section 4.1 of the note, as it stood at `595a74d`:

  The propellers of `TRAINTNL` 683 and 1123 and `INTRO` 3301 (#1641) are one-pass rows whose words give span 0 and the solid arm, where the capture draws the flecks; a rule drawing 683's and 1123's class (1 after 1) line was estimated at under +0.001 a film and -0.0001095 on `LOCATION`, so not tried (3301 is 1 after 2); all three are now labelled line (`[Bounded Observation]`, canonical lavapipe).
  _Source: [the recorded words leave all three pages at span 0](../../2026-12/1641_propeller-arm/journal.md#2026-12-02-the-recorded-words-leave-all-three-pages-at-span-0)._

**Lives in** [`angle-bank.md`](../../../research/playone-exe/angle-bank.md) section 4.1.

## 2026-12-02: the logged word does not name LOCATION's arm (#1657)

From section 4.1 and Ruled out of the note, as it stood at `595a74d`:

* **The logged word does not name LOCATION's arm (#1657).**
  `[Bounded Observation]`, canonical lavapipe, the three captures re-recorded with word `0x12` and `p10` in the video log ([`page-timing.md` § 2](../../../research/playone-exe/page-timing.md#2-the-slot-words-date-a-page)): drawing each page with the word logged on its composing pass's row (the page's own row on a stale read, the previous emulated frame's at span 0) raises `INTRO` by +0.0013675 and `TRAINTNL` by +0.0005985, drawing the flecks at `TRAINTNL` 1123 and `INTRO` 3301, and lowers `LOCATION` by 0.0005864 with 18 pages falling by more than 0.005 (837 by 0.1458).
  On `LOCATION` 1013, 1068 and 1090 both rows log one word above the rotor's `0x0FA0` and the capture draws the solid blades, so even a word the two rows agree on is not always the word the rotor was drawn with; `TRAINTNL` 683 logs `0`, the solid blade, on the frame before and `0x1800` on its own row.
  The log samples the bank once per emulated frame and PLAYONE can write it more than once between two samples (on 1,239 of LOCATION's 4,159 rows where `p10` moved, the word is 0, which takes at least two writes), so a page can be drawn with a word no row holds; against #1167's 2,384 labelled pictures the word *k* rows back agrees on at most 70.8% (k = 3), against 79.5% for var 10's change between the composing passes the slot words name.
  Our render keeps the span rule above.
  _Source: [which logged word draws the arm](../../2026-12/1657_bank-word-log/journal.md#2026-12-02-which-logged-word-draws-the-arm), [the per-frame log misses the pass that drew the rotor](../../2026-12/1657_bank-word-log/journal.md#2026-12-02-the-per-frame-log-misses-the-pass-that-drew-locations-rotor)._
  _Source: [the recorded previous-frame words give #1167's `W`](../../2026-11/1353_rotor-arm-per-page/journal.md#2026-11-29-the-recorded-previous-frame-words-give-1167s-w-on-every-scored-page), [LOCATION drawn with the arm its words name](../../2026-11/1353_rotor-arm-per-page/journal.md#2026-11-29-location-drawn-with-the-arm-its-words-name-rises-by-00028714)._

* **Word `0x12` logged on the composing pass's row as the arm on every page** (section 4.1, [#1657](https://github.com/neilsh/stunt-reel/issues/1657)): the sweep's best variant raises `INTRO` and `TRAINTNL` but lowers `LOCATION` by 0.0005864 (837 by 0.1458), so the evidence track adopts none. [Journal](../../2026-12/1657_bank-word-log/journal.md#2026-12-02-which-logged-word-draws-the-arm).

**Lives in** [`angle-bank.md`](../../../research/playone-exe/angle-bank.md) section 4.1 and Ruled out.

## 2026-12-03: drawing the labelled arms (#1726)

From section 4.1 of the note, as it stood at `595a74d` ([#1726's journal](../../2026-12/1726_rotor-arm-labels/journal.md#2026-12-03-drawing-the-labelled-arms)):

  `LOCATION` rises by +0.0015597, `TRAINTNL` by +0.0008276 and `INTRO` by +0.0016768, no frame falling by more than 0.005; the labels came from forced renders scored on these pages, so the gain is not independent evidence.

**Lives in** [`angle-bank.md`](../../../research/playone-exe/angle-bank.md) section 4.1.
