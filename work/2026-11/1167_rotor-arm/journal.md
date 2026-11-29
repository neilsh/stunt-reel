# Journal: the rotor's arm on LOCATION (#1167)

## 2026-11-29: the rotor's arm follows the pass that composed the picture, which the film tick does not name

- **Question**: on every LOCATION stream picture that shows shape `0x3E57`'s rotor, which arm did `PLAYONE` draw, and which candidate rule for word `0x12` (#1167's plan, step 3) reproduces it?
- **Method**: `main` at `18f048a3`.
  Captures: the data root's full-rate recording `captures-video/vault-location/` (`meta.json` sha256 `d7612212…`, stream `sha256_raw` `d9719d72…`, the recording #1232 read) and the pinned frame capture `captures/vault-location/frames` (`mise run capture-digest` prints the pin `088ab90c…`).
  Var 10 per integer tick from `FilmTimeline::sample`, the renderer's interpolation of `0x136F` ([`palette-fade.md`](../../../research/playone-exe/palette-fade.md) § 2), through a temporary `stunt-core` example (not committed) on `corpus/stuntisl/VAULT/LOCATION.FLM`.
  Forced-arm renders: a temporary switch `DBG_ROTOR_ARM` (not committed) in `Vm::bvgt` (`crates/stunt-core/src/sod/vm.rs`) that takes `BVGT`'s branch on operand `0x12` at 1 and never at 0, rendered with `mise run frame -- --film location --ticks <ticks 0..1430 and 7560..8266> --software-only --var DBG_ROTOR_ARM=0,1` (called through `parity_frame.main`, since the tick list overflows the Windows command line), on Windows lavapipe (mesa-dist-win 25.2.8, `llvmpipe (LLVM 21.1.7, 256 bits)`), not the canonical adapter.
  The windows are where the two arms render differently on a pinned page: rendered at the 745 pinned pages' tags and the render ticks ADR 0057 pairs them with, the forced arms differ on 25 to 1,136 pixels (rows 0..178) at 12..705, 78 to 6,874 at 793..1409 and 48 to 1,623 at 7580..8263, and on 1 to 7 pixels elsewhere (1607..1640, 2201..2322, 5424..5699, 7097..7569), which the table leaves out.
  Two scripts, kept uncommitted as the plan says, wrote [`arm-table.csv`](arm-table.csv) (one line per non-held stream row with film tick in 0..1430 or 7560..8266: its words, class, labels and each rule's arm), [`arm-table.txt`](arm-table.txt) and [`arm-crosstab.txt`](arm-crosstab.txt):
  - *Box*: rows 0..178, the pixels where the forced-solid and forced-line renders differ at any candidate render tick (ADR 0057's `rt - 1`, `rt`, `rt + 1` and `slot_clock + 1`, with `rt = slot_clock - slot_ticks + 1`), grown by 3 pixels; under 20 pixels, `unobservable`.
  - *Pixel count* (the classifier, D2): `c` the capture's index-0 and index-23 pixels in the box, `L` the most any candidate's line render has; solid when `c - L` is at least 30 and at least half of the fewest any candidate's solid render has over `L`; line when `c - L` is under 30 and either every candidate's two renders differ on 60 or more box pixels or the capture's pixels are thin (20 or more, no index 23, under 10% with dark pixels directly above and below, as `ZLINETO` lines are: every forced-line render in 711..906 scores 0%, every forced-solid one of 40 pixels or more 26% or more); else unclear.
  - *Forced-arm check*: the arm whose forced render at its best candidate tick equals the capture on more box pixels, by 1% of the box or more, else unclear.
    The label is the count's where the check agrees or is unclear, else unclear.
  - *Moving*: var 10 changed by 16 or more over the tick before `slot_clock - slot_ticks` (rule `H2` below), so the arm depends on how far apart the passes were; on a row where it did not, every rule but `H3` and `H1b` predicts solid.
  - *Rules*, each "line when `(v10(a) - v10(b)) mod 2^16 >= 16`": `H1` `a = Cp(f)`, `b = Cp` of the previous non-held row, `Cp = slot_clock - slot_ticks`; `H1s` the same with `Cp = slot_clock` on a stale row (#1232); `H1b` `b = Cp - slot_ticks` of the latest earlier row whose `slot_clock` is `Cp`; `H1bs` that with a stale row's own pass; `H2` `a = Cp`, `b = Cp - 1` (film-only); `H3` `a = slot_clock`, `b = slot_clock - slot_ticks`; `H4` one pass per 70.086 Hz emulated frame from `film_start_frame` 1278, clock `floor((n - 1278) * 50 / 70.086) + 4` (4 the modal offset to `slot_clock`), the picture of the pass one frame back; `W` solid on a one-pass or stale row (#1232's classes), else line; `K` solid when the row's own `slot_ticks` is 1 or more.
- **Result**:
  - *Labels.* 2,903 rows: ticks 0..709, 958 rows, 709 solid, 141 line, 108 unclear; 710..906, 271 rows, 69 solid, 26 line, 176 unclear; 907..1430, 696 rows, 276 solid, 311 line, 91 unclear, 18 unobservable; 7560..8266, 978 rows, 559 solid, 293 line, 122 unclear, 4 unobservable.
    In 711..906 106 of the 196 render ticks draw the same picture under both arms, the blades out of view, so most of that window's pictures are unclear.
  - *Validation.* The count and the forced-arm check decide alike on 2,334 of the 2,377 rows where both decide, and on 150 of 153 pinned pages.
    Against whole-frame SSIM on the 141 labelled pinned pages whose SSIM differs between the forced arms (next entry), the labelled arm scores higher on 134: 76 of 82 solid pages and 58 of 59 line pages.
  - *Still rows.* Of 787 labelled rows where var 10 moved by under 16 over the tick before the composing clock, 759 are solid.
    The other 28 lie at film ticks 8026..8211, where var 10 moves 14 or 15 a tick, so a pass two ticks after its predecessor draws the line arm and one a tick after draws the solid one.
    14 are one-pass rows after a row whose `slot_ticks` is 2, so ADR 0057's pass is that row's, two ticks after its own predecessor (`H1b` line); the other 14 are stale rows repeating those rows' words, whose pictures show the same line arm, not the solid arm of the pass their words name (one tick after its predecessor).
    A crop of frame 12524 (tick 8026) beside the forced renders at 8025 and 8026 (not kept) shows line blades with gaps in the capture, unlike the forced-solid bar with red tips.
  - *Moving rows.* 1,597 labelled, 854 solid.
    By the row's class against the row before it (#1232's `page_classes.classify`), its `slot_ticks` and the row before's: extra, 0, 0: 515 line, 54 solid; one, 1, 0: 288 solid, 11 line; one, 0, 1: 234 solid, 68 line; one, 1, 1: 108 solid, 103 line; stale, 0, 0: 163 solid, 3 line; stale, 1, 1: 17 line, 2 solid; seven other cells hold 31 rows.
    The best any rule on these three words can do on them is the majority of each cell, 1,353 of 1,597 (84.7%).
  - *Agreement on moving rows* (all rows; pinned pages): `W` 1,329 of 1,597 = 83.2% (91 of 110 = 82.7%); `H1` 72.7% (77.3%); `H1s` 72.6% (77.3%); `H1b` 650 of 1,008 with an earlier row at `Cp` = 64.5% (41 of 62 = 66.1%); `H1bs` 64.0% (66.1%); `K` 62.9% (76.4%); `H4` 60.1% (63.6%); constant solid, our render today, 53.5% (46.4%); `H2` 46.5% (53.6%), which on these rows is the constant line arm by definition, since `H2`'s test is what makes a row moving; `H3` 36.9% (23.6%).
    Over all labelled rows, still ones included (all; pinned): `H1` 79.5% (81.0%), `H4` 71.5% (72.5%), constant solid 67.7% (60.8%), `H2` 63.0% (66.0%), `H3` 54.1% (41.8%).
  - Read with #1232's two moments of a read (`[Hypothesis]`: the passes between two reads are not logged): on an extra row two or more passes ran since the previous read and the last two shared a clock, and the picture is line, as ADR 0057's pass (the one before the last) gives when it was the first pass at its clock; on a one-pass row after a 0-ticks row it is solid, as ADR 0057's pass, the one the row before named with ticks word 0, gives; on a moving stale row it is the arm of the pass its words name on 183 of 189 (163 solid at ticks word 0, 20 line at 1 or 2), though the 14 stale rows at film ticks 8026..8211 above show ADR 0057's pass; a one-pass row with `slot_ticks` 0 after one with 1 is solid on 234 of 302, the arm of the pass its words name (a read after that pass's copy), not ADR 0057's, which a tick after its predecessor draws line.
    A one-pass row with `slot_ticks` 1 after another with 1 is split 108 solid to 103 line: the words do not record whether the read fell before or after the copy, nor how many passes ran at the earlier clock.
- **Verdict**: control, no renderer change.
  No film-only rule reproduces the table. `H2` draws the line arm on every moving row by definition; on the pinned pages it beats the constant solid arm (53.6% against 46.4% of the moving ones, 66.0% against 60.8% of all), and the next entry rejects it by the per-frame guard. `H4` needs the emulated frame a page was read at, which no render input holds.
  Only rules on the page's words do better than the constant arm, `W` (the previous row's words too) best at 83.2% of moving rows, so by decision 1 (option A) the rule and this negative are recorded and the work stops; the next entry measures what they would score.
- **Lives in**: [`angle-bank.md`](../../../research/playone-exe/angle-bank.md) § 4.

## 2026-11-29: what each arm rule would score on LOCATION's pinned pages

- **Question**: how much would LOCATION's `mean_ssim_scored` move if each pinned page drew the arm a rule names, and is the film-only `H2` worth a sweep?
- **Method**: the same build, switch and Windows lavapipe adapter as the entry above (not the canonical adapter).
  `mise run parity -- --films location --software-only --no-build` without the switch (word `0x12` is 0 under `PREVIOUS_FRAME_TICKS = 0`, so the solid arm on every page, today's render; 0.9178697, pinned 0.9178698) and with `DBG_ROTOR_ARM=1` (the line arm on every page; 0.9185210).
  A page's SSIM depends on its own render, so a rule's film mean takes each of the 732 scored pages' SSIM from the report of the arm the rule names, from its row in `arm-table.csv` by `emu_frame`; a page with no row keeps solid.
  An uncommitted script wrote [`arm-gain.csv`](arm-gain.csv) (each scored page's two SSIMs, label and the arms of `H2`, `K` and `W`) and [`arm-gain.txt`](arm-gain.txt).
  Rules: `H2` line where var 10 moved over the tick before the composing clock; `K` that and the page's own `slot_ticks` is 0; `W` that and the page's row is neither one-pass nor stale; `label` the labelled arm (unclear stays solid); `best` each page's better arm, an upper bound.
- **Result**: 207 scored pages differ between the arms, from -0.145 (837) to +0.148 (903).

  | Rule | Needs | Mean | Delta | Pages changed | Rose | Fell by more than 0.025 |
  |---|---|---|---|---|---|---|
  | constant solid (today) | nothing | 0.9178698 | 0 | 0 | 0 | 0 |
  | line on the 174 pages with an arm-table row | nothing | 0.9185257 | +0.0006559 | 160 | 77 | 43 |
  | line on every page | nothing | 0.9185216 (report 0.9185210) | +0.0006518 | 207 | 98 | 43 |
  | `H2` | the film | 0.9191112 | +0.0012414 | 127 | 69 | 35 |
  | `K` | the page's words | 0.9201399 | +0.0022701 | 72 | 54 | 11 |
  | `W` | the page's and the previous emulated frame's words | 0.9207442 | +0.0028745 | 52 | 47 | 0 |
  | `label` | the picture | 0.9213367 | +0.0034669 | 59 | 58 | 0 |
  | `best` | the picture | 0.9221373 | +0.0042676 | 98 | 98 | 0 |

  In the plan's target ranges `H2` draws the line arm on 18 of 19 scored pages in 705..903 and 8 of 9 in 1002..1090, and 815 (-0.048), 837 (-0.145), 881 (-0.097), 1013 (-0.098), 1068 (-0.082) and 1090 (-0.056) fall by more than 0.025.
- **Verdict**: control; `H2` was not swept.
  Its LOCATION gain, +0.0012414, is below the heuristic film-mean bar (+0.004 on one film), and six of its target pages fall by more than the per-frame guard's 0.025, so the sweep the plan names (`--target location:705-903 --target location:1002-1090`) could only reject it; it also writes word `0x12` for every reader, CTRY's `OP_ANIMATE` candidates included ([`angle-bank.md`](../../../research/playone-exe/angle-bank.md) § 5).
  `W` is the measured gain a per-page arm would bring, +0.0028745 on LOCATION with no page falling by more than 0.025, needing the previous emulated frame's words, which the frame capture does not record; `K`, on the words the pinned pages already carry, +0.0022701 with 11 pages falling by more than 0.025.
  Both are decision 1's option B, [#1353](https://github.com/neilsh/stunt-reel/issues/1353).
- **Lives in**: [`angle-bank.md`](../../../research/playone-exe/angle-bank.md) § 4.
