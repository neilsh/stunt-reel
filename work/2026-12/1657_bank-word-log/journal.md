# Journal: log bank word 0x12 (#1657)

## 2026-12-02: the video log carries the bank word

The plan's phase 1, narrowed: the video log and `meta.json` gain `bank_word_12` and `previous_var10`, the layout records where they were read, and `video-derive bank-words` reads them at a pinned capture's pages.
`CapturedFrame` fields, the window pass's `s<f>` words and the render's use of the word wait for phase 3, whose route (capture fields or a sidecar table) Neil decides.
The `--table` output serves either route.

The recording checks the work segment: the script reads `DS:work_segment_pointer` once the loop ends, and `record_video` refuses a run whose segment is not the layout's, so a wrong segment cannot fill the column with another segment's word.

Phase 2's run, per film (`traintnl`, `intro`, `location`), with the `--film` the film's `captures-video` `meta.json` names:

```
mise run capture-video -- --film <FILM> --game-root <data root>/builds/patch3 --out <out> --stream
mise run video-derive -- replay <data root>/captures-video/vault-<film> <out>
mise run video-derive -- bank-words <film> --dir <out> --table <out>/bank-words.json
```

`replay` exits 1 because `meta.json` gains columns, and names `log.bank_word_12` and `log.previous_var10` (the old log lacks them); the pass is no other `differs: log.*` line and `bank-words` deriving every page with none missing or differing.

## 2026-12-02: the three films re-recorded with the bank word

On Legion (`main` at 45463af, Patch #3 tree from `mise run game-builds`, no `--stream`), each recording went to `<data root>/bench/<film>/video-1657`; no stored capture or pin changed.
Every recording's `layout.work_segment` is `0x16B4`, and `replay` against the stored recording found the AVI bytes identical and no log or palette difference but the two new columns.

| Film | Frames | Pages derived | Off-step rows | Word zero at the page / frame before |
|---|---|---|---|---|
| TRAINTNL | 1,768 | 112 of 112 | 64 | 19 / 26 |
| INTRO | 5,383 | 347 of 347 | 179 | 221 / 234 |
| LOCATION | 11,616 | 745 of 745 | 1,357 | 508 / 527 |

No page lacked a log row or had words differing from the log, so nothing in these counts stops `bank-words --replace` from carrying the words onto all three pinned captures; it has not been run yet.
Off-step rows are rows where `p10` moved but word `0x12` is not its change since the row before; their share was not split into "two bank writes between samples" and "a wrong `p10` offset", so `p10` on Patch #3 is not yet confirmed by them.
Each film's per-page table is `bank-words.json` in its `video-1657` folder.

## 2026-12-02: which logged word draws the arm

The three captures were promoted with `bank-words --replace` on Legion (digests `c805ec79` TRAINTNL, `afd88f97` INTRO, `11d14308` LOCATION; captures archive `v2/captures-a172b8ea8ad2cdfa`), so TRAINTNL and INTRO also gain their previous-frame slot words.
For the sweep the render took word `0x12` from a page's `arm_word()` when it had one (plumbing kept as a patch, below); the sweep's `DBG_ARM_WORD` switch picks the variant: 0 none (the span rule alone, today's render on the promoted captures), 1 the candidate rule (a stale read takes `bank_word_12`, a page whose composing pass is the previous frame's `prev_bank_word_12`, otherwise none), 2 `bank_word_12` always, 3 `prev_bank_word_12` always.
The logged words already name the capture's arm on the three #1641 pages: TRAINTNL 683 (`0x1800`) and 1123 (`0x2000`) and INTRO 3301 (`0x1900`) are at or above their propeller's threshold (`0x0FA0`, `0x0FA0`, `0x1770`), so the flecks; the frame before holds `0`, `0x2000` and `0x3000`.

The sweep, on the canonical lavapipe:

```
mise run sweep -- --var DBG_ARM_WORD=0,1,2,3 --jobs 1 --track evidence --record work/2026-12/1657_bank-word-log --topic arm-word --images work/2026-12/1657_bank-word-log/images --target traintnl:661-705 --target traintnl:1101-1145 --target intro:3279-3323 --target location:705-903 --target location:1002-1090
```

The switch, with the plumbing it gates, is [`switches/DBG_ARM_WORD.diff`](switches/DBG_ARM_WORD.diff) (apply it on `main` at this entry's merge to repeat the sweep).
The capture's rule is read in Python, which builds the render's `--bank-word-12`, so the patch also copies the variant from the sweep's environment into `os.environ` in `render_film`; that is why `--jobs 1`.
A first run without that copy scored the four variants identically.

Verdict: none adopts (`mise run judge -- --recheck sweeps/arm-word.toml` gives the same line), the best variant 1 stopped by the target-frame guard at LOCATION 837 (-0.1458).
Figures in [`sweeps/arm-word.toml`](sweeps/arm-word.toml), pictures in [`images/`](images/).

| Film | Variant 0 (`mean_ssim_scored`) | 1 the rule | 2 `bank_word_12` | 3 `prev_bank_word_12` |
|---|---|---|---|---|
| TRAINTNL | 0.9612559 | +0.0005985 | +0.0002628 | +0.0005985 |
| INTRO | 0.9589590 | +0.0013675 | +0.0012245 | +0.0013675 |
| LOCATION | 0.9491901 | -0.0005864 | -0.0029863 | -0.0033716 |

The other four films do not move: their captures carry no logged word.
Variant 0 equals `main`'s render on the promoted captures to the digit (`expected/lavapipe.toml` before and after the repin), so the promotion alone moves no score.

* **The propellers.**
  Variant 1 draws the flecks at TRAINTNL 1123 (+0.0079) and INTRO 3301 (+0.0067), and on most INTRO pages in 3081..3301 (+0.0059 to +0.018 each; 3125, 3136, 3158 and 3213 do not move; picture `intro-3279`).
  TRAINTNL 683 is a span-0 page whose previous frame logged word 0, so variant 1 keeps the solid blade; variant 2 (its own row's `0x1800`) draws the flecks (+0.0055) but loses 705 (-0.0182) and 650 (-0.0092), where the own row's word is above the threshold and the previous frame's is 0.
* **LOCATION's rotor disagrees with the logged word.**
  Variant 1 raises 16 LOCATION pages in 1145..1409 (+0.028 to +0.057 each) and lowers 18 by more than 0.005 (-0.008 to -0.146): 7 in 815..1090, 6 in 7602..7965, 1168 and 1189, and 309, 364 and 386; at 837 (previous frame `0x2800`) the rotor's solid blades, the black shape at the lower left of the capture, are drawn as lines (picture `location-837`).
  At 1013, 1068 and 1090 both rows log the same word (`0x1700`, `0x1A00`, `0x1700`, all above `0x0FA0`), yet the capture draws the solid blades and the logged word loses 0.077 to 0.117; 1189 logs `0x1700` on both rows too and loses 0.049, while 1145 (`0x1700` after `0x1600`) gains 0.057.
  So on LOCATION neither row's sampled word is always the word the page's rotor was drawn with, even where the two rows agree; #1353's span rule stays.
  Why is open: the word may change between the sampled row and the pass that drew the page (the off-step rows of the entry above, 1,357 on LOCATION, are not yet split between that and a wrong `p10` offset), or the helicopter's rotor may read the word at another point of the pass than the propellers do.

Not adopted: the render keeps #1353's span rule; the captures keep their logged words, and `expected/lavapipe.toml` is repinned for their new digests with every score unchanged.


## 2026-12-02: the per-frame log misses the pass that drew LOCATION's rotor

Neil asked why the LOCATION pages fell.
The three recordings' full logs (one row per emulated frame: `slot_clock`, `slot_ticks`, `bank_word_12`, `previous_var10`) were set against #1167's arm labels, the 2,384 pictures of LOCATION's recording its [arm table](../../2026-11/1167_rotor-arm/arm-table.csv) labels solid or line (same emulated frames: the recordings replay byte for byte, and all 2,384 rows' slot words agree).

* **No row's word names the arm.**
  The arm the word logged *k* rows before the picture names agrees with the label on 61.1% (k = 0), 57.9% (1), 69.7% (2), 70.8% (3) and 57.9% (4) of the pictures; the smallest word over rows 0..2 agrees on 70.8%.
  The constant solid arm agrees on 67.7%, and #1167's `H1` (var 10's change between the composing passes the slot words name) on 79.5% of them, so the logged word does worse than the slot words it was meant to replace.
* **More than one bank write between two reads.**
  On 1,239 of the 4,159 rows where `p10` moved since the row before, word `0x12` is 0.
  A write sets `p10` to var 10 and the word to their difference, so a moved `p10` with word 0 takes at least two writes since the last read, the last at an unchanged var 10.
  So a pass the log never samples can write the word a page is drawn with, and pages whose rows are alike draw opposite arms: at 815, 837 and 969 (own row ticks 0 and word 0, the row before ticks 1 and a word above `0x0FA0`, `0x1600` to `0x2B00`) #1167's table labels the solid blades, at 1178, 1200, 1376 and 1387 (rows of the same kind) the line blades.
* **What would tell.**
  A log of every bank write (`0x1D96`, the word and the clock) and every page copy to `A000`, in order, under the capture profile; the video harness reads memory once per emulated frame and has no execution hook, and DOSBox-X breaks ([ADR 0034](../../../docs/adr/0034-breakpoints-run-on-dosbox-x.md)) run another emulator, whose pass spacing need not match the capture's.
