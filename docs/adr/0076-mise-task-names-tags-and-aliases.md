# Mise tasks are named for reading, tagged by file and renamed behind aliases

## Status

Accepted 2026-12-22 ([#3007](https://github.com/neilsh/stunt-reel/issues/3007), Neil's choice of the plan with a few renames).

## Context

The repository had 161 tasks in one `mise.toml`, with descriptions of up to 1,233 characters.
[#1773](https://github.com/neilsh/stunt-reel/issues/1773) grouped them by a `[group]` prefix on each description and renamed none.

## Decision

* **A new or renamed task is `family:name`, or one word that is clear alone.**
  Existing hyphen names otherwise stay.
* **Tasks live in `mise-tasks/`, one file per area, and each carries one tag: its file's name.**
  `mise run help` groups by the tag.
  This replaces #1773's `[group]` prefix.
* **A renamed task keeps its old name** as a mise `alias`, or as a hidden wrapper in `mise-tasks/old-names.toml` where it became a subcommand, because an alias cannot carry one.
  `reap` keeps its name and gets no alias: `.claude/settings.json` denies `mise run reap *--force*` by name.
* **Live files use the current name.**
  `mise run tasks:refs -- --check` fails on an old or unknown one, and a `docs` test runs it.
  This replaces #1773's rule that no task is renamed.
* **A description is one sentence.**
  Usage belongs in the script's `--help`.

## Consequences

* An old name keeps working in shell history, saved notes and dated records, which are not edited.
* A new task file is listed in `mise.toml` `[task_config] includes`, which a test checks.

## Considered options

* **Rename every task to `family:name`.**
  In one run each of a 40-request quiz, agents that saw descriptions got 38 right with it and 40 without (`work/2026-12/3007_mise-tasks/plan.md`).
