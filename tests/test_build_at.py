"""``build_at`` isolates the build's temporary files and reports a worktree it cannot remove."""

from __future__ import annotations

import subprocess
lazy from pathlib import Path

import build_at
import pytest

pytestmark = pytest.mark.windows


def test_build_points_every_temporary_directory_at_its_build_tmp(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    build_root = tmp_path / "build"
    monkeypatch.setattr(build_at, "BUILD_ROOT", build_root)
    monkeypatch.setattr(build_at, "tool", lambda name: name)
    seen: dict[str, str] = {}

    def run(
        argv: list[str], *, cwd: Path, env: dict[str, str], check: bool
    ) -> subprocess.CompletedProcess[bytes]:
        assert cwd == tmp_path / "worktree"
        assert check
        seen.update(env)
        return subprocess.CompletedProcess(argv, 0)

    monkeypatch.setattr(subprocess, "run", run)
    build_at.build(tmp_path / "worktree")
    assert (build_root / "tmp").is_dir()
    for name in ("TMP", "TEMP", "TMPDIR"):
        assert seen[name] == str(build_root / "tmp")


def test_discard_reports_a_worktree_git_could_not_remove(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str]
) -> None:
    monkeypatch.setattr(build_at, "tool", lambda name: name)
    failed = subprocess.CompletedProcess(["git"], 1, "", "fatal: could not remove\n")
    monkeypatch.setattr(subprocess, "run", lambda *_args, **_kwargs: failed)
    build_at.discard(tmp_path / "worktree")
    err = capsys.readouterr().err
    assert "could not remove" in err
    assert "fatal: could not remove" in err


def test_discard_is_quiet_when_git_removes_the_worktree(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str]
) -> None:
    monkeypatch.setattr(build_at, "tool", lambda name: name)
    removed = subprocess.CompletedProcess(["git"], 0, "", "")
    monkeypatch.setattr(subprocess, "run", lambda *_args, **_kwargs: removed)
    build_at.discard(tmp_path / "worktree")
    assert capsys.readouterr().err == ""
