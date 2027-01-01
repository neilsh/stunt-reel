"""The reap path never lets git delete through a data-root link.

Git's ``worktree remove`` has recursed through Windows junctions on one build and left
their skeletons on another, so [worktree_reap.py](../python/stunt_reel/worktree_reap.py)
unlinks every link git does not track, proves none remain, and only then removes the
checkout. These tests hold that order, the walker that never descends, and the refusal rules.
"""

from __future__ import annotations

import json
import os
import shutil
import subprocess
import sys
import time
from pathlib import Path
lazy from collections.abc import Iterator

import pytest

from git_helpers import run_git
from pytest_helpers import remove_basetemp, short_basetemp
from stunt_reel import dataroot, worktree_git, worktree_reap

SCRIPTS_DIR = Path(__file__).resolve().parent.parent / "python" / "scripts"
if str(SCRIPTS_DIR) not in sys.path:
    sys.path.insert(0, str(SCRIPTS_DIR))

import worktree_init  # noqa: E402

pytestmark = pytest.mark.windows


@pytest.fixture(autouse=True)
def _orca_base_relative_to_basetemp(
    monkeypatch: pytest.MonkeyPatch, tmp_path_factory: pytest.TempPathFactory
) -> None:
    """Judge Orca bases from a path's parts below pytest's basetemp, when it is under it.

    The basetemp lives inside this checkout, and an Orca checkout itself sits under an
    ``orca/workspaces`` folder, so a fixture path there would otherwise count as an Orca
    workspace base however the test built it. A path outside the basetemp is judged as
    given, unresolved, as the direct-call cases require.
    """
    original = worktree_reap._in_orca_base
    basetemp = tmp_path_factory.getbasetemp().resolve()

    def relative(path: Path) -> bool:
        resolved = path.resolve()
        if resolved.is_relative_to(basetemp):
            return original(Path(*resolved.relative_to(basetemp).parts))
        return original(path)

    monkeypatch.setattr(worktree_reap, "_in_orca_base", relative)


PORCELAIN = """\
worktree D:/git/example
HEAD 1111111111111111111111111111111111111111
branch refs/heads/main

worktree D:/git/example/.agents/worktrees/wt-a
HEAD 2222222222222222222222222222222222222222
branch refs/heads/wt-a

worktree C:/Users/me/orca/workspaces/example/fluke
HEAD 3333333333333333333333333333333333333333
branch refs/heads/neilsh/fluke

worktree D:/git/example/.agents/worktrees/detached
HEAD 4444444444444444444444444444444444444444
detached
"""


def _run_git(cwd: Path, *args: str) -> str:
    """Run git in the fixture repository at *cwd*, pinned to its own git directory (issue #868)."""
    return run_git(cwd, *args, check=True).stdout


def _init_repo(tmp_path: Path) -> Path:
    repo = tmp_path / "repo"
    repo.mkdir()
    _run_git(repo, "init", "-q", "-b", "main")
    (repo / "a.txt").write_text("a", encoding="utf-8")
    _run_git(repo, "add", "a.txt")
    _run_git(
        repo,
        "commit",
        "-qm",
        "init",
    )
    return repo


def _head(worktree: Path) -> str:
    """The commit a worktree holds, as reap classifies it."""
    return _run_git(worktree, "rev-parse", "HEAD").strip()


def _ignore_corpus(repo: Path) -> None:
    """Ignore the data-root link as a real checkout's .gitignore does."""
    exclude = repo / ".git" / "info" / "exclude"
    exclude.write_bytes(exclude.read_bytes() + b"corpus\n")


def _junction(link: Path, target: Path) -> None:
    if os.name != "nt":
        pytest.skip("directory junctions are a Windows feature")
    shell = os.environ.get("COMSPEC", "cmd.exe")
    subprocess.run(  # noqa: S603
        [shell, "/c", "mklink", "/J", str(link), str(target)],
        capture_output=True,
        text=True,
        check=True,
    )


def _symlink(link: Path, target: Path) -> None:
    """Make *link* a symlink to *target*, skipping where the OS refuses the privilege."""
    try:
        link.symlink_to(target, target_is_directory=target.is_dir())
    except OSError as err:
        pytest.skip(f"cannot make a symlink here: {err}")


def test_parse_worktrees_reads_primary_branch_and_detached() -> None:
    entries = worktree_git._parse_worktrees(PORCELAIN)
    assert [entry.branch for entry in entries] == ["main", "wt-a", "neilsh/fluke", None]
    assert entries[0].path == Path("D:/git/example")
    assert entries[2].path == Path("C:/Users/me/orca/workspaces/example/fluke")


def test_walker_finds_a_junction_without_descending(tmp_path: Path) -> None:
    target = tmp_path / "data"
    (target / "nested").mkdir(parents=True)
    (target / "nested" / "keep.txt").write_text("keep", encoding="utf-8")
    checkout = tmp_path / "checkout"
    checkout.mkdir()
    _junction(checkout / "corpus", target)
    links = worktree_reap._reparse_points(checkout)
    assert links is not None
    assert [path.name for path in links] == ["corpus"]


def test_walker_refuses_when_a_directory_cannot_be_listed(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    """A skipped directory must not look link-free: the empty list is the removal proof."""
    root = tmp_path / "checkout"
    (root / "nested").mkdir(parents=True)
    (root / "nested" / "keep.txt").write_text("keep", encoding="utf-8")
    unreadable = root / "nested"
    real_scandir = os.scandir

    def scandir(path: str | Path) -> object:
        if Path(path) == unreadable:
            raise PermissionError(5, "Access is denied")
        return real_scandir(path)

    monkeypatch.setattr(os, "scandir", scandir)

    with pytest.raises(worktree_reap._UnreadableError) as raised:
        worktree_reap._reparse_points(root)

    assert raised.value.path == unreadable


def _refuse_scan(monkeypatch: pytest.MonkeyPatch, path: Path) -> None:
    """Make the link walk stop at *path*, as a directory it cannot list does."""

    def scan(_root: Path) -> list[Path]:
        raise worktree_reap._UnreadableError(path)

    monkeypatch.setattr(worktree_reap, "_reparse_points", scan)


def test_unlinking_keeps_the_target_and_clears_every_link(tmp_path: Path) -> None:
    target = tmp_path / "data"
    target.mkdir()
    (target / "keep.txt").write_text("keep", encoding="utf-8")
    checkout = tmp_path / "checkout"
    checkout.mkdir()
    _junction(checkout / "corpus", target)
    _junction(checkout / "captures", target)
    assert worktree_reap._unlink_reparse_points(checkout) == []
    assert worktree_reap._reparse_points(checkout) == []
    assert (target / "keep.txt").read_text(encoding="utf-8") == "keep"


def _refuse_rmdir_on(monkeypatch: pytest.MonkeyPatch, link: Path) -> None:
    """Make Python's directory removal fail on *link* the way a Controlled Folder Access host does."""
    real = Path.rmdir

    def refuse(self: Path) -> None:
        if self == link:
            raise PermissionError(5, "Access is denied", str(self))
        real(self)

    monkeypatch.setattr(Path, "rmdir", refuse)


def test_remove_link_falls_back_to_the_shell_rmdir_when_python_is_refused(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    target = tmp_path / "data"
    (target / "nested").mkdir(parents=True)
    (target / "nested" / "keep.txt").write_text("keep", encoding="utf-8")
    link = tmp_path / "corpus"
    _junction(link, target)
    _refuse_rmdir_on(monkeypatch, link)
    calls: list[str] = []
    real_run = subprocess.run

    def spy(command: str, *args: object, **kwargs: object) -> subprocess.CompletedProcess[str]:
        calls.append(command)
        return real_run(command, *args, **kwargs)  # type: ignore[call-overload,no-any-return]

    monkeypatch.setattr(subprocess, "run", spy)

    dataroot.remove_link(link)

    assert not os.path.lexists(link)
    assert (target / "nested" / "keep.txt").read_text(encoding="utf-8") == "keep"
    (command,) = calls
    # The path rides in the environment, never on cmd's command line.
    assert command.endswith(f'/d /v:on /c rmdir "!{dataroot._RMDIR_PATH_VAR}!"')
    assert str(link) not in command
    assert "/s" not in command.lower()


@pytest.mark.parametrize(
    "name", ["x&rmdir data&x", "x%PATH%x", "a;b", "p (1)", "c^d", "e!f!g", "Jos\u00e9"]
)
def test_shell_rmdir_takes_any_valid_name_as_plain_text(tmp_path: Path, name: str) -> None:
    """cmd metacharacters and non-ASCII in a junction name neither run nor block removal."""
    target = tmp_path / "data"
    target.mkdir()
    (target / "keep.txt").write_text("keep", encoding="utf-8")
    plain = tmp_path / "plain"
    _junction(plain, target)
    # mklink would parse the name itself, so make the junction plain and rename it.
    link = tmp_path / name
    plain.rename(link)

    dataroot._shell_rmdir(link)

    assert not os.path.lexists(link)
    assert (target / "keep.txt").read_text(encoding="utf-8") == "keep"
    assert sorted(p.name for p in tmp_path.iterdir()) == ["data"]


def test_remove_link_reports_both_errors_when_the_fallback_fails_too(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    target = tmp_path / "data"
    target.mkdir()
    link = tmp_path / "corpus"
    _junction(link, target)
    _refuse_rmdir_on(monkeypatch, link)

    def refuse_shell(_path: Path) -> None:
        raise OSError("rmdir exited 5: Access is denied.")

    monkeypatch.setattr(dataroot, "_shell_rmdir", refuse_shell)

    with pytest.raises(OSError, match=r"WinError 5|Access is denied") as raised:
        dataroot.remove_link(link)

    assert "rmdir exited 5" in str(raised.value)
    assert "rmdir refused" in str(raised.value)
    assert dataroot.is_link(link)


def test_reap_one_leaves_the_worktree_alone_when_a_link_cannot_be_removed(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    repo = _init_repo(tmp_path)
    worktree = tmp_path / "wt"
    _run_git(repo, "worktree", "add", "-q", str(worktree), "-b", "wt-test")
    target = tmp_path / "data"
    target.mkdir()
    link = worktree / "corpus"
    _junction(link, target)
    _refuse_rmdir_on(monkeypatch, link)

    def refuse_shell(_path: Path) -> None:
        raise OSError("rmdir exited 5: Access is denied.")

    monkeypatch.setattr(dataroot, "_shell_rmdir", refuse_shell)
    candidate = worktree_reap._Candidate(
        worktree=worktree_git._Worktree(path=worktree, head=_head(worktree), branch="wt-test"),
        merged=True,
        dirty=[],
        untracked=[],
        links=[link],
        size=0,
    )

    error = worktree_reap._reap_one(repo, candidate, stash_dirty=False, discard_untracked=False)

    assert error is not None
    assert "cannot unlink" in error
    assert "rmdir refused" in error
    assert "rmdir exited 5" in error
    assert worktree.is_dir()
    assert worktree_reap._reparse_points(worktree) == [link]
    assert "wt-test" in _run_git(repo, "branch", "--format=%(refname:short)").split()


def test_reap_one_finishes_through_the_fallback_and_keeps_the_target(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    repo = _init_repo(tmp_path)
    worktree = tmp_path / "wt"
    _run_git(repo, "worktree", "add", "-q", str(worktree), "-b", "wt-test")
    target = tmp_path / "data"
    target.mkdir()
    (target / "keep.txt").write_text("keep", encoding="utf-8")
    link = worktree / "corpus"
    _junction(link, target)
    _ignore_corpus(repo)
    _refuse_rmdir_on(monkeypatch, link)
    candidate = worktree_reap._Candidate(
        worktree=worktree_git._Worktree(path=worktree, head=_head(worktree), branch="wt-test"),
        merged=True,
        dirty=[],
        untracked=[],
        links=[link],
        size=0,
    )

    assert (
        worktree_reap._reap_one(repo, candidate, stash_dirty=False, discard_untracked=False) is None
    )
    assert not worktree.exists()
    assert (target / "keep.txt").read_text(encoding="utf-8") == "keep"


def test_blocked_names_the_flag_that_lifts_it() -> None:
    candidate = worktree_reap._Candidate(
        worktree=worktree_git._Worktree(path=Path("D:/git/example/wt"), head="0", branch="b"),
        merged=True,
        dirty=[" M a.txt"],
        untracked=["?? scratch.txt"],
        links=[],
        size=0,
    )
    assert len(worktree_reap._blocked(candidate, stash_dirty=False, discard_untracked=False)) == 2
    assert worktree_reap._blocked(candidate, stash_dirty=True, discard_untracked=False) == [
        "untracked files; pass --discard-untracked to drop them"
    ]
    assert worktree_reap._blocked(candidate, stash_dirty=True, discard_untracked=True) == []


def test_reap_one_unlinks_then_removes_and_keeps_the_target(tmp_path: Path) -> None:
    if os.name != "nt":
        pytest.skip("directory junctions are a Windows feature")
    repo = _init_repo(tmp_path)
    worktree = tmp_path / "wt"
    _run_git(repo, "worktree", "add", "-q", str(worktree), "-b", "wt-test")
    target = tmp_path / "data"
    (target / "nested").mkdir(parents=True)
    (target / "nested" / "keep.txt").write_text("keep", encoding="utf-8")
    _junction(worktree / "corpus", target)
    _ignore_corpus(repo)
    candidate = worktree_reap._Candidate(
        worktree=worktree_git._Worktree(path=worktree, head=_head(worktree), branch="wt-test"),
        merged=True,
        dirty=[],
        untracked=[],
        links=worktree_reap._reparse_points(worktree),
        size=0,
    )
    assert candidate.links
    assert (
        worktree_reap._reap_one(repo, candidate, stash_dirty=False, discard_untracked=False) is None
    )
    assert not worktree.exists()
    assert (target / "nested" / "keep.txt").read_text(encoding="utf-8") == "keep"
    branches = _run_git(repo, "branch", "--format=%(refname:short)")
    assert "wt-test" not in branches.split()


def test_reap_one_keeps_a_tracked_symlink_and_reaps(tmp_path: Path) -> None:
    """A tracked symlink is git's leaf to remove, not a data-root link (issue #541)."""
    repo = _init_repo(tmp_path)
    target = tmp_path / "shared"
    target.mkdir()
    (target / "keep.txt").write_text("keep", encoding="utf-8")
    _symlink(repo / "skills", target)
    _run_git(repo, "add", "skills")
    _run_git(
        repo,
        "commit",
        "-qm",
        "tracked symlink",
    )
    mode = _run_git(repo, "ls-files", "-s", "skills").split(" ", 1)[0]
    if mode != "120000":
        pytest.skip(f"git recorded the symlink as mode {mode}; core.symlinks is off here")
    worktree = tmp_path / "wt"
    _run_git(repo, "worktree", "add", "-q", str(worktree), "-b", "wt-test")
    assert dataroot.is_link(worktree / "skills")
    assert _run_git(worktree, "status", "--porcelain").strip() == ""
    candidate = worktree_reap._Candidate(
        worktree=worktree_git._Worktree(path=worktree, head=_head(worktree), branch="wt-test"),
        merged=True,
        dirty=[],
        untracked=[],
        links=worktree_reap._reparse_points(worktree),
        size=0,
    )

    error = worktree_reap._reap_one(repo, candidate, stash_dirty=False, discard_untracked=False)

    assert error is None
    assert not worktree.exists()
    assert (target / "keep.txt").read_text(encoding="utf-8") == "keep"


def _tracked_symlink_repo(tmp_path: Path) -> tuple[Path, Path, Path]:
    """A repo whose skills path is a tracked symlink, a worktree holding it, and its target."""
    repo = _init_repo(tmp_path)
    target = tmp_path / "shared"
    target.mkdir()
    (target / "keep.txt").write_text("keep", encoding="utf-8")
    _symlink(repo / "skills", target)
    _run_git(repo, "add", "skills")
    _run_git(
        repo,
        "commit",
        "-qm",
        "tracked symlink",
    )
    mode = _run_git(repo, "ls-files", "-s", "skills").split(" ", 1)[0]
    if mode != "120000":
        pytest.skip(f"git recorded the symlink as mode {mode}; core.symlinks is off here")
    worktree = tmp_path / "wt"
    _run_git(repo, "worktree", "add", "-q", str(worktree), "-b", "wt-test")
    assert dataroot.is_link(worktree / "skills")
    return repo, worktree, target


def _candidate(worktree: Path) -> worktree_reap._Candidate:
    """The candidate _reap_one would see for a worktree holding wt-test."""
    return worktree_reap._Candidate(
        worktree=worktree_git._Worktree(path=worktree, head=_head(worktree), branch="wt-test"),
        merged=True,
        dirty=[],
        untracked=[],
        links=worktree_reap._reparse_points(worktree),
        size=0,
    )


def test_reap_one_unlinks_a_junction_at_a_tracked_symlink_before_stashing(
    tmp_path: Path,
) -> None:
    """The stash restores the tracked symlink through the junction, emptying its target."""
    repo, worktree, target = _tracked_symlink_repo(tmp_path)
    link = worktree / "skills"
    link.unlink()
    _junction(link, target)
    (worktree / "a.txt").write_text("edited", encoding="utf-8")

    error = worktree_reap._reap_one(
        repo, _candidate(worktree), stash_dirty=True, discard_untracked=False
    )

    assert error is None
    assert not worktree.exists()
    assert (target / "keep.txt").read_text(encoding="utf-8") == "keep"
    assert [path.name for path in target.iterdir()] == ["keep.txt"]


def test_reap_one_unlinks_a_junction_over_a_tracked_directory_before_stashing(
    tmp_path: Path,
) -> None:
    """The stash wrote the tracked files through the junction into its target."""
    repo = _init_repo(tmp_path)
    (repo / "skills").mkdir()
    (repo / "skills" / "a.txt").write_text("a", encoding="utf-8")
    (repo / "skills" / "b.txt").write_text("b", encoding="utf-8")
    _run_git(repo, "add", "skills")
    _run_git(
        repo,
        "commit",
        "-qm",
        "tracked directory",
    )
    target = tmp_path / "shared"
    target.mkdir()
    (target / "keep.txt").write_text("keep", encoding="utf-8")
    worktree = tmp_path / "wt"
    _run_git(repo, "worktree", "add", "-q", str(worktree), "-b", "wt-test")
    shutil.rmtree(worktree / "skills")
    _junction(worktree / "skills", target)
    (worktree / "a.txt").write_text("edited", encoding="utf-8")
    # The target's own file looks untracked beneath the tracked directory, so this run
    # has to allow discarding untracked files as well as stashing the edit.
    assert "?? skills/keep.txt" in _run_git(worktree, "status", "--porcelain")

    error = worktree_reap._reap_one(
        repo, _candidate(worktree), stash_dirty=True, discard_untracked=True
    )

    assert error is None
    assert not worktree.exists()
    assert (target / "keep.txt").read_text(encoding="utf-8") == "keep"
    assert [path.name for path in target.iterdir()] == ["keep.txt"]


def test_stashing_another_file_leaves_a_clean_tracked_symlink_to_git(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    """Only a link git reports changed is unlinked; a clean one stays for git (#541)."""
    repo, worktree, target = _tracked_symlink_repo(tmp_path)
    (worktree / "a.txt").write_text("edited", encoding="utf-8")
    unlinked: list[Path] = []
    remove = dataroot.remove_link

    def record(path: Path) -> None:
        unlinked.append(path)
        remove(path)

    monkeypatch.setattr(worktree_reap, "remove_link", record)

    error = worktree_reap._reap_one(
        repo, _candidate(worktree), stash_dirty=True, discard_untracked=False
    )

    assert error is None
    assert not worktree.exists()
    assert worktree / "skills" not in unlinked
    assert (target / "keep.txt").read_text(encoding="utf-8") == "keep"
    assert "reap wt-test: uncommitted work" in _run_git(repo, "stash", "list")


def test_reap_one_refuses_to_stash_when_a_changed_tracked_link_cannot_be_unlinked(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    """A link the stash would follow is unlinked first, or the worktree is left alone."""
    repo, worktree, target = _tracked_symlink_repo(tmp_path)
    link = worktree / "skills"
    link.unlink()
    _junction(link, target)
    (worktree / "a.txt").write_text("edited", encoding="utf-8")
    _refuse_rmdir_on(monkeypatch, link)

    def refuse_shell(_path: Path) -> None:
        raise OSError("rmdir exited 5: Access is denied.")

    monkeypatch.setattr(dataroot, "_shell_rmdir", refuse_shell)

    error = worktree_reap._reap_one(
        repo, _candidate(worktree), stash_dirty=True, discard_untracked=False
    )

    assert error is not None
    assert "cannot unlink" in error
    assert str(link) in error
    assert worktree.is_dir()
    assert dataroot.is_link(link)
    assert (worktree / "a.txt").read_text(encoding="utf-8") == "edited"
    assert (target / "keep.txt").read_text(encoding="utf-8") == "keep"
    assert _run_git(worktree, "stash", "list") == ""
    assert "wt-test" in _run_git(repo, "branch", "--format=%(refname:short)").split()


def test_reap_one_refuses_when_the_tracked_links_cannot_be_listed(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    """An unreadable link list must stop reap before it unlinks anything (issue #541)."""
    repo = _init_repo(tmp_path)
    target = tmp_path / "shared"
    target.mkdir()
    (target / "keep.txt").write_text("keep", encoding="utf-8")
    _symlink(repo / "skills", target)
    _run_git(repo, "add", "skills")
    _run_git(
        repo,
        "commit",
        "-qm",
        "tracked symlink",
    )
    mode = _run_git(repo, "ls-files", "-s", "skills").split(" ", 1)[0]
    if mode != "120000":
        pytest.skip(f"git recorded the symlink as mode {mode}; core.symlinks is off here")
    worktree = tmp_path / "wt"
    _run_git(repo, "worktree", "add", "-q", str(worktree), "-b", "wt-test")
    real_git = worktree_git._git

    def refuse_ls_files(repo_path: Path, *args: str) -> subprocess.CompletedProcess[str]:
        if args[:3] == ("ls-files", "-s", "-z"):
            return subprocess.CompletedProcess(
                args=["git", *args], returncode=128, stdout="", stderr="boom"
            )
        return real_git(repo_path, *args)

    monkeypatch.setattr(worktree_reap, "_git", refuse_ls_files)
    candidate = worktree_reap._Candidate(
        worktree=worktree_git._Worktree(path=worktree, head=_head(worktree), branch="wt-test"),
        merged=True,
        dirty=[],
        untracked=[],
        links=worktree_reap._reparse_points(worktree),
        size=0,
    )

    error = worktree_reap._reap_one(repo, candidate, stash_dirty=False, discard_untracked=False)

    assert error is not None
    assert "tracked symlinks" in error
    assert worktree.is_dir()
    assert dataroot.is_link(worktree / "skills")


def test_reap_one_refuses_when_the_links_cannot_be_scanned(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    """An incomplete walk cannot prove no link remains, so reap must leave the worktree."""
    repo = _init_repo(tmp_path)
    worktree = tmp_path / "wt"
    _run_git(repo, "worktree", "add", "-q", str(worktree), "-b", "wt-test")
    unreadable = worktree / "nested"
    candidate = worktree_reap._Candidate(
        worktree=worktree_git._Worktree(path=worktree, head=_head(worktree), branch="wt-test"),
        merged=True,
        dirty=[],
        untracked=[],
        links=[],
        size=0,
    )
    _refuse_scan(monkeypatch, unreadable)

    error = worktree_reap._reap_one(repo, candidate, stash_dirty=False, discard_untracked=False)

    assert error is not None
    assert f"cannot scan {unreadable} for links" in error
    assert worktree.is_dir()
    assert "wt-test" in _run_git(repo, "branch", "--format=%(refname:short)").split()


def test_reap_one_refuses_when_the_proof_rescan_fails(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    """The second walk is ADR 0018's proof: a partial one must refuse ``worktree remove``."""
    repo = _init_repo(tmp_path)
    worktree = tmp_path / "wt"
    _run_git(repo, "worktree", "add", "-q", str(worktree), "-b", "wt-test")
    nested = worktree / "nested"
    nested.mkdir()
    scans = 0
    real_scandir = os.scandir

    def scandir(path: str | Path) -> object:
        nonlocal scans
        if Path(path) == nested:
            scans += 1
            if scans == 2:
                raise PermissionError(5, "Access is denied")
        return real_scandir(path)

    monkeypatch.setattr(os, "scandir", scandir)
    candidate = worktree_reap._Candidate(
        worktree=worktree_git._Worktree(path=worktree, head=_head(worktree), branch="wt-test"),
        merged=True,
        dirty=[],
        untracked=[],
        links=[],
        size=0,
    )

    error = worktree_reap._reap_one(repo, candidate, stash_dirty=False, discard_untracked=False)

    assert scans == 2
    assert error is not None
    assert f"cannot scan {nested} for links" in error
    assert worktree.is_dir()
    assert "wt-test" in _run_git(repo, "branch", "--format=%(refname:short)").split()
    assert worktree in [entry.path for entry in worktree_git._worktrees(repo)]


def test_reap_one_discards_the_worktrees_cached_environment(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    # The environment lives in the shared cache, outside the checkout git removes, so
    # reap has to delete it or every reaped worktree leaves one behind.
    if os.name != "nt":
        pytest.skip("directory junctions are a Windows feature")
    repo = _init_repo(tmp_path)
    worktree = tmp_path / "wt"
    _run_git(repo, "worktree", "add", "-q", str(worktree), "-b", "wt-test")
    monkeypatch.setattr(dataroot, "REPO_ROOT", repo)
    target = dataroot.env_target(worktree)
    target.mkdir(parents=True)
    dataroot.env_marker(target).write_text(str(worktree), encoding="utf-8")
    dataroot.create_link(worktree / ".venv", target)
    candidate = worktree_reap._Candidate(
        worktree=worktree_git._Worktree(path=worktree, head=_head(worktree), branch="wt-test"),
        merged=True,
        dirty=[],
        untracked=[],
        links=worktree_reap._reparse_points(worktree),
        size=0,
    )
    assert (
        worktree_reap._reap_one(repo, candidate, stash_dirty=False, discard_untracked=False) is None
    )
    assert not target.exists()
    assert not dataroot.env_marker(target).exists()


def test_candidates_keep_unmerged_and_outside_pool(tmp_path: Path) -> None:
    repo = _init_repo(tmp_path)
    pool = repo / ".agents" / "worktrees"
    pool.mkdir(parents=True)
    _run_git(repo, "worktree", "add", "-q", str(pool / "merged"), "-b", "merged")
    _merge_into_main(repo, pool / "merged", "m.txt")
    _run_git(repo, "worktree", "add", "-q", str(pool / "unmerged"), "-b", "unmerged")
    (pool / "unmerged" / "b.txt").write_text("b", encoding="utf-8")
    _run_git(pool / "unmerged", "add", "b.txt")
    _run_git(
        pool / "unmerged",
        "commit",
        "-qm",
        "work",
    )
    outside = tmp_path / "outside"
    _run_git(repo, "worktree", "add", "-q", str(outside), "-b", "outside")

    candidates, skipped = worktree_reap._candidates(
        repo, worktree_git._worktrees(repo), include_cherry=False
    )

    assert [candidate.worktree.branch for candidate in candidates] == ["merged"]
    joined = "\n".join(skipped)
    assert "unmerged: 1 patch(es) not in main" in joined
    assert "outside: outside this checkout's worktree pool" in joined


def test_unmerged_patch_count_is_none_when_git_cherry_fails(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    """A failed `git cherry` is unknown, not zero unmerged patches."""

    def failing_cherry(_repo: Path, *args: str) -> subprocess.CompletedProcess[str]:
        assert args[:1] == ("cherry",)
        return subprocess.CompletedProcess(args, 128, "", "fatal: not a git repository")

    monkeypatch.setattr(worktree_reap, "_git", failing_cherry)

    assert worktree_reap._unmerged_patch_count(tmp_path, "work") is None


def test_candidates_keep_a_branch_when_git_cherry_fails(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    """`--cherry` must not classify an unmerged branch from an unknown patch count."""
    repo = _init_repo(tmp_path)
    pool = repo / ".agents" / "worktrees"
    pool.mkdir(parents=True)
    _run_git(repo, "worktree", "add", "-q", str(pool / "work"), "-b", "work")
    (pool / "work" / "b.txt").write_text("b", encoding="utf-8")
    _run_git(pool / "work", "add", "b.txt")
    _run_git(pool / "work", "commit", "-qm", "work")
    monkeypatch.setattr(worktree_reap, "_unmerged_patch_count", lambda *_args: None)

    candidates, skipped = worktree_reap._candidates(
        repo, worktree_git._worktrees(repo), include_cherry=True
    )

    assert candidates == []
    assert any("cannot tell which patches are in main" in line for line in skipped)


def test_candidates_skip_a_worktree_when_the_link_scan_fails(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    """An unreadable walk is a skip that names the directory, never a candidate."""
    repo = _init_repo(tmp_path)
    pool = repo / ".agents" / "worktrees"
    pool.mkdir(parents=True)
    _run_git(repo, "worktree", "add", "-q", str(pool / "merged"), "-b", "merged")
    _merge_into_main(repo, pool / "merged", "m.txt")
    unreadable = pool / "merged" / "nested"
    _refuse_scan(monkeypatch, unreadable)

    candidates, skipped = worktree_reap._candidates(
        repo, worktree_git._worktrees(repo), include_cherry=False
    )

    assert candidates == []
    assert skipped == [f"merged: cannot scan {unreadable} for links; left alone"]


def test_prune_branches_deletes_a_cherry_branch_by_expected_head(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    """A cherry-equivalent branch goes by compare-and-delete, never by name."""
    head = "a" * 40
    calls: list[tuple[str, ...]] = []

    def fake_git(_repo: Path, *args: str) -> subprocess.CompletedProcess[str]:
        calls.append(args)
        if args[:1] == ("for-each-ref",):
            return subprocess.CompletedProcess(args, 0, f"work {head}\n", "")
        if args[:2] == ("merge-base", "--is-ancestor"):
            return subprocess.CompletedProcess(args, 1, "", "")
        if args[:1] == ("update-ref",):
            return subprocess.CompletedProcess(args, 0, "", "")
        return subprocess.CompletedProcess(args, 1, "", "unexpected")

    monkeypatch.setattr(worktree_reap, "_git", fake_git)
    monkeypatch.setattr(worktree_reap, "_unmerged_patch_count", lambda *_args: 0)

    removed, kept = worktree_reap._prune_branches(tmp_path, [], include_cherry=True, confirmed=True)

    assert (removed, kept) == (1, 0)
    assert ("update-ref", "-d", "refs/heads/work", head) in calls
    assert not any(call[:2] == ("branch", "-D") for call in calls)


def test_prune_branches_keeps_a_branch_when_git_cherry_fails(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    """An unknown patch count keeps the branch, even with `--cherry`."""
    head = "b" * 40
    calls: list[tuple[str, ...]] = []

    def fake_git(_repo: Path, *args: str) -> subprocess.CompletedProcess[str]:
        calls.append(args)
        if args[:1] == ("for-each-ref",):
            return subprocess.CompletedProcess(args, 0, f"work {head}\n", "")
        if args[:2] == ("merge-base", "--is-ancestor"):
            return subprocess.CompletedProcess(args, 1, "", "")
        return subprocess.CompletedProcess(args, 1, "", "unexpected")

    monkeypatch.setattr(worktree_reap, "_git", fake_git)
    monkeypatch.setattr(worktree_reap, "_unmerged_patch_count", lambda *_args: None)

    removed, kept = worktree_reap._prune_branches(tmp_path, [], include_cherry=True, confirmed=True)

    assert (removed, kept) == (0, 1)
    assert not any(call[:1] == ("update-ref",) for call in calls)


def test_prune_branches_keeps_a_cherry_branch_that_moved_before_the_delete(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str]
) -> None:
    """#1300: the delete names the classified head, so a branch that moved after it is kept."""
    repo = _init_repo(tmp_path)
    _run_git(repo, "branch", "work")
    _run_git(repo, "switch", "-q", "work")
    _commit(repo, "w.txt")
    _run_git(repo, "switch", "-q", "main")
    old_tip = _run_git(repo, "rev-parse", "refs/heads/work").strip()

    def move_then_report_zero(_repo: Path, branch: str) -> int:
        tree = _run_git(repo, "rev-parse", f"{branch}^{{tree}}").strip()
        moved = _run_git(repo, "commit-tree", tree, "-p", old_tip, "-m", "moved").strip()
        _run_git(repo, "update-ref", f"refs/heads/{branch}", moved, old_tip)
        return 0

    monkeypatch.setattr(worktree_reap, "_unmerged_patch_count", move_then_report_zero)

    removed, kept = worktree_reap._prune_branches(
        repo, worktree_git._worktrees(repo), include_cherry=True, confirmed=True
    )

    moved_tip = _run_git(repo, "rev-parse", "refs/heads/work").strip()
    out = capsys.readouterr().out
    assert (removed, kept) == (0, 1)
    assert moved_tip != old_tip
    assert _run_git(repo, "rev-parse", "refs/heads/work").strip() == moved_tip
    assert "branch   work" in out
    assert "! work:" in out


def test_prune_leftovers_keeps_a_leftover_when_the_link_scan_fails(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str]
) -> None:
    """An unreadable walk keeps the leftover and names the directory (#1301)."""
    repo = _init_repo(tmp_path)
    leftover = repo / ".agents" / "worktrees" / "leftover"
    unreadable = leftover / "nested"
    unreadable.mkdir(parents=True)
    _refuse_scan(monkeypatch, unreadable)

    removed, freed = worktree_reap._prune_leftovers(worktree_git._worktrees(repo), confirmed=True)

    assert (removed, freed) == (0, 0)
    assert leftover.is_dir()
    out = capsys.readouterr().out
    assert f"! leftover: cannot scan {unreadable} for links; left alone" in out


def test_a_fresh_worktree_is_skipped_and_a_fast_forwarded_branch_is_reaped(
    tmp_path: Path,
) -> None:
    """A branch with no commits of its own is an ancestor of main from birth (issue #196)."""
    repo = _init_repo(tmp_path)
    pool = repo / ".agents" / "worktrees"
    pool.mkdir(parents=True)
    _run_git(repo, "worktree", "add", "-q", str(pool / "new"), "-b", "new", "main")
    _run_git(repo, "worktree", "add", "-q", str(pool / "done"), "-b", "done", "main")
    _merge_into_main(repo, pool / "done", "d.txt")

    candidates, skipped = worktree_reap._candidates(
        repo, worktree_git._worktrees(repo), include_cherry=False
    )

    assert [candidate.worktree.branch for candidate in candidates] == ["done"]
    assert skipped == ["new: no commits in its reflog"]


def test_a_fresh_worktree_that_synced_with_base_is_still_skipped(tmp_path: Path) -> None:
    """A fast-forward onto main is a reflog entry but not a commit of the branch's own."""
    repo = _init_repo(tmp_path)
    _commit(repo, "second.txt")
    pool = repo / ".agents" / "worktrees"
    pool.mkdir(parents=True)
    _run_git(repo, "worktree", "add", "-q", str(pool / "new"), "-b", "new", "main~1")
    _run_git(pool / "new", "merge", "-q", "--ff-only", "main")
    assert len(_run_git(repo, "reflog", "show", "refs/heads/new").splitlines()) >= 2

    candidates, skipped = worktree_reap._candidates(
        repo, worktree_git._worktrees(repo), include_cherry=False
    )

    assert candidates == []
    assert skipped == ["new: no commits in its reflog"]


def test_a_fresh_worktree_rebased_onto_main_is_still_skipped(tmp_path: Path) -> None:
    repo = _init_repo(tmp_path)
    _commit(repo, "second.txt")
    pool = repo / ".agents" / "worktrees"
    pool.mkdir(parents=True)
    _run_git(repo, "worktree", "add", "-q", str(pool / "new"), "-b", "new", "main~1")
    _run_git(pool / "new", "rebase", "-q", "main")

    candidates, skipped = worktree_reap._candidates(
        repo, worktree_git._worktrees(repo), include_cherry=False
    )

    assert candidates == []
    assert skipped == ["new: no commits in its reflog"]


def test_a_branch_with_its_own_commit_rebased_and_fast_forwarded_is_reaped(
    tmp_path: Path,
) -> None:
    repo = _init_repo(tmp_path)
    pool = repo / ".agents" / "worktrees"
    pool.mkdir(parents=True)
    _run_git(repo, "worktree", "add", "-q", str(pool / "work"), "-b", "work", "main")
    _commit(pool / "work", "w.txt")
    _commit(repo, "second.txt")
    _run_git(pool / "work", "rebase", "-q", "main")
    _run_git(repo, "merge", "-q", "--ff-only", "work")

    candidates, skipped = worktree_reap._candidates(
        repo, worktree_git._worktrees(repo), include_cherry=False
    )

    assert skipped == []
    assert [candidate.worktree.branch for candidate in candidates] == ["work"]


@pytest.mark.parametrize(
    ("subject", "is_work"),
    [
        ("commit: x", True),
        ("commit (merge): x", True),
        ("merge main: Merge made by the 'ort' strategy.", True),
        ("pull origin main: Merge made by the 'ort' strategy.", True),
        ("pull: Fast-forward", False),
        ("merge main: Fast-forward", False),
        ("rebase (finish): refs/heads/b onto abc", False),
        ("reset: moving to origin/main", False),
        ("branch: Created from main", False),
    ],
)
def test_work_subject_classification(subject: str, is_work: bool) -> None:
    assert bool(worktree_reap._WORK_SUBJECT.match(subject)) is is_work


def test_a_branch_without_a_reflog_is_skipped(tmp_path: Path) -> None:
    repo = _init_repo(tmp_path)
    pool = repo / ".agents" / "worktrees"
    pool.mkdir(parents=True)
    _run_git(repo, "worktree", "add", "-q", str(pool / "old"), "-b", "old", "main")
    _merge_into_main(repo, pool / "old", "o.txt")
    (repo / ".git" / "logs" / "refs" / "heads" / "old").unlink()

    candidates, skipped = worktree_reap._candidates(
        repo, worktree_git._worktrees(repo), include_cherry=False
    )

    assert candidates == []
    assert skipped == ["old: no commits in its reflog"]


def test_a_fresh_branch_named_by_a_merged_pr_is_still_reaped(tmp_path: Path) -> None:
    repo = _init_repo(tmp_path)
    pool = repo / ".agents" / "worktrees"
    pool.mkdir(parents=True)
    _run_git(repo, "worktree", "add", "-q", str(pool / "new"), "-b", "new", "main")
    tip = _head(pool / "new")
    prs: list[dict[str, object]] = [{"number": 5, "headRefName": "new", "headRefOid": tip}]
    merged_prs = worktree_reap._MergedPrs(repo, _gh_stub(prs))  # type: ignore[arg-type]

    candidates, skipped = worktree_reap._candidates(
        repo, worktree_git._worktrees(repo), include_cherry=False, merged_prs=merged_prs
    )

    assert skipped == []
    assert [candidate.worktree.branch for candidate in candidates] == ["new"]


def _commit(cwd: Path, name: str) -> str:
    (cwd / name).write_text(name, encoding="utf-8")
    _run_git(cwd, "add", name)
    _run_git(
        cwd,
        "commit",
        "-qm",
        name,
    )
    return _run_git(cwd, "rev-parse", "HEAD").strip()


def _merge_into_main(repo: Path, worktree: Path, name: str) -> None:
    """Commit once on a worktree's branch, then fast-forward ``main`` onto it."""
    _commit(worktree, name)
    branch = _run_git(worktree, "branch", "--show-current").strip()
    _run_git(repo, "merge", "-q", "--ff-only", branch)


def _gh_stub(
    prs: list[dict[str, object]] | None = None,
    *,
    returncode: int = 0,
    stderr: str = "",
    error: Exception | None = None,
    calls: list[tuple[str, ...]] | None = None,
) -> object:
    """A ``gh`` replacement: the tests never reach the network."""

    def run(_repo: Path, *args: str) -> subprocess.CompletedProcess[str]:
        if calls is not None:
            calls.append(args)
        if error is not None:
            raise error
        return subprocess.CompletedProcess(
            args=["gh", *args],
            returncode=returncode,
            stdout=json.dumps(prs or []),
            stderr=stderr,
        )

    return run


def _squash_repo(tmp_path: Path) -> tuple[Path, Path, str]:
    """A repo whose pool holds ``feat``: two commits that main never merged."""
    repo = _init_repo(tmp_path)
    pool = repo / ".agents" / "worktrees"
    pool.mkdir(parents=True)
    worktree = pool / "feat"
    _run_git(repo, "worktree", "add", "-q", str(worktree), "-b", "feat")
    _commit(worktree, "one.txt")
    tip = _commit(worktree, "two.txt")
    # main gets the same change as one squash commit, which ancestry and cherry cannot see.
    (repo / "squashed.txt").write_text("one two", encoding="utf-8")
    _commit(repo, "squashed.txt")
    return repo, worktree, tip


def test_squash_merged_branch_is_a_candidate_with_its_pr_number(tmp_path: Path) -> None:
    repo, worktree, tip = _squash_repo(tmp_path)
    prs: list[dict[str, object]] = [
        {"number": 89, "headRefName": "feat", "headRefOid": tip},
        {"number": 7, "headRefName": "other", "headRefOid": "0" * 40},
    ]
    merged_prs = worktree_reap._MergedPrs(repo, _gh_stub(prs))  # type: ignore[arg-type]

    candidates, skipped = worktree_reap._candidates(
        repo, worktree_git._worktrees(repo), include_cherry=False, merged_prs=merged_prs
    )

    assert skipped == []
    assert [candidate.worktree.branch for candidate in candidates] == ["feat"]
    assert candidates[0].pr == 89
    assert not candidates[0].merged
    assert "merged as #89" in worktree_reap._describe(candidates[0])
    assert worktree_reap._describe(candidates[0]).lstrip().startswith("squash")
    assert worktree.is_dir()


def test_squash_merged_branch_is_removed_and_its_branch_force_deleted(tmp_path: Path) -> None:
    repo, worktree, tip = _squash_repo(tmp_path)
    merged_prs = worktree_reap._MergedPrs(
        repo,
        _gh_stub([{"number": 89, "headRefName": "feat", "headRefOid": tip}]),  # type: ignore[arg-type]
    )
    candidates, _ = worktree_reap._candidates(
        repo, worktree_git._worktrees(repo), include_cherry=False, merged_prs=merged_prs
    )

    error = worktree_reap._reap_one(repo, candidates[0], stash_dirty=False, discard_untracked=False)

    assert error is None
    assert not worktree.exists()
    assert "feat" not in _run_git(repo, "branch", "--format=%(refname:short)").split()


def test_a_commit_after_classification_keeps_the_worktree_and_branch(tmp_path: Path) -> None:
    repo, worktree, tip = _squash_repo(tmp_path)
    merged_prs = worktree_reap._MergedPrs(
        repo,
        _gh_stub([{"number": 89, "headRefName": "feat", "headRefOid": tip}]),  # type: ignore[arg-type]
    )
    candidates, _ = worktree_reap._candidates(
        repo, worktree_git._worktrees(repo), include_cherry=False, merged_prs=merged_prs
    )
    later = _commit(worktree, "three.txt")

    error = worktree_reap._reap_one(repo, candidates[0], stash_dirty=False, discard_untracked=False)

    assert error is not None
    assert "tip moved" in error
    assert worktree.is_dir()
    assert _run_git(repo, "rev-parse", "refs/heads/feat").strip() == later


def test_an_edit_after_classification_blocks_a_forced_removal(tmp_path: Path) -> None:
    repo, worktree, tip = _squash_repo(tmp_path)
    (worktree / "scratch.txt").write_text("untracked", encoding="utf-8")
    merged_prs = worktree_reap._MergedPrs(
        repo,
        _gh_stub([{"number": 89, "headRefName": "feat", "headRefOid": tip}]),  # type: ignore[arg-type]
    )
    candidates, _ = worktree_reap._candidates(
        repo, worktree_git._worktrees(repo), include_cherry=False, merged_prs=merged_prs
    )
    assert candidates[0].untracked
    assert not candidates[0].dirty
    (worktree / "two.txt").write_text("edited after reap listed it", encoding="utf-8")

    error = worktree_reap._reap_one(repo, candidates[0], stash_dirty=False, discard_untracked=True)

    assert error is not None
    assert "modified files" in error
    assert (worktree / "two.txt").read_text(encoding="utf-8") == "edited after reap listed it"


def test_a_worktree_switched_to_another_branch_is_left_alone(tmp_path: Path) -> None:
    repo, worktree, tip = _squash_repo(tmp_path)
    merged_prs = worktree_reap._MergedPrs(
        repo,
        _gh_stub([{"number": 89, "headRefName": "feat", "headRefOid": tip}]),  # type: ignore[arg-type]
    )
    candidates, _ = worktree_reap._candidates(
        repo, worktree_git._worktrees(repo), include_cherry=False, merged_prs=merged_prs
    )
    _run_git(worktree, "switch", "-q", "-c", "other")

    error = worktree_reap._reap_one(repo, candidates[0], stash_dirty=False, discard_untracked=False)

    assert error is not None
    assert "worktree changed" in error
    assert worktree.is_dir()
    assert _run_git(repo, "rev-parse", "refs/heads/feat").strip() == tip


def test_branch_that_moved_on_after_the_merge_is_skipped_with_a_reason(tmp_path: Path) -> None:
    repo, worktree, tip = _squash_repo(tmp_path)
    _commit(worktree, "after-merge.txt")
    merged_prs = worktree_reap._MergedPrs(
        repo,
        _gh_stub([{"number": 89, "headRefName": "feat", "headRefOid": tip}]),  # type: ignore[arg-type]
    )

    candidates, skipped = worktree_reap._candidates(
        repo, worktree_git._worktrees(repo), include_cherry=False, merged_prs=merged_prs
    )

    assert candidates == []
    assert len(skipped) == 1
    assert skipped[0].startswith("feat: ")
    assert "tip differs from the head of merged #89" in skipped[0]


def test_cherry_does_not_take_a_branch_that_moved_on_after_its_merge(tmp_path: Path) -> None:
    repo = _init_repo(tmp_path)
    pool = repo / ".agents" / "worktrees"
    pool.mkdir(parents=True)
    worktree = pool / "feat"
    _run_git(repo, "worktree", "add", "-q", str(worktree), "-b", "feat")
    merged_head = _commit(worktree, "one.txt")
    _commit(worktree, "two.txt")
    # main holds both patches, so --cherry alone would call the branch merged. Its own
    # messages keep its commits from matching the branch's byte for byte within one second.
    for name in ("one.txt", "two.txt"):
        (repo / name).write_text(name, encoding="utf-8")
        _run_git(repo, "add", name)
        _run_git(
            repo,
            "commit",
            "-qm",
            f"main: {name}",
        )
    merged_prs = worktree_reap._MergedPrs(
        repo,
        _gh_stub([{"number": 89, "headRefName": "feat", "headRefOid": merged_head}]),  # type: ignore[arg-type]
    )

    candidates, skipped = worktree_reap._candidates(
        repo, worktree_git._worktrees(repo), include_cherry=True, merged_prs=merged_prs
    )

    assert candidates == []
    assert "tip differs from the head of merged #89" in skipped[0]


@pytest.mark.parametrize(
    "stub",
    [
        _gh_stub(error=FileNotFoundError("gh is not on PATH")),
        _gh_stub(returncode=4, stderr="To get started with GitHub CLI, please run: gh auth login"),
        _gh_stub(error=subprocess.TimeoutExpired(cmd="gh", timeout=30)),
    ],
    ids=["missing", "signed-out", "offline"],
)
def test_without_gh_reap_falls_back_to_git_checks_and_says_so(
    tmp_path: Path,
    stub: object,
    monkeypatch: pytest.MonkeyPatch,
    capsys: pytest.CaptureFixture[str],
) -> None:
    repo, worktree, _tip = _squash_repo(tmp_path)
    monkeypatch.setattr(worktree_reap, "REPO_ROOT", repo)
    monkeypatch.setattr(worktree_reap, "_gh", stub)

    assert worktree_reap._reap(False) == 0

    out = capsys.readouterr().out
    assert "gh unavailable" in out
    assert "squash-merged branches are not recognised" in out
    assert "feat: 2 patch(es) not in main" in out
    assert worktree.is_dir()


def test_dry_run_lists_the_squash_merged_branch_without_removing_it(
    tmp_path: Path,
    monkeypatch: pytest.MonkeyPatch,
    capsys: pytest.CaptureFixture[str],
) -> None:
    repo, worktree, tip = _squash_repo(tmp_path)
    calls: list[tuple[str, ...]] = []
    monkeypatch.setattr(worktree_reap, "REPO_ROOT", repo)
    monkeypatch.setattr(
        worktree_reap,
        "_gh",
        _gh_stub([{"number": 89, "headRefName": "feat", "headRefOid": tip}], calls=calls),
    )

    assert worktree_reap._reap(False) == 0

    out = capsys.readouterr().out
    assert "squash" in out
    assert "merged as #89" in out
    assert "gh unavailable" not in out
    assert worktree.is_dir()
    assert len(calls) == 1, "one gh call covers every branch"
    assert "--state" in calls[0]
    assert "merged" in calls[0]


def test_gh_is_not_asked_when_every_branch_is_already_in_main(tmp_path: Path) -> None:
    repo = _init_repo(tmp_path)
    pool = repo / ".agents" / "worktrees"
    pool.mkdir(parents=True)
    _run_git(repo, "worktree", "add", "-q", str(pool / "merged"), "-b", "merged")
    _merge_into_main(repo, pool / "merged", "m.txt")
    calls: list[tuple[str, ...]] = []
    merged_prs = worktree_reap._MergedPrs(repo, _gh_stub(calls=calls))  # type: ignore[arg-type]

    candidates, _ = worktree_reap._candidates(
        repo, worktree_git._worktrees(repo), include_cherry=False, merged_prs=merged_prs
    )

    assert [candidate.worktree.branch for candidate in candidates] == ["merged"]
    assert calls == []


def _stub_reap(monkeypatch: pytest.MonkeyPatch, tmp_path: Path, free: int | OSError) -> list[Path]:
    """``_reap`` over one squash-merged ``feat`` candidate on a drive with *free* bytes.

    Nothing touches git, and a call to ``_git`` fails the test: these tests decide whether
    ``_reap`` removes, not how. The returned list records each worktree ``_reap_one`` was asked
    to remove.
    """
    feat = worktree_git._Worktree(tmp_path / ".agents" / "worktrees" / "feat", "1" * 40, "feat")
    monkeypatch.setattr(worktree_reap, "REPO_ROOT", tmp_path)
    monkeypatch.setattr(dataroot, "REPO_ROOT", tmp_path)
    monkeypatch.setattr(worktree_reap, "_gh", _gh_stub())
    monkeypatch.setattr(
        worktree_reap,
        "_worktrees",
        lambda _repo: [worktree_git._Worktree(tmp_path, "0" * 40, "main"), feat],
    )
    candidate = worktree_reap._Candidate(
        worktree=feat, merged=True, dirty=[], untracked=[], links=[], size=0, pr=89
    )
    monkeypatch.setattr(worktree_reap, "_candidates", lambda *_a, **_k: ([candidate], []))

    def free_bytes(_path: Path) -> int:
        if isinstance(free, OSError):
            raise free
        return free

    monkeypatch.setattr(worktree_reap, "_free_bytes", free_bytes)
    removed: list[Path] = []

    def reap_one(_repo: Path, chosen: worktree_reap._Candidate, **_kwargs: object) -> None:
        removed.append(chosen.worktree.path)

    monkeypatch.setattr(worktree_reap, "_reap_one", reap_one)

    def no_git(_repo: Path, *args: str) -> object:
        pytest.fail(f"a stubbed reap ran git {' '.join(args)}")

    monkeypatch.setattr(worktree_reap, "_git", no_git)
    # The stale-script check fetches origin; tmp_path sits inside this checkout, so it would
    # compare this branch's script with the real origin/main.
    monkeypatch.setattr(worktree_reap, "_script_is_stale", lambda _repo: (False, []))
    return removed


def _feat(tmp_path: Path) -> Path:
    return tmp_path / ".agents" / "worktrees" / "feat"


def test_space_is_short_only_below_the_bar() -> None:
    gib = worktree_reap.GIB
    assert worktree_reap._space_is_short(34 * gib, worktree_reap.DEFAULT_MIN_FREE_GB)
    assert not worktree_reap._space_is_short(35 * gib, worktree_reap.DEFAULT_MIN_FREE_GB)


def test_reap_with_plenty_of_space_removes_nothing(
    monkeypatch: pytest.MonkeyPatch, tmp_path: Path, capsys: pytest.CaptureFixture[str]
) -> None:
    removed = _stub_reap(monkeypatch, tmp_path, 50 * worktree_reap.GIB)

    assert worktree_reap._reap(True) == 0
    assert removed == []
    assert "nothing removed" in capsys.readouterr().out


def test_reap_below_the_bar_removes_the_worktree(
    monkeypatch: pytest.MonkeyPatch, tmp_path: Path
) -> None:
    removed = _stub_reap(monkeypatch, tmp_path, 5 * worktree_reap.GIB)

    assert worktree_reap._reap(True) == 0
    assert removed == [_feat(tmp_path)]


def test_force_reaps_with_plenty_of_space(monkeypatch: pytest.MonkeyPatch, tmp_path: Path) -> None:
    removed = _stub_reap(monkeypatch, tmp_path, 50 * worktree_reap.GIB)

    assert worktree_reap._reap(True, force=True) == 0
    assert removed == [_feat(tmp_path)]


def test_min_free_gb_moves_the_bar(monkeypatch: pytest.MonkeyPatch, tmp_path: Path) -> None:
    removed = _stub_reap(monkeypatch, tmp_path, 50 * worktree_reap.GIB)

    assert worktree_reap._reap(True, min_free_gb=100.0) == 0
    assert removed == [_feat(tmp_path)]


def test_unknown_free_space_removes_nothing_without_force(
    monkeypatch: pytest.MonkeyPatch, tmp_path: Path, capsys: pytest.CaptureFixture[str]
) -> None:
    removed = _stub_reap(monkeypatch, tmp_path, OSError("boom"))

    assert worktree_reap._reap(True) == 0
    assert removed == []
    out = capsys.readouterr().out
    assert "free space unknown" in out
    assert "plenty of space" not in out


def test_force_reaps_when_free_space_is_unknown(
    monkeypatch: pytest.MonkeyPatch, tmp_path: Path
) -> None:
    removed = _stub_reap(monkeypatch, tmp_path, OSError("boom"))

    assert worktree_reap._reap(True, force=True) == 0
    assert removed == [_feat(tmp_path)]


def test_prune_with_plenty_of_space_prunes_nothing(
    monkeypatch: pytest.MonkeyPatch, tmp_path: Path
) -> None:
    removed = _stub_reap(monkeypatch, tmp_path, 50 * worktree_reap.GIB)
    seen: list[bool] = []

    def spy(*_args: object, confirmed: bool, **_kwargs: object) -> tuple[int, int]:
        seen.append(confirmed)
        return 0, 0

    for name in ("_prune_leftovers", "_prune_envs", "_prune_branches"):
        monkeypatch.setattr(worktree_reap, name, spy)

    assert worktree_reap._reap(True, prune=True) == 0
    assert removed == []
    assert seen
    assert True not in seen


def test_reap_cli_defaults_and_flags(monkeypatch: pytest.MonkeyPatch) -> None:
    calls: list[dict[str, object]] = []

    def spy(_confirmed: bool, **kwargs: object) -> int:
        calls.append(kwargs)
        return 0

    # The entrypoint imports the command it runs inside main(), after the interpreter guard.
    monkeypatch.setattr(worktree_reap, "_reap", spy)

    worktree_init.main(["reap"])
    worktree_init.main(["reap", "--force", "--min-free-gb", "5"])
    worktree_init.main(["reap", "--allow-stale-script"])

    assert (calls[0]["force"], calls[0]["min_free_gb"]) == (False, 35.0)
    assert (calls[1]["force"], calls[1]["min_free_gb"]) == (True, 5.0)
    assert [call["allow_stale_script"] for call in calls] == [False, False, True]


def test_negative_min_free_gb_is_refused() -> None:
    with pytest.raises(SystemExit):
        worktree_init.main(["reap", "--min-free-gb", "-1"])


#: The CLI entrypoint, the first of the sources reap's rules live in.
ENTRY = worktree_reap.SCRIPT_PATHS[0]


def _all_sources(text: str) -> dict[str, str]:
    """Every file reap runs, each with *text*."""
    return dict.fromkeys(worktree_reap.SCRIPT_PATHS, text)


def _commit_scripts(repo: Path, texts: dict[str, str]) -> dict[str, str]:
    """Commit *texts* as the repo's reap sources; return each path's blob."""
    for relative, text in texts.items():
        script = repo / relative
        script.parent.mkdir(parents=True, exist_ok=True)
        script.write_text(text, encoding="utf-8")
    _run_git(repo, "add", *texts)
    _run_git(repo, "commit", "-qm", " ".join(texts))
    return {relative: _run_git(repo, "rev-parse", f"HEAD:{relative}").strip() for relative in texts}


def _reap_env(
    monkeypatch: pytest.MonkeyPatch, tmp_path: Path, free: int | OSError
) -> tuple[Path, Path]:
    """A squash-merged ``feat`` worktree that ``_reap`` will see, on a drive with *free* bytes.

    Real git, for the stale-script checks, which compare blobs with ``origin``; the free-space
    tests use :func:`_stub_reap` instead.
    """
    repo, worktree, tip = _squash_repo(tmp_path)
    monkeypatch.setattr(worktree_reap, "REPO_ROOT", repo)
    monkeypatch.setattr(dataroot, "REPO_ROOT", repo)
    monkeypatch.setattr(
        worktree_reap,
        "_gh",
        _gh_stub([{"number": 89, "headRefName": "feat", "headRefOid": tip}]),
    )

    def free_bytes(_path: Path) -> int:
        if isinstance(free, OSError):
            raise free
        return free

    monkeypatch.setattr(worktree_reap, "_free_bytes", free_bytes)
    return repo, worktree


def _stale_env(
    monkeypatch: pytest.MonkeyPatch,
    tmp_path: Path,
    free: int,
    *,
    stale: bool = True,
    source: str = ENTRY,
    missing: str | None = None,
) -> tuple[Path, Path, dict[str, str], dict[str, str]]:
    """``_reap_env`` plus a local ``origin`` whose main holds a newer reap source when *stale*.

    *source* is the file main changed, by default the entrypoint; pass a module to hold a stale
    one. *missing* is a file main drops, which HEAD still has. Returns the repo, the
    squash-merged worktree, and the blobs of HEAD's and main's copy.
    """
    repo, worktree = _reap_env(monkeypatch, tmp_path, free)
    ours = _commit_scripts(repo, _all_sources("old rules"))
    main = _commit_scripts(repo, {source: "new rules"}) if stale else ours
    if stale and missing is not None:
        _run_git(repo, "rm", "-q", missing)
        _run_git(repo, "commit", "-q", "--amend", "--no-edit")
    origin = tmp_path / "origin.git"
    _run_git(tmp_path, "clone", "-q", "--bare", str(repo), str(origin))
    _run_git(repo, "remote", "add", "origin", str(origin))
    _run_git(repo, "fetch", "-q", "origin")
    if stale:
        # The primary checkout sits one commit behind the main it fetched (issue #218).
        _run_git(repo, "reset", "-q", "--hard", "HEAD~1")
    return repo, worktree, ours, main


def test_a_stale_script_refuses_a_confirmed_reap_and_names_both_blobs(
    monkeypatch: pytest.MonkeyPatch, tmp_path: Path, capsys: pytest.CaptureFixture[str]
) -> None:
    _, worktree, ours, main = _stale_env(monkeypatch, tmp_path, 5 * worktree_reap.GIB)

    assert worktree_reap._reap(True) == 1
    assert worktree.is_dir()
    out = capsys.readouterr().out
    assert ours[ENTRY] in out
    assert main[ENTRY] in out
    assert "update the primary checkout" in out
    assert "--allow-stale-script" in out


def test_a_stale_module_refuses_a_confirmed_reap(
    monkeypatch: pytest.MonkeyPatch, tmp_path: Path, capsys: pytest.CaptureFixture[str]
) -> None:
    """The guard follows reap's rules out of the entrypoint into the modules it runs (#218)."""
    module = "python/stunt_reel/worktree_reap.py"
    _, worktree, ours, main = _stale_env(
        monkeypatch, tmp_path, 5 * worktree_reap.GIB, source=module
    )

    assert worktree_reap._reap(True) == 1
    assert worktree.is_dir()
    out = capsys.readouterr().out
    assert f"stale reap: HEAD:{module} is {ours[module]}" in out
    assert f"origin/main:{module} is {main[module]}" in out
    assert "--allow-stale-script" in out


def test_an_unreadable_source_does_not_mask_a_later_stale_one(
    monkeypatch: pytest.MonkeyPatch, tmp_path: Path, capsys: pytest.CaptureFixture[str]
) -> None:
    """A source main dropped is reported, and the guard still compares the rest."""
    module = "python/stunt_reel/worktree_reap.py"
    _, worktree, ours, _ = _stale_env(
        monkeypatch, tmp_path, 5 * worktree_reap.GIB, source=module, missing=ENTRY
    )

    assert worktree_reap._reap(True) == 1
    assert worktree.is_dir()
    out = capsys.readouterr().out
    assert f"origin/main:{ENTRY} is unreadable" in out
    assert f"stale reap: HEAD:{module} is {ours[module]}" in out
    assert "--allow-stale-script" in out


def test_force_does_not_lift_the_stale_script_refusal(
    monkeypatch: pytest.MonkeyPatch, tmp_path: Path
) -> None:
    _, worktree, _, _ = _stale_env(monkeypatch, tmp_path, 50 * worktree_reap.GIB)

    assert worktree_reap._reap(True, force=True) == 1
    assert worktree.is_dir()


def test_allow_stale_script_reaps_anyway(monkeypatch: pytest.MonkeyPatch, tmp_path: Path) -> None:
    _, worktree, _, _ = _stale_env(monkeypatch, tmp_path, 5 * worktree_reap.GIB)

    assert worktree_reap._reap(True, allow_stale_script=True) == 0
    assert not worktree.exists()


def test_a_dry_run_warns_about_a_stale_script_and_still_lists_candidates(
    monkeypatch: pytest.MonkeyPatch, tmp_path: Path, capsys: pytest.CaptureFixture[str]
) -> None:
    _, worktree, ours, _ = _stale_env(monkeypatch, tmp_path, 5 * worktree_reap.GIB)

    assert worktree_reap._reap(False) == 0
    assert worktree.is_dir()
    out = capsys.readouterr().out
    assert f"stale reap: HEAD:{ENTRY} is {ours[ENTRY]}" in out
    assert "merged as #89" in out
    assert "dry run" in out


def test_a_current_script_reaps_without_a_warning(
    monkeypatch: pytest.MonkeyPatch, tmp_path: Path, capsys: pytest.CaptureFixture[str]
) -> None:
    _, worktree, _, _ = _stale_env(monkeypatch, tmp_path, 5 * worktree_reap.GIB, stale=False)

    assert worktree_reap._reap(True) == 0
    assert not worktree.exists()
    assert "stale reap" not in capsys.readouterr().out


def test_a_checkout_ahead_of_main_is_told_to_merge_not_update(
    monkeypatch: pytest.MonkeyPatch, tmp_path: Path, capsys: pytest.CaptureFixture[str]
) -> None:
    repo, worktree, _, main = _stale_env(monkeypatch, tmp_path, 5 * worktree_reap.GIB, stale=False)
    ours = _commit_scripts(repo, {ENTRY: "unmerged rules"})[ENTRY]

    assert worktree_reap._reap(True) == 1
    assert worktree.is_dir()
    out = capsys.readouterr().out
    assert ours in out
    assert main[ENTRY] in out
    assert "merge it first" in out
    assert "update the primary checkout" not in out


def test_offline_reap_compares_with_the_last_fetched_main(
    monkeypatch: pytest.MonkeyPatch, tmp_path: Path, capsys: pytest.CaptureFixture[str]
) -> None:
    repo, worktree, _, main = _stale_env(monkeypatch, tmp_path, 5 * worktree_reap.GIB)
    _run_git(repo, "remote", "set-url", "origin", str(tmp_path / "gone.git"))

    assert worktree_reap._reap(True) == 1
    assert worktree.is_dir()
    out = capsys.readouterr().out
    assert "cannot fetch origin main" in out
    assert main[ENTRY] in out


def test_a_narrowed_fetch_refspec_still_updates_origin_main(
    monkeypatch: pytest.MonkeyPatch, tmp_path: Path, capsys: pytest.CaptureFixture[str]
) -> None:
    repo, worktree, _, _ = _stale_env(monkeypatch, tmp_path, 5 * worktree_reap.GIB, stale=False)
    # A single-branch clone: a bare `git fetch origin main` would move only FETCH_HEAD.
    _run_git(repo, "config", "remote.origin.fetch", "+refs/heads/other:refs/remotes/origin/other")
    pusher = tmp_path / "pusher"
    _run_git(tmp_path, "clone", "-q", str(tmp_path / "origin.git"), str(pusher))
    newer = _commit_scripts(pusher, {ENTRY: "new rules"})[ENTRY]
    _run_git(pusher, "push", "-q", "origin", "HEAD:main")

    assert worktree_reap._reap(True) == 1
    assert worktree.is_dir()
    assert newer in capsys.readouterr().out


def test_an_uncommitted_script_edit_refuses_until_allowed(
    monkeypatch: pytest.MonkeyPatch, tmp_path: Path, capsys: pytest.CaptureFixture[str]
) -> None:
    repo, worktree, _, main = _stale_env(monkeypatch, tmp_path, 5 * worktree_reap.GIB, stale=False)
    # HEAD matches main; reap runs the working-tree file, which has an edit.
    (repo / ENTRY).write_text("edited rules", encoding="utf-8")

    assert worktree_reap._reap(True) == 1
    assert worktree.is_dir()
    out = capsys.readouterr().out
    assert "uncommitted changes" in out
    assert main[ENTRY] in out

    assert worktree_reap._reap(True, allow_stale_script=True) == 0
    assert not worktree.exists()


def test_a_bounded_run_does_not_wait_for_a_child_holding_stderr(tmp_path: Path) -> None:
    # A grandchild that keeps the stderr handle, as git's ssh can after git is killed. Read
    # through a pipe, the timeout would wait the grandchild's full 8 s.
    child = (
        "import subprocess, sys, time; "
        "subprocess.Popen([sys.executable, '-c', 'import time; time.sleep(8)'], stderr=sys.stderr); "
        "time.sleep(8)"
    )
    start = time.monotonic()
    with pytest.raises(subprocess.TimeoutExpired):
        worktree_reap._run_bounded([sys.executable, "-c", child], tmp_path, 1)
    assert time.monotonic() - start < 5


def test_a_bounded_run_returns_the_exit_code_and_stderr(tmp_path: Path) -> None:
    code = "import sys; sys.stderr.write('fatal: nope\\n'); sys.exit(3)"
    returncode, stderr = worktree_reap._run_bounded([sys.executable, "-c", code], tmp_path, 30)
    assert (returncode, stderr.strip()) == (3, "fatal: nope")


# --- Orca workspaces (issue #861) ---------------------------------------------------------------


def _ps_row(
    path: Path,
    *,
    terminals: int = 0,
    agents: tuple[str, ...] = ("done",),
    unverifiable: int = 0,
    created: bool = True,
) -> dict[str, object]:
    """One workspace of ``orca worktree ps --json``, with only the fields reap reads."""
    return {
        "worktreeId": f"repo-id::{path.as_posix()}",
        "path": path.as_posix(),
        "liveTerminalCount": terminals,
        "unverifiableTerminalCount": unverifiable,
        "creatorProvenance": {"kind": "host"} if created else None,
        "agents": [{"state": state} for state in agents],
    }


class _FakeOrca:
    """A stand-in for the ``orca`` executable: ``ps`` lists *rows*, ``rm`` removes the worktree.

    Like Orca, ``rm`` fails (exit 1, "Failed to delete worktree") when a tracked file is
    modified, which is what an unlinked tracked symlink looks like, and it records the
    reparse points still in the workspace when it runs.
    """

    def __init__(self, repo: Path, rows: list[dict[str, object]]) -> None:
        self.repo = repo
        self.rows = rows
        self.calls: list[tuple[str, ...]] = []
        self.links_at_rm: list[list[Path]] = []

    def __call__(self, _repo: Path, *args: str) -> subprocess.CompletedProcess[str]:
        self.calls.append(args)
        if args[:2] == ("worktree", "ps"):
            payload = {"ok": True, "result": {"worktrees": self.rows, "truncated": False}}
            return subprocess.CompletedProcess(args, 0, json.dumps(payload), "")
        assert args[:3] == ("worktree", "rm", "--worktree"), args
        row = next(row for row in self.rows if f"id:{row['worktreeId']}" == args[3])
        path = Path(str(row["path"]))
        links = worktree_reap._reparse_points(path)
        self.links_at_rm.append(links)
        if _run_git(path, "status", "--porcelain", "--untracked-files=no").strip():
            return subprocess.CompletedProcess(args, 1, "", "Failed to delete worktree: D skills")
        _run_git(self.repo, "worktree", "remove", "--force", str(path))
        return subprocess.CompletedProcess(args, 0, "", "")


def _orca_repo(tmp_path: Path) -> tuple[Path, Path, worktree_reap._MergedPrs]:
    """A repo, an Orca workspace outside its pool that main squash-merged, and gh's view of it."""
    repo = _init_repo(tmp_path)
    workspace = tmp_path / "orca" / "workspaces" / "feat"
    workspace.parent.mkdir(parents=True)
    _run_git(repo, "worktree", "add", "-q", str(workspace), "-b", "feat")
    _commit(workspace, "one.txt")
    tip = _commit(workspace, "two.txt")
    (repo / "squashed.txt").write_text("one two", encoding="utf-8")
    _commit(repo, "squashed.txt")
    prs = [{"number": 89, "headRefName": "feat", "headRefOid": tip}]
    return repo, workspace, worktree_reap._MergedPrs(repo, _gh_stub(prs))  # type: ignore[arg-type]


def _classify(
    repo: Path,
    merged_prs: worktree_reap._MergedPrs,
    orca: worktree_reap._OrcaWorkspaces,
    **kwargs: bool,
) -> tuple[list[worktree_reap._Candidate], list[str]]:
    return worktree_reap._candidates(
        repo,
        worktree_git._worktrees(repo),
        include_cherry=False,
        merged_prs=merged_prs,
        orca=orca,
        **kwargs,
    )


def _reap_env_for_orca(
    monkeypatch: pytest.MonkeyPatch, repo: Path, workspace: Path, orca: object
) -> None:
    """Point ``_reap`` at *repo*, with *orca* for Orca and a gh that knows ``feat`` merged."""
    tip = _head(workspace)
    monkeypatch.setattr(worktree_reap, "REPO_ROOT", repo)
    monkeypatch.setattr(dataroot, "REPO_ROOT", repo)
    monkeypatch.setattr(worktree_reap, "_orca", orca)
    monkeypatch.setattr(
        worktree_reap, "_gh", _gh_stub([{"number": 89, "headRefName": "feat", "headRefOid": tip}])
    )
    monkeypatch.setattr(worktree_reap, "_script_is_stale", lambda _repo: (False, []))


def test_a_merged_clean_orca_workspace_is_removed_with_orca_worktree_rm(tmp_path: Path) -> None:
    repo, workspace, merged_prs = _orca_repo(tmp_path)
    fake = _FakeOrca(repo, [_ps_row(workspace)])
    orca = worktree_reap._OrcaWorkspaces(repo, fake)

    candidates, skipped = _classify(repo, merged_prs, orca)
    assert skipped == []
    assert [candidate.orca for candidate in candidates] == [f"id:repo-id::{workspace.as_posix()}"]
    assert "orca workspace" in worktree_reap._describe(candidates[0])

    error = worktree_reap._reap_one(
        repo, candidates[0], stash_dirty=False, discard_untracked=False, orca=orca
    )

    assert error is None
    assert fake.calls[-1] == ("worktree", "rm", "--worktree", candidates[0].orca)
    assert not workspace.exists()
    assert _run_git(repo, "branch", "--list", "feat").strip() == ""


@pytest.mark.parametrize(
    ("row_kwargs", "reason"),
    [
        ({"terminals": 1}, "1 live terminal(s)"),
        ({"agents": ("done", "working")}, "agent working"),
        ({"agents": ("blocked",)}, "agent blocked"),
        ({"unverifiable": 1}, "cannot verify"),
    ],
)
def test_a_live_orca_workspace_is_skipped_and_says_why(
    tmp_path: Path, row_kwargs: dict[str, object], reason: str
) -> None:
    repo, workspace, merged_prs = _orca_repo(tmp_path)
    fake = _FakeOrca(repo, [_ps_row(workspace, **row_kwargs)])  # type: ignore[arg-type]

    candidates, skipped = _classify(repo, merged_prs, worktree_reap._OrcaWorkspaces(repo, fake))

    assert candidates == []
    assert len(skipped) == 1
    assert "Orca workspace is live" in skipped[0]
    assert reason in skipped[0]
    assert workspace.is_dir()


def test_a_worker_that_goes_live_after_classification_keeps_the_workspace(tmp_path: Path) -> None:
    repo, workspace, merged_prs = _orca_repo(tmp_path)
    fake = _FakeOrca(repo, [_ps_row(workspace)])
    orca = worktree_reap._OrcaWorkspaces(repo, fake)
    candidates, _ = _classify(repo, merged_prs, orca)
    fake.rows = [_ps_row(workspace, agents=("working",))]

    error = worktree_reap._reap_one(
        repo, candidates[0], stash_dirty=False, discard_untracked=False, orca=orca
    )

    assert error is not None
    assert "left alone" in error
    assert workspace.is_dir()
    assert not any(call[1] == "rm" for call in fake.calls)


def test_a_dirty_orca_workspace_is_skipped_not_a_reason_to_refuse_the_rest(
    tmp_path: Path,
) -> None:
    repo, workspace, merged_prs = _orca_repo(tmp_path)
    (workspace / "one.txt").write_text("edited", encoding="utf-8")
    orca = worktree_reap._OrcaWorkspaces(repo, _FakeOrca(repo, [_ps_row(workspace)]))

    candidates, skipped = _classify(repo, merged_prs, orca)

    assert candidates == []
    assert any("Orca workspace has modified files" in line for line in skipped)
    allowed, _ = _classify(repo, merged_prs, orca, stash_dirty=True)
    assert [candidate.worktree.path for candidate in allowed] == [workspace]


@pytest.fixture
def short_root() -> Iterator[Path]:
    """A fresh root under the OS temp directory, short enough for a deeply nested fixture.

    A ``tmp_path`` sits under the checkout's per-run basetemp, so a fixture that nests several
    directories more passes Windows ``MAX_PATH`` from a long checkout path (issue #940).
    """
    root = short_basetemp()
    root.mkdir()
    try:
        yield root
    finally:
        remove_basetemp(root)


def test_an_orca_workspace_holding_nested_worktrees_is_skipped_and_names_them(
    short_root: Path,
) -> None:
    repo, workspace, merged_prs = _orca_repo(short_root)
    nested = workspace / "build" / "tmp" / "base"
    _run_git(repo, "worktree", "add", "-q", "--detach", str(nested))
    rows = [_ps_row(workspace), _ps_row(nested)]
    orca = worktree_reap._OrcaWorkspaces(repo, _FakeOrca(repo, rows))

    candidates, skipped = _classify(repo, merged_prs, orca)

    assert candidates == []
    assert any("holds nested worktrees (base)" in line for line in skipped)
    assert any("(detached): outside this checkout's worktree pool" in line for line in skipped)
    assert workspace.is_dir()
    assert nested.is_dir()


def test_a_worktree_orca_lists_without_a_creator_stays_outside_the_pool(tmp_path: Path) -> None:
    """``ps`` lists every worktree of the repo; only a row Orca created is a workspace."""
    repo, workspace, merged_prs = _orca_repo(tmp_path)
    fake = _FakeOrca(repo, [_ps_row(workspace, created=False)])

    candidates, skipped = _classify(repo, merged_prs, worktree_reap._OrcaWorkspaces(repo, fake))

    assert candidates == []
    assert skipped == ["feat: outside this checkout's worktree pool"]


def test_entries_sharing_a_path_never_mask_a_live_one(tmp_path: Path) -> None:
    repo, workspace, merged_prs = _orca_repo(tmp_path)
    rows = [_ps_row(workspace, agents=("working",)), _ps_row(workspace)]
    fake = _FakeOrca(repo, rows)

    candidates, skipped = _classify(repo, merged_prs, worktree_reap._OrcaWorkspaces(repo, fake))

    assert candidates == []
    assert "agent working" in skipped[0]


def test_entries_sharing_a_path_are_never_removed_blind(tmp_path: Path) -> None:
    repo, workspace, _prs = _orca_repo(tmp_path)
    orca = worktree_reap._OrcaWorkspaces(repo, _FakeOrca(repo, [_ps_row(workspace)] * 2))

    found = orca.find(workspace)

    assert found is not None
    assert found.live == "several Orca entries share this path"


def test_the_orca_base_guess_wants_an_orca_workspaces_folder() -> None:
    assert worktree_reap._in_orca_base(Path("C:/Users/me/orca/workspaces/repo/name"))
    assert worktree_reap._in_orca_base(Path("E:/Orca/Workspaces/repo/name"))
    assert not worktree_reap._in_orca_base(Path("E:/git/orca/repo/workspaces"))
    assert not worktree_reap._in_orca_base(Path("D:/elsewhere/feat"))


def test_without_orca_only_a_worktree_under_an_orca_base_is_presumed_a_workspace(
    monkeypatch: pytest.MonkeyPatch,
    tmp_path: Path,
) -> None:
    repo, workspace, merged_prs = _orca_repo(tmp_path)
    # tmp_path itself sits under this checkout's own Orca base, so name the base explicitly.
    monkeypatch.setattr(worktree_reap, "_in_orca_base", lambda path: path == workspace)
    elsewhere = tmp_path / "elsewhere" / "feat2"
    elsewhere.parent.mkdir()
    _run_git(repo, "worktree", "add", "-q", str(elsewhere), "-b", "feat2")

    def no_orca(_repo: Path, *_args: str) -> subprocess.CompletedProcess[str]:
        raise FileNotFoundError("orca is not on PATH")

    orca = worktree_reap._OrcaWorkspaces(repo, no_orca)
    candidates, skipped = _classify(repo, merged_prs, orca)

    assert [candidate.worktree.path for candidate in candidates] == [workspace]
    assert skipped == ["feat2: outside this checkout's worktree pool"]


def test_a_worktree_orca_does_not_manage_stays_outside_the_pool(tmp_path: Path) -> None:
    repo, _workspace, merged_prs = _orca_repo(tmp_path)
    orca = worktree_reap._OrcaWorkspaces(repo, _FakeOrca(repo, []))

    candidates, skipped = _classify(repo, merged_prs, orca)

    assert candidates == []
    assert skipped == ["feat: outside this checkout's worktree pool"]


def test_an_orca_workspace_keeps_its_tracked_symlink_and_loses_its_untracked_links(
    tmp_path: Path,
) -> None:
    """Orca's removal fails on a modified tree, so only untracked links may be unlinked (#541)."""
    repo, worktree, target = _tracked_symlink_repo(tmp_path)
    cache = tmp_path / "pytest-links-target"
    cache.mkdir()
    (cache / "keep.txt").write_text("keep", encoding="utf-8")
    # Gitignored, as pytest's cache is: the link must not read as an untracked file.
    exclude = repo / ".git" / "info" / "exclude"
    exclude.write_bytes(exclude.read_bytes() + b"current\n")
    _junction(worktree / "current", cache)
    fake = _FakeOrca(repo, [_ps_row(worktree)])
    orca = worktree_reap._OrcaWorkspaces(repo, fake)
    candidate = _candidate(worktree)
    candidate.orca = f"id:repo-id::{worktree.as_posix()}"

    error = worktree_reap._reap_one(
        repo, candidate, stash_dirty=False, discard_untracked=False, orca=orca
    )

    assert error is None
    assert [[path.name for path in links] for links in fake.links_at_rm] == [["skills"]]
    assert not worktree.exists()
    assert (target / "keep.txt").read_text(encoding="utf-8") == "keep"
    assert (cache / "keep.txt").read_text(encoding="utf-8") == "keep"


@pytest.mark.parametrize(
    "failure",
    [FileNotFoundError("orca is not on PATH"), subprocess.TimeoutExpired("orca", 60)],
)
def test_without_orca_reap_prints_the_removal_line_and_removes_nothing(
    monkeypatch: pytest.MonkeyPatch,
    tmp_path: Path,
    capsys: pytest.CaptureFixture[str],
    failure: Exception,
) -> None:
    repo, workspace, _prs = _orca_repo(tmp_path)

    def no_orca(_repo: Path, *_args: str) -> subprocess.CompletedProcess[str]:
        raise failure

    _reap_env_for_orca(monkeypatch, repo, workspace, no_orca)

    assert worktree_reap._reap(True, force=True) == 0

    out = capsys.readouterr().out
    assert "orca unavailable" in out
    assert f'orca worktree rm --worktree "path:{workspace.as_posix()}"' in out
    assert "reaped 0 worktree(s)" in out
    assert workspace.is_dir()
    assert _run_git(repo, "branch", "--list", "feat").strip() != ""


def test_reap_removes_an_orca_workspace_through_orca_and_counts_it(
    monkeypatch: pytest.MonkeyPatch, tmp_path: Path, capsys: pytest.CaptureFixture[str]
) -> None:
    repo, workspace, _prs = _orca_repo(tmp_path)
    _reap_env_for_orca(monkeypatch, repo, workspace, _FakeOrca(repo, [_ps_row(workspace)]))

    assert worktree_reap._reap(True, force=True) == 0

    assert "reaped 1 worktree(s)" in capsys.readouterr().out
    assert not workspace.exists()


def test_orca_output_that_cannot_be_read_marks_orca_unavailable(tmp_path: Path) -> None:
    repo = _init_repo(tmp_path)

    def garbage(_repo: Path, *args: str) -> subprocess.CompletedProcess[str]:
        return subprocess.CompletedProcess(args, 0, "not json", "")

    orca = worktree_reap._OrcaWorkspaces(repo, garbage)

    assert orca.find(tmp_path) is None
    assert orca.unavailable is not None
    assert orca.unavailable.startswith("unreadable orca output")


# --- Detached review worktrees (issue #912) -----------------------------------------------------


def _review_worktree(tmp_path: Path, name: str = "review-1") -> tuple[Path, Path]:
    """A repo with a detached review checkout under .claude/worktrees.

    The checkout gitignores pytest's cache as the real one does, so a test run's output is not
    an untracked file and a review worktree meets the same refusal rules as any other.
    """
    repo = _init_repo(tmp_path)
    exclude = repo / ".git" / "info" / "exclude"
    exclude.write_bytes(exclude.read_bytes() + b".pytest_cache/\n")
    pool = repo / ".claude" / "worktrees"
    pool.mkdir(parents=True)
    worktree = pool / name
    _run_git(repo, "worktree", "add", "-q", "--detach", str(worktree), "main")
    return repo, worktree


def _backdate(root: Path, *, hours: float) -> None:
    """Set every entry's modification time under *root* to *hours* ago, following no link."""
    when = time.time() - hours * 3600
    stack = [root]
    while stack:
        current = stack.pop()
        try:
            os.utime(current, (when, when))
            with os.scandir(current) as entries:
                for entry in entries:
                    path = Path(entry.path)
                    try:
                        os.utime(path, (when, when))
                    except OSError:
                        continue
                    if entry.is_dir(follow_symlinks=False) and not dataroot.is_link(path):
                        stack.append(path)
        except OSError:
            continue


def _age_review(worktree: Path, *, hours: float = worktree_reap.REVIEW_QUIET_HOURS + 1) -> None:
    """Age a review worktree past the quiet period, its admin git dir included."""
    admin = worktree_reap._review_admin_dir(worktree)
    assert admin is not None
    _backdate(worktree, hours=hours)
    _backdate(admin, hours=hours)


def _registered_worktrees(repo: Path) -> list[Path]:
    """Every worktree path git has registered in *repo*."""
    return [entry.path for entry in worktree_git._worktrees(repo)]


def _idle_orca(repo: Path) -> worktree_reap._OrcaWorkspaces:
    """Orca listing no workspace, so nothing at a review worktree's path is live."""
    return worktree_reap._OrcaWorkspaces(repo, _FakeOrca(repo, []))


def _classify_reviews(
    repo: Path,
    orca: worktree_reap._OrcaWorkspaces | None = None,
    *,
    reviews: bool = True,
) -> tuple[list[worktree_reap._Candidate], list[str]]:
    return worktree_reap._candidates(
        repo,
        worktree_git._worktrees(repo),
        include_cherry=False,
        orca=orca if orca is not None else _idle_orca(repo),
        reviews=reviews,
    )


def _reap_env_for_reviews(monkeypatch: pytest.MonkeyPatch, repo: Path) -> None:
    """Point ``_reap`` at *repo*, with an idle Orca, no merged PRs and the disk under its bar."""
    monkeypatch.setattr(worktree_reap, "REPO_ROOT", repo)
    monkeypatch.setattr(dataroot, "REPO_ROOT", repo)
    monkeypatch.setattr(worktree_reap, "_gh", _gh_stub())
    monkeypatch.setattr(worktree_reap, "_orca", _FakeOrca(repo, []))
    monkeypatch.setattr(worktree_reap, "_script_is_stale", lambda _repo: (False, []))
    monkeypatch.setattr(worktree_reap, "_free_bytes", lambda _path: 0)


def test_a_detached_review_worktree_is_a_candidate_and_is_reaped(tmp_path: Path) -> None:
    repo, worktree = _review_worktree(tmp_path)
    cache = worktree / ".pytest_cache" / "basetemp-1"
    cache.mkdir(parents=True)
    (cache / "leftover").write_text("x", encoding="utf-8")
    _age_review(worktree)
    orca = _idle_orca(repo)

    candidates, skipped = _classify_reviews(repo, orca)

    assert skipped == []
    assert [(candidate.worktree.path, candidate.review) for candidate in candidates] == [
        (worktree, True)
    ]
    assert worktree_reap._describe(candidates[0]).startswith("  review review-1")
    assert (
        worktree_reap._reap_one(
            repo, candidates[0], stash_dirty=False, discard_untracked=False, orca=orca
        )
        is None
    )
    assert not worktree.exists()
    assert worktree not in _registered_worktrees(repo)


def test_a_reaped_review_worktree_is_checked_by_path_not_by_substring(tmp_path: Path) -> None:
    """The checkout's own path may hold "review-1", so only the removed path must be gone."""
    (tmp_path / "review-1").mkdir()
    repo, worktree = _review_worktree(tmp_path / "review-1")
    _age_review(worktree)
    candidates, skipped = _classify_reviews(repo)

    assert skipped == []
    assert (
        worktree_reap._reap_one(
            repo, candidates[0], stash_dirty=False, discard_untracked=False, orca=_idle_orca(repo)
        )
        is None
    )
    assert worktree not in _registered_worktrees(repo)


def test_a_review_worktree_on_a_branch_is_not_a_candidate_by_name(tmp_path: Path) -> None:
    repo = _init_repo(tmp_path)
    pool = repo / ".claude" / "worktrees"
    pool.mkdir(parents=True)
    worktree = pool / "review-2"
    _run_git(repo, "worktree", "add", "-q", str(worktree), "-b", "review-branch")
    _commit(worktree, "b.txt")

    candidates, skipped = _classify_reviews(repo)

    assert candidates == []
    assert skipped == ["review-branch: 1 patch(es) not in main"]
    assert worktree.exists()


def test_an_in_use_review_worktree_is_not_removed(tmp_path: Path) -> None:
    repo, worktree = _review_worktree(tmp_path)
    (worktree / "a.txt").write_text("edited", encoding="utf-8")
    _age_review(worktree)

    candidates, skipped = _classify_reviews(repo)

    assert candidates == []
    assert skipped == ["review-1: review worktree has 1 modified file(s)"]
    assert worktree.exists()


def test_a_review_worktree_orca_calls_live_is_not_removed(tmp_path: Path) -> None:
    repo, worktree = _review_worktree(tmp_path)
    orca = worktree_reap._OrcaWorkspaces(repo, _FakeOrca(repo, [_ps_row(worktree, terminals=1)]))

    candidates, skipped = _classify_reviews(repo, orca)

    assert candidates == []
    assert skipped == ["review-1: review worktree is in use (1 live terminal(s))"]
    assert worktree.exists()


def test_a_review_worktree_is_skipped_without_the_reviews_flag(tmp_path: Path) -> None:
    repo, worktree = _review_worktree(tmp_path)
    _age_review(worktree)

    candidates, skipped = _classify_reviews(repo, reviews=False)

    assert candidates == []
    assert skipped == ["review-1: review worktree; reap reaps one only with --reviews"]
    assert worktree.exists()


def test_a_review_worktree_is_skipped_when_the_link_scan_fails(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    """An unreadable walk keeps an idle review worktree and names the directory (#1301)."""
    repo, worktree = _review_worktree(tmp_path)
    _age_review(worktree)
    unreadable = worktree / "nested"
    _refuse_scan(monkeypatch, unreadable)

    candidates, skipped = _classify_reviews(repo)

    assert candidates == []
    assert skipped == [f"review-1: cannot scan {unreadable} for links; left alone"]
    assert worktree.is_dir()


def test_a_review_worktree_changed_recently_is_skipped(tmp_path: Path) -> None:
    """A fresh review checkout is inside the quiet period, as a just-made one should be."""
    repo, worktree = _review_worktree(tmp_path)

    candidates, skipped = _classify_reviews(repo)

    assert candidates == []
    assert "quiet period" in skipped[0]
    assert worktree.exists()


def test_a_review_worktree_touched_in_its_checkout_is_skipped(tmp_path: Path) -> None:
    repo, worktree = _review_worktree(tmp_path)
    _age_review(worktree)
    (worktree / "pytest-tmp").mkdir()

    candidates, skipped = _classify_reviews(repo)

    assert candidates == []
    assert "quiet period" in skipped[0]
    assert worktree.exists()


def test_a_review_worktree_touched_in_its_git_dir_is_skipped(tmp_path: Path) -> None:
    """A subagent that only reads leaves activity in the admin dir, not the checkout."""
    repo, worktree = _review_worktree(tmp_path)
    _age_review(worktree)
    admin = worktree_reap._review_admin_dir(worktree)
    assert admin is not None
    (admin / "ORIG_HEAD").touch()

    candidates, skipped = _classify_reviews(repo)

    assert candidates == []
    assert "quiet period" in skipped[0]
    assert worktree.exists()


def _no_orca(_repo: Path, *_args: str) -> subprocess.CompletedProcess[str]:
    raise FileNotFoundError("orca is not on PATH")


def test_an_idle_review_worktree_is_reaped_while_orca_is_unavailable(tmp_path: Path) -> None:
    """A review is a subagent in the coordinator's terminal; Orca not running says nothing."""
    repo, worktree = _review_worktree(tmp_path)
    _age_review(worktree)
    orca = worktree_reap._OrcaWorkspaces(repo, _no_orca)

    candidates, skipped = _classify_reviews(repo, orca)

    assert skipped == []
    assert [candidate.worktree.path for candidate in candidates] == [worktree]
    assert (
        worktree_reap._reap_one(
            repo, candidates[0], stash_dirty=False, discard_untracked=False, orca=orca
        )
        is None
    )
    assert worktree not in _registered_worktrees(repo)


@pytest.mark.parametrize("with_orca_object", [True, False])
def test_a_busy_review_worktree_stays_while_orca_is_unavailable(
    tmp_path: Path, with_orca_object: bool
) -> None:
    repo, worktree = _review_worktree(tmp_path)  # fresh: inside its quiet period
    orca = worktree_reap._OrcaWorkspaces(repo, _no_orca) if with_orca_object else None

    candidates, skipped = worktree_reap._candidates(
        repo,
        worktree_git._worktrees(repo),
        include_cherry=False,
        orca=orca,
        reviews=True,
    )

    assert candidates == []
    assert "quiet period" in skipped[0]
    assert worktree.exists()


def test_a_review_worktree_under_an_orca_base_stays_while_orca_is_unavailable(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    """An Orca workspace is left alone when Orca cannot be read, however idle it looks."""
    repo, worktree = _review_worktree(tmp_path)
    _age_review(worktree)
    monkeypatch.setattr(worktree_reap, "_in_orca_base", lambda path: path == worktree)
    orca = worktree_reap._OrcaWorkspaces(repo, _no_orca)

    candidates, skipped = _classify_reviews(repo, orca)

    assert candidates == []
    assert skipped == [
        "review-1: review worktree; Orca is unavailable, so whether a workspace is live is unknown"
    ]
    assert worktree.exists()


def test_a_review_worktree_holding_nested_worktrees_is_skipped_and_names_them(
    short_root: Path,
) -> None:
    repo, worktree = _review_worktree(short_root)
    nested = worktree / ".claude" / "worktrees" / "inner"
    nested.parent.mkdir(parents=True)
    _run_git(repo, "worktree", "add", "-q", "--detach", str(nested), "main")
    _age_review(worktree)

    candidates, skipped = _classify_reviews(repo)

    assert candidates == []
    assert skipped[0] == (
        "review-1: review worktree holds nested worktrees (inner); remove them first"
    )
    assert nested.is_dir()


def test_a_review_worktree_with_untracked_files_needs_discard_untracked(tmp_path: Path) -> None:
    repo, worktree = _review_worktree(tmp_path)
    (worktree / "notes.md").write_text("notes", encoding="utf-8")
    _age_review(worktree)
    orca = _idle_orca(repo)

    candidates, skipped = _classify_reviews(repo, orca)

    assert skipped == []
    assert worktree_reap._blocked(candidates[0], stash_dirty=False, discard_untracked=False) == [
        "untracked files; pass --discard-untracked to drop them"
    ]
    assert (
        worktree_reap._reap_one(
            repo, candidates[0], stash_dirty=False, discard_untracked=False, orca=orca
        )
        == "review-1: untracked files"
    )
    assert worktree.exists()
    assert (
        worktree_reap._reap_one(
            repo, candidates[0], stash_dirty=False, discard_untracked=True, orca=orca
        )
        is None
    )
    assert not worktree.exists()


def test_a_detached_worktree_not_named_review_is_still_skipped(tmp_path: Path) -> None:
    repo = _init_repo(tmp_path)
    pool = repo / ".claude" / "worktrees"
    pool.mkdir(parents=True)
    _run_git(repo, "worktree", "add", "-q", "--detach", str(pool / "wt-detached"), "main")

    candidates, skipped = _classify_reviews(repo)

    assert candidates == []
    assert skipped == ["(detached): detached HEAD"]


@pytest.mark.parametrize("kind", ["junction", "symlink"])
def test_a_review_worktree_with_an_in_tree_current_link_is_reaped(
    tmp_path: Path, kind: str
) -> None:
    """pytest's real current link (under its ignored cache) points inside the worktree."""
    repo, worktree = _review_worktree(tmp_path)
    basetemp = worktree / ".pytest_cache" / "basetemp-1" / "inner"
    basetemp.mkdir(parents=True)
    link = worktree / ".pytest_cache" / "basetemp-1" / "popen-gw0" / "current"
    link.parent.mkdir(parents=True)
    if kind == "junction":
        _junction(link, basetemp)
    else:
        _symlink(link, basetemp)
    _age_review(worktree)
    orca = _idle_orca(repo)

    candidates, skipped = _classify_reviews(repo, orca)

    assert skipped == []
    assert candidates[0].links == [link]
    assert (
        worktree_reap._reap_one(
            repo, candidates[0], stash_dirty=False, discard_untracked=False, orca=orca
        )
        is None
    )
    assert not worktree.exists()


def test_a_review_worktree_keeps_a_junction_target_when_reaped(tmp_path: Path) -> None:
    """ADR 0018's guarantee, reached through the review candidate path."""
    repo, worktree = _review_worktree(tmp_path)
    _ignore_corpus(repo)
    target = tmp_path / "data"
    target.mkdir()
    (target / "keep.txt").write_text("keep", encoding="utf-8")
    _junction(worktree / "corpus", target)
    _age_review(worktree)
    orca = _idle_orca(repo)

    candidates, skipped = _classify_reviews(repo, orca)

    assert skipped == []
    assert (
        worktree_reap._reap_one(
            repo, candidates[0], stash_dirty=False, discard_untracked=False, orca=orca
        )
        is None
    )
    assert not worktree.exists()
    assert (target / "keep.txt").read_text(encoding="utf-8") == "keep"


def test_a_review_that_goes_live_after_classification_is_kept(tmp_path: Path) -> None:
    repo, worktree = _review_worktree(tmp_path)
    _age_review(worktree)
    fake = _FakeOrca(repo, [])
    orca = worktree_reap._OrcaWorkspaces(repo, fake)
    candidates, _ = _classify_reviews(repo, orca)
    fake.rows = [_ps_row(worktree, terminals=1)]

    error = worktree_reap._reap_one(
        repo, candidates[0], stash_dirty=False, discard_untracked=False, orca=orca
    )

    assert error is not None
    assert "is in use (1 live terminal(s))" in error
    assert worktree.exists()


def test_a_review_whose_orca_load_fails_after_classification_is_still_judged_by_activity(
    tmp_path: Path,
) -> None:
    """Orca gone between classification and removal changes nothing: the quiet period decides."""
    repo, worktree = _review_worktree(tmp_path)
    _age_review(worktree)
    loads = 0

    def failing_second_load(_repo: Path, *args: str) -> subprocess.CompletedProcess[str]:
        nonlocal loads
        loads += 1
        if loads > 1:
            raise FileNotFoundError("orca is not on PATH")
        payload = {"ok": True, "result": {"worktrees": [], "truncated": False}}
        return subprocess.CompletedProcess(args, 0, json.dumps(payload), "")

    orca = worktree_reap._OrcaWorkspaces(repo, failing_second_load)
    candidates, skipped = _classify_reviews(repo, orca)
    assert skipped == []
    assert len(candidates) == 1

    error = worktree_reap._reap_one(
        repo, candidates[0], stash_dirty=False, discard_untracked=False, orca=orca
    )

    assert error is None
    assert worktree not in _registered_worktrees(repo)


def test_a_review_that_wakes_after_classification_is_kept(tmp_path: Path) -> None:
    """The quiet period is read again before removal: a review woken meanwhile is kept."""
    repo, worktree = _review_worktree(tmp_path)
    _age_review(worktree)
    orca = _idle_orca(repo)
    candidates, skipped = _classify_reviews(repo, orca)
    assert skipped == []
    (worktree / "pytest-tmp").mkdir()

    error = worktree_reap._reap_one(
        repo, candidates[0], stash_dirty=False, discard_untracked=False, orca=orca
    )

    assert error is not None
    assert "quiet period" in error
    assert worktree.exists()


def test_newest_mtime_fails_closed_when_an_entry_cannot_be_read(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    """A stat that fails makes the age unknown, as a directory that cannot be listed does."""
    root = tmp_path / "root"
    root.mkdir()
    (root / "one.txt").write_text("x", encoding="utf-8")
    real_scandir = os.scandir

    class _UnreadableEntry:
        path = str(root / "one.txt")

        def stat(self, **_kwargs: object) -> os.stat_result:
            raise OSError("cannot stat")

        def is_dir(self, **_kwargs: object) -> bool:
            return False

    class _Scandir:
        def __init__(self, path: str | Path) -> None:
            self._path = path

        def __enter__(self) -> list[_UnreadableEntry]:
            return [_UnreadableEntry()]

        def __exit__(self, *_exc: object) -> None:
            return None

    def scandir(path: str | Path) -> object:
        if Path(path) == root:
            return _Scandir(path)
        return real_scandir(path)

    monkeypatch.setattr(os, "scandir", scandir)

    assert worktree_reap._newest_mtime(root) is None


def test_reap_dry_run_lists_then_removes_a_review_worktree(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str]
) -> None:
    repo, worktree = _review_worktree(tmp_path)
    (worktree / ".pytest_cache").mkdir()
    (worktree / ".pytest_cache" / "current").write_text("x", encoding="utf-8")
    _age_review(worktree)
    _reap_env_for_reviews(monkeypatch, repo)

    assert worktree_reap._reap(False, reviews=True) == 0
    dry = capsys.readouterr().out
    assert "review review-1" in dry
    assert worktree.exists()

    assert worktree_reap._reap(True, reviews=True) == 0
    out = capsys.readouterr().out
    assert "removed  review-1" in out
    assert not worktree.exists()


def test_reap_removes_an_idle_review_worktree_while_orca_is_unavailable(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str]
) -> None:
    repo, worktree = _review_worktree(tmp_path)
    _age_review(worktree)
    _reap_env_for_reviews(monkeypatch, repo)
    monkeypatch.setattr(worktree_reap, "_orca", _no_orca)

    assert worktree_reap._reap(True, reviews=True) == 0

    out = capsys.readouterr().out
    assert "removed  review-1" in out
    assert not worktree.exists()


def test_reap_without_the_reviews_flag_leaves_a_review_worktree(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str]
) -> None:
    repo, worktree = _review_worktree(tmp_path)
    _age_review(worktree)
    _reap_env_for_reviews(monkeypatch, repo)

    assert worktree_reap._reap(True, force=True) == 0

    out = capsys.readouterr().out
    assert "reap reaps one only with --reviews" in out
    assert "reaped 0 worktree(s)" in out
    assert worktree.exists()


def _targets_repo(tmp_path: Path) -> tuple[Path, Path]:
    """A repo with a merged, an open and a detached worktree under ``t3/``, and one in the pool.

    Each holds a ``target/`` with 100 bytes of build output. ``t3/`` sits outside the checkout,
    where T3 Code puts its worktrees.
    """
    repo = _init_repo(tmp_path)
    t3 = tmp_path / "t3"
    t3.mkdir()
    _run_git(repo, "worktree", "add", "-q", str(t3 / "merged"), "-b", "merged")
    _merge_into_main(repo, t3 / "merged", "m.txt")
    _run_git(repo, "worktree", "add", "-q", str(t3 / "open"), "-b", "open")
    _commit(t3 / "open", "o.txt")
    _run_git(repo, "worktree", "add", "-q", "--detach", str(t3 / "detached"))
    pool = repo / ".agents" / "worktrees"
    pool.mkdir(parents=True)
    _run_git(repo, "worktree", "add", "-q", str(pool / "inpool"), "-b", "inpool")
    for home, name in ((t3, "merged"), (t3, "open"), (t3, "detached"), (pool, "inpool")):
        debug = home / name / "target" / "debug"
        debug.mkdir(parents=True)
        (debug / "bin").write_bytes(b"x" * 100)
    return repo, t3


def _targets_reap_env(monkeypatch: pytest.MonkeyPatch, repo: Path) -> None:
    """Point ``_reap`` at *repo* with no network, no real Orca and a drive with room."""
    monkeypatch.setattr(worktree_reap, "REPO_ROOT", repo)
    monkeypatch.setattr(dataroot, "REPO_ROOT", repo)
    monkeypatch.setattr(worktree_reap, "_gh", _gh_stub())
    monkeypatch.setattr(worktree_reap, "_orca", _no_orca)
    monkeypatch.setattr(worktree_reap, "_script_is_stale", lambda _repo: (False, []))
    monkeypatch.setattr(worktree_reap, "_free_bytes", lambda _path: 50 * worktree_reap.GIB)


def test_target_candidates_take_merged_and_detached_outside_the_pool(tmp_path: Path) -> None:
    repo, _t3 = _targets_repo(tmp_path)
    merged_prs = worktree_reap._MergedPrs(repo, _gh_stub())  # type: ignore[arg-type]
    orca = worktree_reap._OrcaWorkspaces(repo, _no_orca)

    found, skipped = worktree_reap._target_candidates(
        repo,
        worktree_git._worktrees(repo),
        merged_prs=merged_prs,
        orca=orca,
        claimed=frozenset(),
    )

    assert sorted(worktree.path.name for worktree, _size in found) == ["detached", "merged"]
    assert all(size == 100 for _worktree, size in found)
    assert "open: target kept, branch not merged" in skipped
    assert not any("inpool" in line for line in skipped)


def test_targets_dry_run_prints_sizes_and_removes_nothing(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str]
) -> None:
    repo, t3 = _targets_repo(tmp_path)
    _targets_reap_env(monkeypatch, repo)

    assert worktree_reap._reap(False, targets=True) == 0

    out = capsys.readouterr().out
    assert "target   merged" in out
    assert "target   (detached)" in out
    assert "dry run" in out
    for name in ("merged", "open", "detached"):
        assert (t3 / name / "target" / "debug" / "bin").is_file()


def test_targets_yes_clears_merged_and_detached_targets_only(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str]
) -> None:
    repo, t3 = _targets_repo(tmp_path)
    _targets_reap_env(monkeypatch, repo)

    assert worktree_reap._reap(True, targets=True, force=True) == 0

    assert not (t3 / "merged" / "target").exists()
    assert not (t3 / "detached" / "target").exists()
    assert (t3 / "open" / "target" / "debug" / "bin").is_file()
    assert (repo / ".agents" / "worktrees" / "inpool" / "target").is_dir()
    assert (t3 / "merged").is_dir()
    assert (t3 / "detached").is_dir()
    assert "cleared 2 target dir(s)" in capsys.readouterr().out


def test_clear_target_unlinks_a_link_and_keeps_what_it_points_at(tmp_path: Path) -> None:
    worktree = tmp_path / "t3" / "w"
    target = worktree / "target"
    (target / "debug").mkdir(parents=True)
    (target / "debug" / "bin").write_bytes(b"x")
    outside = tmp_path / "data"
    outside.mkdir()
    (outside / "keep.txt").write_text("keep", encoding="utf-8")
    _symlink(target / "data", outside)

    error = worktree_reap._clear_target(
        worktree_git._Worktree(path=worktree, head="0" * 40, branch=None)
    )

    assert error is None
    assert not target.exists()
    assert (outside / "keep.txt").read_text(encoding="utf-8") == "keep"


def test_clear_target_leaves_a_target_it_cannot_scan(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    worktree = tmp_path / "t3" / "w"
    target = worktree / "target"
    unreadable = target / "debug"
    unreadable.mkdir(parents=True)
    _refuse_scan(monkeypatch, unreadable)

    error = worktree_reap._clear_target(
        worktree_git._Worktree(path=worktree, head="0" * 40, branch=None)
    )

    assert error is not None
    assert "left alone" in error
    assert unreadable.is_dir()


def test_prune_removes_a_checkout_that_holds_files_git_does_not_know(tmp_path: Path) -> None:
    repo = _init_repo(tmp_path)
    leftover = repo / ".claude" / "worktrees" / "review-542c27e"
    (leftover / "src").mkdir(parents=True)
    (leftover / "Cargo.toml").write_text("[package]", encoding="utf-8")
    (leftover / "AGENTS.md").write_text("guide", encoding="utf-8")
    (leftover / "src" / "lib.rs").write_text("", encoding="utf-8")

    removed, freed = worktree_reap._prune_leftovers(worktree_git._worktrees(repo), confirmed=True)

    assert removed == 1
    assert freed > 0
    assert not leftover.exists()


def _fake_checkout(leftover: Path) -> None:
    leftover.mkdir(parents=True)
    (leftover / "Cargo.toml").write_text("[package]", encoding="utf-8")
    (leftover / "AGENTS.md").write_text("guide", encoding="utf-8")


def test_prune_keeps_a_worktree_registered_after_the_snapshot(tmp_path: Path) -> None:
    repo = _init_repo(tmp_path)
    snapshot = worktree_git._worktrees(repo)
    live = repo / ".claude" / "worktrees" / "new-session"
    _run_git(repo, "worktree", "add", "-q", str(live), "-b", "late")
    (live / "Cargo.toml").write_text("[package]", encoding="utf-8")
    (live / "AGENTS.md").write_text("guide", encoding="utf-8")
    (live / "uncommitted.rs").write_text("work", encoding="utf-8")

    removed, _freed = worktree_reap._prune_leftovers(snapshot, confirmed=True)

    assert removed == 0
    assert (live / "uncommitted.rs").is_file()


def test_prune_keeps_a_clone_with_its_own_git_directory(tmp_path: Path) -> None:
    repo = _init_repo(tmp_path)
    clone = repo / ".claude" / "worktrees" / "clone"
    _fake_checkout(clone)
    (clone / ".git").mkdir()

    removed, _freed = worktree_reap._prune_leftovers(worktree_git._worktrees(repo), confirmed=True)

    assert removed == 0
    assert (clone / "Cargo.toml").is_file()


def test_prune_removes_a_checkout_whose_gitdir_is_gone(tmp_path: Path) -> None:
    repo = _init_repo(tmp_path)
    leftover = repo / ".claude" / "worktrees" / "dangling"
    _fake_checkout(leftover)
    (leftover / ".git").write_text(f"gitdir: {tmp_path / 'gone'}\n", encoding="utf-8")

    removed, _freed = worktree_reap._prune_leftovers(worktree_git._worktrees(repo), confirmed=True)

    assert removed == 1
    assert not leftover.exists()


def test_targets_yes_held_by_free_space_clears_nothing(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    repo, t3 = _targets_repo(tmp_path)
    _targets_reap_env(monkeypatch, repo)
    monkeypatch.setattr(worktree_reap, "_free_bytes", lambda _path: 50 * worktree_reap.GIB)

    assert worktree_reap._reap(True, targets=True) == 0

    for name in ("merged", "open", "detached"):
        assert (t3 / name / "target" / "debug" / "bin").is_file()


def test_a_branch_cut_from_main_with_no_commits_keeps_its_target(tmp_path: Path) -> None:
    repo = _init_repo(tmp_path)
    t3 = tmp_path / "t3"
    t3.mkdir()
    _run_git(repo, "worktree", "add", "-q", str(t3 / "fresh"), "-b", "fresh")
    (t3 / "fresh" / "target").mkdir()
    (t3 / "fresh" / "target" / "bin").write_bytes(b"x" * 100)

    found, skipped = worktree_reap._target_candidates(
        repo,
        worktree_git._worktrees(repo),
        merged_prs=worktree_reap._MergedPrs(repo, _gh_stub()),  # type: ignore[arg-type]
        orca=worktree_reap._OrcaWorkspaces(repo, _no_orca),
        claimed=frozenset(),
    )

    assert found == []
    assert any("fresh" in line for line in skipped)


def test_prune_keeps_a_directory_with_files_that_is_not_a_checkout(
    tmp_path: Path, capsys: pytest.CaptureFixture[str]
) -> None:
    repo = _init_repo(tmp_path)
    leftover = repo / ".agents" / "worktrees" / "notes"
    leftover.mkdir(parents=True)
    (leftover / "Cargo.toml").write_text("[package]", encoding="utf-8")
    (leftover / "scratch.txt").write_text("mine", encoding="utf-8")

    removed, _freed = worktree_reap._prune_leftovers(worktree_git._worktrees(repo), confirmed=True)

    assert removed == 0
    assert (leftover / "scratch.txt").is_file()
    assert "holds files git does not know; left alone" in capsys.readouterr().out


def test_a_failed_worktree_remove_hints_at_prune(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    repo, worktree, _tip = _squash_repo(tmp_path)
    real_git = worktree_git._git

    def refuse_remove(cwd: Path, *args: str) -> subprocess.CompletedProcess[str]:
        if args[:2] == ("worktree", "remove"):
            return subprocess.CompletedProcess(
                args=[], returncode=1, stdout="", stderr="Permission denied"
            )
        return real_git(cwd, *args)

    monkeypatch.setattr(worktree_reap, "_git", refuse_remove)
    candidate = worktree_reap._Candidate(
        worktree=worktree_git._Worktree(path=worktree, head=_head(worktree), branch="feat"),
        merged=False,
        dirty=[],
        untracked=[],
        links=[],
        size=0,
        pr=89,
    )

    error = worktree_reap._reap_one(repo, candidate, stash_dirty=False, discard_untracked=False)

    assert error is not None
    assert "git worktree remove failed: Permission denied" in error
    assert "mise run reap -- --prune --yes" in error


def test_reap_cli_passes_targets(monkeypatch: pytest.MonkeyPatch) -> None:
    calls: list[dict[str, object]] = []

    def spy(_confirmed: bool, **kwargs: object) -> int:
        calls.append(kwargs)
        return 0

    monkeypatch.setattr(worktree_reap, "_reap", spy)

    worktree_init.main(["reap", "--targets"])
    worktree_init.main(["reap"])

    assert [call["targets"] for call in calls] == [True, False]
