"""Start a work item's folder under ``work/``, or list every work folder with its status.

A work item is a GitHub issue. Its folder is ``work/<YYYY-MM>/<issue>_<slug>/``, named for the
month the work started, and the README's frontmatter is the folder's record
(``stunt_reel.work_items`` holds the rules).

``new <slug> --issue N`` makes this month's folder for issue N, its README titled as the issue
is; when ``gh`` cannot give the title, the README takes the slug and one note on stderr says
so, and that the issue may not exist. Without ``--issue`` it needs ``gh`` to file the issue
first, titled with ``--title`` (else the slug) and labelled ``status:needs-triage``, into the repository ``gh`` targets,
and only when that is the one the ``origin`` remote names: in a fork ``gh`` can target the
upstream parent (``docs/agents/issue-tracker.md``). Filing needs ``--problem``, the issue's
body, which gains a line naming the current branch; it refuses when an open issue already has
the slug or title, ignoring case, punctuation, a plural ``s`` and a ``type(scope):`` prefix. It refuses an issue that
already has a folder, in any month.

``list`` prints one line per folder: month, folder, status, title, outcome. An issue folder's
status is its issue's, read in one ``gh`` call; when ``gh`` is missing or fails, it is
``unknown`` and one note on stderr says so. A folder with no issue is ``landed``, or
``abandoned`` when its README says ``status: abandoned``. ``--status`` keeps the folders with
that status.

Usage: ``mise run work -- new <slug> (--issue N | --problem TEXT [--title TEXT])`` or ``mise run work -- list [--status
active|landed|abandoned]``; either takes ``--root DIR`` for a work root other than ``work/``.
Exit status: ``0`` on success, ``1`` when ``new`` cannot make the folder or ``list`` finds a
folder that breaks the layout, ``2`` for bad arguments.
"""

from __future__ import annotations

import argparse
import json
import re
import subprocess
import sys
from datetime import date, datetime
from pathlib import Path

import labels

from stunt_reel.work_items import (
    ISSUE_PAGE,
    MONTH_PATTERN,
    WORK_ROOT,
    Runner,
    WorkFolderError,
    folder_name,
    issue_statuses,
    readme_text,
    run_command,
    scan,
)

STATUSES = ("active", "landed", "abandoned")
_ISSUE_URL = re.compile(r"/issues/([1-9][0-9]*)$")
# A Conventional Commit `type(scope)!: ` at the start of an issue title.
_TITLE_PREFIX = re.compile(r"^[a-z]+(?:\([^)]*\))?!?: ")
# `owner/name` at the end of a remote URL: https, ssh (`git@host:owner/name.git`) or a proxy.
_REMOTE_REPO = re.compile(r"([^/:]+/[^/:]+?)(?:\.git)?/?$")


class _RefusedError(Exception):
    """`new` cannot go on; the message says why."""


def create_folder(slug: str, issue: int, title: str, today: date, root: Path) -> Path:
    """Make ``<root>/<today's month>/<issue>_<slug>/README.md`` and return the folder.

    The README's frontmatter holds *title*, *today* as ``started``, *issue* and an empty
    ``outcome``. Raises WorkFolderError for a bad slug or issue or a title that is not one
    non-blank line, and FileExistsError when *issue* has a folder in any month.
    """
    name = folder_name(issue, slug)
    readme = readme_text(title, today, "", issue=issue)
    _refuse_a_second_folder(root, issue)
    path = root / today.strftime("%Y-%m") / name
    path.mkdir(parents=True)
    (path / "README.md").write_text(readme, encoding="utf-8", newline="\n")
    return path


def main(
    argv: list[str] | None = None, run: Runner = run_command, today: date | None = None
) -> int:
    """Run ``new`` or ``list`` from *argv*, with *run* for gh and git and *today* as the date."""
    parser = _parser()
    args = parser.parse_args(argv)
    if args.command == "new":
        if args.issue is None and not (args.problem or "").strip():
            parser.error("new: filing an issue needs --problem, the problem or question it states")
        if args.issue is not None and args.problem is not None:
            parser.error("new: --problem files a new issue, so it cannot go with --issue")
        return _new(
            args.slug,
            args.issue,
            (args.title, args.problem),
            args.root,
            run,
            today or datetime.now().astimezone().date(),
        )
    return _list(args.root, args.status, run)


def _parser() -> argparse.ArgumentParser:
    parser = argparse.ArgumentParser(
        prog="mise run work --",
        description=__doc__,
        formatter_class=argparse.RawDescriptionHelpFormatter,
    )
    common = argparse.ArgumentParser(add_help=False)
    common.add_argument(
        "--root", type=Path, default=WORK_ROOT, help="the work root (default: work/)"
    )
    commands = parser.add_subparsers(dest="command", required=True)
    new = commands.add_parser(
        "new", parents=[common], help="make this month's folder for an issue, filing one if none"
    )
    new.add_argument("slug", help="lowercase kebab-case, as in docs-streamline")
    source = new.add_mutually_exclusive_group()
    source.add_argument("--issue", type=int, help="the issue's number; without it, file one")
    source.add_argument("--title", help="the filed issue's and README's title (default: the slug)")
    new.add_argument("--problem", help="the filed issue's body: the problem or question it states")
    listing = commands.add_parser("list", parents=[common], help="list work folders")
    listing.add_argument("--status", choices=STATUSES, help="keep folders with this status")
    return parser


def _new(
    slug: str,
    issue: int | None,
    filing: tuple[str | None, str | None],
    root: Path,
    run: Runner,
    today: date,
) -> int:
    title, problem = filing
    try:
        folder_name(issue, slug)
        if issue is None:
            title = title or slug
            readme_text(title, today, "")  # a title create_folder would refuse must not file gh
            issue = _file_issue(slug, title, problem or "", run)
        else:
            _refuse_a_second_folder(root, issue)
            title = _issue_title(issue, slug, run)
        path = create_folder(slug, issue, title, today, root)
    except (WorkFolderError, FileExistsError, _RefusedError) as error:
        print(f"work: {error}", file=sys.stderr)
        return 1
    print(f"created {path / 'README.md'}")
    return 0


def _issue_title(issue: int, slug: str, run: Runner) -> str:
    """Issue *issue*'s title as gh gives it; else *slug*, with one line on stderr saying why."""
    # REST, not `gh issue view`: a cloud session's proxy refuses the GraphQL that `gh issue` uses.
    # The issues route also answers for a pull request, which this refuses as `gh issue view` did.
    view = [
        "gh",
        "api",
        f"repos/{{owner}}/{{repo}}/issues/{issue}",
        "--jq",
        "{title, pull_request}",
    ]
    reason = "`gh api` answered without an issue's title"
    try:
        answer = json.loads(_output(run, view))
        title = answer["title"]
    except _RefusedError as error:
        reason = str(error)
    # ValueError is malformed JSON; KeyError and TypeError are JSON of another shape.
    except ValueError, KeyError, TypeError:
        pass
    else:
        if answer.get("pull_request") is not None:
            reason = f"`gh api` found pull request {issue}, not an issue"
        elif isinstance(title, str):
            return title
    reason = " ".join(reason.split())
    print(
        f"work: {reason}; titled the README with the slug, {slug!r}: retitle it. Issue {issue} "
        "may not exist: if its number is mistyped, delete the new folder and make it again with "
        "the right number.",
        file=sys.stderr,
    )
    return slug


def _file_issue(slug: str, title: str, problem: str, run: Runner) -> int:
    """File an issue titled *title*, its body *problem*, where gh targets.

    Refuses unless that is origin's repository, and when an open issue there has *slug* or
    *title* already.
    """
    # REST throughout, as in _issue_title: `gh repo view` and `gh issue create` use GraphQL.
    target = _output(run, ["gh", "api", "repos/{owner}/{repo}", "--jq", ".full_name"]).strip()
    remote = _output(run, ["git", "remote", "get-url", "origin"]).strip()
    origin = match[1] if (match := _REMOTE_REPO.search(remote)) else remote
    if target.lower() != origin.lower():
        raise _RefusedError(
            f"gh would file the issue in {target}, but origin is {origin}: run "
            f"`gh repo set-default {origin}`, or file the issue yourself and pass --issue"
        )
    _refuse_a_duplicate(target, slug, title, run)
    filed = f"Filed by `mise run work -- new {slug}`"
    try:
        branch = _output(run, ["git", "branch", "--show-current"]).strip()
    except _RefusedError:
        branch = ""
    if branch:
        filed += f" on branch `{branch}`"
    filed += "."
    if title == slug:
        filed += " It is titled with the slug: retitle it as type(scope): text."
    body = f"{problem.strip()}\n\n---\n{filed}"
    create = ["gh", "api", f"repos/{target}/issues", "-X", "POST", "-f", f"title={title}"]
    fields = ["-f", f"body={body}", "-f", f"labels[]={labels.NEEDS_TRIAGE}", "--jq", ".html_url"]
    url = _output(run, [*create, *fields]).strip()
    if not (match := _ISSUE_URL.search(url)):
        raise _RefusedError(f"`gh api` printed {url!r}, not an issue URL; was the issue filed?")
    print(f"filed {url}")
    return int(match[1])


def _refuse_a_duplicate(target: str, slug: str, title: str, run: Runner) -> None:
    """Raise _RefusedError naming the open issue in *target* whose title matches *slug* or *title*."""
    wanted = {_title_key(slug), _title_key(title)}
    page = 1
    while True:
        listing = [
            "gh",
            "api",
            f"repos/{target}/issues?state=open&per_page={ISSUE_PAGE}&page={page}",
            "--jq",
            ".[] | {number, title, pull_request}",
        ]
        lines = [line for line in _output(run, listing).splitlines() if line]
        try:
            issues = [json.loads(line) for line in lines]
            match = next(
                (
                    issue
                    for issue in issues
                    if issue["pull_request"] is None and _title_key(issue["title"]) in wanted
                ),
                None,
            )
        # ValueError is malformed JSON; KeyError and TypeError are JSON of another shape.
        except ValueError, KeyError, TypeError:
            raise _RefusedError("`gh api` listed the open issues in an unexpected shape") from None
        if match is not None:
            raise _RefusedError(
                f"open issue {match['number']} is already titled {match['title']!r}: pass "
                f"--issue {match['number']} to make its folder, or retitle one of them"
            )
        if len(lines) < ISSUE_PAGE:
            return
        page += 1


def _title_key(text: str) -> str:
    """*text*, less a ``type(scope):`` prefix, as lowercase words with a trailing ``s`` dropped."""
    words = re.findall(r"[a-z0-9]+", _TITLE_PREFIX.sub("", text).lower())
    return "-".join(word.removesuffix("s") for word in words)


def _output(run: Runner, args: list[str]) -> str:
    """*args*' stdout through *run*; raises _RefusedError naming the command if it cannot run or fails."""
    command = " ".join(args[:3])
    try:
        return run(args)
    except OSError as error:
        raise _RefusedError(f"`{command}` cannot run, {args[0]} unavailable: {error}") from error
    except subprocess.CalledProcessError as error:
        detail = str(error.stderr or "").strip() or f"exit status {error.returncode}"
        raise _RefusedError(f"`{command}` failed: {detail}") from error


def _refuse_a_second_folder(root: Path, issue: int) -> None:
    found = (p for p in root.glob(f"*/{issue}_*") if MONTH_PATTERN.fullmatch(p.parent.name))
    if existing := next((p for p in sorted(found) if p.is_dir()), None):
        raise FileExistsError(f"issue {issue} already has a work folder: {existing}")


def _list(root: Path, wanted: str | None, run: Runner) -> int:
    try:
        folders = scan(root)
    except WorkFolderError as error:
        print(f"work: {error}", file=sys.stderr)
        return 1
    statuses = issue_statuses((f.issue for f in folders if f.issue is not None), run)
    if statuses is None:
        print(
            "work: gh unavailable or signed out, so issue status shows as unknown", file=sys.stderr
        )
        statuses = {}
    rows = []
    for folder in folders:
        if folder.issue is None:
            status: str = folder.status or "unknown"
        else:
            status = statuses.get(folder.issue, "unknown")
        if wanted is None or status == wanted:
            rows.append((folder.month, folder.path.name, status, folder.title, folder.outcome))
    widths = [max((len(row[column]) for row in rows), default=0) for column in range(4)]
    for row in rows:
        cells = [cell.ljust(width) for cell, width in zip(row[:4], widths, strict=True)]
        print("  ".join([*cells, row[4]]).rstrip())
    return 0


if __name__ == "__main__":
    sys.exit(main())
