# A captured page is paired by the slot pass before the one that drew it

## Status

accepted 2026-11-27 for [#1163](https://github.com/neilsh/stunt-reel/issues/1163); the owner approved the build on 2026-11-27 after the plan's pass bar held on all seven films.
Amends the pairing step of [ADR 0028](0028-a-film-has-one-capture-of-each-kind.md) and the `meta.json` fields of [ADR 0048](0048-the-python-parity-adapter-is-checked-against-a-generated-schema.md): a frame may carry two more words, and the score reads them.
Amended 2026-11-29 for [#1353](https://github.com/neilsh/stunt-reel/issues/1353): a page also pairs by its bank span; see the amendment after Considered Options.
Amended 2026-12-02 for [#1555](https://github.com/neilsh/stunt-reel/issues/1555), as the owner adopted on [#1232](https://github.com/neilsh/stunt-reel/issues/1232) on 2026-11-29: a stale page pairs at its slot clock; see the second amendment.

## Context

The score paired a captured page with the render at its tag `film_tick`, which the renderer models as the state at `film_tick - 1`.
On the seven reference films that left a tick or two of timing error on up to nearly half of a film's pages (INTRO's 161 of 347): the best offset in -2..+2 per page would have raised LOCATION by 0.0195 and INTRO by 0.0191 ([`evidence-limits.md` § 3](../../research/parity/measurement/evidence-limits.md#3-what-is-not-yet-evidence)).
Reading PLAYONE's slot pass at the kept frame found the cause the tag could not carry: the page on screen was composed by the slot pass before the one whose state a read at the kept frame sees, and the clock of that earlier pass is the slot clock minus the ticks word (`0x489A - 0x22DC`, Patch 3 `0x4220 - 0x1C62`; [`page-timing.md` § 2](../../research/playone-exe/page-timing.md#2-the-slot-words-date-a-page)).
The rule was fixed before the three held-out films were recaptured, and held on all of them ([the journal](../../work/2026-11/1163_pair-by-slot-clock/journal.md)).

## Decision

* **The harness records two words.**
  A window pass reads the slot pass's clock and the ticks word in the step that reads the page, and `meta.json` writes them per frame as `slot_clock` and `slot_ticks`, both optional (`PlayoneLayout.slot_clock`, `slot_ticks`; Patch 3's are inferred from the build's uniform `0x67A` shift, as its composed-page offsets are).
* **The score pairs by `render_tick`.**
  A frame's `render_tick` is `slot_clock - slot_ticks + 1`, the store keying the state at `T - 1` at `T`; a frame without both words, or whose ticks word exceeds its clock, takes its `film_tick`, which is the old pairing.
  The rule is `CapturedFrame::render_tick` in `stunt-parity` and `CapturedFrame.render_tick` in the Python adapter, and the scorer, `--compare`'s sheets and verdict, the Python pairing and `--retime` all use it.
* **`film_tick` stays the tag.**
  Reports, `--compare` and the judge join on it; no report field changes.
* **The seven reference captures are recaptured with the words**, index-identical to the ones they replace on every page (compared on rows 0..184, palettes equal), and `references.toml` pins their new content hashes; the `lavapipe` expected scores are repinned.

## Consequences

* The seven films gain 0.0013 to 0.0189 mean SSIM on lavapipe (+0.0132 over their 1,687 scored frames), with no change to the renderer; the repin is those figures.
  A candidate's gain is measured against the new pins, not the old ones.
* A capture made before the words, and one made with a build whose layout lacks them, scores at its tag as before, so the batch survey's captures and older references keep working; a render needs no change for either.
* The state a render draws for a page is now chosen per page, so a render must hold the ticks a capture's `render_tick`s name: the Python pipeline renders their range, not the tags'.
* The words are two reads of Patch 3 offsets inferred from the unpatched build's; the replay check (every page's rows 0..184 identical, the words equal across two recaptures) found them stable, and `slot_clock` is the tag or one below it on every page, which a wrong offset would be unlikely to give.
* The cause of the ticks word's values is not established (`[Hypothesis]`: passes run once per emulated frame against a 50 Hz clock); the rule uses the word as read.
* A reference's `references.toml` pin and its stored archive in the cloud-assets `captures` bundle move together: the bundle must be packed and uploaded with the owner's credentials before a cloud session can fetch the new references.
* Fidelity is judged on lavapipe ([ADR 0055](0055-fidelity-pins-on-lavapipe-and-agreement-is-measured-apart.md)); whether the gain holds on a GPU class is the agreement batch's to measure, and the capture's words do not depend on the renderer.

## Considered Options

* **Pair by the tag only, the old rule.** Leaves the timing error on up to nearly half of a film's pages.
* **Pair by the HUD clock (`h - dct`) or by the last slot clock at or below the HUD (`R_prev`).** Both scored below the slot clock on four of the five films that had them and equal to it at four places on TRAINTNL (CTRY, INTRO, LOCATION, BALLOON, [journal](../../work/2026-11/1163_pair-by-slot-clock/journal.md)).
* **Choose each page's best offset by score.** A ceiling, not a rule: it fits the render, picks up chance gains and cannot be applied to a page without a reference.
* **Store the derived tick instead of the words.** One field fewer, but the words are the evidence the variants above were scored from; they are kept and the rule lives in one function per adapter.

## Amendment 2026-11-29: a page pairs by its render tick and its bank span

* **The harness's previous-frame words choose word `0x12`'s span.**
  A frame may carry `prev_slot_clock` and `prev_slot_ticks`, the words read at the emulated frame before it (#1360).
  Its *bank span* is 1 when all four words are present, the ticks word does not exceed the clock, the words differ from the previous frame's, and `slot_clock - slot_ticks` is not `prev_slot_clock`; else 0 (`CapturedFrame::bank_span` and `CapturedFrame.bank_span`).
  At span 1 the render tick is drawn with word `0x12` from var 10's change over the tick before; at 0 as before ([`angle-bank.md` § 4.1](../../research/playone-exe/angle-bank.md#41-the-arm-the-reference-recording-draws)).
* **`render.json` records the span.**
  A tick may carry `bank_span` (absent means 0, the schema version unchanged), and a page pairs only with a store tick that holds its `render_tick` drawn at its span: the scorer, `--compare` and the Python pairing and `check_render` all apply it.
  The pipeline passes `--bank-span-ticks` only when a capture has span-1 pages, so a capture without the words renders and scores as before.
* **Consequences.**
  LOCATION's reference is promoted to a capture carrying the words, derived from its full-rate video log (`video-derive prev-words --replace`), and rises by +0.0028714 on Windows lavapipe ([the journal](../../work/2026-11/1353_rotor-arm-per-page/journal.md)); the `lavapipe` expected scores are repinned and the `captures` bundle repacked.
  A render made before the amendment pairs with a span-1 page no longer, so it is re-rendered, which `check_render` asks for.
  Two pages needing one render tick at two spans could not both be scored; none of LOCATION's do.

## Amendment 2026-12-02: a stale page pairs at its slot clock

* **A page whose words repeat the previous frame's pairs at `slot_clock + 1`.**
  A frame is a *stale read* when `slot_clock`, `slot_ticks`, `prev_slot_clock` and `prev_slot_ticks` are all present, the ticks word does not exceed the clock, and `(slot_clock, slot_ticks)` equals `(prev_slot_clock, prev_slot_ticks)` (`stale_read` in `stunt-parity` and the Python adapter).
  Its `render_tick` is `slot_clock + 1`, the state of the pass the words name: no slot pass ran between the two reads, so the page was read after that pass's own copy ([`page-timing.md` § 3](../../research/playone-exe/page-timing.md#3-a-read-after-its-own-passs-copy)).
  Any other frame keeps the rule above, and a stale read's bank span stays 0.
* **Consequences.**
  Only a capture with the previous words moves, and on it only the stale pages with a nonzero ticks word: with ticks word 0 the two rules name one tick.
  Of the seven references only LOCATION carries the words, and its stale pages with a nonzero ticks word are 1321, 2003 and 2080; LOCATION rises by +0.0005403 on Linux lavapipe (0.9252341 to 0.9257744), its `lavapipe` expected score is repinned, and the other six films score as before.
  A render made before the amendment may lack a stale page's new tick, so it is re-rendered, which `check_render` asks for.
