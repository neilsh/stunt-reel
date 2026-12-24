"""Tests for the ``SHA256SUMS`` manifest the Pages build publishes (#2611)."""

from __future__ import annotations

import hashlib
from typing import TYPE_CHECKING

import pytest

from stunt_reel import site_checksums
from stunt_reel.site_checksums import MANIFEST_NAME, manifest_text, write_manifest

if TYPE_CHECKING:
    from pathlib import Path


def _write(path: Path, data: bytes) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_bytes(data)


def _lines(root: Path) -> dict[str, str]:
    text = (root / MANIFEST_NAME).read_text(encoding="utf-8")
    assert text.endswith("\n")
    entries: dict[str, str] = {}
    for line in text.splitlines():
        digest, separator, relative = line.partition("  ")
        assert separator == "  "
        assert len(digest) == 64
        assert set(digest) <= set("0123456789abcdef")
        assert relative not in entries
        entries[relative] = digest
    return entries


def test_manifest_covers_every_file_except_itself(tmp_path: Path) -> None:
    files = {
        "index.html": b"<html></html>",
        "assets/app.js": b"console.log(1);\n",
        "assets/deep/style.css": b"body{}",
        "kit/PLAYONE.zip": b"\x00\x01binary",
        "films/v1/ctry.flm.gz": b"\x1f\x8bbytes",
    }
    for relative, data in files.items():
        _write(tmp_path / relative, data)
    target, count = write_manifest(tmp_path)
    assert target == tmp_path / MANIFEST_NAME
    assert count == len(files)
    lines = _lines(tmp_path)
    assert set(lines) == set(files)
    assert MANIFEST_NAME not in lines
    for relative, data in files.items():
        assert lines[relative] == hashlib.sha256(data).hexdigest()


def test_manifest_ignores_a_previous_manifest(tmp_path: Path) -> None:
    _write(tmp_path / "a.txt", b"a")
    (tmp_path / MANIFEST_NAME).write_text("stale\n", encoding="utf-8")
    _, count = write_manifest(tmp_path)
    assert count == 1
    assert set(_lines(tmp_path)) == {"a.txt"}


def test_manifest_paths_are_relative_posix_and_sorted(tmp_path: Path) -> None:
    for relative in ("z.txt", "a/b.txt", "a/a.txt", "B.txt", "a/c/d.txt"):
        _write(tmp_path / relative, relative.encode("utf-8"))
    first = manifest_text(site_checksums.manifest_entries(tmp_path))
    second = manifest_text(site_checksums.manifest_entries(tmp_path))
    assert first == second
    paths = [line.split("  ", 1)[1] for line in first.splitlines()]
    assert paths == ["B.txt", "a/a.txt", "a/b.txt", "a/c/d.txt", "z.txt"]
    assert all(not path.startswith("/") and "\\" not in path and ":" not in path for path in paths)


def test_manifest_of_an_empty_site_is_empty(tmp_path: Path) -> None:
    target, count = write_manifest(tmp_path)
    assert count == 0
    assert target.read_bytes() == b""


def test_manifest_refuses_a_missing_site_directory(tmp_path: Path) -> None:
    with pytest.raises(NotADirectoryError):
        write_manifest(tmp_path / "missing")
