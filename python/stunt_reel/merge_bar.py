"""The merge bar's checks for one pull request, as report lines and reasons."""

from __future__ import annotations

import os
import re
import subprocess
from dataclasses import dataclass, field
from typing import TYPE_CHECKING, Any

from stunt_reel import pr_threads
from stunt_reel.git_env import isolated_env
from stunt_reel.pr_body import issue_links, rewritten_links

if TYPE_CHECKING:
    from collections.abc import Sequence
    from pathlib import Path

#: The only base a pull request may be armed on: a stacked PR's base has no ruleset.
BASE = "main"
#: ``author_association`` values whose comments count as the review's verdict.
TRUSTED = ("OWNER", "MEMBER", "COLLABORATOR")
#: Check-run conclusions and status states that fail a check; anything else finished is fine.
FAILED = frozenset({"FAILURE", "TIMED_OUT", "CANCELLED", "STARTUP_FAILURE", "ACTION_REQUIRED"})
FAILED_STATES = frozenset({"FAILURE", "ERROR"})
#: Status-context states that are not yet decided.
PENDING_STATES = frozenset({"PENDING", "EXPECTED"})
#: A review comment's first line: ``<reviewer> review at <sha>: <verdict>``. The SHA is one
#: the template writes, 7 to 64 lowercase hex digits, so a shorter word cannot name the head.
_REVIEW_LINE = re.compile(r"^[^:]+ review at ([0-9a-f]{7,64}): (.*)$")
#: A path under one of these prefixes, or equal to one of these files, is human-gated.
GATED_PREFIXES = ("docs/adr/",)
GATED_FILES = frozenset({"crates/stunt-core/Cargo.toml", "research/parity/references.toml"})
#: A pull request touching one of these is checked against current ``main`` before it merges.
CODE_PATHS = ("crates/", "tests/")
#: Items per page of a REST list; a shorter page is the last.
REST_PAGE = 100


def is_claude_code_cloud() -> bool:
    """True in a Claude Code cloud session (``CLAUDE_CODE_REMOTE=true``, case-insensitive)."""
    return os.environ.get("CLAUDE_CODE_REMOTE", "").lower() == "true"


@dataclass
class Pull:
    """The parts of a pull request the bar reads, the same from GraphQL and from REST."""

    head: str
    base: str
    draft: bool
    state: str
    body: str
    #: ``(author association, body)`` of each issue comment, oldest first.
    comments: list[tuple[str, str]] = field(default_factory=list)
    #: ``(name, "failed" | "pending" | "ok")`` of each check at the head.
    checks: list[tuple[str, str]] = field(default_factory=list)
    #: Every path the pull request changes, a rename's old path included.
    files: list[str] = field(default_factory=list)


def _check_state(status: str, conclusion: str) -> str:
    """A check run's ``failed``, ``pending`` or ``ok``, from its status and conclusion."""
    if status.upper() != "COMPLETED":
        return "pending"
    return "failed" if conclusion.upper() in FAILED else "ok"


def _context_state(state: str) -> str:
    """A commit status's ``failed``, ``pending`` or ``ok``."""
    if state.upper() in FAILED_STATES:
        return "failed"
    return "pending" if state.upper() in PENDING_STATES else "ok"


def newest_runs(runs: Sequence[tuple[str, str, tuple[str, int]]]) -> list[tuple[str, str]]:
    """``(name, state)`` of the newest run of each check name, in order of first appearance.

    A concurrency group cancels a superseded run, so a name often has a ``CANCELLED`` run
    followed by its passing rerun; only the newest counts, as in ``gh pr checks``. Each run
    carries ``(name, state, (start time, id))``, and the larger key is newer.
    """
    newest: dict[str, tuple[str, tuple[str, int]]] = {}
    for name, state, key in runs:
        if name not in newest or key > newest[name][1]:
            newest[name] = (state, key)
    return [(name, state) for name, (state, _) in newest.items()]


def graphql_pull(number: int) -> Pull | None:
    """Pull request *number* through ``gh pr view``; ``None`` when it does not exist."""
    fields = "headRefOid,baseRefName,isDraft,state,body,comments,statusCheckRollup"
    try:
        raw = pr_threads._gh("pr", "view", str(number), "--json", fields)
    except pr_threads.GhError as err:
        if "Could not resolve to a PullRequest" in str(err):
            return None
        raise
    checks = newest_runs(
        [
            (
                str(c.get("name") or c.get("context") or "?"),
                _context_state(c.get("state") or "")
                if c.get("__typename") == "StatusContext"
                else _check_state(c.get("status") or "", c.get("conclusion") or ""),
                (c.get("startedAt") or "", index),
            )
            for index, c in enumerate(raw["statusCheckRollup"] or [])
        ]
    )
    return Pull(
        head=raw["headRefOid"],
        base=raw["baseRefName"],
        draft=raw["isDraft"],
        state=raw["state"],
        body=raw["body"] or "",
        comments=[(c["authorAssociation"], c["body"]) for c in raw["comments"]],
        checks=checks,
    )


def _rest_pages(path: str, key: str | None = None) -> list[dict[str, Any]]:
    """Every item of the REST list at *path*, page by page by number.

    *key* names the list inside an object answer (``check_runs``); without it the answer is
    the list.
    """
    items: list[dict[str, Any]] = []
    page = 1
    while True:
        answer = pr_threads._gh("api", f"{path}?per_page={REST_PAGE}&page={page}")
        batch = (answer[key] if key else answer) or []
        items += batch
        if len(batch) < REST_PAGE:
            return items
        page += 1


def rest_pull(owner: str, name: str, number: int) -> Pull | None:
    """Pull request *number* through REST, for a cloud session; ``None`` on a 404."""
    repo = f"repos/{owner}/{name}"
    try:
        raw = pr_threads._gh("api", f"{repo}/pulls/{number}")
    except pr_threads.GhError as err:
        if "HTTP 404" in str(err):
            return None
        raise
    head = raw["head"]["sha"]
    runs = [
        (
            r["name"],
            _check_state(r.get("status") or "", r.get("conclusion") or ""),
            (r.get("started_at") or "", int(r.get("id") or 0)),
        )
        for r in _rest_pages(f"{repo}/commits/{head}/check-runs", "check_runs")
    ]
    runs += [
        (
            c["context"],
            _context_state(c["state"]),
            (c.get("updated_at") or "", int(c.get("id") or 0)),
        )
        for c in _rest_pages(f"{repo}/commits/{head}/status", "statuses")
    ]
    checks = newest_runs(runs)
    return Pull(
        head=head,
        base=raw["base"]["ref"],
        draft=bool(raw.get("draft")),
        state="MERGED" if raw.get("merged") else str(raw["state"]).upper(),
        body=raw.get("body") or "",
        comments=[
            (c["author_association"], c["body"])
            for c in _rest_pages(f"{repo}/issues/{number}/comments")
        ],
        checks=checks,
    )


def pull_files(owner: str, name: str, number: int) -> list[str]:
    """Every path pull request *number* changes through REST, a rename's old path included."""
    paths: list[str] = []
    for item in _rest_pages(f"repos/{owner}/{name}/pulls/{number}/files"):
        paths.append(item["filename"])
        if item.get("previous_filename"):
            paths.append(item["previous_filename"])
    return paths


def human_gated(paths: Sequence[str]) -> list[str]:
    """The sorted, distinct *paths* that need a reviewer or a human to decide."""
    return sorted(
        {p for p in paths if p in GATED_FILES or any(p.startswith(d) for d in GATED_PREFIXES)}
    )


def touches_code(paths: Sequence[str]) -> bool:
    """True when a path is under :data:`CODE_PATHS`."""
    return any(p.startswith(CODE_PATHS) for p in paths)


class GitError(Exception):
    """git could not read ``main``; the message names the command and git's answer."""


@dataclass
class MainState:
    """What landed on ``origin/main`` under :data:`CODE_PATHS` that a pull request lacks."""

    #: ``origin/main``'s SHA after the fetch.
    tip: str
    #: ``<sha> <subject>`` of each unchecked commit, newest first.
    since: list[str]
    #: The caller's checked SHA when it names no commit on ``origin/main``.
    unknown: str | None = None


def _git(repo: Path, *args: str) -> subprocess.CompletedProcess[str]:
    return subprocess.run(  # noqa: S603 - fixed git verbs, the caller's SHA after --end-of-options
        ["git", *args],  # noqa: S607 - git from PATH
        cwd=repo,
        env=isolated_env(keep_index=False),
        stdin=subprocess.DEVNULL,
        capture_output=True,
        text=True,
        encoding="utf-8",
        errors="replace",
        check=False,
    )


def _git_out(repo: Path, *args: str) -> str:
    done = _git(repo, *args)
    if done.returncode != 0:
        raise GitError(f"git {' '.join(args)}: {done.stderr.strip() or done.returncode}")
    return done.stdout.strip()


def read_main(repo: Path, number: int, head: str, checked: str | None = None) -> MainState:
    """Fetch ``main`` and pull request *number* into *repo*, and list what *head* lacks.

    Commits since the merge base count, less those reachable from *checked*, the ``origin/main``
    SHA the caller test-merged. A shallow clone is deepened first: its merge base can be wrong.
    Raises :class:`GitError`.
    """
    shallow = _git_out(repo, "rev-parse", "--is-shallow-repository") == "true"
    _git_out(
        repo,
        "fetch",
        "--quiet",
        *(["--unshallow"] if shallow else []),
        "origin",
        "+refs/heads/main:refs/remotes/origin/main",
        f"refs/pull/{number}/head",
    )
    tip = _git_out(repo, "rev-parse", "origin/main")
    exclude = [f"^{_git_out(repo, 'merge-base', tip, head)}"]
    unknown = None
    if checked is not None:
        found = _git(
            repo, "rev-parse", "--verify", "--quiet", "--end-of-options", f"{checked}^{{commit}}"
        )
        sha = found.stdout.strip()
        if (
            found.returncode == 0
            and _git(repo, "merge-base", "--is-ancestor", sha, tip).returncode == 0
        ):
            exclude.append(f"^{sha}")
        else:
            unknown = checked
    log = _git_out(repo, "log", "--format=%h %s", tip, *exclude, "--", *CODE_PATHS)
    return MainState(tip=tip, since=log.splitlines(), unknown=unknown)


def _main_lines(main: MainState, number: str) -> list[str]:
    """The commands that check a pull request against ``main``, indented under the report line."""
    return [
        f"       {line}"
        for line in (
            *main.since,
            'check them (pr-and-filing.md step 5, "Current main"):',
            f"  mise run review-worktree -- {number}",
            "  then, in that worktree:",
            "  git fetch origin main && git merge --no-commit --no-ff origin/main",
            "  mise exec -- cargo check --locked --workspace --all-targets --all-features",
            "  mise exec -- cargo check --locked -p stunt-render --test gpu",
            "  run any repo-wide test by name, then git merge --abort",
            "rerun with --main-checked <the origin/main SHA you merged>",
        )
    ]


def review_verdict(pull: Pull) -> tuple[str, str] | None:
    """The review comment's ``(sha, verdict)``, or ``None`` when no trusted comment is one.

    Among trusted comments whose first line names the head's SHA it is the newest, as in the
    step 5 command this replaces, whatever later comments say of older SHAs. With none at the
    head it is the newest at any other SHA, so the caller can say the review is stale.
    """
    newest: tuple[str, str] | None = None
    at_head: tuple[str, str] | None = None
    for association, body in pull.comments:
        if association not in TRUSTED:
            continue
        line = body.split("\n", 1)[0].rstrip("\r")
        match = _REVIEW_LINE.match(line)
        if match:
            newest = (match.group(1), match.group(2))
            if pull.head.startswith(match.group(1)):
                at_head = newest
    return at_head or newest


def _list(names: Sequence[str]) -> str:
    return ", ".join(names)


def evaluate(
    pull: Pull,
    *,
    threads: Sequence[str],
    findings: Sequence[str],
    issue: int | None = None,
    attribution: Sequence[str] = (),
    main: MainState | None = None,
    number: int | None = None,
) -> tuple[list[str], list[str]]:
    """The report lines and the failure reasons for *pull*.

    *threads* and *findings* are ``pr_threads``' lines for the open review threads and the
    review-body findings since the head commit. With *issue*, the body must link that issue.
    *attribution* is ``stunt_reel.pr_body.attribution_failures``' lines, listed as a note, never a failure.
    """
    head = pull.head[:7]
    lines: list[str] = []
    reasons: list[str] = []

    def record(ok: bool, label: str, detail: str, reason: str) -> None:
        lines.append(f"{'ok  ' if ok else 'FAIL'} {label}: {detail}")
        if not ok:
            reasons.append(reason)

    record(
        pull.base == BASE,
        "head and base",
        f"{head} on base {pull.base}" + ("" if pull.base == BASE else f" (not {BASE})"),
        f"base is {pull.base}, not {BASE}",
    )
    record(
        pull.state != "CLOSED",
        "state",
        pull.state.lower(),
        "the PR is closed unmerged",
    )

    failed = [n for n, s in pull.checks if s == "failed"]
    pending = [n for n, s in pull.checks if s == "pending"]
    detail = f"{len(failed)} failed" + (f" ({_list(failed)})" if failed else "")
    detail += f", {len(pending)} pending" + (f" ({_list(pending)})" if pending else "")
    detail += f", {len(pull.checks)} checks at {head}"
    record(not failed, "ci", detail, f"CI failed: {_list(failed)}")

    paths = " or ".join(CODE_PATHS)
    if main is None:
        lines.append("ok   main: no check against current main needed")
    elif main.unknown is not None and main.since:
        record(
            False,
            "main",
            f"--main-checked {main.unknown} is not a commit on origin/main",
            "--main-checked does not name a commit on origin/main",
        )
        lines += _main_lines(main, str(number or "<n>"))
    elif main.since:
        record(
            False,
            "main",
            f"{len(main.since)} unchecked commit(s) on origin/main touch {paths}",
            f"origin/main has commits under {paths} that were not checked",
        )
        lines += _main_lines(main, str(number or "<n>"))
    else:
        lines.append(f"ok   main: no unchecked commit up to {main.tip[:7]} touches {paths}")

    verdict = review_verdict(pull)
    at_head = verdict is not None and pull.head.startswith(verdict[0])
    if verdict is None:
        review = f"no review comment by {'/'.join(TRUSTED)}"
    elif not at_head:
        review = f"newest review comment is at {verdict[0]}, not {head}"
    else:
        review = f"comment at {head} says {verdict[1]}"
    clean = (
        at_head
        and verdict is not None
        and (verdict[1] == "clean" or verdict[1].endswith(": clean"))
    )
    record(clean, "review", review, f"no clean review comment at {head}")

    links = issue_links(pull.body)
    numbers = [int(m.group(1)) for m in links]
    if not links:
        link_detail = "no `Fixes`, `Closes` or `Part of #N` line"
        link_reason = "the body has no Fixes, Closes or Part of #N line"
    else:
        link_detail = "has " + ", ".join(f"`{m.group(0)}`" for m in links)
        link_reason = f"the body links {', '.join(f'#{n}' for n in numbers)}, not #{issue}"
    if issue is not None:
        link_detail += f" (wanted #{issue})"
    record(bool(links) if issue is None else issue in numbers, "body", link_detail, link_reason)

    rewritten = rewritten_links(pull.body)
    record(
        not rewritten,
        "links",
        f"{len(rewritten)} link target(s) rewritten into inline code",
        f"the GitHub write path rewrote {len(rewritten)} link target(s) into inline code; "
        "make each a plain link or a committed path in backticks",
    )
    lines += [f"       {url}" for url in rewritten]

    record(
        not threads,
        "threads",
        f"{len(threads)} open review threads",
        f"{len(threads)} open review threads",
    )
    lines += [f"       {line}" for line in threads]
    note = f"{len(findings)} review-body findings since the head commit"
    lines.append(f"{'note' if findings else 'ok  '} findings: {note}")
    lines += [f"       {line}" for line in findings]

    if attribution:
        lines.append(f"note attribution: {len(attribution)} failure(s) (listed, not failed)")
    else:
        lines.append("ok   attribution: the body ends with an attribution line")
    lines += [f"       {line}" for line in attribution]

    gated = human_gated(pull.files)
    record(
        not gated,
        "human paths",
        f"touches {_list(gated)}" if gated else f"none of {len(pull.files)} changed files",
        f"touches human-gated paths: {_list(gated)}; a reviewer or human decides",
    )
    record(
        not pull.draft, "draft", "draft" if pull.draft else "ready for review", "the PR is a draft"
    )
    return lines, reasons
