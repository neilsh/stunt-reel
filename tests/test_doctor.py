"""The environment doctor: one line per check, failing only on a required missing one."""

from __future__ import annotations

import shutil
lazy from pathlib import Path

import doctor
lazy import pytest

from stunt_reel import dataroot


def _data_root(tmp_path: Path) -> Path:
    """A data root holding one file, as a fetched cloud session's does."""
    root = tmp_path / "data"
    root.mkdir()
    (root / "corpus").mkdir()
    (root / "corpus" / "README.md").write_text("game files\n", encoding="utf-8")
    return root


def _icd(tmp_path: Path) -> Path:
    """A stand-in lavapipe ICD manifest."""
    path = tmp_path / "lvp_icd.json"
    path.write_text("{}\n", encoding="utf-8")
    return path


def _use_data_root(monkeypatch: pytest.MonkeyPatch, root: Path) -> None:
    """Point the doctor's data-root lookup at *root*."""
    monkeypatch.setenv(dataroot.DATA_ENV, str(root))
    dataroot.data_root.cache_clear()


def test_a_missing_required_dsh_exits_1(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str]
) -> None:
    monkeypatch.setattr(
        shutil,
        "which",
        lambda name: None if name == "dsh" else f"/usr/bin/{name}",
    )
    monkeypatch.setattr(doctor, "find_icd", lambda: _icd(tmp_path))
    _use_data_root(monkeypatch, _data_root(tmp_path))

    assert doctor.main(["--cloud"]) == 1

    lines = capsys.readouterr().out.splitlines()
    assert "missing dsh: dsh is not on PATH" in lines
    assert "ok uv" in lines
    assert "ok archives" in lines


def test_a_complete_cloud_environment_exits_0(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str]
) -> None:
    monkeypatch.setattr(shutil, "which", lambda name: f"/usr/bin/{name}")
    monkeypatch.setattr(doctor, "find_icd", lambda: _icd(tmp_path))
    _use_data_root(monkeypatch, _data_root(tmp_path))

    assert doctor.main(["--cloud"]) == 0

    assert capsys.readouterr().out.splitlines() == [
        "ok dsh",
        "ok blender",
        "ok vulkan-icd",
        "ok uv",
        "ok archives",
    ]


def test_a_missing_icd_is_required_in_cloud(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str]
) -> None:
    monkeypatch.setattr(shutil, "which", lambda name: f"/usr/bin/{name}")
    monkeypatch.setattr(doctor, "find_icd", lambda: None)
    _use_data_root(monkeypatch, _data_root(tmp_path))

    assert doctor.main(["--cloud"]) == 1

    lines = capsys.readouterr().out.splitlines()
    assert any(line.startswith("missing vulkan-icd:") for line in lines)


def test_without_cloud_blender_and_archives_are_informational(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str]
) -> None:
    monkeypatch.setattr(
        shutil,
        "which",
        lambda name: "/usr/bin/uv" if name == "uv" else None,
    )
    monkeypatch.setattr(doctor, "find_icd", lambda: None)
    _use_data_root(monkeypatch, tmp_path / "missing-data")

    assert doctor.main([]) == 0

    lines = capsys.readouterr().out.splitlines()
    assert any(line.startswith("missing blender:") for line in lines)
    assert any(line.startswith("missing archives:") for line in lines)
    assert "ok uv" in lines
