# Plan: when `PLAYONE` applies a camera cut (#1624)

Written by a planner before the work; the [journal](journal.md) holds what was found.

## Hypotheses and what decides each

- **H0: the switch lands with the slots.**
  `PLAYONE` applies a `view_obj` switch in the film step that decodes its slice, and the page shows the state at `slot_clock - slot_ticks` ([ADR 0057](../../../docs/adr/0057-a-captured-page-is-paired-by-the-slot-pass-before-the-one-that-drew-it.md)); LAND 419's and BOMB 3302's mismatches came from the tag pairing ADR 0057 replaced, and the sampler stays.
  Decided by: each witness page (state at the cut tick or the tick before it) peaking at render offset 0 under the pairing as built, and a static read placing the view's write and read in one per-frame call.
- **H1: the view lags the slots by one pass.**
  Predicts the old shot on the pages at the cut tick.
- **H2: the view leads by one pass.**
  Predicts the new shot on the pages a tick before the cut.
- **H3: a per-page lag ([#826](https://github.com/neilsh/stunt-reel/issues/826)).**
  A witness peaking off 0 alone is a page-timing residual, not a cut rule.

## Steps, cheapest first

1. **Pinned data, no render.**
   List each film's cuts from `FilmTimeline::slices()`, join them to each capture's slot words, and mark the witnesses (`cut_join.py`).
2. **Profiles on the witnesses** (lavapipe).
   `mise run frame -- --software-only --film <film> --ticks <neighbours>` per witness; index agreement at offsets -3..+3 (`cut_pages.py`) and `mise run parity-probe -- register --time-reach 3 --with-props`.
3. **Static read** (`mise run re-tool`).
   The per-frame call `0x49F9`, the film step `0x3A72`, the `0x90..0x97` handler and the snapshot copy `0x39AE` and its callers: is the view the render reads written in the same call as the slots it is drawn with?
   Only if this leaves it open, a DOSBox-X trace breaking where the view is written, on LAND 410..425.

## Decision rule

- Change the sampler only if the witnesses all peak at one nonzero offset with a gain of 0.02 or more, or the static read puts the view a pass away from the slots.
  Then the change goes behind a `DBG_` switch, is swept on the seven films with the cut pages as targets, and is adopted only under the seven-film adoption rule ([`judge-a-candidate-against-a-baseline.md`](../../../docs/howto/judge-a-candidate-against-a-baseline.md)).
- Otherwise record the findings only.

## Notes rewritten

- [`framing-and-actors.md`](../../../research/parity/drawing/framing-and-actors.md) § 4 and open question 6.
- [`attribution.md`](../../../research/parity/surveys/attribution.md) open question 7 and its 3302 line; [`prop-shape-loss.md`](../../../research/parity/drawing/prop-shape-loss.md)'s 3302 share.
- [`timeline-and-ticks.md`](../../../research/formats/concepts/timeline-and-ticks.md) § 3.2's unread camera slot.
- [`memory-map-main.md`](../../../research/playone-exe/memory-map-main.md) for new offsets.

## Verification

`mise run check` with no warnings; a fresh reviewer per AGENTS.md § 3.5, recomputing each quoted figure from the journal's files.
If the sampler changes: `mise run check-rust`, the sweep, `mise run judge -- --recheck` and the comparison picture.
