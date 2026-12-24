"""The wasm build's pin check and reproducible player build (#2610).

`python/stunt_reel/wasm_build.py` reads the wasm-bindgen pin from `Cargo.toml`, compares it
with the CLI on PATH, and scopes `SOURCE_DATE_EPOCH` plus path remapping to the film player;
`artifact_hashes` covers the shipped player artifacts the double-build comparison hashes.
"""

from __future__ import annotations

import subprocess
from typing import TYPE_CHECKING

import pytest

if TYPE_CHECKING:
    from pathlib import Path

from stunt_reel.wasm_build import (
    WasmBuildError,
    artifact_hashes,
    bindgen_diagnostic,
    check_bindgen_cli,
    compare_artifacts,
    hash_report,
    parse_bindgen_version,
    pinned_version,
    remap_flags,
    reproducible_env,
)


def _cargo_toml(root: Path, pin: str) -> Path:
    path = root / "Cargo.toml"
    path.write_text(f"[workspace.dependencies]\nwasm-bindgen = {pin}\n", encoding="utf-8")
    return path


@pytest.mark.parametrize(
    ("pin", "expected"),
    [
        ('"=0.2.129"', "0.2.129"),
        ('"0.2.129"', "0.2.129"),
        ('{ version = "=0.2.129" }', "0.2.129"),
    ],
)
def test_pinned_version_reads_an_exact_requirement(tmp_path: Path, pin: str, expected: str) -> None:
    assert pinned_version(_cargo_toml(tmp_path, pin)) == expected


@pytest.mark.parametrize("pin", ['">=0.2"', '"0.2"', '{ version = ">=0.2" }'])
def test_pinned_version_rejects_a_ranged_requirement(tmp_path: Path, pin: str) -> None:
    with pytest.raises(WasmBuildError, match="not an exact version"):
        pinned_version(_cargo_toml(tmp_path, pin))


def test_pinned_version_names_a_missing_pin(tmp_path: Path) -> None:
    (tmp_path / "Cargo.toml").write_text("[workspace]\n", encoding="utf-8")
    with pytest.raises(WasmBuildError, match="no workspace wasm-bindgen pin"):
        pinned_version(tmp_path / "Cargo.toml")


def test_parse_bindgen_version_reads_the_cli_banner() -> None:
    assert parse_bindgen_version("wasm-bindgen 0.2.129") == "0.2.129"
    assert parse_bindgen_version("something else entirely") is None


def _completed(stdout: str = "", *, code: int = 0) -> subprocess.CompletedProcess[str]:
    return subprocess.CompletedProcess(["wasm-bindgen"], code, stdout=stdout, stderr="")


def test_check_bindgen_cli_accepts_the_pinned_version() -> None:
    def fake_run(command: list[str], **_kwargs: object) -> subprocess.CompletedProcess[str]:
        assert command == ["wasm-bindgen", "--version"]
        return _completed("wasm-bindgen 0.2.129\n")

    assert check_bindgen_cli("0.2.129", run=fake_run) == "0.2.129"


def test_check_bindgen_cli_names_expected_found_and_install_on_mismatch() -> None:
    def fake_run(command: list[str], **_kwargs: object) -> subprocess.CompletedProcess[str]:
        del command, _kwargs
        return _completed("wasm-bindgen 0.2.100\n")

    with pytest.raises(WasmBuildError, match=r"pins 0.2.129.*reports 0.2.100") as raised:
        check_bindgen_cli("0.2.129", run=fake_run)
    assert "cargo install --locked wasm-bindgen-cli --version 0.2.129" in str(raised.value)


def test_check_bindgen_cli_names_the_install_when_the_cli_is_missing() -> None:
    def fake_run(command: list[str], **_kwargs: object) -> subprocess.CompletedProcess[str]:
        del command, _kwargs
        raise FileNotFoundError("wasm-bindgen")

    with pytest.raises(WasmBuildError, match=r"not found on PATH.*0.2.129") as raised:
        check_bindgen_cli("0.2.129", run=fake_run)
    assert "cargo install --locked wasm-bindgen-cli --version 0.2.129" in str(raised.value)


@pytest.mark.parametrize(
    "done",
    [
        _completed("", code=1),
        _completed("nonsense, no version here\n"),
    ],
    ids=["non-zero-exit", "unparseable-output"],
)
def test_check_bindgen_cli_names_no_version_when_the_cli_reports_none(
    done: subprocess.CompletedProcess[str],
) -> None:
    def fake_run(command: list[str], **_kwargs: object) -> subprocess.CompletedProcess[str]:
        del command, _kwargs
        return done

    with pytest.raises(WasmBuildError, match=r"pins 0.2.129.*reports no version") as raised:
        check_bindgen_cli("0.2.129", run=fake_run)
    assert "no version (unparseable --version output)" in str(raised.value)
    assert "cargo install --locked wasm-bindgen-cli --version 0.2.129" in str(raised.value)


def test_the_diagnostic_keeps_expected_found_and_install_together() -> None:
    text = bindgen_diagnostic("0.2.129", "0.2.100")
    assert "0.2.129" in text
    assert "0.2.100" in text
    assert "cargo install --locked wasm-bindgen-cli --version 0.2.129" in text


def test_reproducible_env_uses_a_preset_epoch_and_keeps_rustflags(tmp_path: Path) -> None:
    def fake_run(_command: list[str], **_kwargs: object) -> subprocess.CompletedProcess[str]:
        raise AssertionError("git must not run when SOURCE_DATE_EPOCH is set")

    env = reproducible_env(
        tmp_path, {"SOURCE_DATE_EPOCH": "1700000000", "RUSTFLAGS": "-C opt-level=3"}, fake_run
    )
    assert env["SOURCE_DATE_EPOCH"] == "1700000000"
    assert env["RUSTFLAGS"].startswith("-C opt-level=3 --remap-path-prefix=")
    assert f"{tmp_path.resolve()}=/stunt-reel" in env["RUSTFLAGS"]


def test_reproducible_env_rejects_a_preset_non_integer_epoch(tmp_path: Path) -> None:
    with pytest.raises(WasmBuildError, match="not a non-negative integer"):
        reproducible_env(tmp_path, {"SOURCE_DATE_EPOCH": "now"}, subprocess.run)


def test_reproducible_env_derives_the_epoch_from_head(tmp_path: Path) -> None:
    def fake_run(command: list[str], **_kwargs: object) -> subprocess.CompletedProcess[str]:
        assert command == ["git", "-C", str(tmp_path), "log", "-1", "--format=%ct", "HEAD"]
        return _completed("1234567890\n")

    env = reproducible_env(tmp_path, {}, fake_run)
    assert env["SOURCE_DATE_EPOCH"] == "1234567890"


def test_reproducible_env_names_the_fix_when_head_has_no_epoch(tmp_path: Path) -> None:
    def fake_run(command: list[str], **_kwargs: object) -> subprocess.CompletedProcess[str]:
        del command, _kwargs
        return subprocess.CompletedProcess(["git"], 128, stdout="", stderr="not a repo")

    with pytest.raises(WasmBuildError, match="set SOURCE_DATE_EPOCH") as raised:
        reproducible_env(tmp_path, {}, fake_run)
    assert "not a repo" in str(raised.value)


def test_remap_flags_skip_a_cargo_home_inside_the_checkout(tmp_path: Path) -> None:
    inside = tmp_path / ".cache" / "cargo"
    flags = remap_flags(tmp_path, inside)
    assert flags == [f"--remap-path-prefix={tmp_path.resolve()}=/stunt-reel"]


def test_remap_flags_cover_a_cargo_home_outside_the_checkout(tmp_path: Path) -> None:
    outside = tmp_path.parent / "elsewhere-cargo"
    flags = remap_flags(tmp_path, outside)
    assert f"--remap-path-prefix={tmp_path.resolve()}=/stunt-reel" in flags
    assert f"--remap-path-prefix={outside.resolve()}=/cargo-home" in flags


def _build_tree(root: Path, *, wasm: bytes = b"wasm", zip_bytes: bytes = b"zip") -> None:
    player = root / "site" / "src" / "wasm" / "player"
    player.mkdir(parents=True, exist_ok=True)
    (player / "stunt_player_wasm_bg.wasm").write_bytes(wasm)
    (player / "stunt_player_wasm.js").write_text("glue\n", encoding="utf-8")
    open_dir = root / "site" / "public" / "open"
    open_dir.mkdir(parents=True, exist_ok=True)
    (open_dir / "open-assets-abc.zip").write_bytes(zip_bytes)
    (open_dir / "open-people-def.zip").write_bytes(b"lazy")
    (open_dir / "open-assets.json").write_text("{}\n", encoding="utf-8")


def test_artifact_hashes_cover_the_shipped_player_outputs(tmp_path: Path) -> None:
    _build_tree(tmp_path)
    hashes = artifact_hashes(tmp_path)
    assert set(hashes) == {
        "site/src/wasm/player/stunt_player_wasm_bg.wasm",
        "site/src/wasm/player/stunt_player_wasm.js",
        "site/public/open/open-assets-abc.zip",
        "site/public/open/open-people-def.zip",
        "site/public/open/open-assets.json",
    }
    assert all(len(digest) == 64 for digest in hashes.values())


def test_artifact_hashes_refuse_an_unbuilt_tree(tmp_path: Path) -> None:
    with pytest.raises(WasmBuildError, match="no player artifacts"):
        artifact_hashes(tmp_path)


def test_compare_artifacts_passes_identical_builds_and_names_differences(
    tmp_path: Path,
) -> None:
    first_root, second_root = tmp_path / "a", tmp_path / "b"
    _build_tree(first_root)
    _build_tree(second_root)
    first, second = artifact_hashes(first_root), artifact_hashes(second_root)
    assert compare_artifacts(first, second) == []

    _build_tree(second_root, zip_bytes=b"different zip")
    changed = artifact_hashes(second_root)
    problems = compare_artifacts(first, changed)
    assert len(problems) == 1
    assert "site/public/open/open-assets-abc.zip" in problems[0]

    del changed["site/public/open/open-assets.json"]
    problems = compare_artifacts(first, changed)
    assert any(
        "only in the first build" in problem and "open-assets.json" in problem
        for problem in problems
    )


def test_hash_report_lists_each_build_sorted_by_path() -> None:
    hashes = {"b.wasm": "b" * 64, "a.js": "a" * 64}
    report = hash_report("first:", hashes)
    assert report.splitlines() == [f"first: a.js {'a' * 64}", f"first: b.wasm {'b' * 64}"]
