"""``reap``: remove merged worktrees without letting git delete through a data-root link.

Git's ``worktree remove`` has recursed through Windows junctions on some builds, so reap
unlinks every link git does not track, leaves the symlinks it does (git removes those as
leaves), proves no untracked link remains, and only then removes the checkout (ADR 0018). A
``--stash-dirty`` stash runs only after the links it would write through are unlinked (issue
#557). A merged pull request whose head is the branch tip is found with ``gh``, and a
confirmed reap refuses while any source it runs differs from ``origin/main``'s (issue #218).
A detached worktree named ``review-*`` is review scratch: with ``--reviews``, reap removes it
once nothing under it, or in its git dir, changed for ``REVIEW_QUIET_HOURS``, and only when the
drive is under its free-space bar or ``--force`` is passed; a review runs as a subagent in the
coordinator's terminal, which Orca does not see, so Orca not running does not keep one
(issues #912, #1112). With ``--targets``, reap also clears ``target/`` in a worktree outside the
pool (a T3 Code worktree, say) whose branch has merged or whose HEAD is detached, after the same
link check; it touches nothing else in such a worktree (issue #1437).
"""

from __future__ import annotations

import json
import os
import re
import shutil
import subprocess
import tempfile
import time
from dataclasses import dataclass
from itertools import pairwise
from pathlib import Path
from typing import TYPE_CHECKING

from stunt_reel.dataroot import (
    REPO_ROOT,
    SharedDataError,
    discard_env,
    is_link,
    orphan_envs,
    remove_link,
    sweep_orphan_envs,
)
from stunt_reel.worktree_clean import _remove_tree, _size
from stunt_reel.worktree_git import _git, _Worktree, _worktrees

if TYPE_CHECKING:
    from collections.abc import Callable

#: Directories inside the primary checkout where linked worktrees live (AGENTS.md, Worktrees).
POOL_DIRS: tuple[str, ...] = (".agents/worktrees", ".claude/worktrees")

#: Folder-name prefix of a review's own detached worktree (.claude/agents/reviewer.md).
REVIEW_PREFIX = "review-"

#: Hours a review worktree must be untouched before reap calls its review finished. A review runs
#: as a subagent in the coordinator's terminal, so Orca holds no terminal or agent at the path;
#: the only sign of a live review is a change under the checkout or in its admin git dir.
REVIEW_QUIET_HOURS = 1
#: :data:`REVIEW_QUIET_HOURS` in seconds.
REVIEW_QUIET_SECONDS = REVIEW_QUIET_HOURS * 60 * 60


@dataclass
class _Candidate:
    """A worktree ``reap`` may remove, with the state that decides whether it may."""

    worktree: _Worktree
    merged: bool
    dirty: list[str]
    untracked: list[str]
    links: list[Path]
    size: int
    #: The merged pull request that squash-landed this branch, when that is why it may go.
    pr: int | None = None
    #: The ``--worktree`` selector ``orca worktree rm`` takes, for an Orca workspace.
    orca: str | None = None
    #: True for a detached review scratch checkout: there is no branch to delete.
    review: bool = False


def _is_ancestor(repo: Path, branch: str) -> bool:
    """True when ``main`` already contains every commit of *branch*."""
    return _git(repo, "merge-base", "--is-ancestor", branch, "main").returncode == 0


#: Reflog subjects that record work done on a branch: a commit (also amend, merge, initial), a
#: cherry-pick, revert or am, or a merge or pull that made a merge commit. A rebase is not listed: onto
#: ``main`` it writes ``rebase (finish)`` even with nothing of the branch's own to replay, and
#: commits that were rebased already left a ``commit:``, ``am:`` or ``cherry-pick:`` entry.
#: "Merge made" is git's English message; another locale fails to match and errs toward keeping.
_WORK_SUBJECT = re.compile(r"(commit|cherry-pick|revert|am)(:| \()|(merge|pull)\b[^:]*: Merge made")


def _never_committed(repo: Path, branch: str) -> bool:
    """True when no entry in *branch*'s reflog records work made on it.

    A branch cut from ``main`` is an ancestor of ``main`` from birth, and one that then syncs with
    base (fast-forward merge, ``reset --hard``) stays one, so ancestry cannot tell it from a merged
    branch. Creation, ``reset:`` and ``Fast-forward`` entries are not work. A missing, empty or
    unreadable reflog also counts as fresh, which means a very old merged branch whose reflog
    expired is kept until removed by hand: keeping a worktree is the safe mistake.
    """
    result = _git(repo, "reflog", "show", "--format=%gs", f"refs/heads/{branch}")
    if result.returncode != 0:
        return True
    return not any(_WORK_SUBJECT.match(line) for line in result.stdout.splitlines())


def _unmerged_patch_count(repo: Path, branch: str) -> int | None:
    """Patches on *branch* that ``main`` does not already hold, or ``None`` if git cannot say.

    A failed ``git cherry`` must not read as zero: zero is what lets ``--cherry`` delete the
    branch, and a missing local ``main`` or a shallow clone is enough to make it fail.
    """
    result = _git(repo, "cherry", "main", branch)
    if result.returncode != 0:
        return None
    return sum(1 for line in result.stdout.splitlines() if line.startswith("+"))


#: Merged pull requests asked of GitHub in one call; older ones fall back to the git checks.
MERGED_PR_LIMIT = 200
#: Seconds to wait for ``gh`` before treating it as offline.
GH_TIMEOUT = 30


def _gh(repo: Path, *args: str) -> subprocess.CompletedProcess[str]:
    """Run one ``gh`` command in *repo*; tests replace this, so the gate stays offline."""
    gh = shutil.which("gh")
    if gh is None:
        raise FileNotFoundError("gh is not on PATH")
    return subprocess.run(  # noqa: S603
        [gh, *args],
        cwd=repo,
        capture_output=True,
        text=True,
        check=False,
        timeout=GH_TIMEOUT,
    )


class _MergedPrs:
    """The merged pull requests of the repository, fetched once and only when needed.

    Every PR lands on ``main`` as one squash commit, so neither ancestry nor ``git
    cherry`` recognises a branch with several commits.  GitHub does: a branch whose
    local tip is the head commit of a merged PR was merged, and a tip that moved on
    after the merge is not.  When ``gh`` is missing, signed out or offline,
    :attr:`unavailable` says why and :meth:`find` matches nothing, which leaves the
    git checks as the only ones.
    """

    def __init__(self, repo: Path, gh: Callable[..., subprocess.CompletedProcess[str]] = _gh):
        self._repo = repo
        self._gh = gh
        self._loaded = False
        self._heads: dict[str, list[tuple[int, str]]] = {}
        self.unavailable: str | None = None

    def _load(self) -> None:
        self._loaded = True
        try:
            result = self._gh(
                self._repo,
                "pr",
                "list",
                "--state",
                "merged",
                "--base",
                "main",
                "--json",
                "number,headRefName,headRefOid",
                "--limit",
                str(MERGED_PR_LIMIT),
            )
        except (OSError, subprocess.SubprocessError) as err:
            self.unavailable = str(err) or type(err).__name__
            return
        if result.returncode != 0:
            lines = result.stderr.strip().splitlines()
            self.unavailable = lines[0] if lines else f"gh exited {result.returncode}"
            return
        try:
            for item in json.loads(result.stdout):
                self._heads.setdefault(item["headRefName"], []).append(
                    (int(item["number"]), str(item["headRefOid"]))
                )
        except (ValueError, KeyError, TypeError) as err:
            self._heads.clear()
            self.unavailable = f"unreadable gh output ({err})"

    def find(self, branch: str, tip: str) -> int | None:
        """The merged PR number whose head is *branch* at *tip*, or None."""
        if not self._loaded:
            self._load()
        for number, head in self._heads.get(branch, []):
            if head == tip:
                return number
        return None

    def moved_on(self, branch: str) -> int | None:
        """The newest merged PR from *branch* when its tip is no longer that PR's head."""
        numbers = [number for number, _ in self._heads.get(branch, [])]
        return max(numbers) if numbers else None


#: Seconds to wait for ``orca`` before treating it as unavailable.
ORCA_TIMEOUT = 60
#: Rows asked of ``orca worktree ps`` in one call.
ORCA_LIMIT = 1000


def _orca(repo: Path, *args: str) -> subprocess.CompletedProcess[str]:
    """Run one ``orca`` command in *repo*; tests replace this, so the gate never starts Orca."""
    orca = shutil.which("orca")
    if orca is None:
        raise FileNotFoundError("orca is not on PATH")
    return subprocess.run(  # noqa: S603
        [orca, *args],
        cwd=repo,
        capture_output=True,
        text=True,
        check=False,
        timeout=ORCA_TIMEOUT,
    )


@dataclass(frozen=True)
class _OrcaWorkspace:
    """What Orca knows of one workspace: how to select it, why it is live (if it is), who made it.

    *created* is true when Orca made the row itself (it records a creator); ``ps`` also lists
    every other worktree of the repository, the primary and pool worktrees included.
    """

    selector: str
    live: str | None
    created: bool = True


def _live_reason(row: dict[str, object]) -> str | None:
    """Why *row* (one ``orca worktree ps`` workspace) is not safe to remove, or None.

    A workspace is live while it holds a terminal, a terminal Orca cannot verify, or an agent
    that has not reported ``done``: a dispatched worker, or one blocked waiting for an answer.
    """
    reasons: list[str] = []
    terminals = row.get("liveTerminalCount")
    if not isinstance(terminals, int) or terminals > 0:
        reasons.append(f"{terminals} live terminal(s)" if terminals else "terminals unknown")
    if row.get("unverifiableTerminalCount"):
        reasons.append("a terminal Orca cannot verify")
    agents = row.get("agents")
    for agent in agents if isinstance(agents, list) else []:
        state = agent.get("state") if isinstance(agent, dict) else None
        if state != "done":
            reasons.append(f"agent {state or 'in an unknown state'}")
    return "; ".join(reasons) or None


class _OrcaWorkspaces:
    """The workspaces Orca manages, read once with ``orca worktree ps`` and only when needed.

    :attr:`unavailable` says why Orca could not be read (not installed, failed, unreadable or
    truncated output); :meth:`find` then matches nothing, and ``reap`` removes nothing from Orca.
    """

    def __init__(self, repo: Path, orca: Callable[..., subprocess.CompletedProcess[str]] = _orca):
        self._repo = repo
        self._orca = orca
        self._loaded = False
        self._rows: dict[str, _OrcaWorkspace] = {}
        self.unavailable: str | None = None

    def run(self, *args: str) -> subprocess.CompletedProcess[str]:
        """Run one ``orca`` command; raises ``OSError`` or ``subprocess.SubprocessError``."""
        return self._orca(self._repo, *args)

    def refresh(self) -> None:
        """Forget what was read, so the next :meth:`find` asks Orca again."""
        self._loaded = False

    def _load(self) -> None:
        self._loaded = True
        self._rows = {}
        self.unavailable = None
        try:
            result = self.run("worktree", "ps", "--json", "--limit", str(ORCA_LIMIT))
        except (OSError, subprocess.SubprocessError) as err:
            self.unavailable = str(err) or type(err).__name__
            return
        if result.returncode != 0:
            lines = (result.stderr or result.stdout).strip().splitlines()
            self.unavailable = lines[0] if lines else f"orca exited {result.returncode}"
            return
        try:
            payload = json.loads(result.stdout)["result"]
            if payload.get("truncated"):
                self.unavailable = f"more than {ORCA_LIMIT} workspaces"
                return
            for row in payload["worktrees"]:
                key = os.path.normcase(str(Path(row["path"])))
                entry = _OrcaWorkspace(
                    selector=f"id:{row['worktreeId']}",
                    live=_live_reason(row),
                    created=bool(row.get("creatorProvenance")),
                )
                earlier = self._rows.get(key)
                if earlier is not None:
                    # Several entries can share a path (folder workspaces): none may mask a live one.
                    reasons = [r for r in (earlier.live, entry.live) if r]
                    entry = _OrcaWorkspace(
                        selector=earlier.selector,
                        live="; ".join(reasons) or "several Orca entries share this path",
                        created=earlier.created and entry.created,
                    )
                self._rows[key] = entry
        except (ValueError, KeyError, TypeError, AttributeError) as err:
            self._rows = {}
            self.unavailable = f"unreadable orca output ({err})"

    def find(self, path: Path) -> _OrcaWorkspace | None:
        """The workspace at *path*, or None when Orca does not manage one there."""
        if not self._loaded:
            self._load()
        return self._rows.get(os.path.normcase(str(path)))


def _changed(path: Path, *, untracked: bool) -> list[str]:
    """Modified tracked files, or untracked ones, of one checkout.

    Read with ``--no-optional-locks`` so reap's own inspection does not rewrite the index;
    that rewrite is part of the review quiet period's signal, and reap must not fake it.
    """
    flag = "--untracked-files=normal" if untracked else "--untracked-files=no"
    result = _git(path, "--no-optional-locks", "status", "--porcelain=v1", flag)
    if result.returncode != 0:
        return [f"cannot read status: {result.stderr.strip()}"]
    lines = result.stdout.splitlines()
    if untracked:
        return [line for line in lines if line.startswith("??")]
    return [line for line in lines if not line.startswith("??")]


class _UnreadableError(OSError):
    """A directory the link walk could not list; :attr:`path` is the one a refusal names."""

    def __init__(self, path: Path) -> None:
        super().__init__(f"cannot scan {path} for links")
        self.path = path


def _reparse_points(root: Path) -> list[Path]:
    """Every link under *root*, never descending into one.

    Raises :class:`_UnreadableError` naming the directory that could not be listed, which the caller
    must refuse on: an empty list is the proof that no link remains, and a directory skipped
    after a transient ``OSError`` would make that proof false.
    """
    found: list[Path] = []
    stack = [root]
    while stack:
        current = stack.pop()
        try:
            with os.scandir(current) as entries:
                for entry in entries:
                    path = Path(entry.path)
                    if is_link(path):
                        found.append(path)
                    elif entry.is_dir(follow_symlinks=False):
                        stack.append(path)
        except OSError as err:
            raise _UnreadableError(current) from err
    return found


def _tracked_symlinks(worktree: Path) -> frozenset[str] | None:
    """The *worktree*'s tracked symlink paths (git mode 120000) relative to its root.

    Git removes a tracked symlink as a leaf, so reap must leave it in place: unlinking it
    leaves the checkout modified and the clean-tree check then refuses (issue #541).
    Returns ``None`` when git cannot list them: unlink nothing blind, refuse the worktree.
    """
    result = _git(worktree, "ls-files", "-s", "-z")
    if result.returncode != 0:
        return None
    tracked: set[str] = set()
    for entry in result.stdout.split("\0"):
        if entry.startswith("120000 "):
            _, _, relative = entry.partition("\t")
            if relative:
                tracked.add(os.path.normcase(relative))
    return frozenset(tracked)


def _changed_paths(worktree: Path) -> frozenset[str] | None:
    """The tracked paths git status reports changed, normalized, or None if it cannot say.

    Read in its NUL-separated form, which quotes no name, so a path holding a space, a
    quote or a non-ASCII character stays exact.
    """
    result = _git(
        worktree, "--no-optional-locks", "status", "--porcelain=v1", "-z", "--untracked-files=no"
    )
    if result.returncode != 0:
        return None
    fields = result.stdout.split("\0")
    paths: set[str] = set()
    index = 0
    while index < len(fields):
        entry = fields[index]
        index += 1
        if len(entry) < 4:
            continue
        paths.add(os.path.normcase(entry[3:]))
        # A rename or copy names the path it came from in the field that follows.
        if (entry[0] in "RC" or entry[1] in "RC") and index < len(fields) and fields[index]:
            paths.add(os.path.normcase(fields[index]))
            index += 1
    return frozenset(paths)


def _links_a_stash_would_follow(root: Path, changed: frozenset[str]) -> list[Path]:
    """Links whose path, or a path beneath it, git status reports changed.

    Raises :class:`_UnreadableError` naming the directory that stopped the walk. git stash push
    restores a changed tracked path by writing it out, and a link at that path or above it
    sends the write through the link: on Windows a junction at a tracked symlink's path loses
    the target's contents, and one over a tracked directory receives the tracked files
    (issue #557). A link git checked out clean, such as a tracked symlink, is in no changed
    path and stays for git to remove as a leaf (issue #541).
    """
    following: list[Path] = []
    for link in _reparse_points(root):
        relative = os.path.normcase(link.relative_to(root).as_posix())
        beneath = relative + os.sep
        if any(path == relative or path.startswith(beneath) for path in changed):
            following.append(link)
    return following


def _links_reap_may_unlink(root: Path, tracked: frozenset[str]) -> list[Path]:
    """Links under *root* that *tracked* does not name.

    Raises :class:`_UnreadableError` naming the directory that stopped the walk.
    """
    return [
        path
        for path in _reparse_points(root)
        if os.path.normcase(path.relative_to(root).as_posix()) not in tracked
    ]


def _unlink_links(links: list[Path]) -> list[str]:
    """Unlink *links* without following them; return the ones that refused."""
    failures: list[str] = []
    for path in links:
        try:
            remove_link(path)
        except OSError as err:
            failures.append(f"{path}: {err}")
    return failures


def _unlink_reparse_points(root: Path, *, tracked: frozenset[str] = frozenset()) -> list[str]:
    """Unlink every link under *root* that *tracked* does not name.

    Returns the links that refused, and an empty list when all went. Raises
    :class:`_UnreadableError` naming the directory that stopped the walk, so the caller refuses
    rather than proving a partial walk.
    """
    return _unlink_links(_links_reap_may_unlink(root, tracked))


def _in_orca_base(path: Path) -> bool:
    """Whether *path* sits under an ``orca/workspaces`` folder, Orca's default workspace base.

    The guess ``reap`` falls back on only when Orca cannot say which worktrees it created.
    """
    parts = [part.lower() for part in path.parts]
    return any(a == "orca" and b == "workspaces" for a, b in pairwise(parts))


def _outside_pool(
    worktree: _Worktree,
    entries: list[_Worktree],
    orca: _OrcaWorkspaces | None,
) -> tuple[str | None, str]:
    """Judge a worktree outside the pool: ``(Orca selector, "")`` to classify it, else ``(None, why)``.

    Only an Orca workspace may be reaped from outside the pool: one that no other worktree
    encloses, that Orca created (when Orca cannot be read, one under ``orca/workspaces`` is
    presumed one, and ``reap`` only prints its removal line), that holds no nested worktree and
    that Orca does not call live.
    """
    label = worktree.branch or "(detached)"
    outside = f"{label}: outside this checkout's worktree pool"
    others = [entry for entry in entries[1:] if entry.path != worktree.path]
    if orca is None or any(entry.path in worktree.path.parents for entry in others):
        return None, outside
    found = orca.find(worktree.path)
    if found is None and (orca.unavailable is None or not _in_orca_base(worktree.path)):
        return None, outside
    if found is not None and not found.created:
        return None, outside
    nested = sorted(entry.path.name for entry in others if worktree.path in entry.path.parents)
    if nested:
        names = ", ".join(nested)
        return None, f"{label}: holds nested worktrees ({names}); remove them first"
    if found is not None and found.live is not None:
        return None, f"{label}: Orca workspace is live ({found.live})"
    selector = found.selector if found is not None else f"path:{worktree.path.as_posix()}"
    return selector, ""


def _newest_mtime(root: Path) -> float | None:
    """The newest modification time under *root*, following no link, or None if unreadable.

    The walk is ``_size``'s: a link is skipped and never descended, so a data-root junction's
    target never reads as activity in the checkout. The directory that holds a new link still
    records that it appeared, in its own modification time. An entry that cannot be stat'ed,
    like a directory that cannot be listed, makes the age unknown rather than younger.
    """
    newest = 0.0
    stack = [root]
    while stack:
        current = stack.pop()
        try:
            newest = max(newest, current.stat(follow_symlinks=False).st_mtime)
            with os.scandir(current) as entries:
                for entry in entries:
                    path = Path(entry.path)
                    if is_link(path):
                        continue
                    try:
                        newest = max(newest, entry.stat(follow_symlinks=False).st_mtime)
                    except OSError:
                        return None
                    if entry.is_dir(follow_symlinks=False):
                        stack.append(path)
        except OSError:
            return None
    return newest


def _review_admin_dir(worktree: Path) -> Path | None:
    """The git directory of *worktree* alone (``<common-dir>/worktrees/<name>``), or None."""
    result = _git(worktree, "rev-parse", "--path-format=absolute", "--git-dir")
    text = result.stdout.strip()
    if result.returncode != 0 or not text:
        return None
    return Path(text)


def _review_activity(worktree: _Worktree) -> str | None:
    """Why review *worktree* reads as active, or None when it has been quiet long enough.

    The checkout and its admin git dir are both read, and both are read before any status
    call runs: a subagent that only reads leaves activity in the admin dir, and git may
    rewrite the index, which is this signal itself.
    """
    admin = _review_admin_dir(worktree.path)
    if admin is None:
        return "git cannot name its git dir, so its activity is unknown"
    checkout = _newest_mtime(worktree.path)
    gitdir = _newest_mtime(admin)
    if checkout is None or gitdir is None:
        return "its activity cannot be read"
    age = time.time() - max(checkout, gitdir)
    if age < REVIEW_QUIET_SECONDS:
        return f"changed {_age(age)} ago, inside its {REVIEW_QUIET_HOURS}-hour quiet period"
    return None


def _age(seconds: float) -> str:
    """Roughly how long ago *seconds* were, in the shortest whole unit."""
    if seconds < 90:
        return "under 2 minutes"
    minutes = round(seconds / 60)
    if minutes < 120:
        return f"{minutes} minutes"
    return f"{round(seconds / 3600)} hours"


def _review_skip(
    worktree: _Worktree,
    entries: list[_Worktree],
    orca: _OrcaWorkspaces | None,
    *,
    reviews: bool,
) -> str | None:
    """Why review worktree *worktree* stays, or None when it may be reaped.

    A review runs as a subagent in the coordinator's terminal, so Orca has no terminal or agent
    at the path and a clean tree says nothing about the review. Reap therefore reaps one only
    when *reviews* asks for it, nothing under the checkout or in its admin git dir changed for
    :data:`REVIEW_QUIET_SECONDS`, it holds no nested worktree, and Orca, when it can be read,
    does not call it live. Orca not running does not keep an idle review (issue #1112), except
    one under an ``orca/workspaces`` folder, which may be an Orca workspace. Untracked files are
    left to the usual ``--discard-untracked`` refusal.
    """
    if not reviews:
        return "review worktree; reap reaps one only with --reviews"
    nested = sorted(entry.path.name for entry in entries[1:] if worktree.path in entry.path.parents)
    if nested:
        return f"review worktree holds nested worktrees ({', '.join(nested)}); remove them first"
    found = orca.find(worktree.path) if orca is not None else None
    if orca is None or orca.unavailable is not None:
        if _in_orca_base(worktree.path):
            return "review worktree; Orca is unavailable, so whether a workspace is live is unknown"
    elif found is not None and found.live is not None:
        return f"review worktree is in use ({found.live})"
    active = _review_activity(worktree)
    if active is not None:
        return f"review worktree; {active}"
    dirty = _changed(worktree.path, untracked=False)
    if dirty:
        return f"review worktree has {len(dirty)} modified file(s)"
    return None


def _candidates(
    repo: Path,
    entries: list[_Worktree],
    *,
    include_cherry: bool,
    merged_prs: _MergedPrs | None = None,
    orca: _OrcaWorkspaces | None = None,
    stash_dirty: bool = False,
    discard_untracked: bool = False,
    reviews: bool = False,
) -> tuple[list[_Candidate], list[str]]:
    """Classify worktrees under *repo*; return what may go and what will not.

    An Orca workspace is judged as a pool worktree is, but one with files *stash_dirty* or
    *discard_untracked* does not allow is skipped, not a reason to refuse every other removal.
    A detached worktree whose folder is named ``review-*`` is a review's scratch checkout: only
    *reviews* makes it a candidate, and then only while :func:`_review_skip` finds it idle; a
    worktree on a branch is never one just because its folder is named that.
    """
    primary = entries[0].path
    candidates: list[_Candidate] = []
    skipped: list[str] = []
    for worktree in entries[1:]:
        label = worktree.branch or "(detached)"
        selector: str | None = None
        if primary not in worktree.path.parents:
            selector, why = _outside_pool(worktree, entries, orca)
            if selector is None:
                skipped.append(why)
                continue
        if worktree.path == repo or worktree.path in repo.parents:
            skipped.append(f"{label}: contains this checkout")
            continue
        if worktree.branch is None:
            if not worktree.path.name.startswith(REVIEW_PREFIX):
                skipped.append(f"{label}: detached HEAD")
                continue
            review_why = _review_skip(worktree, entries, orca, reviews=reviews)
            if review_why is not None:
                skipped.append(f"{worktree.path.name}: {review_why}")
                continue
            try:
                links = _reparse_points(worktree.path)
            except _UnreadableError as err:
                skipped.append(f"{worktree.path.name}: {err}; left alone")
                continue
            candidates.append(
                _Candidate(
                    worktree=worktree,
                    merged=False,
                    dirty=[],
                    untracked=_changed(worktree.path, untracked=True),
                    links=links,
                    size=_size(worktree.path),
                    review=True,
                )
            )
            continue
        merged = _is_ancestor(repo, worktree.branch)
        pr: int | None = None
        if (
            merged
            and _never_committed(repo, worktree.branch)
            and (merged_prs is None or merged_prs.find(worktree.branch, worktree.head) is None)
        ):
            skipped.append(f"{label}: no commits in its reflog")
            continue
        if not merged:
            if merged_prs is not None:
                pr = merged_prs.find(worktree.branch, worktree.head)
            if pr is None:
                patches = _unmerged_patch_count(repo, worktree.branch)
                # A branch that moved on after its PR merged keeps its worktree, --cherry or not.
                later = merged_prs.moved_on(worktree.branch) if merged_prs else None
                if patches is None:
                    suffix = (
                        f"; tip differs from the head of merged #{later}"
                        if later is not None
                        else ""
                    )
                    skipped.append(f"{label}: cannot tell which patches are in main{suffix}")
                    continue
                reason = f"{patches} patch(es) not in main"
                if later is not None:
                    skipped.append(
                        f"{label}: {reason}; tip differs from the head of merged #{later}"
                    )
                    continue
                if not (include_cherry and patches == 0):
                    skipped.append(f"{label}: {reason}")
                    continue
        dirty = _changed(worktree.path, untracked=False)
        untracked = _changed(worktree.path, untracked=True)
        try:
            links = _reparse_points(worktree.path)
        except _UnreadableError as err:
            skipped.append(f"{label}: {err}; left alone")
            continue
        if selector is not None:
            reasons = _blocked(
                _Candidate(worktree, merged, dirty, untracked, [], 0),
                stash_dirty=stash_dirty,
                discard_untracked=discard_untracked,
            )
            if reasons:
                skipped.append(f"{label}: Orca workspace has {'; '.join(reasons)}")
                continue
        candidates.append(
            _Candidate(
                worktree=worktree,
                merged=merged,
                dirty=dirty,
                untracked=untracked,
                links=links,
                size=_size(worktree.path),
                pr=pr,
                orca=selector,
            )
        )
    return candidates, skipped


def _describe(candidate: _Candidate) -> str:
    """One report line for a candidate."""
    worktree = candidate.worktree
    if candidate.review:
        state = "review"
    else:
        state = "merged" if candidate.merged else "squash" if candidate.pr else "cherry"
    flags: list[str] = []
    if candidate.pr:
        flags.append(f"merged as #{candidate.pr}")
    if candidate.dirty:
        flags.append(f"{len(candidate.dirty)} modified")
    if candidate.untracked:
        flags.append(f"{len(candidate.untracked)} untracked")
    if candidate.links:
        flags.append(f"{len(candidate.links)} link(s)")
    if candidate.orca:
        flags.append("orca workspace")
    detail = ", ".join(flags) if flags else "clean"
    branch = worktree.branch or worktree.path.name
    return (
        f"  {state:<6} {branch:<42}{candidate.size / 1_048_576:9.1f} MiB"
        f"  {worktree.head[:10]}  {detail}"
    )


def _blocked(candidate: _Candidate, *, stash_dirty: bool, discard_untracked: bool) -> list[str]:
    """What stops *candidate* from being removed without losing work."""
    reasons: list[str] = []
    if candidate.dirty and not stash_dirty:
        reasons.append("modified files; pass --stash-dirty to stash them")
    if candidate.untracked and not discard_untracked:
        reasons.append("untracked files; pass --discard-untracked to drop them")
    return reasons


def _reap_one(
    repo: Path,
    candidate: _Candidate,
    *,
    stash_dirty: bool,
    discard_untracked: bool,
    orca: _OrcaWorkspaces | None = None,
) -> str | None:
    """Remove one candidate; return a failure message, or None on success.

    An Orca workspace goes through *orca* (``orca worktree rm``) after the same unlinking, and
    only while Orca, asked again now, still calls it idle. A review worktree is checked again
    the same way, and is kept when a nested worktree appeared under it since classification
    (neither status check sees a registered worktree's contents), when Orca now calls it live (or
    cannot be read and the path may be an Orca workspace), or when its quiet period started
    again while earlier candidates went.
    """
    worktree = candidate.worktree
    branch = worktree.branch
    path = worktree.path
    label = branch or path.name
    # The worktree must still hold the branch and tip it was classified with: one switched to
    # another branch is not this candidate, and a commit made since is in neither main nor
    # the merged PR.
    entries = _worktrees(repo)
    current = next((entry for entry in entries if entry.path == path), None)
    if current is None or current.branch != branch:
        return f"{label}: worktree changed since it was classified; left alone"
    if current.head != worktree.head:
        return (
            f"{label}: tip moved since it was classified "
            f"({worktree.head[:10]} -> {current.head[:10]}); left alone"
        )
    if candidate.review:
        nested = sorted(entry.path.name for entry in entries if path in entry.path.parents)
        if nested:
            return f"{label}: holds nested worktrees ({', '.join(nested)}); left alone"
        if orca is not None:
            orca.refresh()
        found = orca.find(path) if orca is not None else None
        if orca is None or orca.unavailable is not None:
            if _in_orca_base(path):
                return f"{label}: Orca is unavailable; left alone"
        elif found is not None and found.live is not None:
            return f"{label}: review worktree is in use ({found.live}); left alone"
        active = _review_activity(worktree)
        if active is not None:
            return f"{label}: review worktree; {active}; left alone"
    if candidate.orca is not None:
        if orca is None:
            return f"{label}: Orca workspace with no way to remove it; left alone"
        orca.refresh()
        found = orca.find(path)
        if found is None or found.live is not None:
            return f"{label}: Orca workspace is live or gone since it was classified; left alone"
    # Cleanliness is read now, not taken from classification: a forced remove must not drop
    # an edit made after reap listed the worktree.
    dirty = _changed(path, untracked=False)
    untracked = _changed(path, untracked=True)
    if dirty and not stash_dirty:
        return f"{label}: modified files"
    if untracked and not discard_untracked:
        return f"{label}: untracked files"
    if dirty:
        # The stash writes a changed tracked path back out through any link at or above it:
        # on Windows that empties a junction's target or fills it with tracked files (#557).
        changed = _changed_paths(path)
        if changed is None:
            return f"{label}: cannot list the changed paths; left alone"
        try:
            links = _links_a_stash_would_follow(path, changed)
        except _UnreadableError as err:
            return f"{label}: {err}; left alone"
        failures = _unlink_links(links)
        if failures:
            return f"{label}: cannot unlink: {'; '.join(failures)}"
        stash = _git(path, "stash", "push", "--message", f"reap {label}: uncommitted work")
        if stash.returncode != 0:
            return f"{label}: git stash failed: {stash.stderr.strip()}"
        if _changed(path, untracked=False):
            return f"{label}: still modified after stashing"
    tracked = _tracked_symlinks(path)
    if tracked is None:
        return f"{label}: cannot list tracked symlinks; left alone"
    try:
        unlink_failures = _unlink_reparse_points(path, tracked=tracked)
    except _UnreadableError as err:
        return f"{label}: {err}; left alone"
    if unlink_failures:
        return f"{label}: cannot unlink: {'; '.join(unlink_failures)}"
    try:
        remaining = _links_reap_may_unlink(path, tracked)
    except _UnreadableError as err:
        return f"{label}: {err}; left alone"
    if remaining:
        return f"{label}: links remain: {', '.join(str(item) for item in remaining)}"
    if _changed(path, untracked=False):
        return f"{label}: modified files appeared before removal; left alone"
    if candidate.orca is not None and orca is not None:
        orca_args = ["worktree", "rm", "--worktree", candidate.orca]
        if untracked:
            orca_args.append("--force")
        try:
            gone = orca.run(*orca_args)
        except (OSError, subprocess.SubprocessError) as err:
            return f"{label}: orca worktree rm failed: {err}"
        if gone.returncode != 0:
            detail = (gone.stderr or gone.stdout).strip()
            return f"{label}: orca worktree rm failed: {detail}"
    else:
        remove_args = ["worktree", "remove"]
        if untracked:
            remove_args.append("--force")
        remove = _git(repo, *remove_args, str(path))
        if remove.returncode != 0:
            return (
                f"{label}: git worktree remove failed: {remove.stderr.strip()}; if it left a"
                " directory behind, `mise run reap -- --prune --yes` removes it"
            )
    if branch is not None:
        if candidate.merged:
            delete = _git(repo, "branch", "-d", branch)
        else:
            # Compare-and-delete: refused if the branch moved off the classified tip.
            delete = _git(repo, "update-ref", "-d", f"refs/heads/{branch}", worktree.head)
        if delete.returncode != 0:
            return f"{label}: git branch delete failed: {delete.stderr.strip()}"
    # The environment lives in the shared cache, outside the checkout git just removed.
    discard_env(path)
    return None


def _is_checkout(path: Path) -> bool:
    """Whether *path* is a stunt-reel checkout: it holds both ``Cargo.toml`` and ``AGENTS.md``.

    Only called once :func:`_reparse_points` has proven *path* holds no link, so these are plain
    files and nothing here follows a junction.
    """
    return (path / "Cargo.toml").is_file() and (path / "AGENTS.md").is_file()


def _is_unregistered(path: Path) -> bool:
    """Whether *path* has no ``.git`` or a ``.git`` file naming a gitdir that is gone.

    This is git's own prunable test; a ``.git`` directory (a clone) is never unregistered.
    """
    marker = path / ".git"
    if marker.is_dir():
        return False
    if not marker.exists():
        return True
    try:
        text = marker.read_text(encoding="utf-8", errors="replace")
    except OSError:
        return False
    first = text.splitlines()[0] if text.strip() else ""
    if not first.startswith("gitdir:"):
        return False
    gitdir = Path(first.removeprefix("gitdir:").strip())
    if not gitdir.is_absolute():
        gitdir = path / gitdir
    return not gitdir.exists()


def _prune_leftovers(entries: list[_Worktree], *, confirmed: bool) -> tuple[int, int]:
    """Remove pool directories git no longer registers; return count and bytes."""
    primary = entries[0].path
    registered = {entry.path for entry in entries}
    removed = 0
    freed = 0
    for relative in POOL_DIRS:
        pool = primary / relative
        if not pool.is_dir() or is_link(pool):
            continue
        for child in sorted(pool.iterdir()):
            if not child.is_dir() or is_link(child) or child in registered:
                continue
            size = _size(child)
            print(f"  leftover {relative}/{child.name:<38}{size / 1_048_576:9.1f} MiB")
            if not confirmed:
                continue
            try:
                failures = _unlink_reparse_points(child)
                remaining = _reparse_points(child)
            except _UnreadableError as err:
                print(f"  ! {child.name}: {err}; left alone")
                continue
            if failures or remaining:
                print(f"  ! {child.name}: links remain; left alone")
                continue
            checkout = _is_checkout(child)
            if checkout and not _is_unregistered(child):
                print(f"  ! {child.name}: has a live .git; left alone")
                continue
            if not checkout and any(child.iterdir()):
                print(f"  ! {child.name}: holds files git does not know; left alone")
                continue
            try:
                # A checkout git lost (a failed remove) holds read-only git objects too.
                if checkout:
                    _remove_tree(child)
                else:
                    child.rmdir()
            except OSError as err:
                print(f"  ! {child.name}: {err}")
                continue
            discard_env(child)
            removed += 1
            freed += size
    return removed, freed


def _prune_envs(*, confirmed: bool) -> int:
    """Remove cached environments whose checkout is gone; return how many."""
    stale = orphan_envs()
    for target in stale:
        print(f"  env      {target.name}")
    if not confirmed or not stale:
        return 0
    return len(sweep_orphan_envs())


def _prune_branches(
    repo: Path, entries: list[_Worktree], *, include_cherry: bool, confirmed: bool
) -> tuple[int, int]:
    """Delete branches no worktree holds; return removed and kept counts.

    A merged branch is deleted by ``git branch -d``, which refuses an unmerged tip; a
    patch-equivalent one by its expected head (``update-ref -d <ref> <head>``), so a branch that
    moves between the classification and the delete is kept. A failed ``git cherry`` also keeps
    it, because unknown is not zero unmerged patches.
    """
    held = {entry.branch for entry in entries if entry.branch}
    result = _git(repo, "for-each-ref", "--format=%(refname:short) %(objectname)", "refs/heads")
    removed = 0
    kept = 0
    for line in sorted(result.stdout.splitlines()):
        branch, _, head = line.partition(" ")
        if not branch or branch == "main" or branch in held:
            continue
        merged = _is_ancestor(repo, branch)
        if not merged:
            if not include_cherry:
                kept += 1
                continue
            patches = _unmerged_patch_count(repo, branch)
            if patches is None:
                print(f"  ! {branch}: cannot tell which patches are in main; kept")
                kept += 1
                continue
            if patches != 0:
                kept += 1
                continue
        print(f"  branch   {branch:<48}{'merged' if merged else 'patch-equivalent'}")
        if not confirmed:
            continue
        if merged:
            delete = _git(repo, "branch", "-d", branch)
        else:
            delete = _git(repo, "update-ref", "-d", f"refs/heads/{branch}", head)
        if delete.returncode == 0:
            removed += 1
        else:
            print(f"  ! {branch}: {delete.stderr.strip()}")
            kept += 1
    return removed, kept


#: The build output ``--targets`` clears, Cargo's default target directory.
TARGET_DIR = "target"


def _target_is_merged(repo: Path, worktree: _Worktree, merged_prs: _MergedPrs) -> bool:
    """Whether *worktree*'s work is in main: a detached HEAD, a merged PR, or the ancestry test.

    The same tests :func:`_candidates` applies to a branch: a squash-merged PR found by
    :meth:`_MergedPrs.find`, or ancestry that :func:`_never_committed` does not discount.
    """
    if worktree.branch is None:
        return True
    if merged_prs.find(worktree.branch, worktree.head) is not None:
        return True
    return _is_ancestor(repo, worktree.branch) and not _never_committed(repo, worktree.branch)


def _target_candidates(
    repo: Path,
    entries: list[_Worktree],
    *,
    merged_prs: _MergedPrs,
    orca: _OrcaWorkspaces,
    claimed: frozenset[Path],
) -> tuple[list[tuple[_Worktree, int]], list[str]]:
    """Worktrees outside the pool whose ``target/`` may be cleared, with its size, and why not.

    *claimed* are the worktrees reap removes outright, whose ``target/`` goes with them. A
    worktree inside a pool directory is left to the rest of reap, and a live Orca workspace is
    never cleared, since a build may be writing into it.
    """
    pools = [repo / relative for relative in POOL_DIRS]
    found: list[tuple[_Worktree, int]] = []
    skipped: list[str] = []
    for worktree in entries[1:]:
        if worktree.path in claimed or any(pool in worktree.path.parents for pool in pools):
            continue
        target = worktree.path / TARGET_DIR
        if is_link(target):
            skipped.append(f"{worktree.path.name}: {TARGET_DIR} is a link; left alone")
            continue
        if not target.is_dir():
            continue
        label = worktree.branch or "(detached)"
        if not _target_is_merged(repo, worktree, merged_prs):
            skipped.append(f"{label}: {TARGET_DIR} kept, branch not merged")
            continue
        # find() reads Orca on first use, which is what sets unavailable.
        hit = orca.find(worktree.path)
        if hit is None and orca.unavailable is not None and _in_orca_base(worktree.path):
            skipped.append(f"{label}: {TARGET_DIR} kept, Orca is unavailable")
            continue
        if hit is not None and hit.live is not None:
            skipped.append(f"{label}: {TARGET_DIR} kept, Orca workspace is live ({hit.live})")
            continue
        found.append((worktree, _size(target)))
    return found, skipped


def _clear_target(worktree: _Worktree) -> str | None:
    """Delete one worktree's ``target/`` after unlinking every link inside it; a failure message or None.

    The walk never follows a link, the links are unlinked (never their targets) and a second
    walk proves none remain before the tree is removed, the same order ``reap`` uses for a
    checkout (ADR 0018).
    """
    label = worktree.branch or worktree.path.name
    target = worktree.path / TARGET_DIR
    if is_link(target) or not target.is_dir():
        return f"{label}: {TARGET_DIR} changed since it was classified; left alone"
    try:
        failures = _unlink_reparse_points(target)
        remaining = _reparse_points(target)
    except _UnreadableError as err:
        return f"{label}: {err}; left alone"
    if failures:
        return f"{label}: cannot unlink: {'; '.join(failures)}"
    if remaining:
        return f"{label}: links remain: {', '.join(str(item) for item in remaining)}"
    try:
        _remove_tree(target)
    except OSError as err:
        return f"{label}: cannot remove {TARGET_DIR}: {err}"
    return None


GIB = 1 << 30
DEFAULT_MIN_FREE_GB = 20.0


def _free_bytes(path: Path) -> int:
    """Free bytes on the drive holding *path*."""
    return shutil.disk_usage(path).free


def _space_is_short(free: int, min_free_gb: float) -> bool:
    """Whether *free* bytes is under the reaping bar of *min_free_gb* GiB."""
    return free < min_free_gb * GIB


#: Every source reap's rules live in: the entrypoint plus the modules it runs (issue #218).
SCRIPT_PATHS: tuple[str, ...] = (
    "python/scripts/worktree_init.py",
    "python/stunt_reel/worktree_clean.py",
    "python/stunt_reel/worktree_ensure.py",
    "python/stunt_reel/worktree_git.py",
    "python/stunt_reel/worktree_provision.py",
    "python/stunt_reel/worktree_reap.py",
    "python/stunt_reel/dataroot.py",
)
FETCH_TIMEOUT = 30


def _script_is_stale(repo: Path) -> tuple[bool, list[str]]:
    """Whether any source reap runs differs from ``origin/main``'s, and what to print.

    The primary checkout runs its own copy, so a checkout left on an old branch reaps with
    rules main has since fixed (issue #218). Each of :data:`SCRIPT_PATHS` must match main in
    both the committed copy and the working-tree file reap actually runs. A failed fetch
    compares with the last fetched ``origin/main``; a side that cannot be read is reported,
    does not count as stale on its own, and does not stop the other files being compared.
    """
    lines: list[str] = []
    fetch_error = _fetch_main(repo)
    if fetch_error is not None:
        lines.append(
            f"  ! cannot fetch origin main ({fetch_error}); comparing with the last fetched copy"
        )
    for relative in SCRIPT_PATHS:
        blobs: list[str] = []
        unreadable = False
        for rev in ("HEAD", "origin/main"):
            result = _git(repo, "rev-parse", "--verify", "--quiet", f"{rev}:{relative}")
            if result.returncode != 0:
                lines.append(f"  ! {rev}:{relative} is unreadable; cannot tell if reap is current")
                unreadable = True
                break
            blobs.append(result.stdout.strip())
        if unreadable:
            continue
        ours, main = blobs
        if ours == main:
            # HEAD matches, but reap runs the working-tree file, edits included.
            hashed = _git(repo, "hash-object", "--", relative)
            if hashed.returncode != 0:
                lines.append(f"  ! {relative} is unreadable; cannot tell if reap is current")
                continue
            local = hashed.stdout.strip()
            if local == main:
                continue
            lines.append(f"  ! stale reap: the working-tree {relative} is {local}")
            lines.append(f"    but origin/main:{relative} is {main};")
            lines.append(
                "    the working-tree copy has uncommitted changes; merge or discard them,"
                " or review them and pass --allow-stale-script to reap with them"
            )
            return True, lines
        lines.append(f"  ! stale reap: HEAD:{relative} is {ours}")
        lines.append(f"    but origin/main:{relative} is {main};")
        if _git(repo, "merge-base", "--is-ancestor", "origin/main", "HEAD").returncode == 0:
            # Ahead of main, not behind it: updating would not change the copy reap runs.
            lines.append(
                "    HEAD carries a reap change main lacks; merge it first,"
                " or review it and pass --allow-stale-script to reap with it"
            )
        else:
            lines.append(
                "    update the primary checkout to origin/main and run reap from it again"
            )
        return True, lines
    return False, lines


def _run_bounded(
    args: list[str], cwd: Path, timeout: float, env: dict[str, str] | None = None
) -> tuple[int, str]:
    """Run *args* for at most *timeout* seconds; return its exit code and stderr.

    No output goes through a pipe. On a timeout ``subprocess.run`` kills the process and
    then reads its pipes to the end, which never comes while a child it started (git's
    ssh, say) still holds them open. A temporary file has no end to wait for. Raises
    ``subprocess.TimeoutExpired`` and ``OSError`` as ``subprocess.run`` does.
    """
    with tempfile.TemporaryFile() as err:
        result = subprocess.run(  # noqa: S603
            args,
            cwd=cwd,
            stdin=subprocess.DEVNULL,
            stdout=subprocess.DEVNULL,
            stderr=err,
            check=False,
            timeout=timeout,
            env=env,
        )
        err.seek(0)
        return result.returncode, err.read().decode("utf-8", errors="replace")


def _fetch_main(repo: Path) -> str | None:
    """Fetch ``origin``'s ``main`` quietly; return why it failed, or ``None``.

    The refspec names the destination, so ``origin/main`` moves even when
    ``remote.origin.fetch`` does not cover ``main`` (a single-branch clone), where a bare
    ``git fetch origin main`` would update only ``FETCH_HEAD``.
    """
    git = shutil.which("git")
    if git is None:
        return "git is not on PATH"
    try:
        returncode, stderr = _run_bounded(
            [git, "fetch", "--quiet", "origin", "+refs/heads/main:refs/remotes/origin/main"],
            repo,
            FETCH_TIMEOUT,
            # Offline or signed out, git must fail rather than wait at a credential prompt.
            env={**os.environ, "GIT_TERMINAL_PROMPT": "0"},
        )
    except (OSError, subprocess.TimeoutExpired) as err:
        return str(err)
    if returncode == 0:
        return None
    lines = stderr.strip().splitlines()
    return lines[0] if lines else f"exit {returncode}"


def _reap(
    confirmed: bool,
    *,
    include_cherry: bool = False,
    prune: bool = False,
    stash_dirty: bool = False,
    discard_untracked: bool = False,
    force: bool = False,
    min_free_gb: float = DEFAULT_MIN_FREE_GB,
    allow_stale_script: bool = False,
    reviews: bool = False,
    targets: bool = False,
) -> int:
    """Remove merged worktrees and, with *reviews*, idle review ones, unlinking links first.

    With *targets*, it also clears ``target/`` in worktrees outside the pool whose work is merged
    or whose HEAD is detached (see :func:`_target_candidates`).

    A confirmed reap refuses when any source it runs differs from ``origin/main``'s, unless
    *allow_stale_script* is set; *force* does not lift that.
    It still removes nothing while the drive has *min_free_gb* GiB free or its free
    space cannot be read, unless *force* is set.
    """
    repo = REPO_ROOT
    try:
        entries = _worktrees(repo)
    except SharedDataError as err:
        print(f"  ! {err}")
        return 1
    if len(entries) < 2:
        print("no linked worktrees")
        return 0
    if entries[0].path != repo:
        print("reap must run from the primary checkout")
        return 1
    stale, notes = _script_is_stale(repo)
    for line in notes:
        print(line)
    if stale and confirmed and not allow_stale_script:
        print("\nrefusing to reap with a stale script; --allow-stale-script reaps anyway")
        return 1
    merged_prs = _MergedPrs(repo, _gh)
    orca = _OrcaWorkspaces(repo, _orca)
    candidates, skipped = _candidates(
        repo,
        entries,
        include_cherry=include_cherry,
        merged_prs=merged_prs,
        orca=orca,
        stash_dirty=stash_dirty,
        discard_untracked=discard_untracked,
        reviews=reviews,
    )
    print(f"worktree   {repo}")
    try:
        free = _free_bytes(repo)
    except OSError as err:
        print(f"  ! free space unknown ({err}); nothing removed without --force")
        short = False
        hold_reason = "free space unknown"
    else:
        print(
            f"disk       {free / GIB:.1f} GB free; reaping waits for under"
            f" {min_free_gb:g} GB (--force skips)"
        )
        short = _space_is_short(free, min_free_gb)
        hold_reason = "plenty of space"
    if merged_prs.unavailable is not None:
        print(
            f"  ! gh unavailable ({merged_prs.unavailable}); squash-merged branches are not"
            " recognised, using the ancestry and --cherry checks only"
        )
    if orca.unavailable is not None:
        print(
            f"  ! orca unavailable ({orca.unavailable}); Orca workspaces are not removed,"
            " and whether one is live is unknown; with --reviews, review worktrees are judged by activity"
        )
    print("candidates:")
    for candidate in candidates:
        print(_describe(candidate))
    if not candidates:
        print("  (none)")
    cleared: list[tuple[_Worktree, int]] = []
    if targets:
        claimed = frozenset(candidate.worktree.path for candidate in candidates)
        cleared, target_skipped = _target_candidates(
            repo, entries, merged_prs=merged_prs, orca=orca, claimed=claimed
        )
        skipped.extend(target_skipped)
        print(f"{TARGET_DIR} outside the pool:")
        for worktree, size in cleared:
            label = worktree.branch or "(detached)"
            print(f"  target   {label:<42}{size / 1_048_576:9.1f} MiB  {worktree.head[:10]}")
        if not cleared:
            print("  (none)")
    if skipped:
        print("skipped:")
        for line in skipped:
            print(f"  {line}")
    blocked = False
    for candidate in candidates:
        reasons = _blocked(candidate, stash_dirty=stash_dirty, discard_untracked=discard_untracked)
        if reasons:
            label = candidate.worktree.branch or "(detached)"
            print(f"  ! {label}: {'; '.join(reasons)}")
            blocked = True
    if blocked:
        print("\nrefusing to remove anything until every candidate is clean or allowed")
        return 1
    held = confirmed and not (short or force)
    if held:
        confirmed = False
    if not confirmed:
        if prune:
            _prune_leftovers(entries, confirmed=False)
            _prune_envs(confirmed=False)
            _prune_branches(repo, entries, include_cherry=include_cherry, confirmed=False)
        if held:
            print(f"\n{hold_reason}: nothing removed; --force reaps anyway")
        else:
            print("\ndry run; re-run with --yes to reap")
        return 0
    failed = 0
    reclaimed = 0
    reaped = 0
    for candidate in candidates:
        if candidate.orca is not None and orca.unavailable is not None:
            print(
                f'  orca worktree rm --worktree "{candidate.orca}"  # {candidate.worktree.branch}'
            )
            continue
        error = _reap_one(
            repo,
            candidate,
            stash_dirty=stash_dirty,
            discard_untracked=discard_untracked,
            orca=orca,
        )
        if error is not None:
            print(f"  ! {error}")
            failed += 1
            continue
        reaped += 1
        reclaimed += candidate.size
        removed = candidate.worktree.branch or candidate.worktree.path.name
        print(f"  removed  {removed}")
    print(f"\nreaped {reaped} worktree(s), {reclaimed / 1_048_576:.1f} MiB")
    if targets:
        cleared_bytes = 0
        cleared_count = 0
        for worktree, size in cleared:
            error = _clear_target(worktree)
            if error is not None:
                print(f"  ! {error}")
                failed += 1
                continue
            cleared_count += 1
            cleared_bytes += size
            print(f"  cleared  {worktree.branch or worktree.path.name} {TARGET_DIR}")
        print(f"cleared {cleared_count} {TARGET_DIR} dir(s), {cleared_bytes / 1_048_576:.1f} MiB")
    if prune:
        print("\npruning pool leftovers and branches without a worktree:")
        fresh = _worktrees(repo)
        leftover_dirs, leftover_bytes = _prune_leftovers(fresh, confirmed=True)
        envs = _prune_envs(confirmed=True)
        branches, kept = _prune_branches(repo, fresh, include_cherry=include_cherry, confirmed=True)
        print(
            f"  removed {branches} branch(es), {leftover_dirs} leftover dir(s) and"
            f" {envs} environment(s), {leftover_bytes / 1_048_576:.1f} MiB;"
            f" kept {kept} unmerged branch(es)"
        )
    return 1 if failed else 0
