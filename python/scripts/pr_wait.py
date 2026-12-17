#!/usr/bin/env python3
"""Wait for several pull requests' checks, printing only transitions and a final summary.

Reads each pull request with ``stunt_reel.merge_bar``'s readers -- ``graphql_pull`` locally,
``rest_pull`` in a cloud session (``CLAUDE_CODE_REMOTE=true``) -- exactly as ``merge_bar.py``
selects between them, and keeps only each pull's head, draft, state and checks. Every observable
check counts (no required-check discovery: it is unreliable on intermediate stack bases);
``Pull.checks`` already keeps only the newest run of each check name, so a newer rerun replaces
an older cancelled run. A pull passes when its checks are non-empty and all ``ok``, fails when
any check is ``failed`` and none is ``pending``, and is otherwise ``pending`` -- an empty rollup
is ``pending`` ("no checks yet"), never a pass. Drafts are watched like any other pull request;
``MERGED`` is terminal and does not fail the wait, ``CLOSED`` unmerged is terminal and does.
``merge-bar`` stays the merge-policy authority; this only watches checks.

Usage: ``mise run pr-wait -- <number> [<number> ...] [--interval <seconds>] [--timeout
<seconds>]`` (defaults 10 and 1800, both > 0). Prints each pull's initial line, then a line only
when its summarized state changes, then one final line per pull and a ``PASS``/``FAIL``/``TIMEOUT``
result line. Exit status: ``0`` when every pull passed or merged, ``1`` on a failed or
closed-unmerged pull or on timeout, ``2`` when a pull is absent, the repository cannot be
resolved, or three consecutive polls of a pull fail to read.
"""

from __future__ import annotations

import argparse
import math
import os
import sys
import time
from dataclasses import dataclass, field
from typing import TYPE_CHECKING

from stunt_reel import pr_threads
from stunt_reel.merge_bar import Pull, graphql_pull, rest_pull

if TYPE_CHECKING:
    from collections.abc import Callable, Sequence

#: Consecutive failed polls of one pull request after which the wait gives up (exit 2).
MAX_CONSECUTIVE_ERRORS = 3
#: Summaries that end a pull's wait: it is never polled again.
TERMINAL = frozenset({"pass", "fail", "merged", "closed"})


def _is_cloud() -> bool:
    return os.environ.get("CLAUDE_CODE_REMOTE") == "true"


@dataclass
class _Snapshot:
    """One pull request's last seen state, its printed line, and its read-error streak."""

    number: int
    head: str = ""
    summary: str = "pending"
    line: str = ""
    pull: Pull | None = None
    failures: int = 0

    @property
    def terminal(self) -> bool:
        return self.summary in TERMINAL


@dataclass
class _Wait:
    """The polling state for every named pull request."""

    snapshots: dict[int, _Snapshot] = field(default_factory=dict)


def summarize(pull: Pull) -> str:
    """A pull's wait summary: ``merged``/``closed``, else ``pass``/``fail``/``pending`` from its checks."""
    state = pull.state.upper()
    if state == "MERGED":
        return "merged"
    if state == "CLOSED":
        return "closed"
    failed = [name for name, check in pull.checks if check == "failed"]
    pending = [name for name, check in pull.checks if check == "pending"]
    if pull.checks and not failed and not pending:
        return "pass"
    if failed and not pending:
        return "fail"
    return "pending"


def format_line(number: int, pull: Pull) -> str:
    """One compact line for *pull*: short head, PR state and summary, draft, and check counts/names."""
    failed = [name for name, check in pull.checks if check == "failed"]
    pending = [name for name, check in pull.checks if check == "pending"]
    ok = [name for name, check in pull.checks if check == "ok"]
    failed_part = (
        f"{len(failed)} failed ({', '.join(failed)})" if failed else f"{len(failed)} failed"
    )
    if pending:
        pending_part = f"{len(pending)} pending ({', '.join(pending)})"
    elif pull.checks:
        pending_part = "0 pending"
    else:
        pending_part = "0 pending (no checks yet)"
    draft = " draft" if pull.draft else ""
    return (
        f"#{number} {pull.head[:7]} {pull.state.lower()} {summarize(pull)}{draft}: "
        f"{failed_part}, {pending_part}, {len(ok)} ok"
    )


def _positive_float(text: str) -> float:
    value = float(text)
    if not math.isfinite(value) or value <= 0:
        raise argparse.ArgumentTypeError(f"must be > 0, not {text}")
    return value


def _default_reader() -> tuple[str, Callable[[int], Pull | None]]:
    """The repository's ``full_name`` and a reader for its pulls, as ``merge_bar.py`` selects."""
    # REST, not `gh repo view`, which goes through GraphQL.
    repo = pr_threads._gh("api", "repos/{owner}/{repo}")["full_name"]
    owner, name = repo.split("/", 1)
    if _is_cloud():
        return repo, lambda number: rest_pull(owner, name, number)
    return repo, graphql_pull


def main(
    argv: Sequence[str] | None = None,
    *,
    read: Callable[[int], Pull | None] | None = None,
    repo: str = "",
    now: Callable[[], float] = time.monotonic,
    sleep: Callable[[float], None] = time.sleep,
) -> int:
    """Poll the pull requests on the command line until they settle, the deadline passes, or reads fail.

    *read* returns a pull's :class:`~stunt_reel.merge_bar.Pull` (or ``None`` when absent) and
    raises ``GhError``/``OSError`` on a transient failure; by default it is built from
    ``merge_bar``'s GraphQL/REST readers above. *now* and *sleep* are the clock; tests inject fakes.
    """
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument(
        "numbers", nargs="+", type=int, metavar="number", help="pull request number(s)"
    )
    parser.add_argument(
        "--interval",
        type=_positive_float,
        default=10.0,
        metavar="SECONDS",
        help="seconds between polls (default 10)",
    )
    parser.add_argument(
        "--timeout",
        type=_positive_float,
        default=1800.0,
        metavar="SECONDS",
        help="overall deadline in seconds (default 1800)",
    )
    args = parser.parse_args(argv)
    numbers = list(dict.fromkeys(args.numbers))

    if read is None:
        try:
            repo, read = _default_reader()
        except (pr_threads.GhError, OSError) as err:
            print(f"pr-wait: {err}", file=sys.stderr)
            return 2

    wait = _Wait({number: _Snapshot(number) for number in numbers})
    deadline = now() + args.timeout
    timed_out = False
    while True:
        for number in numbers:
            snapshot = wait.snapshots[number]
            if snapshot.terminal:
                continue
            try:
                pull = read(number)
            except (pr_threads.GhError, OSError) as err:
                snapshot.failures += 1
                if snapshot.failures >= MAX_CONSECUTIVE_ERRORS:
                    print(f"pr-wait: #{number}: {err}", file=sys.stderr)
                    return 2
                continue
            if pull is None:
                where = (
                    f"{repo} has no pull request {number}" if repo else f"no pull request #{number}"
                )
                print(f"pr-wait: {where}", file=sys.stderr)
                return 2
            snapshot.failures = 0
            # A new head resets the snapshot: only the new head's line/counts are judged and
            # printed from here, so an old head's failure never survives into the new summary.
            if pull.head != snapshot.head:
                snapshot.head = pull.head
                snapshot.line = ""
            snapshot.pull = pull
            snapshot.summary = summarize(pull)
            line = format_line(number, pull)
            if line != snapshot.line:
                snapshot.line = line
                print(line)
        if all(item.terminal for item in wait.snapshots.values()):
            break
        remaining = deadline - now()
        if remaining <= 0:
            timed_out = True
            break
        sleep(min(args.interval, remaining))

    for number in numbers:
        snapshot = wait.snapshots[number]
        if snapshot.pull is not None:
            print(format_line(number, snapshot.pull))
    failed = any(item.summary in {"fail", "closed"} for item in wait.snapshots.values())
    if failed:
        print("FAIL")
        return 1
    if timed_out:
        print("TIMEOUT")
        return 1
    print("PASS")
    return 0


if __name__ == "__main__":
    sys.exit(main())
