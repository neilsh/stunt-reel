"""Which paths a branch changed since it left its base, named with git.

The gate, the work-folder checks and the Markdown and PR checks all ask the same question: a
changed path is one the branch commits, stages, edits or leaves untracked. This module is
standard-library only and avoids ``lazy`` imports, so ``gate.py`` can load it by path under bare
``python`` (ADR 0014), and ``scope`` can on the pre-3.15 Python CI's runner ships (ADR 0047).
"""

from __future__ import annotations

import functools
import os
import shutil
import subprocess
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from pathlib import Path

#: Left set for `_git_paths`: the caller's index, its object stores and command-scope settings.
_KEPT = frozenset(
    {
        "GIT_INDEX_FILE",
        "GIT_OBJECT_DIRECTORY",
        "GIT_ALTERNATE_OBJECT_DIRECTORIES",
        "GIT_CONFIG_PARAMETERS",
        "GIT_CONFIG_COUNT",
        "GIT_NO_REPLACE_OBJECTS",
        "GIT_REPLACE_REF_BASE",
    }
)


class ChangedPathsError(Exception):
    """git could not say which paths the branch changed; the message is git's."""


def _git_paths(repo: Path, *args: str) -> list[str]:
    """Run one git command that prints NUL-separated paths, and return them."""
    git = shutil.which("git")
    if git is None:
        raise ChangedPathsError("git is not on PATH")
    # *repo* decides the repository: GIT_DIR and its kin left set by a hook or a shell could name
    # another checkout and scope this run by that checkout's changes. The index and command-scope
    # settings (`git -c`, `--no-replace-objects`) stay the caller's. gate.py runs on bare Python,
    # so it cannot import stunt_reel.git_env; _KEPT mirrors its INDEX_SCOPE and COMMAND_SCOPE.
    drop = _git_local_env_vars() - _KEPT
    env = {key: value for key, value in os.environ.items() if key not in drop}
    proc = subprocess.run(  # noqa: S603 - fixed git arguments, git resolved from PATH
        [git, *args], cwd=repo, env=env, capture_output=True, check=False
    )
    if proc.returncode != 0:
        message = proc.stderr.decode("utf-8", errors="replace").strip()
        raise ChangedPathsError(message or f"git {args[0]} exited {proc.returncode}")
    return [path for path in proc.stdout.decode("utf-8").split("\0") if path]


def default_base(repo: Path) -> str:
    """``origin/main`` when it resolves to a commit in *repo*, else ``main``."""
    try:
        _git_paths(repo, "rev-parse", "--verify", "--quiet", "origin/main^{commit}")
    except ChangedPathsError:
        return "main"
    return "origin/main"


def changed_paths(repo: Path, base: str | None = None) -> list[str]:
    """Every path the branch changed since it left *base*: committed, staged, unstaged, untracked.

    *base* defaults to ``default_base(repo)``. ``--no-renames`` lists both sides of a rename, so a
    file moved across categories counts in both. ``-z`` keeps a non-ASCII name as itself instead of git's quoted octal.
    """
    base = base or default_base(repo)
    merge_base = _git_paths(repo, "merge-base", "HEAD", base)
    if not merge_base:
        raise ChangedPathsError(f"no merge base between HEAD and {base}")
    changed = _git_paths(repo, "diff", "--name-only", "--no-renames", "-z", merge_base[0].strip())
    untracked = _git_paths(repo, "ls-files", "--others", "--exclude-standard", "-z")
    return sorted({*changed, *untracked})


@functools.cache
def _git_local_env_vars() -> frozenset[str]:
    """The variables that point git at a repository, as ``git rev-parse --local-env-vars`` lists.

    Empty when git is missing or fails.
    """
    git = shutil.which("git")
    if git is None:
        return frozenset()
    proc = subprocess.run(  # noqa: S603 - fixed git arguments, git resolved from PATH
        [git, "rev-parse", "--local-env-vars"], capture_output=True, text=True, check=False
    )
    return frozenset(proc.stdout.split()) if proc.returncode == 0 else frozenset()
