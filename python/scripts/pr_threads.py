#!/usr/bin/env python3
"""Print a pull request's open review threads and review-body findings, one line each.

``gh pr view --comments`` and the REST comments endpoint return every comment whole, and a
bot review (CodeRabbit) wraps each finding in HTML comments, ``<details>`` blocks of analysis
scripts and agent prompts: one PR's comments ran past 60 KB. This reads the review threads
through GitHub's GraphQL API, keeps the unresolved ones, and prints for each its location, its
severity when the bot names one, its title, and the database id of its first comment, which is
the id ``--reply`` and ``--resolve`` take. GitHub's REST API neither lists threads nor
resolves one. A cloud session's proxy refuses GraphQL but offers REST routes that do
(``/pulls/{n}/ccr/review_threads`` and ``.../ccr/comments/{id}/resolve``;
``docs/cloud-sessions.md``), so when GraphQL is refused this reads and resolves threads through
them instead, with each thread's comments from the REST comments list.

Findings CodeRabbit cannot post as a thread, under "Outside diff range comments" or
"Additional comments", live only in its review's body and have no thread to resolve, so they
are answered with a PR comment. Those print after the threads, from every review submitted
since the head commit; the commit date stands in for "not yet answered by a push".

Usage: ``mise run pr-threads -- <number> [--all]``. ``--all`` keeps resolved threads, marked
``resolved``, and review-body findings from every review. Every page of threads and reviews
is read.

To answer a thread: ``mise run pr-threads -- <number> --reply <id> --body <text>`` (or
``--body-file <path>``, ``-`` for stdin) posts a reply in the thread whose first comment has
database id *id*, and ``--resolve <id>`` resolves that thread. Given together, the reply is
posted first. Either one replaces the listing.

Exit status: ``0`` on success, ``2`` when ``gh`` fails, the query returns errors, or no thread
starts with the comment ``--resolve`` names.
"""

from __future__ import annotations

import argparse
import sys
from pathlib import Path
from typing import TYPE_CHECKING

from stunt_reel import pr_threads

if TYPE_CHECKING:
    from collections.abc import Sequence


def _reply_body(args: argparse.Namespace) -> str:
    """The reply text from ``--body`` or ``--body-file`` (``-`` reads stdin)."""
    if args.body is not None:
        return str(args.body)
    if args.body_file == "-":
        return sys.stdin.read()
    return Path(args.body_file).read_text(encoding="utf-8")


def _answer(args: argparse.Namespace, owner: str, name: str) -> int:
    """Post ``--reply``, then apply ``--resolve``; the exit status."""
    if args.reply is not None:
        url = pr_threads.reply(owner, name, args.number, args.reply, _reply_body(args))
        print(f"replied to comment {args.reply}: {url}")
    if args.resolve is not None:
        done = pr_threads.resolve(owner, name, args.number, args.resolve)
        if done is None:
            where = f"{owner}/{name}#{args.number}"
            print(
                f"pr-threads: no thread on {where} starts with comment {args.resolve}",
                file=sys.stderr,
            )
            return 2
        print(f"thread of comment {args.resolve} {'resolved' if done else 'was already resolved'}")
    return 0


def main(argv: Sequence[str] | None = None) -> int:
    """List, answer or resolve the review threads of the pull request on the command line."""
    parser = argparse.ArgumentParser(
        description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter
    )
    parser.add_argument("number", type=int, help="pull request number")
    parser.add_argument(
        "--all",
        action="store_true",
        help="include resolved threads and review-body findings from every review",
    )
    parser.add_argument(
        "--reply", type=int, metavar="COMMENT_ID", help="reply in the thread this comment starts"
    )
    text = parser.add_mutually_exclusive_group()
    text.add_argument("--body", help="the reply text")
    text.add_argument(
        "--body-file", metavar="PATH", help="read the reply text from PATH (- for stdin)"
    )
    parser.add_argument(
        "--resolve", type=int, metavar="COMMENT_ID", help="resolve the thread this comment starts"
    )
    args = parser.parse_args(argv)
    if (args.reply is None) != (args.body is None and args.body_file is None):
        parser.error("--reply and --body (or --body-file) go together")
    try:
        # REST, not `gh repo view`, which goes through GraphQL.
        repo = pr_threads._gh("api", "repos/{owner}/{repo}")["full_name"]
        owner, name = repo.split("/", 1)
        if args.reply is not None or args.resolve is not None:
            return _answer(args, owner, name)
        nodes = pr_threads.read_threads(owner, name, args.number)
        reviews = pr_threads.read_reviews(owner, name, args.number) if nodes is not None else None
    except (pr_threads.GhError, OSError) as err:
        print(f"pr-threads: {err}", file=sys.stderr)
        return 2
    if nodes is None or reviews is None:
        print(f"pr-threads: {repo} has no pull request {args.number}", file=sys.stderr)
        return 2
    lines = pr_threads.thread_lines(nodes, include_resolved=args.all)
    print(f"{len(lines)} {'review' if args.all else 'open review'} threads on {repo}#{args.number}")
    for line in lines:
        print(line)
    findings = pr_threads.outside_lines(reviews[1], reviews[0], include_all=args.all)
    if findings:
        scope = "every review" if args.all else "reviews since the head commit"
        print(f"{len(findings)} review-body findings from {scope} (answer with gh pr comment)")
        for line in findings:
            print(line)
    return 0


if __name__ == "__main__":
    sys.exit(main())
