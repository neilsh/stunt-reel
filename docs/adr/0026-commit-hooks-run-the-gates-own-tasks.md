# Commit hooks run through prek, calling the gate's own tasks

## Status

accepted. Amended 2026-11-05: `crlf-check` repairs a CRLF-only working copy (below). Amended
2026-11-08: `check-work-frozen` holds a frozen work folder to its outcome (below). Superseded in
part 2026-11-09 by [ADR 0044](0044-commit-messages-carry-no-gate-line.md): the commit-msg hook
checks the subject only, with no gate line. Amended 2026-11-13: two shebang built-ins (below).
Amended 2026-11-15: `crlf-check` is removed, and CI checks the pull request title, not every
commit (below). Amended 2026-11-16: the whitespace built-ins replace
`diff-check`, and six more built-ins join (below).
Amended 2026-11-18 by [ADR 0049](0049-a-sweeps-figures-file-is-written-with-tomli-w.md):
`check-added-large-files` skips a sweep's figures file, `work/*/*/sweeps/*.toml`.
Amended 2026-11-29: a second `check-added-large-files` instance caps a committed video under a
work folder's `images/` at 2 MB (below).
Amended 2026-12-04: that cap is 5 MB (below).
Amended 2026-12-22: `lint-secrets` scans for secrets (below).
Supersedes
the `staged` plan that
[#32](https://github.com/neilsh/stunt-reel/pull/32) added to
[`gate.py`](../../python/scripts/gate.py); keeps that change's committed `.githooks/` and its
installation by `mise run init`. Reverses the deletion of `.pre-commit-config.yaml` recorded in
[`review-dsh-friction-salvage.md`](../../work/2026-10/review-dsh-friction-salvage/review-dsh-friction-salvage.md) on the
condition that removed it: the hooks hold no copy of the gate.

## Context

The repository once shipped a `.pre-commit-config.yaml`. Nothing installed or ran it, and it
pinned ruff `0.9.1` while the gate ran `0.17.1`. It was deleted for the reason
[ADR 0014](0014-the-gate-is-one-ordered-script.md) gives: a second copy of the gate drifts.

#32 then added a committed pre-commit hook: `mise run init` points `core.hooksPath` at
`.githooks/`, whose `pre-commit` runs `mise run pre-commit`, which ran `gate.py staged`. That plan
read the staged paths, ran `fmt-check-py` and `lint-py` (and `test-docs` when Markdown was
staged) and `git diff --cached --check`. It is a small hook runner of the repository's own, and
it has two gaps:

- **It checks the working tree, not the commit.** `gate.py staged` lists the staged paths and
  then runs ruff over the tree as it stands, so an unstaged edit can fail a clean commit or pass
  a broken one.
- **Each new check is code.** Choosing steps by file type, and checks such as large files or
  Windows-illegal names, are Python branches with their own tests.

[prek](https://github.com/j178/prek) is a single-binary, pre-commit-compatible hook runner. Before
a default run it saves unstaged changes to a patch, checks the index out over the tree
(`git checkout --`), runs the hooks, and reapplies the patch (prek 0.5.5 `src/cli/run/stash.rs`),
so hooks see what is being committed. It selects hooks by file type from configuration and ships
native built-in checks that need no network or Python environment.

## Decision

prek runs the commit-time checks; `gate.py` stays the gate.

- **Installation is unchanged.** `.githooks/pre-commit` still chains to an untracked hook and then
  runs `mise run pre-commit`; `mise run init` still sets `core.hooksPath`. The `pre-commit` task
  now runs `prek run --quiet --config prek.toml`. No `prek install`: the committed hook is the shim, and
  because `core.hooksPath` is relative, a checkout of an older branch runs that branch's own
  `.githooks/`.
- **`prek.toml` holds the plan.** Every local hook is exactly `mise run <task>` for a leaf task of
  [`mise.toml`](../../mise.toml), with `pass_filenames = false`, so each command is still defined
  once. A hook fires on its file types, or on every commit with `always_run = true`:

  | hook id | entry | fires on |
  | --- | --- | --- |
  | `diff-check` | `mise run diff-check` (`git diff --cached --check`) | every commit (`always_run`; removed 2026-11-16) |
  | `crlf-check` | `mise run crlf-check` (`check_crlf.py`, deleted 2026-11-15) | every commit (`always_run`) |
  | `fmt-check-rust` | `mise run fmt-check-rust` | `types = ["rust"]` |
  | `fmt-check-py` | `mise run fmt-check-py` | `types = ["python"]` |
  | `lint-py` | `mise run lint-py` | `types = ["python"]` |
  | `test-docs` | `mise run test-docs` | every commit (`always_run`) |
  | `check-work-frozen` | `mise run check-work-frozen` ([`check_work_frozen.py`](../../python/scripts/check_work_frozen.py)) | every commit (`always_run`) |
  | `lint-secrets` | `mise run lint-secrets` (gitleaks, added 2026-12-22) | every commit (`always_run`) |

  prek passes no deleted file to a hook, so a commit that only deletes a linked page would skip a
  hook filtered to Markdown; `test-docs`, `diff-check` and `crlf-check` therefore run on every
  commit. `check-work-frozen` reads the whole index against `HEAD`, so it too runs on every
  commit; the gate repeats it for the branch (`tests/test_work_frozen.py`, a docs test).
  `fmt-check-rust` is new: #32's plan checked no Rust. The rest are prek built-ins that back a rule
  this repository already states:

  | hook id | rule it backs |
  | --- | --- |
  | `check-added-large-files` | asset isolation `[I7]`: no game binaries in Git |
  | `check-illegal-windows-names`, `check-case-conflict` | the gate and the capture tooling run on Windows |
  | `check-merge-conflict` | union-merged append-only files ([AGENTS.md, Committing](../../AGENTS.md#committing)) must not keep markers |
  | `check-toml`, `check-yaml` | `mise.toml`, `pyproject.toml`, `.github/` and `.coderabbit.yaml` are configuration |
  | `detect-private-key` | the repository is public ([ADR 0015](0015-publication-with-a-documented-palette-exception.md)) |
  | `trailing-whitespace`, `end-of-file-fixer` | `.editorconfig` (final newline, trimmed trailing whitespace); in Markdown, where `.editorconfig` keeps trailing whitespace, `--markdown-linebreak-ext=md` lets only a two-space hard break through; they replace `diff-check` |
  | `check-symlinks`, `destroyed-symlinks` | `.claude/skills` is a committed symlink, which a Windows checkout without `core.symlinks` turns into a text file; `destroyed-symlinks` reads `git status`, so it guards the commit and passes unread in CI |
  | `fix-byte-order-marker` | PowerShell 5.1 can write a UTF-8 BOM (`Out-File -Encoding utf8`); a UTF-16 file is not caught; run with `--check`, like the whitespace pair, with the same exemptions |
  | `check-json` | the tracked `.json` configuration and fixtures |
  | `check-vcs-permalinks` | a GitHub `blob` link with a line anchor (`#L<n>`) must name a commit, not a branch, since the lines move; `work/` is exempt |
  | `forbid-new-submodules` | the repository has none |
  | `check-shebang-scripts-are-executable`, `check-executables-have-shebangs` | Linux CI's ruff fails a script whose shebang and executable bit disagree (`EXE001`), which a Windows checkout cannot see; these read git's staged mode there (added 2026-11-13, #461) |

  No hook rewrites files: the two fixers run with `--check`, which reports and writes nothing, and
  the fix for a format failure is `mise run fmt`. They skip `tests/fixtures/` (byte-exact test
  inputs) and `work/` (dated records, frozen) through a per-hook `exclude`, never a top-level one,
  which would also hide those paths from `check-added-large-files` and `detect-private-key`.
- **`gate.py staged` is removed** with its constants, its log path and its tests; `gate.py` runs
  only `all`, `rust` and `py` again.
- **CI runs the hooks' extra checks.** The `quality` job installs prek and runs it with the
  local hooks skipped (`SKIP=diff-check,crlf-check,fmt-check-rust,fmt-check-py,lint-py,test-docs`): the gate
  it already runs covers the format, lint and doc checks, and `diff-check` reads an index that is
  empty in CI, so `check-merge-conflict` stands in for its conflict markers (the current list is
  in the 2026-12-22 amendment). CI stages nothing and
  is not mid-merge, so `check-added-large-files` takes `--enforce-all` and `check-merge-conflict`
  takes `--assume-in-merge`; without them both pass a commit unread. A pull request is checked
  over `--from-ref origin/<base>`, a push to `main` over `--from-ref <previous tip>` (admins may
  push there without a pull request), and a manual run over `--all-files`. A commit made with
  `--no-verify` or without hooks no longer reaches `main`
  unchecked for the built-ins.
- **prek is pinned in `mise.toml`** like every other tool; the hooks carry no versions.
- **The commit message has its own hook, outside prek** (added 2026-11-04). Two commits on #160
  lacked the gate line AGENTS.md's Committing rules ask for and only a reviewer noticed. `.githooks/commit-msg` dispatches
  `mise run commit-msg-check -- <file>`
  ([`check_commit_msg.py`](../../python/scripts/check_commit_msg.py)): a Conventional Commit
  subject, and a line naming `mise run check` in any body (the gate line, dropped by
  [ADR 0044](0044-commit-messages-carry-no-gate-line.md)). It stays out of `prek.toml`, whose
  local hooks take no file and run at pre-commit. CI runs the same task over a pull request's own
  commits (`--range origin/<base>..HEAD`), not over `main`, whose squash merges GitHub writes.
  Amended 2026-11-05: in a range it skips, with a line naming why, a failing commit whose
  non-empty patch `git cherry` finds in the base or that `gh` lists in a merged pull request into
  this repository other than `--pr` (not one merged inside a fork, which nothing here checked),
  since a branch stacked on a squash-merged parent keeps the parent's reviewed commits (#228
  failed on #224's); without `gh` it checks every commit, as before. Rejected: rewriting the
  branch, which needs a force-push the repository forbids; checking only first-parent commits,
  which still include the parent's; and `git cherry` alone, since a squash of several commits is
  patch-equivalent to none of them. Consequences: CI calls the GitHub API only for a failing
  commit; offline, or after a 30-second `gh` timeout, it checks every remaining commit; and a
  commit merged in another pull request is trusted to have been checked there.

## What enforces this

- [`tests/test_prek_config.py`](../../tests/test_prek_config.py) reads `prek.toml` and fails the
  gate if a local hook's entry is not `mise run <task>` for a leaf task of `mise.toml`, if a local
  hook sets any key beyond `id`, `name`, `entry`, `language`, `pass_filenames`, `types` and
  `always_run`, if the hook or built-in sets differ from the tables above, if a repository
  other than `local` or `builtin` appears, or if the `pre-commit` task stops running prek.
- A prek integration test ([`tests/test_prek_hooks.py`](../../tests/test_prek_hooks.py)) builds a
  scratch repository, stages a valid TOML file, leaves a broken edit unstaged, and asserts
  `prek run` passes and the edit survives; the reverse must fail. The same file holds CI's `SKIP`
  list to the local hook ids. It runs
  where prek is installed and is required in CI (`STUNT_REQUIRE_PREK=1`), the way
  `STUNT_REQUIRE_KSC` guards the schema test.

## Considered Options

- **Keep `gate.py staged` and add the missing checks to it.** Rejected: more of the repository's
  own runner to maintain, and it still checks the working tree, not the commit.
- **Keep #32's runner and call prek from `.githooks/pre-commit` for the built-ins only.**
  Rejected: two runners in one hook, and the working-tree gap stays.
- **`prek install` into `.git/hooks`.** Rejected: `core.hooksPath` turns those hooks off, and the
  shared hooks directory fails commits in checkouts without `prek.toml` unless installed with
  `--allow-missing-config`. The committed `.githooks/` has neither problem.
- **Hooks that call the tools directly on the staged files** (`uv run ruff check {files}`).
  Rejected: a second argument list beside the mise task is the drift being avoided.
- **Upstream hook repositories** (`astral-sh/ruff-pre-commit` and others). Rejected: a second
  version pin kept in step by hand, which is the deleted file.
- **Move the untracked noreply `pre-push` check into prek.** Not taken here: whether that policy
  is tracked is a separate decision. `.githooks/pre-push` still chains to it.

## Consequences

- A commit runs the checks that match its staged files, against the staged content, with the
  gate's tool versions. Untracked files are not stashed, so a whole-tree step such as ruff still
  sees untracked `.py` files, as before.
- The hook runs prek with `--quiet`, so a passing commit prints nothing past mise's task line
  and a failing hook prints its id, exit code and output; #32's one-line-per-step report and
  `target/pre-commit.log` go away with `gate.py staged`.
- prek is a required tool for every checkout that runs `mise run init`, and for CI.
- `git commit --no-verify` skips the hooks. The gate covers the gate-step hooks and the CI step
  covers the built-ins.
- Adding a hook means adding a leaf task or choosing a built-in, then updating this record and
  the hook test.

## Amendment 2026-11-05: `crlf-check` repairs a CRLF-only working copy

`crlf-check` is the single exception to "No hook rewrites files". When a staged text file's
working copy equals its index blob apart from line endings, the hook rewrites it from the index
with `git checkout-index` and lets the commit through, so no content the commit carries changes.
A working copy that differs in anything else (unstaged edits) is still rejected and left
untouched. Rejecting a commit that was already correct cost four writers a convert-and-recommit
on 2026-11-05 ([#219](https://github.com/neilsh/stunt-reel/issues/219)).

Considered and rejected:

- **Keep rejecting.** It cost four rejected commits overnight on 2026-11-05, each for a file
  the commit already held correctly.
- **Rewrite any CRLF file to LF.** It would touch a file with unstaged edits.
- **Rely on `.gitattributes` alone.** It normalises the index, not the working copy that
  `ruff format --check` reads.
- **Write the LF bytes from Python instead of `git checkout-index`.** The result is git's own
  checkout only while no filter or attribute changes it; `checkout-index` writes what git would.

Consequences:

- The hook can now change a working copy, but only to a copy equal to the index blob, so the
  content of the commit never changes.
- A file with unstaged edits, an unstaged mode change, or a CR in its index blob is still
  rejected and left untouched.

## Amendment 2026-11-15: `crlf-check` is removed

The `crlf-check` hook, its `mise` task and `check_crlf.py` are deleted, with nothing in their
place. This supersedes the hook table's `crlf-check` row, the `SKIP` list and "`diff-check` and
`crlf-check` run on every commit" above, and the 2026-11-05 amendment's exception to "No hook
rewrites files": no hook rewrites a file again. CI's `SKIP` list is
`diff-check,fmt-check-rust,fmt-check-py,lint-py,test-docs,check-work-frozen`.

Evidence is #577's spec, in its 2026-11-15 spike:

- Six tracked files rewritten to all-CRLF pass `ruff format --check` (`line-ending = "auto"`),
  `ruff check` and `cargo fmt --check` (`newline_style = "Auto"`); both settings date from
  2026-10-17, before the hook. A file with mixed endings still fails `ruff format --check`.
- A CRLF `research/MAP.md` fails `test_research_map_is_current`, which compares its bytes.
- CRLF never reaches a commit: `.gitattributes` (`* text=auto eol=lf`) normalises what `git add`
  stores, and on 2026-11-15 `git ls-files --eol` showed none of the 955 tracked files stored with
  CRLF or mixed endings.

Consequences:

- No hook rewrites a file or rejects an all-CRLF working copy. A Python file with mixed endings
  can still fail `fmt-check-py` at commit and in the gate, and a CRLF `MAP.md` fails the gate;
  `mise run fix` is expected to repair both. No hook checks a Markdown, TOML or YAML file for
  CRLF, apart from the gate's byte-level tests (the `MAP.md` comparison and the AGENTS.md
  budget); that is harmless since the index stores LF.
- The cost the 2026-11-05 amendment fixed
  ([#219](https://github.com/neilsh/stunt-reel/issues/219)), a commit rejected for a working copy
  that differs from its index blob only in line endings, does not recur for an all-CRLF copy.
- [`docs/harness.md`](../harness.md) still tells writers to produce LF.

## Amendment 2026-11-15: CI checks the pull request title

The `--range`/`--pr` mode described under "Decision" is gone. CI's `PR title` workflow
(`.github/workflows/pr-title.yml`) runs `mise run commit-msg-check -- --subject="$TITLE"` on the
pull request's title instead, on `opened`, `edited`, `synchronize` and `reopened`. The title is
what GitHub squash-merges onto `main`, and the range check cost a `gh` lookup and a skip rule for
every branch stacked on a squash-merged parent. The local commit-msg hook is unchanged: it still
checks each commit's subject and the `Fresh-review:` trailer.

Consequences: a commit made with `--no-verify` is no longer checked in CI; only the title is. The
check binds only once the repository owner turns off rebase merging, sets squash merges' title to
"Pull request title" and adds `PR title` to the `main` ruleset's required checks (#577's spec,
section 2). A separate workflow, not a `ci.yml` job, so that `edited` does not re-run the quality
gate on every title edit.

## Amendment 2026-11-16: whitespace built-ins replace `diff-check`

`diff-check` (`git diff --cached --check`) is removed, with its mise task. `trailing-whitespace`
(`--check --markdown-linebreak-ext=md`) and `end-of-file-fixer` (`--check`) back the same rules and
`.editorconfig`, and unlike a check of the index they also run in CI over a commit range.
`check-merge-conflict` already covered conflict markers. What is lost is git's `space-before-tab`
rule. Two differences to expect: they read whole files, where `diff --check` read only added
lines; and Markdown is stricter, since `.gitattributes` once let any trailing whitespace through in
`.md` and now only exactly two spaces (a hard break) pass, so one space or three fail. prek moves to
0.5.10 with it. This supersedes the hook table's `diff-check` row, "`diff-check` and `crlf-check`
run on every commit" above, and the `SKIP` list in the 2026-11-15 amendment: CI's `SKIP` list is
`fmt-check-rust,fmt-check-py,lint-py,test-docs,check-work-frozen`.

The same amendment adds `check-symlinks`, `destroyed-symlinks`, `check-json`,
`fix-byte-order-marker --check`, `check-vcs-permalinks` and `forbid-new-submodules`.
Considered and left out: `no-commit-to-branch` (CI's push to `main` would fail it), `deny-filename-pattern`
(its fixture false positives are unchecked), `mixed-line-ending` (the index is LF already) and
`pretty-format-json` (it reformats files).

The commit-message hook, `check-work-frozen` and `test-docs` stay: no built-in checks a
Conventional Commit subject, a trailer required only when a work `spec.md` or `plan.md` changes,
or a frozen folder. Tracked in [#462](https://github.com/neilsh/stunt-reel/issues/462).

## Amendment 2026-11-29: a committed video clip is checked at 2 MB

`check-added-large-files` skips `work/<YYYY-MM>/<folder>/images/*.{mp4,webm,mkv,avi}` at its 500 KiB default, and a second instance of the hook checks those files at `--maxkb=2048`, where [`NOTICE.md`](../../NOTICE.md#illustrative-comparison-images-and-videos) allows a committed clip of at most 2 MB.
Every other file keeps the 500 KiB cap, except a sweep's figures file ([ADR 0049](0049-a-sweeps-figures-file-is-written-with-tomli-w.md)).
`.gitattributes` marks those extensions binary so no text conversion touches a clip.

## Amendment 2026-12-04: the clip cap is 5 MB

The owner raised [`NOTICE.md`](../../NOTICE.md#illustrative-comparison-images-and-videos)'s committed-clip cap from 2 MB to 5 MB so the README showcase can play at 1280x800 ([#1766](https://github.com/neilsh/stunt-reel/issues/1766)); the clip instance of `check-added-large-files` now runs at `--maxkb=5120`.

## Amendment 2026-12-22: `lint-secrets` scans the working tree for secrets

The `lint-secrets` hook runs gitleaks, with its default rules and [`.gitleaks.toml`](../../.gitleaks.toml), over the working tree on every commit.
prek sets unstaged edits aside, so a tracked file shows its staged content, and an untracked file outside the skipped paths is scanned too, so a secret in one also fails the commit.
It reads no git history, and `gitleaks dir` does not read `.gitignore`, so the config skips the ignored directories and some of the ignored files (an ignored file it does not name is scanned); [`tests/test_secret_scan.py`](../../tests/test_secret_scan.py) fails a config that skips a tracked file or misses an ignored directory of the root `.gitignore`.
It allows each false positive by one file and one text.
The default rules carry their own path allowlist, which skips images, `.bin` fixtures and `package-lock.json` files among others, and gitleaks follows no symlink.
`detect-private-key` stays.

A hook can be skipped, so CI's `lint-secrets` job runs the same task on every pull request (docs-only included) and push to `main`; it is not a required check.
The `quality` job installs no gitleaks, so its `SKIP` list is now `fmt-check-rust,fmt-check-py,lint-py,test-docs,check-work-frozen,lint-secrets`.

gitleaks is a required tool for every checkout that commits: where `MISE_AUTO_INSTALL=false`, as in a cloud session, the hook fails until it is installed, so the cloud setup installs it.

Tracked in [#2614](https://github.com/neilsh/stunt-reel/issues/2614).
