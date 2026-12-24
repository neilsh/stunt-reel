"""``uv sync`` in ``init`` names the first Low-labelled path when the sync fails."""

from __future__ import annotations

import shutil
import subprocess
lazy from pathlib import Path

import pytest

from stunt_reel import integrity_label, worktree_provision

pytestmark = pytest.mark.windows


def _sync(
    monkeypatch: pytest.MonkeyPatch,
    tmp_path: Path,
    *,
    low: set[Path],
    returncode: int = 1,
    windows: bool = True,
    make_venv: bool = True,
) -> tuple[int, list[Path], Path, Path, Path]:
    """Run ``_uv_sync`` against a stand-in primary and checkout; return its probes too."""
    primary = tmp_path / "primary"
    uv_cache = primary / ".cache" / "uv"
    uv_cache.mkdir(parents=True)
    checkout = tmp_path / "checkout"
    venv = checkout / ".venv"
    if make_venv:
        venv.mkdir(parents=True)
    monkeypatch.setattr(worktree_provision, "IS_WINDOWS", windows)
    monkeypatch.setattr(worktree_provision, "cache_root", lambda: primary / ".cache")
    monkeypatch.setattr(worktree_provision, "REPO_ROOT", checkout)
    monkeypatch.setattr(shutil, "which", lambda _name: "/usr/bin/uv")
    monkeypatch.setattr(
        subprocess,
        "run",
        lambda argv, **_kwargs: subprocess.CompletedProcess(argv, returncode),
    )
    probed: list[Path] = []

    def probe(path: Path) -> bool:
        probed.append(path)
        return path in low

    monkeypatch.setattr(integrity_label, "has_low_label", probe)
    return worktree_provision._uv_sync(), probed, primary, uv_cache, venv


@pytest.mark.parametrize(
    "low_name",
    ["root", "uv_cache", "venv"],
)
def test_a_failed_sync_names_the_first_low_labelled_path(
    monkeypatch: pytest.MonkeyPatch,
    tmp_path: Path,
    capsys: pytest.CaptureFixture[str],
    low_name: str,
) -> None:
    paths = {
        "root": tmp_path / "primary",
        "uv_cache": tmp_path / "primary" / ".cache" / "uv",
        "venv": tmp_path / "checkout" / ".venv",
    }
    code, probed, primary, uv_cache, venv = _sync(monkeypatch, tmp_path, low={paths[low_name]})

    assert code == 1
    lines = capsys.readouterr().out.splitlines()
    assert "  ! uv sync failed (exit 1)" in lines
    assert (
        f"  ! {paths[low_name]} carries Mandatory Label\\Low Mandatory Level; "
        "see docs/windows-acl.md (owner repair)"
    ) in lines
    order = [primary, uv_cache, venv]
    assert probed == order[: order.index(paths[low_name]) + 1]


def test_a_failed_sync_with_no_low_label_names_no_path(
    monkeypatch: pytest.MonkeyPatch,
    tmp_path: Path,
    capsys: pytest.CaptureFixture[str],
) -> None:
    code, probed, primary, uv_cache, venv = _sync(monkeypatch, tmp_path, low=set())

    assert code == 1
    assert probed == [primary, uv_cache, venv]
    assert "Low Mandatory Level" not in capsys.readouterr().out


def test_a_failed_sync_skips_a_missing_path(
    monkeypatch: pytest.MonkeyPatch,
    tmp_path: Path,
    capsys: pytest.CaptureFixture[str],
) -> None:
    venv = tmp_path / "checkout" / ".venv"
    code, probed, primary, uv_cache, _venv = _sync(
        monkeypatch, tmp_path, low={venv}, make_venv=False
    )

    assert code == 1
    assert probed == [primary, uv_cache]
    assert "Low Mandatory Level" not in capsys.readouterr().out


def test_a_successful_sync_never_probes(
    monkeypatch: pytest.MonkeyPatch,
    tmp_path: Path,
    capsys: pytest.CaptureFixture[str],
) -> None:
    code, probed, *_paths = _sync(monkeypatch, tmp_path, low={tmp_path / "primary"}, returncode=0)

    assert code == 0
    assert probed == []
    assert "uv sync failed" not in capsys.readouterr().out


@pytest.mark.parametrize("error", [PermissionError("denied"), ValueError("bad .git")])
def test_a_failed_sync_keeps_its_exit_code_when_cache_root_fails(
    monkeypatch: pytest.MonkeyPatch,
    tmp_path: Path,
    capsys: pytest.CaptureFixture[str],
    error: Exception,
) -> None:
    _sync(monkeypatch, tmp_path, low=set())

    def boom() -> Path:
        raise error

    monkeypatch.setattr(worktree_provision, "cache_root", boom)

    assert worktree_provision._uv_sync() == 1
    assert "  ! uv sync failed (exit 1)" in capsys.readouterr().out.splitlines()


def test_a_failed_sync_off_windows_never_probes(
    monkeypatch: pytest.MonkeyPatch,
    tmp_path: Path,
    capsys: pytest.CaptureFixture[str],
) -> None:
    code, probed, *_paths = _sync(monkeypatch, tmp_path, low={tmp_path / "primary"}, windows=False)

    assert code == 1
    assert probed == []
    assert "Low Mandatory Level" not in capsys.readouterr().out
