# Blind-grade an open-model PR

An open-model PR's implementer has a fresh Opus grader judge every row the PR draws differently, on sheets that show no generator names, before the PR's review (#2509).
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
   It needs `SUPERSET.ALL` (`mise run superset-all`), as [`mise run prop-sheet`](render-quick-stills.md#open-model-comparison-for-a-pr) does.
2. Dispatch one `sheet-grader` agent per at most 15 sheets.
   Its brief names only the sheet paths, for example `Grade these sheets: /abs/path/build/scratch/blind/blind-01.png, /abs/path/build/scratch/blind/blind-02.png.`; never name the PR, the issue, the ids, the generators or what the rows were meant to be.
   A session started before `sheet-grader.md` existed cannot dispatch it by name: dispatch a general-purpose agent on Opus instead, its brief the agent file's body below the front matter, then the sheet paths, and name that round's grader `sheet-grader (general-purpose Opus)`.
3. Save each reply's CSV block as `build/scratch/blind/grades.csv` (append the rows of later graders under one header), then join it to the key:

   ```bash
   mise run blind-sheet -- join build/scratch/blind/key.csv build/scratch/blind/grades.csv
   ```

   It prints the counts line and a table of the rows not graded `ok`; it exits 1, naming the rows, when a row is ungraded, graded twice, not in the key, or has an unknown verdict.
4. Fix the wrong rows, then grade the fixed ids again: a fresh `draw` (it draws a new seed) and a fresh `sheet-grader`.
   A row you do not fix is waived in the PR body with a written reason.
5. Post the `labelled/` sheets in the project thread as PNGs; game-derived pictures stay out of the repository and the PR.
6. Write the PR body's section, one block per round, the last round at the PR's head (or at a commit after which nothing under the reviewer's open-model paths changed):

   ```markdown
   ## Blind grades

   Round 1 at 0123abc, 12 ids, grader `sheet-grader`:
   12 rows: 9 ok, 2 wrong-look, 0 wrong-kind, 0 too-close, 0 same-lettering, 1 unsure

   | id | verdict | game | ours | model |
   |---|---|---|---|---|
   | 0x07CC | wrong-look | ... | ... | ... |
   | 0x0641 | wrong-look | ... | ... | ... |
   | 0x0642 | unsure | ... | ... | ... |

   Round 2 at 4567def, 1 id (0x07CC, fixed), grader `sheet-grader`:
   1 rows: 1 ok, 0 wrong-look, 0 wrong-kind, 0 too-close, 0 same-lettering, 0 unsure

   No rows other than ok.

   Waived: 0x0641 wrong-look — <why>
   Waived: 0x0642 unsure — <why>
   ```

   Each row whose last grade is not `ok` gets a `Waived: 0x.... <verdict> — <why>` line; any written reason may waive a row (Neil, 2026-12-12), except a `too-close` row, which only Neil's recorded answer waives: link his comment in the `Waived:` line (#2559 D6).
   A PR that changes no row's drawing says `Blind grades: none — no prop draws differently` instead.

## Who grades

Only Opus grades sheets: Sonnet and Haiku never do.
The grader is a fresh agent with only the `Read` tool, told to open only the sheet paths its brief names.
