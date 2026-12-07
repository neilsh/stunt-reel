#!/usr/bin/env python3
"""Fail a branch and its pull request body on the PR defects reviewers check by hand.

Five checks, each failure a line naming what it read:

* **pin**: every ``crates = "`` pin in a ``research/parity/expected/<class>.toml`` the branch
  changes equals ``git rev-parse HEAD:crates``, and ``crates/`` is clean, as the merge bar asks.
  A file the branch leaves alone is not checked: the catch-up repin policy lets a class's pins
  lag until its next batch (#908).
* **date**: no ``YYYY-MM-DD`` added under ``work/``, ``research/`` or ``docs/``, the trees whose
  dated records carry current facts, nor in a changed work journal's heading, is later than
  today's local day; and no journal heading the branch adds to an issue work folder predates the
  folder's ``started`` date, so a folder carries one date. An issue-less folder is a migrated
  history or a distillation, whose moved-in entries are older by design.
* **body**: the body has a ``Fixes``, ``Closes`` or ``Part of #N`` line, as the merge bar also
  requires; both read the one pattern in :mod:`stunt_reel.pr_body`.
* **path**: the body names no local path, anywhere in it, inline code and fenced blocks
  included, since a leak there is still a leak.
  The rule is one sentence: *a local path is a drive path (one letter, then ``:`` and either
  slash), a UNC path, ``/Users/``, ``/c/Users/`` or ``\\Users\\`` that starts at a line start or
  after no ASCII letter or digit, and the one place it is exempt is inside a URL, which starts
  after no letter, digit, underscore, ``+``, ``.`` or ``-``, with a scheme (a letter, then one or
  more letters, digits, ``+`` or ``-``) before ``://``, or with ``file:`` or ``mailto:``, and
  runs to the next space, bracket, quote, backtick, comma, semicolon or pipe*.
  So ``a:/b`` is a drive and fails wherever it stands, ``3:/4`` is not, and a
  ``Co-Authored-By:`` footer holds no path.
  The failure names the line and the path.
* **route**: the body carries the ``Route:`` line ``docs/harness.md`` defines, exactly and in
  prose (a fenced line does not count), with the template's ``model-tier``, ``escalated`` and
  ``refactor`` values, so the per-tier rework count can be computed from merged PRs; a missing,
  prose-variant or out-of-template line fails naming the template. An escalation carries its
  reason (``gate``, ``unplanned``, ``context`` or ``review``) and a clause, and a model Neil
  named is written ``(named)``. ``--hand`` notes a route failure instead of failing it, for a
  pull request Neil wrote himself.

The **budget** note is never a failure either: it names each evergreen file
(:mod:`stunt_reel.doc_budgets`) the branch leaves over its byte budget and larger than at the merge
base, and each research note the branch changes whose ``summary:`` is over
:data:`stunt_reel.research_notes.SUMMARY_LIMIT` characters, so the finding goes to its subject's
note instead of growing this one; ``mise run doc-health`` reports the whole tree.

The **attribution** note is never a failure: the body's last line, ignoring trailing blank lines,
is :data:`stunt_reel.pr_body.ATTRIBUTION` or :data:`stunt_reel.pr_body.CLOUD_ATTRIBUTION` when a Claude Code session wrote
it, and the footer only records who wrote the PR (#1049). :func:`stunt_reel.pr_body.attribution_failures` words the
note; the CLI prints it as ``note attribution: ...`` and :func:`failures` leaves it out.

The **title** note is never a failure: a title naming ``(#N)`` whose body has no ``Fixes``,
``Closes`` or ``Part of #N`` link for that number prints ``note title: ...``, so a reader can see
what is left of the issue. The title is ``--title``'s value, else the ``pull_request.title`` of
the JSON file ``GITHUB_EVENT_PATH`` names when it parses, else absent and unremarked; the CLI
never calls GitHub. :func:`stunt_reel.pr_body.title_closure_notes` words the note.

The CLI reads the working tree of the checkout holding the working directory, so it runs in the
implementer's checkout before a push; the pin and date checks say nothing about a branch that
checkout does not hold. ``pytest -m docs`` runs :func:`pin_failures` and :func:`date_failures`
on every pull request in CI, on GitHub's merge commit: pins against the pull request head's
``crates`` tree, so a later ``crates/`` change on ``main`` does not fail them, and dates against
the runner's UTC day. ``merge_bar`` reads :func:`stunt_reel.pr_body.attribution_failures` from the body it
fetched, as a note, and checks the body's link itself through :mod:`stunt_reel.pr_body`.

Usage: ``mise run pr-lint -- [--hand] [--title TITLE] <pr-body-file> [<base>]``; the base
defaults to ``origin/main`` when it resolves, else ``main``, and ``--hand`` notes rather than
fails a route line, for a pull request Neil wrote himself. Exit status: 1 naming each failure
(an attribution or title note never counts), 0 clean, 2 for bad arguments, an unreadable body
file or a working directory outside a git checkout.
"""

from __future__ import annotations

import argparse
import json
import os
import re
import subprocess
import sys
from datetime import date, datetime
from pathlib import Path
from typing import TYPE_CHECKING

from stunt_reel.added_lines import AddedLine, added_lines, file_lines
from stunt_reel.changed_paths import ChangedPathsError, changed_paths, default_base
from stunt_reel.dataroot import REPO_ROOT
from stunt_reel.doc_budgets import is_evergreen, size_budget
from stunt_reel.expected_scores import clean_crates_tree, dirty_crates_paths
from stunt_reel.pr_body import attribution_failures, issue_links, title_closure_notes
from stunt_reel.research_notes import SUMMARY_LIMIT, note_summary
from stunt_reel.work_items import WorkFolderError, parse_folder

if TYPE_CHECKING:
    from collections.abc import Sequence

#: A generated expected-scores file the branch may repin.
_EXPECTED = re.compile(r"^research/parity/expected/[^/]+\.toml$")
#: A work folder's journal, whose ``## YYYY-MM-DD: <title>`` headings date its entries.
_JOURNAL = re.compile(r"^work/[0-9]{4}-[0-9]{2}/[^/]+/journal\.md$")
#: A pin line in an expected-scores file.
_PIN = re.compile(r'^crates = "([0-9a-f]{40})"$')
#: The trees whose dated records the future-date rule guards; code may hold a future literal.
_DATED = re.compile(r"^(?:work|research|docs)/")
#: Any ISO date, as the repository writes a dated record.
_ISO_DATE = re.compile(r"\b[0-9]{4}-[0-9]{2}-[0-9]{2}\b")
#: A journal entry's heading, ``## YYYY-MM-DD: <title>``.
_HEADING_DATE = re.compile(r"^## ([0-9]{4}-[0-9]{2}-[0-9]{2}):")
#: The ``Route:`` line ``docs/harness.md`` defines, quoted by a failure so it names the template.
ROUTE_TEMPLATE = (
    "Route: built by <model> · <tier label or no tier> · escalated: no | from <model> "
    "(<reason>: <clause>) · refactor: none | small | reviewed"
)
#: A ``Route:`` line exactly as that template gives it, with named groups for a later tally: the
#: model and its ``(named)`` mark, the tier, and the escalation's model, reason and clause.
_ROUTE = re.compile(
    r"^Route: built by (?P<model>[^·]+?)(?P<named> \(named\))? · "
    r"(?P<tier>model-tier:(?:light|medium|heavy)|no tier) · "
    r"escalated: (?P<escalated>no|from (?P<from>[^·(]+?) "
    r"\((?P<reason>gate|unplanned|context|review): (?P<clause>[^·\s][^·]*)\)) · "
    r"refactor: (?P<refactor>none|small|reviewed)$"
)
#: A URL, the only text exempt from the path rule: after no letter, digit, underscore, ``+``,
#: ``.`` or ``-`` (so ``profile:`` and ``x_file:`` are not ``file:``), a letter and one or more
#: letters, digits, ``+`` or ``-`` before ``://`` (a lone ``C:/`` is a drive; a dot ends a
#: scheme, so ``Open.C://x`` is not one), or ``file:`` or ``mailto:``, to the next space,
#: bracket, quote, backtick, comma, semicolon or pipe, so a path glued after ``)`` or a comma is
#: still read; ``*`` and ``.`` do not end a URL.
_URL = re.compile(
    r"(?<![\w+.-])(?:[A-Za-z][A-Za-z0-9+-]+://|(?:file|mailto):)[^\s()\[\]<>{}`\"',;|]*"
)
#: A local path: a drive (one letter, either slash), a UNC path (``\\host\`` or ``\\?\``) or a
#: home path, from a line start or after no ASCII letter or digit, so ``src/Users/x`` and
#: ``git@host:/x`` are not; the lookbehind, not the match's span, decides where one starts.
_PATH = re.compile(
    r"(?<![A-Za-z0-9])"
    r"(?:[A-Za-z]:[\\/]|\\\\(?:\?|[\w.$-]+)\\|/c/Users/|/Users/|\\Users\\)"
    r"\S*"
)
#: The punctuation or Markdown a failure drops from the end of the path it names.
_TRAILING = ".,;:)]}>|*_`\"'"
#: A fenced code block's opening or closing line.
_FENCE = re.compile(r"^\s{0,3}(`{3,}|~{3,})(.*)$")


def _local_today() -> date:
    """Today's local calendar day, the day ``mise run now`` reports."""
    return datetime.now().astimezone().date()


def _date_or_none(text: str) -> date | None:
    """*text* as a calendar date; None when it is not one, as a shape like 2026-13-40 is not."""
    try:
        return date.fromisoformat(text)
    except ValueError:
        return None


def body_failures(body: str) -> list[str]:
    """The failure for a body with no ``Fixes``, ``Closes`` or ``Part of #N`` line, else none."""
    if issue_links(body):
        return []
    return ["body: no `Fixes`, `Closes` or `Part of #N` line"]


def local_path_failures(body: str) -> list[str]:
    """Each local path the body names, anywhere, naming its line and text."""
    return [
        f"body: line {number} leaks a local path: {path}"
        for number, line in enumerate(body.splitlines(), start=1)
        for path in _local_paths(line)
    ]


def route_match(body: str) -> re.Match[str] | None:
    """The first prose line matching the ``Route:`` template, with its named fields, else None."""
    for _, line in _prose_lines(body):
        match = _ROUTE.match(line)
        if match is not None:
            return match
    return None


def route_failures(body: str) -> list[str]:
    """The failure when no prose line is exactly the ``Route:`` template, else none."""
    prose = _prose_lines(body)
    if any(_ROUTE.match(line) for _, line in prose):
        return []
    named = [line for _, line in prose if line.startswith("Route:")]
    if not named:
        return [f"body: no `Route:` line; it must be exactly `{ROUTE_TEMPLATE}`"]
    return [f"body: the `Route:` line is not the template `{ROUTE_TEMPLATE}`: {named[0]!r}"]


def _prose_lines(body: str) -> list[tuple[int, str]]:
    """Each body line outside a fenced block, its inline code spans blanked to spaces."""
    lines: list[tuple[int, str]] = []
    fence: tuple[str, int] | None = None
    for number, line in enumerate(body.splitlines(), start=1):
        marker = _FENCE.match(line)
        if fence is not None:
            if marker is not None and _closes_fence(marker, fence):
                fence = None
            continue
        if marker is not None:
            fence = (marker.group(1)[0], len(marker.group(1)))
            continue
        lines.append((number, _blank_code_spans(line)))
    return lines


def _closes_fence(marker: re.Match[str], fence: tuple[str, int]) -> bool:
    """Whether *marker* closes *fence*: the same character, at least as long, nothing after."""
    return (
        marker.group(1)[0] == fence[0]
        and len(marker.group(1)) >= fence[1]
        and not marker.group(2).strip()
    )


def _blank_code_spans(line: str) -> str:
    """*line* with each inline code span replaced by spaces, so a path in one is not read."""
    chars = list(line)
    index = 0
    while index < len(line):
        if line[index] != "`":
            index += 1
            continue
        run = 1
        while index + run < len(line) and line[index + run] == "`":
            run += 1
        closing = _closing_run(line, index + run, run)
        if closing is None:
            index += run
            continue
        chars[index : closing + run] = " " * (closing + run - index)
        index = closing + run
    return "".join(chars)


def _closing_run(line: str, start: int, run: int) -> int | None:
    """The index of a run of exactly *run* backticks at or after *start*, else None."""
    needle = "`" * run
    position = start
    while (found := line.find(needle, position)) >= 0:
        after = found + run
        if (found == 0 or line[found - 1] != "`") and (after == len(line) or line[after] != "`"):
            return found
        position = found + 1
    return None


def _local_paths(line: str) -> list[str]:
    """Each local path in *line* outside a URL, as the module docstring's rule reads it."""
    masked = _URL.sub(lambda match: " " * len(match.group(0)), line)
    return [match.group(0).rstrip(_TRAILING) for match in _PATH.finditer(masked)]


def pin_failures(
    repo: Path = REPO_ROOT, base: str | None = None, tree: str | None = None
) -> list[str]:
    """Each pin in an expected-scores file the branch changes that is not the ``crates/`` tree.

    *tree* defaults to ``HEAD:crates`` with ``crates/`` clean; CI passes the pull request head's.
    """
    changed = [path for path in changed_paths(repo, base) if _EXPECTED.match(path)]
    pins = [
        (path, number, match.group(1))
        for path in changed
        for number, text in enumerate(file_lines(repo, path), start=1)
        if (match := _PIN.match(text)) is not None
    ]
    if not pins:
        return []
    if tree is None:
        tree = clean_crates_tree(repo)
        if tree is None:
            return [_unclean_crates(repo)]
    return [
        f"{path}:{number}: crates {pin[:12]} is not HEAD's crates {tree[:12]}"
        for path, number, pin in pins
        if pin != tree
    ]


def _unclean_crates(repo: Path) -> str:
    """Why no pin can be confirmed against ``HEAD:crates``, naming the dirty paths."""
    dirty = dirty_crates_paths(repo)
    if dirty is None:
        return "crates/: git cannot report its working tree, so HEAD:crates cannot be confirmed"
    if not dirty:
        return "crates/: HEAD holds no crates/ tree, so no pin can equal it"
    named = ", ".join(dirty[:3]) + (", ..." if len(dirty) > 3 else "")
    return f"crates/: uncommitted changes ({named}), so no pin can equal HEAD:crates"


def date_failures(
    repo: Path = REPO_ROOT, base: str | None = None, today: date | None = None
) -> list[str]:
    """Each date the branch adds or a changed journal heading carries that breaks the day rules."""
    day = today or _local_today()
    added = added_lines(repo, base)
    failing: list[str] = []
    found = _added_dates(added) | _journal_heading_dates(repo, base, added)
    for path, number, when in sorted(found):
        if when > day:
            failing.append(
                f"{path}:{number}: {when.isoformat()} is later than the local day {day.isoformat()}"
            )
    return [*failing, *_started_failures(repo, added)]


def _added_dates(added: Sequence[AddedLine]) -> set[tuple[str, int, date]]:
    """Every ISO date on an added line under ``work/``, ``research/`` or ``docs/``."""
    found: set[tuple[str, int, date]] = set()
    for line in added:
        if not _DATED.match(line.path):
            continue
        for match in _ISO_DATE.finditer(line.text):
            when = _date_or_none(match.group(0))
            if when is not None:
                found.add((line.path, line.number, when))
    return found


def _journal_heading_dates(
    repo: Path, base: str | None, added: Sequence[AddedLine]
) -> set[tuple[str, int, date]]:
    """Every heading date of a changed journal, added or not, as ``(path, number, date)``."""
    added_sites = {(line.path, line.number) for line in added}
    found: set[tuple[str, int, date]] = set()
    for path in changed_paths(repo, base):
        if not _JOURNAL.match(path):
            continue
        for number, text in enumerate(file_lines(repo, path), start=1):
            heading = _HEADING_DATE.match(text)
            when = _date_or_none(heading.group(1)) if heading is not None else None
            if when is not None and (path, number) not in added_sites:
                found.add((path, number, when))
    return found


def _started_failures(repo: Path, added: Sequence[AddedLine]) -> list[str]:
    """Each journal heading the branch adds to an issue folder before that folder's start."""
    by_journal: dict[str, list[AddedLine]] = {}
    for line in added:
        if _JOURNAL.match(line.path) and _HEADING_DATE.match(line.text):
            by_journal.setdefault(line.path, []).append(line)
    failing: list[str] = []
    for path, lines in sorted(by_journal.items()):
        try:
            folder = parse_folder((repo / path).parent)
        except WorkFolderError as error:
            failing.append(f"{path}: {error}")
            continue
        if folder.issue is None:
            continue
        for line in lines:
            heading = _HEADING_DATE.match(line.text)
            when = _date_or_none(heading.group(1)) if heading is not None else None
            if when is not None and when < folder.started:
                failing.append(
                    f"{path}:{line.number}: heading {when.isoformat()} is before the folder's "
                    f"started date, {folder.started.isoformat()}"
                )
    return failing


def budget_notes(repo: Path = REPO_ROOT, base: str | None = None) -> list[str]:
    """Each evergreen file the branch grows past its budget, and each long summary it touches.

    A file over budget at the merge base is noted only if the branch makes it larger. A git
    failure is one note naming it.
    """
    try:
        paths = changed_paths(repo, base)
        merge_base = _git(repo, "merge-base", "HEAD", base or default_base(repo)).strip()
    except (OSError, subprocess.CalledProcessError, ChangedPathsError) as error:
        return [f"the branch could not be read: {error}"]
    notes: list[str] = []
    for path in paths:
        current = repo / path
        if not current.is_file():
            continue
        if is_evergreen(path):
            size, budget = len(current.read_bytes()), size_budget(path)
            before = _base_size(repo, merge_base, path)
            if size > budget and (before is None or size > before):
                grew = "new" if before is None else f"from {before}"
                notes.append(f"{path}: {size} bytes ({grew}), over the {budget}-byte budget")
        is_note = path.startswith("research/") and path.endswith(".md")
        is_note = is_note and current.name != "README.md" and path != "research/MAP.md"
        summary = note_summary(current) if is_note else None
        if summary is not None and len(summary) > SUMMARY_LIMIT:
            notes.append(f"{path}: summary: is {len(summary)} characters, over {SUMMARY_LIMIT}")
    return notes


def _git(repo: Path, *args: str) -> str:
    """git's standard output for *args* in *repo*; raises CalledProcessError when git fails."""
    return subprocess.run(  # noqa: S603 - this module's own git verbs and paths
        ["git", "-C", str(repo), *args],  # noqa: S607 - git from PATH
        capture_output=True,
        text=True,
        encoding="utf-8",
        check=True,
    ).stdout


def _base_size(repo: Path, merge_base: str, path: str) -> int | None:
    """The byte size of *path* at *merge_base*, or None when it did not exist there."""
    try:
        return int(_git(repo, "cat-file", "-s", f"{merge_base}:{path}").strip())
    except subprocess.CalledProcessError:
        return None


def failures(
    body: str,
    *,
    repo: Path = REPO_ROOT,
    base: str | None = None,
    today: date | None = None,
    route: bool = True,
) -> list[str]:
    """Every way the branch and its pull request *body* fail the checks, branch ones first.

    The attribution note is not one; :func:`stunt_reel.pr_body.attribution_failures` has it. *route* false leaves
    the route check out, so ``--hand`` can note it instead.

    A git failure is one failure naming it, so a caller such as ``merge_bar`` reports it rather
    than crashing.
    """
    try:
        return [
            *pin_failures(repo, base),
            *date_failures(repo, base, today),
            *body_failures(body),
            *local_path_failures(body),
            *(route_failures(body) if route else []),
        ]
    except (OSError, subprocess.CalledProcessError, ChangedPathsError) as error:
        return [f"the branch could not be read: {error}"]


def _title(explicit: str | None) -> str | None:
    """The pull request title: *explicit*, else ``GITHUB_EVENT_PATH``'s ``pull_request.title``.

    A missing event variable, an unreadable file, JSON that does not parse or no title string
    gives none, so the title note stays quiet rather than failing the run.
    """
    if explicit is not None:
        return explicit
    event = os.environ.get("GITHUB_EVENT_PATH")
    if not event:
        return None
    try:
        payload = json.loads(Path(event).read_text(encoding="utf-8"))
    except OSError, UnicodeDecodeError, json.JSONDecodeError:
        return None
    request = payload.get("pull_request") if isinstance(payload, dict) else None
    title = request.get("title") if isinstance(request, dict) else None
    return title if isinstance(title, str) else None


def main(argv: Sequence[str] | None = None) -> int:
    """Print each failure of the branch and the body file on the command line."""
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("body", type=Path, help="the pull request body file")
    parser.add_argument(
        "base",
        nargs="?",
        help="the ref changes are counted from (default: origin/main, else main)",
    )
    parser.add_argument(
        "--hand",
        action="store_true",
        help="note a route failure instead of failing, for a pull request Neil wrote himself",
    )
    parser.add_argument(
        "--title",
        metavar="TITLE",
        help="the pull request title (default: GITHUB_EVENT_PATH's pull_request.title)",
    )
    args = parser.parse_args(argv)
    try:
        body = args.body.read_text(encoding="utf-8")
    except (OSError, UnicodeDecodeError) as error:
        print(f"pr-lint: {error}", file=sys.stderr)
        return 2
    try:
        top = subprocess.run(
            ["git", "rev-parse", "--show-toplevel"],  # noqa: S607 - git from PATH
            capture_output=True,
            text=True,
            encoding="utf-8",
            check=True,
        )
    except (OSError, subprocess.CalledProcessError) as error:
        print(f"pr-lint: the working directory is not in a git checkout: {error}", file=sys.stderr)
        return 2
    found = failures(body, repo=Path(top.stdout.strip()), base=args.base, route=not args.hand)
    for line in found:
        print(line)
    for line in attribution_failures(body):
        print(f"note attribution: {line}")
    title = _title(args.title)
    if title is not None:
        for line in title_closure_notes(title, body):
            print(f"note title: {line}")
    for line in budget_notes(Path(top.stdout.strip()), args.base):
        print(f"note budget: {line}")
    if args.hand:
        for line in route_failures(body):
            print(f"note route: {line}")
    print(f"pr-lint: {len(found)} failure(s).", file=sys.stderr)
    return 1 if found else 0


if __name__ == "__main__":
    raise SystemExit(main())
