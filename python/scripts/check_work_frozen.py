"""Reject a file added to a frozen work folder, or a change to its README's ``outcome`` line.

A work folder is frozen once the PR that finishes its work writes the README ``outcome``; after
that it changes only for link fixes (``work/README.md``, Lifecycle). A link fix cannot be told
from another edit, so edits to existing files pass and review covers them; this check refuses
what can be told apart. ``stunt_reel.work_items.frozen_violations`` holds the rule.

With no arguments (the pre-commit hook, ``mise run check-work-frozen``) it diffs the index for
the changed paths, and judges frozenness at the merge base of ``HEAD`` and the gate's base
(``origin/main`` when it resolves, else ``main``): an outcome this branch wrote is not frozen
until it lands. With no ``main``/``origin/main`` to compare it judges at ``HEAD``; before the
first commit it checks nothing. With ``--branch`` it compares the working tree with that same merge base,
over the paths ``gate.py`` counts; ``tests/test_work_frozen.py`` runs that in the gate's docs
half, so CI checks it too.

Exit status: ``0`` when nothing breaks a frozen folder, ``1`` when something does, ``2`` when git
cannot be run.
"""

from __future__ import annotations

import argparse
import subprocess
import sys
from pathlib import Path
from typing import TYPE_CHECKING

from stunt_reel.changed_paths import ChangedPathsError, changed_paths, default_base
from stunt_reel.work_items import FrozenViolation, frozen_violations

if TYPE_CHECKING:
    from collections.abc import Sequence


def _git(repo: Path, *args: str) -> str:
    """``git *args``' stdout in *repo*; raises CalledProcessError or OSError."""
    return subprocess.run(  # noqa: S603 - fixed git arguments
        ["git", *args],  # noqa: S607 - git from PATH, as every task
        cwd=repo,
        capture_output=True,
        check=True,
        encoding="utf-8",
    ).stdout


def _merge_base(repo: Path, base: str | None = None) -> str | None:
    """The merge base of ``HEAD`` and *base* (default: the gate's), or ``None`` if one is absent."""
    try:
        return _git(repo, "merge-base", "HEAD", base or default_base(repo)).strip()
    except subprocess.CalledProcessError:
        return None


def staged_violations(repo: Path) -> list[FrozenViolation]:
    """What the index breaks, judged at the gate's merge base; none before the first commit.

    The changed paths still come from the index against ``HEAD``, but frozenness is what the
    base holds (``HEAD`` when no base resolves), so a branch may rewrite an outcome it wrote.
    """
    try:
        _git(repo, "rev-parse", "--verify", "--quiet", "HEAD^{commit}")
    except subprocess.CalledProcessError:
        return []
    output = _git(repo, "diff", "--cached", "--name-only", "--no-renames", "-z", "HEAD")
    paths = [path for path in output.split("\0") if path]
    return frozen_violations(_merge_base(repo) or "HEAD", paths, staged=True, repo=repo)


def branch_violations(repo: Path, base: str | None = None) -> list[FrozenViolation]:
    """What the working tree breaks against the merge base of ``HEAD`` and *base*.

    *base* defaults to ``default_base``. Raises ``ChangedPathsError`` when git cannot
    give the merge base or the paths.
    """
    base = base or default_base(repo)
    paths = changed_paths(repo, base)
    merge_base = _merge_base(repo, base)
    if merge_base is None:
        raise ChangedPathsError(f"no merge base between HEAD and {base}")
    return frozen_violations(merge_base, paths, repo=repo)


def main(argv: Sequence[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument(
        "--branch",
        action="store_true",
        help="check the branch since the gate's base, not the index",
    )
    parser.add_argument("--base", help="with --branch, the ref to count from (default: the gate's)")
    args = parser.parse_args(argv)
    try:
        repo = Path(_git(Path.cwd(), "rev-parse", "--show-toplevel").strip())
        violations = branch_violations(repo, args.base) if args.branch else staged_violations(repo)
    except (OSError, subprocess.CalledProcessError, ChangedPathsError) as error:
        print(f"check-work-frozen: git failed: {error}", file=sys.stderr)
        return 2
    if not violations:
        return 0
    print("check-work-frozen: these changes break a frozen work folder:", file=sys.stderr)
    for violation in violations:
        print(f"  {violation.path}: {violation.rule}", file=sys.stderr)
    print(
        "Once its README has an outcome, a work folder changes only for link fixes\n"
        "(work/README.md, Lifecycle). Record new work in a new work item: mise run work -- new.",
        file=sys.stderr,
    )
    return 1


if __name__ == "__main__":
    sys.exit(main())
