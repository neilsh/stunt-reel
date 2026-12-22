---
title: "First run of the open-model sheet audit"
started: 2026-12-22
issue: 2513
outcome: "673 pack-drawn ids graded at a58bd71: 584 ok, 59 wrong-look, 3 wrong-kind, 19 too-close, 8 unsure; 34 wrong rows added to 8 open family issues and 47 filed as #2970, and a58bd71 is the next run's --since"
---

# First run of the open-model sheet audit

The first run of `mise run open-model-audit` (#2513, built by PR 2967), following [Regrade what changed since a commit](../../../docs/howto/blind-grade-open-models.md#regrade-what-changed-since-a-commit).

## Baseline

- `since`: none, because this run used `select --all --pack-drawn` (Neil's choice, 2026-12-20: grade only the pack-drawn ids and keep #2272's grades for `generated` ids).
- `at`: `a58bd71ce11b26bd5ee057f9b2aa89e1bc6ec2dd`.
  The next run passes this as `--since`.
- 311 of the carried ids have no row in #2272's [`findings.csv`](../2272_open-model-audit/findings.csv), so this audit keeps no grade for them, and a `--since` run selects them only when they change.

## Scope

673 ids selected (626 `stunt-gen`, 23 `people`, 13 `sand3d`, 9 `kenney`, 2 `picks`) and 1,734 ids carried (1,678 `generator`, 52 `plane`, 4 `box`).
None were listed for triage.

## Method

`draw` cut five batches (150, 150, 150, 150 and 73 ids, 68 sheets), one fresh Opus `sheet-grader` per batch, and `blind-sheet join --all` accepted all five.
Each grader's reply ran to its batch's last row number.
The rows other than `ok` were retyped from the replies, and a script wrote `ok` for every other row, so `join --all` could not catch a row that a reply skipped or that was lost in retyping.
The replies were not saved as files, so that cannot be rechecked.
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

[`findings.csv`](findings.csv) holds one row per id not graded `ok`, with the issue that now carries it.
34 wrong rows and one `unsure` row are comments on the open family issues #2941, #2870, #2689, #2593, #2819, #2523, #2592 and #2345, one comment per issue.
The other 47 wrong and 7 `unsure` rows had no open family issue and are filed as #2970.
Existing waivers from the pull requests that drew these rows were not checked.

## Left open

Whether and how the audit recurs, and the Opus cap per run, are Neil's choice on #2513.
