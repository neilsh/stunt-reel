"""Tests for the hash-pinned asset bake setup (#2606): bpy and sand3d wheel checks, glyph deps."""

from __future__ import annotations

import hashlib
import io
import re
import shutil
import subprocess
import sys
import tomllib
import urllib.request
from pathlib import Path

import pytest

from stunt_reel import bake_env

ROOT = Path(__file__).resolve().parents[1]
PACK_TOML = ROOT / "assets/packs/sand3d/PACK.toml"
sys.path.insert(0, str(ROOT / "python/scripts"))
import letter_glbs  # noqa: E402 - a script, beside the tests' path
import runway_glyphs  # noqa: E402 - a script, beside the tests' path


def _response(body: bytes) -> io.BytesIO:
    return io.BytesIO(body)


def test_the_pack_pin_table_records_hashes_outside_tools() -> None:
    """bpy and sand3d hashes live beside tool_sha256, not in [tools] that program_hash covers."""
    pack = tomllib.loads(PACK_TOML.read_text(encoding="utf-8"))
    assert pack["tools"] == {"sand3d": "1.7.0", "bpy": "5.3.1", "python": "3.13"}
    hashes = pack["tool_sha256"]
    assert set(hashes) == {"sand3d", "bpy"}
    for name in ("sand3d", "bpy"):
        assert re.fullmatch(r"[0-9a-f]{64}", hashes[name]), name


def test_letter_glbs_refuses_corrupted_bpy_bytes_before_uv_runs(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    """A corrupted bpy wheel fails naming expected and actual sha256, with no installer run."""
    corrupted = b"not the bpy wheel"
    expected = tomllib.loads(PACK_TOML.read_text(encoding="utf-8"))["tool_sha256"]["bpy"]
    calls: list[list[str]] = []

    def fake_urlopen(_url: str, **_kwargs: object) -> io.BytesIO:
        return _response(corrupted)

    def fake_run(cmd: list[str], **_kwargs: object) -> subprocess.CompletedProcess[str]:
        calls.append(list(cmd))
        return subprocess.CompletedProcess(cmd, 0)

    monkeypatch.setattr(urllib.request, "urlopen", fake_urlopen)
    monkeypatch.setattr(subprocess, "run", fake_run)
    monkeypatch.setattr(letter_glbs, "VENV", tmp_path / "bpy-venv")
    monkeypatch.setattr(letter_glbs, "BAKE_PACK", PACK_TOML)
    with pytest.raises(bake_env.DigestMismatchError) as raised:
        letter_glbs.ensure_venv()
    actual = hashlib.sha256(corrupted).hexdigest()
    assert raised.value.package == "bpy"
    assert raised.value.expected == expected
    assert raised.value.actual == actual
    assert expected in str(raised.value)
    assert actual in str(raised.value)
    assert calls == []
    assert not (tmp_path / "bpy-venv").exists()


def test_letter_glbs_replaces_a_bad_cached_font_and_re_downloads_once(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    pack = tmp_path / "pack"
    pack.mkdir()
    good = b"good Quantico font"
    pinned = hashlib.sha256(good).hexdigest()
    (pack / "PACK.toml").write_text(f'[font]\nsha256 = "{pinned}"\n', encoding="utf-8")
    font = tmp_path / "fonts" / "Quantico-Bold.ttf"
    font.parent.mkdir()
    font.write_bytes(b"bad cached font")
    downloads: list[int] = []

    def fake_download() -> bytes:
        downloads.append(1)
        return good

    monkeypatch.setattr(letter_glbs, "PACK", pack)
    monkeypatch.setattr(letter_glbs, "FONT", font)
    monkeypatch.setattr(letter_glbs, "download_font", fake_download)
    letter_glbs.ensure_font()
    assert font.read_bytes() == good
    assert len(downloads) == 1


def test_letter_glbs_removes_a_font_whose_fresh_download_also_fails(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    pack = tmp_path / "pack"
    pack.mkdir()
    pinned = hashlib.sha256(b"good Quantico font").hexdigest()
    (pack / "PACK.toml").write_text(f'[font]\nsha256 = "{pinned}"\n', encoding="utf-8")
    font = tmp_path / "fonts" / "Quantico-Bold.ttf"
    font.parent.mkdir()
    font.write_bytes(b"bad cached font")
    downloads: list[int] = []

    def fake_download() -> bytes:
        downloads.append(1)
        return b"also bad"

    monkeypatch.setattr(letter_glbs, "PACK", pack)
    monkeypatch.setattr(letter_glbs, "FONT", font)
    monkeypatch.setattr(letter_glbs, "download_font", fake_download)
    with pytest.raises(SystemExit) as raised:
        letter_glbs.ensure_font()
    assert "sha256" in str(raised.value)
    assert not font.exists()
    assert len(downloads) == 1


def test_runway_glyphs_replaces_a_bad_cached_font_and_removes_a_bad_fresh_one(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    good = b"good runway font"
    font = tmp_path / "fonts" / "OpenRunwayNumbers.ttf"
    font.parent.mkdir()
    monkeypatch.setattr(runway_glyphs, "FONT", font)
    monkeypatch.setattr(runway_glyphs, "SHA256", hashlib.sha256(good).hexdigest())
    downloads: list[bytes] = []

    def fake_download() -> bytes:
        payload = b"also bad" if len(downloads) else good
        downloads.append(payload)
        return payload

    monkeypatch.setattr(runway_glyphs, "download_font", fake_download)
    font.write_bytes(b"bad cached font")
    assert runway_glyphs.font_path() == font
    assert font.read_bytes() == good
    assert len(downloads) == 1
    font.write_bytes(b"bad cached font")
    monkeypatch.setattr(runway_glyphs, "download_font", lambda: b"also bad")
    with pytest.raises(SystemExit) as raised:
        runway_glyphs.font_path()
    assert "sha256" in str(raised.value)
    assert not font.exists()


def test_runway_glyphs_removes_a_first_download_that_mismatches(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    font = tmp_path / "fonts" / "OpenRunwayNumbers.ttf"
    monkeypatch.setattr(runway_glyphs, "FONT", font)
    monkeypatch.setattr(runway_glyphs, "SHA256", hashlib.sha256(b"good").hexdigest())
    downloads: list[int] = []

    def fake_download() -> bytes:
        downloads.append(1)
        return b"bad"

    monkeypatch.setattr(runway_glyphs, "download_font", fake_download)
    with pytest.raises(SystemExit) as raised:
        runway_glyphs.font_path()
    assert "sha256" in str(raised.value)
    assert not font.exists()
    assert len(downloads) == 2


def test_letter_glbs_in_bpy_runs_without_stunt_reel() -> None:
    """The --in-bpy re-exec uses build/bpy-venv, which has no stunt_reel package."""
    script = ROOT / "python/scripts/letter_glbs.py"
    done = subprocess.run(  # noqa: S603 - fixed arguments, this interpreter
        [sys.executable, "-S", str(script), "--in-bpy", "--only", "A"],
        capture_output=True,
        text=True,
        check=False,
    )
    assert done.returncode != 0
    assert "stunt_reel" not in done.stderr, done.stderr
    assert "No module named 'bpy'" in done.stderr, done.stderr


def test_sand3d_setup_refuses_a_distribution_with_the_wrong_hash(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    """The documented setup verifies the sand3d wheel and leaves the venv untouched on mismatch."""
    pack = tmp_path / "PACK.toml"
    expected_sand3d = hashlib.sha256(b"good sand3d wheel").hexdigest()
    expected_bpy = hashlib.sha256(b"good bpy wheel").hexdigest()
    pack.write_text(
        "[tools]\nsand3d = '1.7.0'\nbpy = '5.3.1'\npython = '3.13'\n"
        f"[tool_sha256]\nsand3d = '{expected_sand3d}'\nbpy = '{expected_bpy}'\n",
        encoding="utf-8",
    )
    calls: list[list[str]] = []

    def fake_urlopen(url: str, **_kwargs: object) -> io.BytesIO:
        if "sand3d" in url:
            return _response(b"tampered sand3d wheel")
        return _response(b"good bpy wheel")

    def fake_run(cmd: list[str], **_kwargs: object) -> subprocess.CompletedProcess[str]:
        calls.append(list(cmd))
        return subprocess.CompletedProcess(cmd, 0)

    def fake_bpy_url(_version: str) -> str:
        return "https://example.test/bpy-5.3.1-cp313-cp313-manylinux_2_28_x86_64.whl"

    def fake_pypi_url(_package: str, _version: str) -> str:
        return "https://example.test/sand3d-1.7.0-py3-none-any.whl"

    monkeypatch.setattr(urllib.request, "urlopen", fake_urlopen)
    monkeypatch.setattr(subprocess, "run", fake_run)
    monkeypatch.setattr(shutil, "which", lambda _name: "uv")
    monkeypatch.setattr(bake_env, "bpy_wheel_url", fake_bpy_url)
    monkeypatch.setattr(bake_env, "_pypi_wheel_url", fake_pypi_url)
    venv = tmp_path / "bpy-venv"
    with pytest.raises(bake_env.DigestMismatchError) as raised:
        bake_env.install_venv(venv, pack)
    actual = hashlib.sha256(b"tampered sand3d wheel").hexdigest()
    assert raised.value.package == "sand3d"
    assert raised.value.expected == expected_sand3d
    assert raised.value.actual == actual
    assert calls == []
    assert not venv.exists()


def test_glyph_bake_runs_from_the_locked_dev_dependencies() -> None:
    """fonttools and shapely are dev-group members pinned in uv.lock; the task passes no --with."""
    pyproject = tomllib.loads((ROOT / "pyproject.toml").read_text(encoding="utf-8"))
    dev = pyproject["dependency-groups"]["dev"]
    names = {re.split(r"[<>=!~;\[ ]", item, maxsplit=1)[0] for item in dev}
    assert {"fonttools", "shapely"} <= names
    lock = tomllib.loads((ROOT / "uv.lock").read_text(encoding="utf-8"))
    locked = {package["name"] for package in lock["package"]}
    assert {"fonttools", "shapely"} <= locked
    task = tomllib.loads((ROOT / "mise.toml").read_text(encoding="utf-8"))["tasks"]
    run = task["runway-glyphs"]["run"]
    assert "--with" not in run
    assert run == "uv run python python/scripts/runway_glyphs.py"
