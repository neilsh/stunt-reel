---
title: "First run of the open-model sheet audit"
started: 2026-12-22
issue: 2513
outcome: "673 pack-drawn ids graded at a58bd71: 584 ok, 59 wrong-look, 3 wrong-kind, 19 too-close, 8 unsure; the 81 wrong rows filed as #2970, and a58bd71 is the next run's --since"
---

# First run of the open-model sheet audit

The first run of `mise run open-model-audit` (#2513, built by PR 2967), following [Regrade what changed since a commit](../../../docs/howto/blind-grade-open-models.md#regrade-what-changed-since-a-commit).

## Baseline

- `since`: none, because this run used `select --all --pack-drawn` (Neil's choice, 2026-12-20: grade only the pack-drawn ids and keep #2272's grades for `generated` ids).
- `at`: `a58bd71ce11b26bd5ee057f9b2aa89e1bc6ec2dd`.
  The next run passes this as `--since`.

## Scope

673 ids selected (626 `stunt-gen`, 23 `people`, 13 `sand3d`, 9 `kenney`, 2 `picks`) and 1,734 `generator` and `box` ids carried.
None were listed for triage.

## Method

`draw` cut five batches (150, 150, 150, 150 and 73 ids, 68 sheets), one fresh Opus `sheet-grader` per batch, and `blind-sheet join --all` accepted all five.
Each grader replied a verdict for every row of its batch; the grade files were retyped from the replies, the rows other than `ok` with their descriptions.
There was no second grading pass or spot check, unlike #2272.
Sheets, keys and labelled copies are in `/mnt/project-files/2513-audit/` (game-derived pictures stay out of the repository).

## Result

| Verdict | Rows |
|---|---|
| `ok` | 584 |
| `wrong-look` | 59 |
| `wrong-kind` | 3 |
| `too-close` | 19 |
| `same-lettering` | 0 |
| `unsure` | 8 |

[`findings.csv`](findings.csv) holds one row per id not graded `ok`.
The how-to asks for one comment per id on its family issue; no `area:open-models` issue was open, so the rows are filed together as #2970.
Existing waivers from the pull requests that drew these rows were not checked.

## Left open

Whether and how the audit recurs, and the Opus cap per run, are Neil's choice on #2513.
