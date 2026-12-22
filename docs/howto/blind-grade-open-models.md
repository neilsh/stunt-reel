# Blind-grade an open-model PR

An open-model PR's implementer has a fresh blind grader judge every row the PR draws differently, on sheets that show no generator names, before the PR's review (#2509).
The final round is always graded by a fresh Opus, and earlier rounds may be graded by Haiku or dsh (#2739).
The maker judging its own labelled sheet passed rows that the #2272 audit later graded wrong, and Sonnet graded by the label and failed that audit's calibration; the [`sheet-grader`](../../.claude/agents/sheet-grader.md) agent carries the audit's rubric, and its sheets label each row only by number.
The [`reviewer`](../../.claude/agents/reviewer.md) blocks an open-model PR whose body has no `## Blind grades` section, but never grades sheets itself: it has read the diff, so it knows which generator drew each row.

A new family's three-row sample ([§ Three sample rows first](../open-models/README.md#three-sample-rows-first)) is not graded before Neil's go.
Its PR body's `## Blind grades` section says `Blind grades: deferred — three-row sample, grading starts after Neil's go`, which the reviewer accepts only on a draft PR that draws three rows with no go recorded.
Grading starts once Neil records his go.

## Steps

1. At the PR head, draw the ids whose drawing the diff changes (rows added or changed under `data/open/props/` or `data/open/packs/`, or every id a changed generator, recipe or pack model draws):

   ```bash
   mise run blind-sheet -- draw --ids 0x07CC,0x07CE,0x0641 --tile 160
   ```

   It writes `build/scratch/blind/blind-01.png`, `blind-02.png`, ... (10 rows each, `--rows` to change) and `key.csv`, shuffling the rows across sheets with a seed it records in the key's first line ([`blind_sheet.py`](../../python/scripts/blind_sheet.py)).
   Each row is labelled only `row NN`, and the id captions `shape-views` draws under each view are cropped off; the key maps rows back to ids, models and sources.
   It also writes a copy of each sheet under `labelled/`, every row labelled with its number and prop id, for people to read and annotate; never give a grader those.
   It needs `SUPERSET.ALL` (`mise run film:archive -- superset`), as [`mise run prop-sheet`](render-quick-stills.md#open-model-comparison-for-a-pr) does.
   A view can come out blank on both halves, and neither cause is a reason to read the game shape's geometry ([provenance](../open-models/provenance.md)).
   A sheet drawn with `--look modern` loses a shape of about 80 m radius or more entirely: `shape-views` puts the eye 100 radii away and the modern fog is total at 8 km ([#3046](https://github.com/neilsh/stunt-reel/issues/3046)), so draw with the default look.
   A very thin shape, such as a bridge's hanger span, can draw nothing in its top view at tile 160, its lines being thinner than a pixel: judge it by the side view, or draw larger, for example `mise run prop-sheet -- --ids 0x0273 --views top --tile 640`.
2. Dispatch one `sheet-grader` agent per at most 15 sheets.
   Its brief names only the sheet paths, for example `Grade these sheets: /abs/path/build/scratch/blind/blind-01.png, /abs/path/build/scratch/blind/blind-02.png.`; never name the PR, the issue, the ids, the generators or what the rows were meant to be.
   A session started before `sheet-grader.md` existed cannot dispatch it by name: dispatch a general-purpose agent on Opus instead, its brief the agent file's body below the front matter, then the sheet paths, and name that round's grader `sheet-grader (general-purpose Opus)`.
   Round kinds (#2739): the final round, the last one at the PR's head, is always a fresh Opus `sheet-grader` over every id the diff changes.
   An earlier round is optional triage: Haiku at `xhigh` effort (dispatch with `model: haiku` and effort `xhigh`, which overrides the agent file's `model: opus`; the per-dispatch effort is untested, see [docs/harness/review.md](../harness/review.md#review)) or dsh may grade it, named `sheet-grader (Haiku xhigh, non-final)` or `sheet-grader (dsh, non-final)`.
   A Haiku or dsh `ok` never skips the final round, and a Haiku or dsh flag may be fixed or ignored.
   Here dsh means the `medium` model of opencode or dsh, never opencode's `light` model ([models](../harness/models.md#notes)).
   For dsh, write a task file holding the agent file's body below its front matter, then the line `Open each sheet with your image reader. Grade these sheets: <absolute paths>`, and run `dsh headless --add-dir "$PWD/build/scratch/blind" - < <task file> > <out file>` from the repo root (`--add-dir` takes an absolute path; run `command -v dsh` first, as the cloud setup installs it), then take the CSV block from its reply.
   Through opencode, copy the sheets alone into a scratch directory (`build/scratch/blind` also holds the key), name them there in the same task file, and run `<repo>/tools/opencode/headless - < <task file> > <events file>` from that directory (its default model is the `medium` one); it opens each PNG with its read tool, and the CSV block is in the last `text` event of the JSON events.
3. Save each reply's CSV block as `build/scratch/blind/grades.csv` (append the rows of later graders under one header), then join it to the key:

   ```bash
   mise run blind-sheet -- join build/scratch/blind/key.csv build/scratch/blind/grades.csv
   ```

   It prints the counts line and a table of the rows not graded `ok`; it exits 1, naming the rows, when a row is ungraded, graded twice, not in the key, or has an unknown verdict.
4. Fix the wrong rows, then grade the fixed ids again: a fresh `draw` (it draws a new seed) and a fresh grader; a non-final round may be Haiku or dsh.
   The final round at the head is a fresh Opus `sheet-grader` over every id the diff changes, not only the fixed ones.
   A row you do not fix is waived in the PR body with a written reason.
5. Post the `labelled/` sheets in the project thread as PNGs; game-derived pictures stay out of the repository and the PR.
6. Write the PR body's section, one block per round, the last round at the PR's head (or at a commit after which nothing under the reviewer's open-model paths changed).
   The last block is the final Opus round and covers every changed id; each earlier block names its non-final grader.

   ```markdown
   ## Blind grades

   Round 1 at 0123abc, 12 ids, grader `sheet-grader (Haiku xhigh, non-final)`:
   12 rows: 9 ok, 2 wrong-look, 0 wrong-kind, 0 too-close, 0 same-lettering, 1 unsure

   | id | verdict | game | ours | model |
   |---|---|---|---|---|
   | 0x07CC | wrong-look | ... | ... | ... |
   | 0x0641 | wrong-look | ... | ... | ... |
   | 0x0642 | unsure | ... | ... | ... |

   Round 2 at 4567def, 12 ids (every id the diff changes; 0x07CC and 0x0641 fixed), grader `sheet-grader`, the final round:
   12 rows: 11 ok, 0 wrong-look, 0 wrong-kind, 0 too-close, 0 same-lettering, 1 unsure

   | id | verdict | game | ours | model |
   |---|---|---|---|---|
   | 0x0642 | unsure | ... | ... | ... |

   Waived: 0x0642 unsure — <why>
   ```

   Each row whose last grade is not `ok` gets a `Waived: 0x.... <verdict> — <why>` line; any written reason may waive a row (Neil, 2026-12-12), except a `too-close` row, which only Neil's recorded answer waives: link his comment in the `Waived:` line (#2559 D6).
   A far row copied from its near row can stray from the game's own far shape.
   Draw the near row on the same sheets: when it grades `ok` in that round, a far row flagged `wrong-look`, `wrong-kind`, `unsure` or `same-lettering` may be waived as `Waived: 0x.... <verdict> — far version of 0x...., which grades ok` (#2918); `too-close` still needs Neil.
   A PR that changes no row's drawing says `Blind grades: none — no prop draws differently` instead.

## Who grades

The final round at the PR's head is graded by a fresh Opus: a waiver rests on that round's grades, and only that round satisfies the reviewer.
Earlier rounds may be graded by Haiku at `xhigh` effort or by dsh (#2739).
Both over-flag rows that Opus passes, though they catch most of the known-wrong rows in a one-off calibration whose sample sets are not kept in the repo, so they triage and never gate.
Sonnet never grades sheets (#2272), because it graded by what a label said.
Every Claude grader is a fresh agent with only the `Read` tool, told to open only the sheet paths its brief names.
A dsh grader gets only its task file, which names the sheet paths.

## Regrade what changed since a commit

The open-model sheet audit (#2513) regrades the rows that draw differently since the last audited commit, on the same blind sheets.

1. Select the ids:

   ```bash
   mise run open-model-audit -- select --since <last audited commit> --out build/scratch/open-model-audit
   ```

   `manifest.json` lists each selected id with its reasons ([`open_model_audit.py`](../../python/scripts/open_model_audit.py)):
   `winner`, another pack or model draws it;
   `row`, its pack, composite, prop, plane or `shapes.csv` row changed;
   `pack`, the winning pack's `[pack]` table changed;
   `source`, its recipe, generator code, model file, texture, letter glyphs or glyph folder changed;
   `shared`, stunt-gen code no single recipe owns, the pack order or `palette.toml`'s anchors changed.
   A change under `open_model*` in `stunt-core` selects every `generated` id, shared stunt-gen code every recipe id and a changed anchor every id; `conservative` counts such guesses.
   A recipe that a stunt-gen file outside `recipes/` imports counts as shared code (the re-exports in `lib.rs` and the registry in `recipe.rs` aside).
   Ids removed, or drawn only as their box, are listed under `triage`.
   The census does not fully follow the `out_of_scope` paths: renderer and model-assembly code, `hills.toml`, `features.toml` and `prop_assets.toml`.
   `open_model*` files outside `open_model_gen/` are listed there as well as selecting `generated` ids, since some of that code also assembles table winners' shapes.
   Read them and judge whether to draw more ids.
   `--all` selects every mapped id, to set a new baseline, and `--pack-drawn` lists `generated` and `box` ids as `carried` instead, keeping their grades.
   Ask Neil before grading more than about 300 ids.
2. Draw from a clean checkout at the manifest's `at`, with `SUPERSET.ALL` built:

   ```bash
   mise run open-model-audit -- draw build/scratch/open-model-audit/manifest.json
   ```

   It draws batches of 150 ids into `coordinator/batch-NN/` and copies each batch's blind sheets to `grader/batch-NN/`.
   A rerun resumes at the first batch with no key.
3. Dispatch one fresh Opus `sheet-grader` per batch, its brief naming the sheets in `grader/batch-NN/`, and join each reply with `mise run blind-sheet -- join <out>/coordinator/batch-NN/key.csv <grades.csv> --all`.
4. File each `wrong-kind`, `wrong-look`, `too-close` and `same-lettering` row on its family issue, one comment per id per audit revision.
5. Record the manifest's `since` and `at` in the run's work folder; `at` is the next run's `--since`.
   Sheets and keys stay out of git ([`NOTICE.md`](../../NOTICE.md)).
