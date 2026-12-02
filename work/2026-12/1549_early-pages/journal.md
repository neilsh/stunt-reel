# Journal

## 2026-12-02: the pages that pair a tick or two early, and the other gainers on the seven films

**Question.**
Why `location` 2003 and 2080 and `intro` 1343 and 1508 match our render one or two ticks after ADR 0057's `render_tick`, and which other scored pages on the seven reference films gain 0.05 SSIM or more at an offset of ±1 or ±2.

**Method.**
On `main` `f264cd5`, Linux lavapipe in a cloud container: `mise run parity` rendered the seven films (each equal to `expected/lavapipe.toml` to the seventh place), then `mise run parity -- --no-render --no-build --retime N` for N in -2, -1, 1, 2 and 3 scored the same render relabelled ([`probes.md` § 6](../../../research/parity/measurement/probes.md#6-timing-hypotheses-post-hoc-retime)).
[`gainers.py`](gainers.py) lists every scored page whose best SSIM over -2..+2 beats offset 0 by 0.05 or more ([`gainers.txt`](gainers.txt)); [`page_curves.py`](page_curves.py) prints each named page's curve and top loss classes ([`page-curves.txt`](page-curves.txt)); [`by_words.py`](by_words.py) joins the retimed reports to #1232's per-page word classes, `work/2026-11/1232_slot-page-offset/page-classes-<film>.csv` ([`by-words.txt`](by-words.txt)); [`ticks0_runs.py`](ticks0_runs.py) bins #1232's full-rate stream curves (`stream-curves-<film>.csv.gz`, best offset by argmax over -3..+5) by tick and ticks word ([`ticks0-runs.txt`](ticks0-runs.txt)); [`explosion_extent.py`](explosion_extent.py) measures the non-background extent above the HUD clock of a captured page and of our render around it ([`explosion-extent.txt`](explosion-extent.txt)).

**Result.**

*The retime covers 575 of LOCATION's 732 scored pages.*
The 157 others are bank-span-1 pages (ADR 0057's 2026-11-29 amendment; 164 of LOCATION's 745 pages are span 1 by `bank_span`'s rule on #1232's `page-classes-location.csv`): each of the 157 is span 1, and no span-0 LOCATION page is scored at offset 0 and not at ±1 or ±2, because the relabelled store holds no render of the shifted tick at the page's span.
The other six films are scored at all five offsets on all but their one or two end pages.

*Eleven pages gain 0.05 or more, five on INTRO, five on LOCATION, one on TRAINTNL; CTRY, LAND, BALLOON and BOMB have none* ([`gainers.txt`](gainers.txt)).

| Film | Tick | -2 | -1 | 0 | +1 | +2 | Best | Gain |
|---|---|---|---|---|---|---|---|---|
| `intro` | 1310 | 0.854 | 0.771 | 0.805 | 0.838 | 0.871 | +2 | +0.066 |
| `intro` | 1321 | 0.846 | 0.871 | 0.818 | 0.866 | 0.851 | -1 | +0.052 |
| `intro` | 1343 | 0.667 | 0.685 | 0.777 | 0.901 | 0.769 | +1 | +0.124 |
| `intro` | 1508 | 0.595 | 0.594 | 0.768 | 0.830 | 0.867 | +2 | +0.099 |
| `intro` | 2685 | 0.796 | 0.804 | 0.845 | 0.889 | 0.901 | +2 | +0.056 |
| `traintnl` | 441 | 0.935 | 0.941 | 0.888 | 0.875 | 0.864 | -1 | +0.054 |
| `location` | 188 | 0.916 | 0.961 | 0.907 | 0.879 | 0.873 | -1 | +0.053 |
| `location` | 243 | 0.883 | 0.938 | 0.862 | 0.838 | 0.843 | -1 | +0.076 |
| `location` | 287 | 0.898 | 0.956 | 0.899 | 0.856 | 0.841 | -1 | +0.057 |
| `location` | 2003 | 0.538 | 0.553 | 0.692 | 0.896 | 0.690 | +1 | +0.203 |
| `location` | 2080 | 0.599 | 0.633 | 0.696 | 0.897 | 0.756 | +1 | +0.201 |

The four pages #1549 names score as the 2026-12-01 survey's table does on `caf9b98`.

*By the frame's words, only the stale rows with a nonzero ticks word gain as a class* ([`by-words.txt`](by-words.txt)).
Of the classes #1232's `page_classes.py` assigns (by the words against the previous log row's), each holds at offset 0 on nearly all its pages (no gain of 0.02 at -1 or +1 on all but at most 9 of a class's pages, the class means at -1 and +1 all negative) except the three stale rows with ticks word 1, `location` 1321, 2003 and 2080: 2003 and 2080 gain at +1 (mean change at +1 over the three, +0.1324), and 1321 holds (0.834 at 0, 0.827 at +1).
These are the pages the stale-page pairing adopted on #1232 (2026-11-29) moves to `slot_clock + 1`; ADR 0057 does not yet carry that amendment and the scorer does not apply it (`CapturedFrame::bank_span` in `crates/stunt-parity/src/capture.rs` reads the previous words only for the bank span).
So `location` 2003 and 2080 are explained, by #1232's finding, and their fix is the unbuilt rule.

*LOCATION 188, 243 and 287 are rows with ticks word 0 after a row at the same clock with ticks word 1, in runs where such rows show the state a tick earlier.*
Their words are (187, 0) after (187, 1), (242, 0) after (242, 1) and (286, 0) after (286, 1) (class `one`, the clock unchanged); 251 of that class's 256 retimed pages hold at offset 0, so the class alone does not explain them.
On #1232's full-rate LOCATION recording, non-stale rows with ticks word 0 match the render best at -1 on 49 of 50 in ticks 0..249, 69 of 182 in 250..499, 92 of 230 in 7500..7749 and 87 of 207 in 7750..7999, against 0 of 112 in 2000..2249 and at most 11 of any other 250-tick bin's 48 to 193 from 1500 to 7499 ([`ticks0-runs.txt`](ticks0-runs.txt)).
The bins 750..999, 1000..1249 and 1250..1499 lie between (37 of 217, 43 of 174 and 22 of 69); 8000..8249 has 0 of 56.
Rows with ticks word 1 in those runs match best at -1 far less often (16 of 48 in 0..249, 11 of 83 in 250..499, 0 of 42 in 7500..7749, 9 of 80 in 7750..7999).
So in those runs ticks-0 rows often show the state a tick before ADR 0057's, while ticks-1 rows mostly do not; what sets those runs apart is not found.
INTRO's recording shows no such run (at most 13 of a bin's ticks-0 rows best at -1).

*INTRO 1310, 1321 and 1343 lie in the montage, ticks 1290..1500, and 2685 in the held sand shots, ticks 2650..2799*, the runs #1232 found most new pictures match our render a tick or more later at either ticks word ([`film-segments.md` § 2.3](../../../research/parity/film-scenes/film-segments.md#23-montage-frames)).
Their curves there are not one offset: 1310 best at +2, 1321 at -1, 1333 at +1 (gain 0.049), 1343 at +1 ([`page-curves.txt`](page-curves.txt)); 2663 and 2696, beside 2685, are best at +2 with gains of 0.035 and 0.042.
Their words are ordinary `one` rows (1310: (1309, 1) after (1308, 0); 1321: (1321, 1) after (1320, 1); 1343: (1342, 1) after (1341, 0); 2685: (2684, 1) after (2683, 0)).

*INTRO 1508 is the last page of an approach into an explosion whose pinned pages all show the explosion larger than ours at the paired tick.*
The approach's pinned pages are 1486, 1497 and 1508; our render's next picture past each changes shot or cel (the extent jumps: 1488 to 1489, 1499 to 1500 and 1510 to 1511), which is the drop at +3 (0.935, 0.691 and 0.573).
The capture's non-background extent above the HUD is 1,052, 15,516 and 25,993 pixels; ours, at render ticks 1486..1488, 1497..1499 and 1508..1510, is 1,003 / 1,025 / 1,050, 15,294 / 15,602 / 16,004 and 25,608 / 26,057 / 26,482, so by this bounding-area proxy the capture's explosion is as large as ours about one to two ticks after the paired one on all three pages (closest: 1488, between 1497 and 1498, and 1509, while 1508's SSIM peaks at +2; 1486's curve is flat over 0..+2) ([`explosion-extent.txt`](explosion-extent.txt)).
1497's curve peaks at +2 as 1508's does (0.884, 0.914 and 0.921 at 0, +1 and +2, a gain of 0.037, under the cut); 1486's is flat from 0 to +2 (0.989, 0.989, 0.986), where the explosion covers about 1,000 pixels.
At 1508 the loss that falls with the offset is the explosion's (actors 0.208 at 0, 0.115 at +2), not the props' (0.024, 0.016).
The full-rate stream rows of the same approach do not agree on one offset: frames 3381 and 3383 match best at -1 and 3384 (the page) at +2 (#1232's `stream-curves-intro.csv.gz`, `best` column), so a page-timing reading of 1508 still needs the explosion's own drawing (its animate word and cel, [#1548](https://github.com/neilsh/stunt-reel/issues/1548)) ruled out.

*TRAINTNL 441's loss at 0 is the horizon band.*
At 0 its top classes are `reference_only` 0.034, sky 0.027 and terrain 0.024, against props 0.025, terrain 0.019 and sky 0.005 at -1; its words are an ordinary `one` row, (441, 1) after (440, 1).
Not examined further.

**Verdict.**
Control (no change made).
The outliers share no one cause: two are #1232's stale reads, whose adopted pairing is unbuilt; three are LOCATION ticks-0 rows in runs where the ticks word over-corrects; four sit in INTRO's montage and sand runs, where our scene is dated late; one is an explosion approach whose captured explosion is a tick or two larger than ours; one is TRAINTNL's horizon band.

**Lives in.**
[`page-timing.md` § 5](../../../research/playone-exe/page-timing.md#5-pages-that-match-a-tick-or-two-off-the-rule).
