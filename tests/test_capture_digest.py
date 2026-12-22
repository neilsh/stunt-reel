"""``mise run capture:pin -- digest``: the hash a promotion pins, and the entry to paste."""

from __future__ import annotations

import json
import sys
import tomllib
from pathlib import Path

import pytest

from stunt_reel import dataroot, parity_layout, references

SCRIPTS_DIR = Path(__file__).resolve().parent.parent / "python" / "scripts"
if str(SCRIPTS_DIR) not in sys.path:
    sys.path.insert(0, str(SCRIPTS_DIR))

import capture_digest  # noqa: E402


@pytest.fixture(autouse=True)
def checkout(tmp_path: Path, monkeypatch: pytest.MonkeyPatch) -> Path:
    """A stand-in checkout whose references.toml pins [ctry] and [intro] and their archives."""
    repo = tmp_path / "checkout"
    pointers = repo / parity_layout.REFERENCES_FILE
    pointers.parent.mkdir(parents=True)
    pointers.write_text(
        "".join(
            f'[{film}]\nfilm = "vault-{film}"\nsha256 = "{film[0] * 64}"\n'
            f'all_sha256 = "{"f" * 64}"\nmakeone = "patch3"\nplayone = "patch3"\n'
            for film in ("ctry", "intro")
        ),
        encoding="utf-8",
    )
    monkeypatch.setattr(dataroot, "REPO_ROOT", repo)
    return repo


def _capture(root: Path, slug: str) -> Path:
    directory = root / parity_layout.frames_path(slug)
    directory.mkdir(parents=True)
    (directory / "meta.json").write_text("{}", encoding="utf-8")
    (directory / "tick_0001.idx").write_bytes(b"\x01\x02")
    return directory


def test_prints_the_digest_and_the_entry_that_promotes_it(
    tmp_path: Path, capsys: pytest.CaptureFixture[str]
) -> None:
    directory = _capture(tmp_path, "vault-ctry")
    digest = references.capture_digest(directory)
    assert capture_digest.main(["vault-ctry"], root=tmp_path) == 0
    out = capsys.readouterr().out.splitlines()
    assert out[0] == "captures/vault-ctry/frames"
    assert out[1] == f'sha256 = "{digest}"'
    # The stand-in references.toml has a [ctry] entry for vault-ctry, so the block follows.
    block = out[out.index("[ctry]") :]
    assert block[:4] == [
        "[ctry]",
        'film = "vault-ctry"',
        f'sha256 = "{digest}"',
        'makeone = "patch3"',
    ]
    assert 'playone = "patch3"' in block
    assert "reason" not in tomllib.loads("\n".join(block))["ctry"]


def test_the_suggested_row_takes_the_builds_the_capture_records(tmp_path: Path) -> None:
    """playone from the capture's meta.json, makeone from the stored archive's hash (ADR 0029)."""
    directory = _capture(tmp_path, "vault-ctry")
    (directory / "meta.json").write_text('{"playone_build": "patch3"}', encoding="utf-8")
    archive = tmp_path / parity_layout.archive_path("vault-ctry")
    archive.mkdir(parents=True)
    makeone = next(h for h, b in references.MAKEONE_BUILDS.items() if b == "patch3")
    (archive / "meta.json").write_text(json.dumps({"makeone_sha256": makeone}), encoding="utf-8")
    builds = capture_digest.recorded_builds(tmp_path, "vault-ctry", directory)
    assert builds == {"playone": "patch3", "makeone": "patch3"}
    lines = capture_digest.report("vault-ctry", "0" * 64, builds=builds)
    assert 'makeone = "patch3"' in lines
    assert 'playone = "patch3"' in lines
    assert not any(line.startswith("reason") for line in lines)


def test_a_build_the_capture_does_not_record_is_not_invented(tmp_path: Path) -> None:
    directory = _capture(tmp_path, "vault-intro")
    assert capture_digest.recorded_builds(tmp_path, "vault-intro", directory) == {}


def _stored_archive(root: Path, slug: str, **meta: str) -> None:
    archive = root / parity_layout.archive_path(slug)
    archive.mkdir(parents=True)
    (archive / "meta.json").write_text(json.dumps(meta), encoding="utf-8")


def test_an_unknown_recorded_build_stays_unknown_in_the_suggested_row(tmp_path: Path) -> None:
    """The row's own build must not stand in for one the capture records but cannot name."""
    directory = _capture(tmp_path, "vault-ctry")
    (directory / "meta.json").write_text('{"playone_build": "beta"}', encoding="utf-8")
    _stored_archive(tmp_path, "vault-ctry", makeone_sha256="0" * 64)
    builds = capture_digest.recorded_builds(tmp_path, "vault-ctry", directory)
    assert builds == {"playone": "?", "makeone": "?"}
    lines = capture_digest.report("vault-ctry", "0" * 64, builds=builds)
    assert any(line.startswith('playone = "?"') for line in lines)
    assert any(line.startswith('makeone = "?"') for line in lines)


def test_a_capture_of_another_archive_does_not_take_the_stored_archives_build(
    tmp_path: Path,
) -> None:
    directory = _capture(tmp_path, "vault-ctry")
    (directory / "meta.json").write_text(json.dumps({"all_sha256": "a" * 64}), encoding="utf-8")
    makeone = next(h for h, b in references.MAKEONE_BUILDS.items() if b == "patch3")
    _stored_archive(tmp_path, "vault-ctry", makeone_sha256=makeone, all_sha256="b" * 64)
    assert capture_digest.recorded_builds(tmp_path, "vault-ctry", directory) == {"makeone": "?"}


def test_the_dir_form_hashes_the_same(checkout: Path, capsys: pytest.CaptureFixture[str]) -> None:
    directory = _capture(checkout, "vault-intro")
    assert capture_digest.main(["--dir", str(directory)], root=checkout) == 0
    out = capsys.readouterr().out.splitlines()
    assert out[1] == f'sha256 = "{references.capture_digest(directory)}"'
    assert "[intro]" in out


def test_a_dir_outside_the_checkout_gets_no_entry(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str]
) -> None:
    """A copy elsewhere is not what parity reads, so no entry may pin it."""
    directory = _capture(tmp_path / "elsewhere", "vault-intro")
    monkeypatch.setattr(dataroot, "REPO_ROOT", tmp_path / "checkout")
    assert capture_digest.main(["--dir", str(directory)], root=tmp_path / "checkout") == 0
    out = capsys.readouterr().out.splitlines()
    assert out[1] == f'sha256 = "{references.capture_digest(directory)}"'
    assert "[intro]" not in out
    assert "no references.toml entry" in out[-1]


def test_the_current_pin_is_recognised() -> None:
    entry = capture_digest._entries()["ctry"]
    lines = capture_digest.report("vault-ctry", str(entry["sha256"]))
    assert lines[-1] == "[ctry] already pins this capture"


def test_a_directory_without_meta_is_refused(
    tmp_path: Path, capsys: pytest.CaptureFixture[str]
) -> None:
    assert capture_digest.main(["vault-ctry"], root=tmp_path) == 1
    assert "not a capture" in capsys.readouterr().err


def test_without_a_root_the_capture_is_read_from_the_data_root(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str]
) -> None:
    """No checkout link is read: a film slug and --dir both resolve in the data root (ADR 0036)."""
    monkeypatch.setenv(dataroot.DATA_ENV, str(tmp_path))
    dataroot.data_root.cache_clear()
    directory = _capture(tmp_path, "vault-intro")
    assert capture_digest.main(["vault-intro"]) == 0
    assert capture_digest.main(["--dir", str(directory)]) == 0
    assert "no references.toml entry" not in capsys.readouterr().out


def test_a_relative_capture_directory_reads_the_data_root(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    monkeypatch.setenv(dataroot.DATA_ENV, str(tmp_path / "data"))
    dataroot.data_root.cache_clear()
    monkeypatch.chdir(tmp_path)
    _capture(tmp_path / "data", "vault-intro")
    assert capture_digest.main(["--dir", "captures/vault-intro/frames"]) == 0


def test_the_suggested_row_pins_the_captures_archive() -> None:
    pin = "a" * 64
    lines = capture_digest.report("vault-ctry", "0" * 64, all_sha256=pin)
    row = lines.index("[ctry]")
    assert lines[row + 2] == f'sha256 = "{"0" * 64}"'
    assert lines[row + 3] == f'all_sha256 = "{pin}"'


def test_main_reads_the_archive_pin_from_the_capture(
    tmp_path: Path, capsys: pytest.CaptureFixture[str]
) -> None:
    directory = _capture(tmp_path, "vault-ctry")
    (directory / "meta.json").write_text(json.dumps({"all_sha256": "b" * 64}), encoding="utf-8")
    assert capture_digest.main(["vault-ctry"], root=tmp_path) == 0
    assert f'all_sha256 = "{"b" * 64}"' in capsys.readouterr().out.splitlines()


def test_promoting_a_capture_with_no_archive_hash_warns_the_pin_goes() -> None:
    lines = capture_digest.report("vault-ctry", "0" * 64)
    row = lines.index("[ctry]")
    assert any("removes the archive pin" in line for line in lines[:row])
    assert not any(line.startswith("all_sha256") for line in lines)
