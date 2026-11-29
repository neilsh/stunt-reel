# Proposal: pair a page read after its own pass's copy at the slot clock (against ADR 0057)

Status: proposed for the owner's decision on [#1232](https://github.com/neilsh/stunt-reel/issues/1232); [ADR 0057](../../../docs/adr/0057-a-captured-page-is-paired-by-the-slot-pass-before-the-one-that-drew-it.md) is unchanged.
Evidence: [the journal entry](journal.md#2026-11-29-a-page-read-after-its-own-passs-copy-shows-the-slot-clock-and-intros-1343-and-2696-lie-in-runs-our-render-dates-late).

## What changes

* **The harness records the previous frame's words.**
  Beside `slot_clock` and `slot_ticks`, `meta.json` records the two words read on the emulated frame before the kept one (say `prev_slot_clock`, `prev_slot_ticks`), both optional.
  The window pass (`window_script` in `tac/luagen.py`) reads the words on every frame of its window and the page on the frame before its first, so this keeps the words it already read on the frame before, plus one read of the two words on that lead frame; no new pass.
* **The score pairs a stale page at its slot clock.**
  When a frame's words equal the previous frame's (no slot pass ran between the two reads), its `render_tick` is `slot_clock + 1`; otherwise it is ADR 0057's `slot_clock - slot_ticks + 1`.
  A frame without the previous words keeps ADR 0057's rule, so existing captures score as now.
* **The seven references are recaptured with the new words**, or, since the full-rate recordings replay every pinned page (each page's words equal its log row's and its rows 0..184 the stream picture at its frame, on all seven films), the previous row's words are taken from them; that choice is the owner's.

## Why

The per-frame call writes the slot words before its picture reaches `A000` (`0x13EA`, then `0x0EE9`, then `0x31C0` calling `[0x2242] = 0x738C`), so a read after the copy and before the next slot pass sees the words over the picture they name, not over the previous one.
Such a read repeats the previous frame's words.
That order holds while `DS:0x488A` is nonzero; when it is zero, `je 4A4Fh` at `0x4A05` runs the swap and copy with no slot pass or render, a branch not excluded on the recordings, which could also repeat the words, though it would show an older picture, not the newer state the stale rows match.
On the full-rate recordings, new pictures on those rows match the state at `slot_clock`: 10 of 11 on `location` and 4 of 5 on `intro` where `slot_ticks` is 1.

## What it would move

* Pinned pages: three of `location`'s 745 (1321, 2003, 2080), by +0.0018, +0.1979 and +0.1948 SSIM; `location`'s mean over 732 scored frames 0.9178698 to 0.9184086 (+0.0005388), on Windows lavapipe, which gives the pinned `location` mean to 0.0000001.
* No pinned page of the other six films is stale with `slot_ticks` above 0, so their pairing and means do not change.
* On every new picture of the two recordings: `location` 0.91792 to 0.91805, `intro` 0.92404 to 0.92411.

## What it does not fix

`intro` 1343, 1508 and 2696 are not stale pages, and no rule on the words pairs them.
1343 and 2696 lie in runs where most new pictures match our render a tick or more later whatever their words.
1508 does not (its neighbours mostly match at ADR 0057's tick); it shows tick 1509, a state no slot pass had reached when it was read, cause open.

## Considered and not proposed

* **The previous frame's slot clock for every page.** It scores below ADR 0057 on both recordings (`location` 0.90894 against 0.91792, `intro` 0.91749 against 0.92404), losing on frames where two passes ran between the reads.
* **A per-page best offset.** A ceiling, not a rule, as ADR 0057 says.
