#!/usr/bin/env python3
"""Report whether a pull request meets the unattended merge bar, one line per condition.

Checks what a script can read: the head commit and base, CI at the head, the dispatched review's
``clean`` comment at the head, a ``Fixes``/``Closes``/``Part of`` line in the body, no link
target the cloud write path rewrote into inline code, the body's attribution line (a note, never
a failure), open review threads, review-body findings,
draft state, and the human-gated paths the pull request changes (REST ``pulls/<n>/files``, on
both the GraphQL and the cloud path). For an open one touching ``crates/`` or ``tests/`` it also
fetches and reads local git, and fails when ``main`` holds such commits the branch lacks, unless
``--main-checked`` covers them. It never arms, merges, comments or edits. What it cannot
read stays with the coordinator: that ``mise run check`` passed locally on the head, that a
CodeRabbit review a person requested has been checked, the worker's acceptance report, and the
``env:local-only`` rule (``.agents/skills/running-unattended/pr-and-filing.md`` step 5). It does
not run ``pr_lint``'s pin and date checks: they read a working tree, so ``pytest -m docs`` runs
them in CI and ``mise run pr-lint`` before a push.

Locally it reads the pull request through ``gh pr view`` (GraphQL); in a cloud session
(``CLAUDE_CODE_REMOTE=true``), whose proxy refuses GraphQL, through REST. Threads and
review-body findings come from ``stunt_reel.pr_threads``.

Usage: ``mise run merge-bar -- <number> [--issue N] [--main-checked SHA]``; with ``--issue`` the body must link
that issue, not just any. Exit status: ``0`` for ``PASS``, ``1`` for
``FAIL``, ``2`` when ``gh`` or ``git`` fails or the pull request is absent.
"""

from __future__ import annotations

import argparse
import sys
from pathlib import Path
from typing import TYPE_CHECKING

from stunt_reel import pr_threads
from stunt_reel.merge_bar import (
    GitError,
    evaluate,
    graphql_pull,
    is_claude_code_cloud,
    pull_files,
    read_main,
    rest_pull,
    touches_code,
)
from stunt_reel.pr_body import attribution_failures

if TYPE_CHECKING:
    from collections.abc import Callable, Sequence


def main(
    argv: Sequence[str] | None = None,
    *,
    attribution: Callable[[str], Sequence[str]] = attribution_failures,
) -> int:
    """Print the merge-bar report for the pull request on the command line.

    *attribution* is the body's attribution lint; tests pass a stub,
    ``attribution_failures`` by default.
    """
    parser = argparse.ArgumentParser(
        description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter
    )
    parser.add_argument("number", type=int, help="pull request number")
    parser.add_argument(
        "--issue",
        type=int,
        metavar="N",
        help="the issue the work is for: the body's Fixes, Closes or Part of line must name it",
    )
    parser.add_argument(
        "--main-checked",
        metavar="SHA",
        help="the origin/main commit that was test-merged with the branch",
    )
    args = parser.parse_args(argv)
    try:
        # REST, not `gh repo view`, which goes through GraphQL.
        repo = pr_threads._gh("api", "repos/{owner}/{repo}")["full_name"]
        owner, name = repo.split("/", 1)
        pull = (
            rest_pull(owner, name, args.number)
            if is_claude_code_cloud()
            else graphql_pull(args.number)
        )
        if pull:
            pull.files = pull_files(owner, name, args.number)
        nodes = pr_threads.read_threads(owner, name, args.number) if pull else None
        reviews = pr_threads.read_reviews(owner, name, args.number) if pull else None
        state = None
        if pull and pull.state == "OPEN" and touches_code(pull.files):
            state = read_main(Path.cwd(), args.number, pull.head, args.main_checked)
    except (pr_threads.GhError, GitError, OSError) as err:
        print(f"merge-bar: {err}", file=sys.stderr)
        return 2
    if pull is None or nodes is None or reviews is None:
        print(f"merge-bar: {repo} has no pull request {args.number}", file=sys.stderr)
        return 2
    threads = pr_threads.thread_lines(nodes, include_resolved=False)
    findings = pr_threads.outside_lines(reviews[1], reviews[0], include_all=False)
    lines, reasons = evaluate(
        pull,
        threads=threads,
        findings=findings,
        issue=args.issue,
        attribution=attribution(pull.body),
        main=state,
        number=args.number,
    )
    print(f"{repo}#{args.number}")
    print(*lines, sep="\n")
    if reasons:
        print(f"FAIL: {'; '.join(reasons)}")
        return 1
    print(
        "PASS (answer the review-body findings by hand)" if findings else "PASS",
    )
    return 0


if __name__ == "__main__":
    sys.exit(main())
