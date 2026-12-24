"""Another commit's ``stuntreel``, built in a worktree of its own (issue #2863).

``shape-atlas --ref`` and ``--pr`` draw shapes as another commit models them.
Building a commit runs its build scripts, and drawing runs its binary, with the caller's own
permissions, a pull request's included: name only a commit you would build and run yourself.
The worktree is ``<primary>/.agents/worktrees/shape-atlas-<sha12>``, which later runs reuse.
Nothing here removes or resets one.
"""

from __future__ import annotations

import os
import re
from dataclasses import dataclass
from typing import TYPE_CHECKING

from stunt_reel import process_tree
from stunt_reel.dataroot import SharedDataError
from stunt_reel.link import BUILD_ARGV, binary_path
from stunt_reel.worktree_git import _git, _worktrees
from stunt_reel.worktree_review import _fetch_commit, _fetch_pr_head, _primary

if TYPE_CHECKING:
    from collections.abc import Sequence
    from pathlib import Path

#: Where a version's worktree lives, inside the primary checkout (AGENTS.md, Worktrees).
POOL = ".agents/worktrees"
#: The folder-name prefix of a version's worktree, before 12 characters of its SHA.
PREFIX = "shape-atlas-"
#: The file ``stuntreel`` finds the open models by: without it, it searches the parent folders.
MARKER = "data/open/features.toml"

_FULL_SHA = re.compile(r"[0-9a-f]{40}")
#: Characters of a failed command's output kept in the error.
_TAIL = 4000


class BuildError(RuntimeError):
    """A commit's ``stuntreel`` did not build."""


@dataclass(frozen=True)
class Version:
    """A commit to draw: what the caller called it, and its full SHA."""

    name: str
    sha: str


@dataclass(frozen=True)
class Checkout:
    """A version's worktree and the ``stuntreel`` built in it."""

    version: Version
    root: Path
    binary: Path

    @property
    def slug(self) -> str:
        """A file-name part that names the commit."""
        return f"ref-{self.version.sha[:12]}"

    @property
    def label(self) -> str:
        """What a page calls the commit."""
        return f"{self.version.name} ({self.version.sha[:7]})"


def resolve(cwd: Path, refs: Sequence[str], prs: Sequence[int]) -> list[Version]:
    """The commits *refs* and *prs* name, one per commit, refs first.

    *refs* resolve in the checkout at *cwd*; a full SHA it lacks is fetched from origin.
    A PR's head is fetched from origin (``pull/N/head``).
    Raises :class:`SharedDataError` for one that names no commit.
    """
    names: dict[str, list[str]] = {}
    for ref in refs:
        names.setdefault(_resolve_ref(cwd, ref), []).append(ref)
    for number in prs:
        sha = _fetch_pr_head(_primary(cwd), str(number))
        names.setdefault(sha, []).append(f"PR {number}")
    return [Version(", ".join(dict.fromkeys(named)), sha) for sha, named in names.items()]


def _resolve_ref(cwd: Path, ref: str) -> str:
    """The full SHA of *ref*."""
    argv = ("rev-parse", "--verify", "--quiet", "--end-of-options", f"{ref}^{{commit}}")
    done = _git(cwd, *argv)
    if done.returncode != 0 and _FULL_SHA.fullmatch(ref):
        _fetch_commit(_primary(cwd), ref)
        done = _git(cwd, *argv)
    sha = done.stdout.strip()
    if done.returncode != 0 or not sha:
        raise SharedDataError(
            f"{ref} names no commit here (a shallow clone may need `git fetch --deepen` first)"
        )
    return sha


def checkout(cwd: Path, version: Version) -> Path:
    """*version*'s worktree, made if it is not there.

    Raises :class:`SharedDataError` rather than use a folder that is not a clean, detached
    worktree at the commit, or a commit whose open models ``stuntreel`` would not find.
    """
    primary = _primary(cwd)
    sha = version.sha
    path = primary / POOL / f"{PREFIX}{sha[:12]}"
    if path.exists():
        _require_clean(primary, path, sha)
    else:
        path.parent.mkdir(parents=True, exist_ok=True)
        added = _git(primary, "worktree", "add", "--detach", str(path), sha)
        if added.returncode != 0:
            raise SharedDataError(f"git worktree add failed: {added.stderr.strip()}")
    if not (path / MARKER).is_file():
        raise SharedDataError(
            f"{version.name} has no {MARKER}, so its binary would draw another tree's models"
        )
    return path


def _require_clean(primary: Path, path: Path, sha: str) -> None:
    """Raises unless *path* is a detached worktree at *sha* with no local change."""
    held = {w.path.resolve(): (w.head, w.branch) for w in _worktrees(primary)}
    if held.get(path.resolve()) != (sha, None):
        raise SharedDataError(
            f"{path} is not a detached worktree at {sha[:7]}; left as it is: move it aside"
        )
    status = _git(path, "status", "--porcelain")
    if status.returncode != 0 or status.stdout.strip():
        raise SharedDataError(f"{path} has local changes; left as it is: move it aside")


def run(argv: list[str], cwd: Path, env: dict[str, str] | None = None) -> tuple[int, str]:
    """Runs *argv* in *cwd* to completion; returns its exit code and output tail."""
    code, output, _ = process_tree.run_status(argv, None, cwd=cwd, env=env)
    return code, output[-_TAIL:]


def prepare(cwd: Path, version: Version, *, build: bool) -> Checkout:
    """*version*'s worktree and binary; with *build* off, the binary must be there already.

    Building runs the commit's own code.
    Raises :class:`SharedDataError` as :func:`checkout` does, or :class:`BuildError`.
    """
    root = checkout(cwd, version)
    binary = root / "target" / "release" / binary_path().name
    if build:
        env = {**os.environ, "CARGO_TARGET_DIR": str(root / "target")}
        code, tail = run(list(BUILD_ARGV), root, env)
        if code != 0:
            raise BuildError(f"cargo exited {code} in {root}:\n{tail.strip()}")
    if not binary.is_file():
        raise BuildError(f"no binary at {binary} (run without --no-build)")
    return Checkout(version, root, binary)
