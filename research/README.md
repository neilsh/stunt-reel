# Research Notes: Where Each Finding Goes

`research/` records what the original game does and how our render differs from it.
What we build from it (goals, invariants, architecture, decisions) lives in [`docs/`](../docs/).
Each finding has exactly one home, chosen by its **subject**, not by the activity that produced it.

**Provenance and licensing.**
These notes are original writing by Stunt Reel contributors and are licensed [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/) (see [`README.md` § License](../README.md#license)).
Quoted third-party material and cited community research remain under their own terms and are not relicensed by this project.
The game-derived constants documented here — the Stunt Island master palette and the 18-entry `.SOD` scale table — are not relicensed either.
No game assets are distributed; see [`NOTICE.md`](../NOTICE.md).

## Layout

| Folder | Subject | Examples |
|---|---|---|
| [`playone-exe/`](playone-exe/) | Behaviour of `PLAYONE.EXE`: code, memory, runtime state, and the tools used to study it | [`terrain-shade.md`](playone-exe/terrain-shade.md), [`lod.md`](playone-exe/lod.md), [`memory-map.md`](playone-exe/memory-map.md) (offset tables), [`static-tooling.md`](playone-exe/static-tooling.md) |
| [`formats/`](formats/) | File formats and engine concepts shared across files; byte layouts only in the `.ksy` schemas | [`INDEX.md`](formats/INDEX.md), [`flm.md`](formats/flm.md), [`sod-opcodes.md`](formats/sod-opcodes.md), [`concepts/`](formats/concepts/) |
| [`makeone-exe/`](makeone-exe/) | Behaviour of `MAKEONE.EXE`, the film linker, as driven under an emulator (DOSBox-X at the time, see [`playone-exe/dosbox-x-legacy.md`](playone-exe/dosbox-x-legacy.md)) to produce a film's `.ALL`, and what that archive holds | [`driving.md`](makeone-exe/driving.md), [`linking.md`](makeone-exe/linking.md) |
| [`sd-exe/`](sd-exe/) | `SITools/SD.EXE`, the developers' scenery designer: image layout, segments, routine offsets. What its files mean stays in their format notes | [`image.md`](sd-exe/image.md) |
| [`stunt-exe/`](stunt-exe/) | Behaviour of `STUNT.EXE`, the authoring executable: sets, events, and the editor's file handling | [`sets.md`](stunt-exe/sets.md) |
| [`parity/`](parity/) | How our render differs from the original's, and how we measure it | [`method.md`](parity/measurement/method.md), [`metric-bench.md`](parity/measurement/metric-bench.md), [`attribution.md`](parity/surveys/attribution.md), [`hero-aircraft-placement.md`](parity/aircraft/hero-aircraft-placement.md) |
| [`parity/measurement/`](parity/measurement/) | The parity tools themselves: the loop, the metrics and how they behave, probes, report fields, backdrop bands, the error readout's graders | [`method.md`](parity/measurement/method.md), [`metric-bench.md`](parity/measurement/metric-bench.md) |
| [`parity/surveys/`](parity/surveys/) | Measurements across many films: the per-layer loss split, the corpus and vault batch surveys, the reference error readouts | [`attribution.md`](parity/surveys/attribution.md), [`batch.md`](parity/surveys/batch.md) |
| [`parity/lavapipe/`](parity/lavapipe/) | How lavapipe's pixels differ from the GPU's and between builds | [`lavapipe.md`](parity/lavapipe/lavapipe.md), [`lavapipe-builds.md`](parity/lavapipe/lavapipe-builds.md) |
| [`parity/aircraft/`](parity/aircraft/) | Where actors and aircraft differ from PLAYONE's: orientation, placement, shadow, shading | [`hero-aircraft-placement.md`](parity/aircraft/hero-aircraft-placement.md) |
| [`parity/drawing/`](parity/drawing/) | How our drawing differs from PLAYONE's: depth buffer against painter's order, vertex snapping, crossed quads, projection and camera, and where prop and terrain loss lies | [`render-model.md`](parity/drawing/render-model.md), [`painter-order.md`](parity/drawing/painter-order.md) |
| [`parity/film-scenes/`](parity/film-scenes/) | Scenes in particular films that PLAYONE shows and we did not, and why a film's mask IoU was low | [`film-segments.md`](parity/film-scenes/film-segments.md) |
| [`render-perf/`](render-perf/) | How fast our renders run, headless and in the browser, and how we time them: render time, workers, draw cost, timing noise, instruction counts | [`lavapipe-render-time.md`](render-perf/lavapipe-render-time.md), [`lavapipe-timing-noise.md`](render-perf/lavapipe-timing-noise.md) |
| [`parity/readouts/`](parity/readouts/) | The error-readout baseline: one `readout.json` per reference film (grades only) and `baseline.toml` naming the commit and adapter they came from; `calibrations.toml` lists the graders that passed calibration | [`baseline.toml`](parity/readouts/baseline.toml) |
| [`parity/error-examples/`](parity/error-examples/) | The only images kept in `research/`: error-category example sheets, indexed by [`parity/error-categories.toml`](parity/error-categories.toml). Every other comparison image a note cites lives in a work folder's `images/` | [`work/README.md`](../work/README.md#images) |

A source card records a *document* rather than a subject; these live beside this file, e.g. [`handbook.md`](handbook.md) for the retail handbook.

To find a note rather than place a finding, read [`MAP.md`](MAP.md): every note by folder with its one-line summary, regenerated by `mise run fix`.

## Routing rule

1. **A fact about the original goes to the note for its subject.**
   "The player Gouraud-shades a `GVPOLY` polygon's index" belongs in `playone-exe/terrain-shade.md`; "a `.ALL` chunk is a copy of a `RES` item" belongs in `formats/all.md`.
   It does not stay in the journal of the experiment that found it.
2. **A fact about our render's residual goes to `parity/`,** in the note for that residual (where the loss sits, framing and camera, the hero aircraft, mismatched film segments), in the subfolder for its subject.
   A finding about how fast a render runs, or how we time it, goes to `render-perf/`.
3. **Every experiment leaves a journal entry in its work folder** ([`work/README.md`](../work/README.md#journal-entries)), and the finding's provenance line links that entry's heading.
4. **Facts stay here; procedures go to `docs/howto/`.**
   A note holds reference and explanation: how the original works, where our render differs from it, and the quality of the evidence (DAC lag, torn pages, recapture noise), since that decides which captures count.
   A tool evaluation is such a fact and stays with what the tool studies, as `playone-exe/static-tooling.md` does for `PLAYONE.EXE`.
   Steps for running our tools are how-to: they go to `docs/howto/<task>.md`, one task per file, and a skill links them rather than repeating them.
   This governs new procedures, and existing ones as their notes are distilled.
5. **A handoff lives in the work folder's README,** or on the issue when there is no folder.
   Open questions about a subject go under its note's `Open questions` heading.
6. **Superseded content is replaced, not kept beside the new result.**
   Its history is the journal entry and git.
7. **A finding that needs a code fix is recorded on the fix's branch,** cut from `main`, after checking the open PRs that touch the same note.
   A verification branch keeps only its journal entry, stacked on the fix branch when it links a note the fix adds.

New offsets also update the appropriate table in the memory-map files that [`memory-map.md`](playone-exe/memory-map.md) lists (`# [MEM-*]` anchors); new format facts follow [`formats/INDEX.md`](formats/INDEX.md).
Evidentiary tiers are defined in [`docs/SPEC.md` § 2.4](../docs/SPEC.md#24-evidentiary-tiers--contract-anchor-system).

## Note shape

Begin each note with a frontmatter block holding `summary:`, one sentence of at most 200 characters saying what the note establishes; [`MAP.md`](MAP.md) is built from it.
Follow [`playone-exe/startup.md`](playone-exe/startup.md) for structure (addresses, register states, flowcharts, tables).
End each finding with a provenance line that links the journal entry it came from, written inline:

```markdown
_Source: [2026-11-07: lens zoom](../../work/2026-11/123_lens-zoom/journal.md#2026-11-07-lens-zoom)._
```

End each subject note with two headings, since the link check finds a Ruled out section by its heading:

- **`Ruled out`:** hypotheses tested and rejected, one or two lines each: what was tried, the score or observation, the verdict, and its journal link.
- **`Open questions`:** open work in priority order.

The notes are published as the research site ([`site/`](../site/published.toml), built by `mise run site`).
A note needs a `# ` heading, or front matter with `title:`, or the site build fails.
Give it a file name in `[A-Za-z0-9-]`: the build fails when a published page links to a note named otherwise.
Move a note with `git mv`, then run the link checker (`mise run test-py-docs`, which also checks the frozen work records) to find links to repair; a published note whose page URL changes needs its `[[redirect]]` entry added to [`site/redirects.toml`](../site/redirects.toml) by hand.

Give a note whose title is longer than 40 characters a shorter `sidebar_label:` in its front matter for the sidebar; the page keeps its full title.

Headings carry no evidentiary tier tag, so links survive a tier promotion; state the tier in the section's first line.
Anchor tokens (`# [FMT-*]`, `# [MEM-*]`) stay in headings.

## Size

Keep each note under about 32 KB so one read covers it; `mise run doc-health` lists the notes over it, and `mise run pr-lint` notes a branch that grows one past it.
When a note grows past that, distill it with the [`distilling-notes`](../.agents/skills/distilling-notes/SKILL.md) skill to about three quarters of the budget, so it has room for the next finding, and if it is still over, split it by subject (for example `sod.md` / `sod-opcodes.md`), not by date.
A finding that would push a note over goes to the note for its narrower subject, a new one if need be, rather than growing this one.
Generated tables (`formats/sod-opcode-coverage.md`) are exempt.
