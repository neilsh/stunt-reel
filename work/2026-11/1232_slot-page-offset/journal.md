# Journal: the pages ADR 0057 pairs one to three ticks early (#1232)

## 2026-11-29: a page read after its own pass's copy shows the slot clock, and intro's 1343 and 2696 lie in runs our render dates late

**Question.**
On the five pages #1232 names (`location` 2003 and 2080, `intro` 1343, 1508 and 2696), what makes the page show a later state than ADR 0057's `slot_clock - slot_ticks` names: the moment the words are read, a pass the read does not see, or our render's timeline?

**Method.**
`main` at `add4f187` (`crates/` tree `58942c37`).
Captures: the data root's `vault-location` and `vault-intro` frame captures, which `mise run capture-digest` reports as the pinned ones (`088ab90c…`, `072edcf3…`; the other five films' pin too), and the full-rate video recordings beside them (`captures-video/vault-<film>/`, `meta.json` sha256 `d7612212…` and `abedc514…`, stream `sha256_raw` `d9719d72…` and `2af7b4a7…`), whose log has one row of `film_tick`, `slot_clock` and `slot_ticks` per emulated frame and whose `stream.mkv` holds each frame's composed picture.
Render: `mise run parity -- --films location,intro --software-only` on Windows lavapipe (mesa-dist-win 25.2.8, `llvmpipe (LLVM 21.1.7, 256 bits)`), which reproduced the pinned scores (`location` 0.9178698, delta -0.0000001; `intro` 0.9247, delta -0.0000145), so not the canonical adapter; then `mise run parity -- --films location --no-render --no-build --retime 1`.
Scripts, each run with `mise exec -- uv run python <script> …`:

* [`page_classes.py`](page_classes.py) (all seven films; [`page-classes.txt`](page-classes.txt), `page-classes-<film>.csv`): each pinned page's log row against the row before it, as `stale` (the row repeats the previous row's words, so no slot pass ran between the two reads), `one` (`slot_clock - slot_ticks` is the previous row's clock: one pass between) or `extra` (more than one pass between).
* [`stream_runs.py`](stream_runs.py) ([`stream-runs.txt`](stream-runs.txt)): the five pages' rows and their neighbours'.
* [`stream_curves.py`](stream_curves.py) ([`stream-curves-location.txt`](stream-curves-location.txt), [`stream-curves-intro.txt`](stream-curves-intro.txt), with one line per row in `stream-curves-<film>.csv.gz`): every stream row whose picture differs from the previous row's on rows 0..178 (a new picture, the HUD timer rows left out), not held and outside the palette lag window, scored against the render at ADR 0057's `render_tick` plus -3..+5 (luma SSIM over rows 0..184, the windows `video-derive pairing` uses), best offset with ties to the offset nearest 0.
* [`offset_bins.py`](offset_bins.py) ([`offset-bins.txt`](offset-bins.txt)): the best offset per 50-tick bin over the rows whose best beats every other offset by 0.01 or more, `stale` rows left out.
* [`stale_rule.py`](stale_rule.py) ([`stale-rule.txt`](stale-rule.txt)): the pinned pages' per-frame SSIM from the two parity reports under the proposal below.

Static: `mise run re-tool -- disasm 0x4A20 0x4A56`, `disasm 0x31C0 0x31CF` and `disasm 0xE5B4 0xE5D6` (the driver vector source `DS:0x10A4`, image `0xD510 + 0x10A4`).

**Result.**

*The recording replays the pinned pages.*
On all seven films every pinned page's words equal its log row's and its rows 0..184 equal the stream picture at its `emu_frame` (`location` 745 of 745, `intro` 347 of 347, `ctry` 121, `land` 103, `balloon` 108, `traintnl` 112, `bomb` 339; 1,875 in all).

*The per-frame call writes the words before it copies the picture.*
When `DS:0x488A` is nonzero, the per-frame call `0x49F9` runs the film step `0x3A72`, the slot pass `0x13EA` (`0x1370` stores `0x489A` and `0x22DC`), the render step `0x0EE9` (`0x4A35`), the HUD clock `0x33C3`, the text driver `[0x225A]`, then `0x31C0` (`0x4A4F`), whose first instruction calls `[0x2242]`.
When `DS:0x488A` is zero, `cmp word [bx+2],0` / `je 4A4Fh` (`0x4A01`, `0x4A05`, `BX = 0x4888`; `mise run re-tool -- disasm 0x49F9 0x4A20`) jumps straight to `call 31C0h`, the swap and copy with no film step, slot pass or render.
`mise run re-tool -- xref 0x488A` finds it a segment word (`mov es,[488Ah]` at `0x38FC`, `mov ds,[488Ah]` at `0x391F`, `mov ax,[488Ah]` at `0x4067`) that `xchg ax,[488Ah]` with `AX = 0` clears at `0x3950` and `0x3964`, each before a call of `0x81A3`; that it stays nonzero through playback was not read on these recordings, so that branch is not excluded on any frame, and it could also give a row whose words repeat while the picture changes, with the older buffer copied.
(Addendum in fix round 1 of the review, 2026-11-29.)
The driver table at `DS:0x2240` is copied from `DS:0x10A4`, whose words read `0x7330`, `0x738C`, `0x7511`, … with `0x7B70` (`set_palette`) at `+0x12`, so `[0x2242]` is `0x738C`, the swap of `[0x22CA]`/`[0x22CC]` and the copy to `A000` (`capture-dosbox-automation.md` § 4.3).
So on the first path, within one call the words name its own pass before its picture reaches `A000`: a read that lands between the slot pass and the end of the copy sees the new words over the previous call's picture (ADR 0057's case), and a read that lands after the copy, before the next call's slot pass, sees the words over the picture they name.

*`location` 2003 and 2080 are reads after the copy.*
Both pages' rows repeat the previous row's words, (2002, 1) at frames 4079 and 4080 and (2079, 1) at 4186 and 4187, while the picture changed between the two rows: no slot pass ran between the reads, but a copy finished.
Over the whole recording, new pictures on `stale` rows score best at offset 0 when `slot_ticks` is 0 (200 of 215 on `location`) and at +1 when it is 1 (10 of 11 on `location`, the other at 0 by 0.014; 4 of 5 on `intro`, the fifth at +2 with +1 within 0.004), that is at `slot_clock`, the clock of the pass the words name, while `one` rows, one pass between the reads, score best at 0 on 4,708 of 5,136 (`location`) and 1,137 of 1,870 (`intro`).
`location` 2003 and 2080 are two of the eleven (0.695 at 0, 0.894 at +1; 0.703, 0.883).
In ticks 1950..2099 every other peaked row of `location` scores best at 0 (125 of 125), so the two pages stand alone in their run.
Of the 1,092 pinned `location` and `intro` pages, 14 are `stale` (all `location`), three of them with `slot_ticks` 1: 1321, 2003 and 2080; no pinned page of the other five films is `stale` with `slot_ticks` above 0 (`ctry` 2, `land` 1 and `bomb` 1 `stale` pages, all `slot_ticks` 0).

*`intro` 1343, 1508 and 2696 are not reads after the copy.*
Their rows are `one`, `extra` and `one`.
Peaked non-`stale` rows of `intro` score best at 0 on 1,083, above 0 on 147 and below on 21, and the bins where above 0 leads are ticks 1300..1349 (34 against 7), 1450..1499 (4 against 2), 2600..2649 (4 against 1) and 2650..2799 (75 against 38).
In those runs the later offset holds at `slot_ticks` 0 as at 1 (1300..1349: +1 on 8 of 12 rows at 0, +1 or +2 on 23 of 31 at 1; 2650..2799: +1 or +2 on 32 of 54 at 0, 42 of 64 at 1), so it does not follow which pass the words name, as a dating error would.
`intro` 1343 (row (1342, 1) after (1341, 0)) scores 0.768 at 0 and 0.905 at +1, and every new picture from frame 3151 to 3157 (ticks 1341 to 1346, the page among them) scores best at +1.
`intro` 2696 (row (2696, 1) after (2695, 1)) scores 0.802, 0.811, 0.848 and 0.879 at 0 to +3; of the 15 other new pictures from tick 2693 to 2707, 14 score best at +1 or +2 and one at 0, tied with +1.
`intro` 1508 (row (1507, 0) after (1506, 0), an `extra` row) scores 0.774, 0.841 and 0.883 at 0 to +2, the state at tick 1509.
The log's slot clocks run 1506, 1507, 1508, 1508 and 1510 over frames 3383 to 3387, and row 3387's words (1510, 1) put the first pass at 1509 between frames 3386 and 3387, three frames after the page, so no pass at 1509 had run when the page was read.
The peaked rows in 1500..1549, the page among them, score best at 0 on 7 of 12 and at -1 to +2 on the rest.
1300..1349 lies in the montage [`film-segments.md`](../../../research/parity/film-scenes/film-segments.md) § 2.3 describes, where five of six reference pages at 1295..1350 matched our render one or two ticks later before ADR 0057, and 2650..2799 overlaps the sand-field run at 2690..2850 whose view § 2.1 leaves open.
A `one` row can also be a read after the copy whose previous read was after the copy too; the words do not separate that case, and on `location` 2,574 of 2,795 `one` rows with `slot_ticks` 1 score best at 0 and 65 at +1.

*Candidate rules on the words, scored on the recording's new pictures* (mean SSIM over every scored row):

| Rule | `location` (7,603 rows) | `intro` (2,314) |
|---|---|---|
| ADR 0057: `slot_clock - slot_ticks + 1` | 0.91792 | 0.92404 |
| a `stale` row at `slot_clock + 1`, else ADR 0057 | 0.91805 | 0.92411 |
| the previous row's `slot_clock + 1` | 0.90894 | 0.91749 |

The previous-row rule loses on `extra` rows (`location` 0.88651 against 0.91740, `intro` 0.91907 against 0.95429): when two passes ran between the reads, the picture is the later pass's predecessor, as ADR 0057 has it, not the earlier read's.

*The proposal on the pinned pages.*
Pairing `location`'s three `stale` pages with `slot_ticks` 1 at `slot_clock + 1` scores 1321 0.8304 to 0.8322, 2003 0.6911 to 0.8890 and 2080 0.6954 to 0.8902, and `location`'s mean over its 732 scored frames 0.9178698 to 0.9184086 (+0.0005388); no other film's pinned pairing changes.
The rule was read from the whole recording's rows before the pinned pages were scored under it, but the issue had already shown 2003 and 2080 at +1, so the pinned figure is not a held-out test.

**Verdict.**
Control, nothing adopted: a pairing change amends ADR 0057, which is the owner's call, so it is proposed in [`proposal.md`](proposal.md).
`location` 2003 and 2080 show the state of the pass their words name, as a read after that pass's copy to `A000` gives, which the words cannot show but the previous frame's words can (the `0x4A05` branch is not excluded, but alone it would show an older state).
`intro` 1343 and 2696 do not differ from their neighbours in what the words record; the later state they match sits in runs where most new pictures match our render a tick or more later whatever their words, so the offset is between the slot clock and our scene there, which this entry does not locate.
`intro` 1508 is not in such a run (7 of 12 peaked rows in 1500..1549 best at 0); the words' dating is ruled out for it only because its best state, tick 1509, is one no slot pass had reached when it was read, and its cause is open.
The issue set no bar for these figures.

**Lives in.**
[`capture.md` § 4](../../2026-12/1504_dosbox-x-notes/capture.md#4-observed-results), [`memory-map-main.md`](../../../research/playone-exe/memory-map-main.md) (`DS:0x2240`, `CS:0x31C0`).
