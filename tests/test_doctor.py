"""The environment doctor: one line per check, failing only on a required missing one."""

from __future__ import annotations

import shutil
import subprocess
lazy from collections.abc import Callable
lazy from pathlib import Path

import doctor
import pytest  # eager: the fixture decorator resolves it at import time (TID255)

from stunt_reel import dataroot, wasm_build

pytestmark = pytest.mark.windows

LOW_ICACLS = """\
E:\\primary\\.cache\\cargo\\bin\\cargo.exe S-1-5-21-1:(I)(M)
                                             BUILTIN\\Users:(I)(RX)
                                             Mandatory Label\\Low Mandatory Level:(I)(NW)

Successfully processed 1 files; Failed processing 0 files
"""

MEDIUM_ICACLS = """\
E:\\primary\\.cache\\cargo\\bin\\cargo.exe S-1-5-21-1:(I)(M)
                                             BUILTIN\\Users:(I)(RX)
                                             Mandatory Label\\Medium Mandatory Level:(I)(NW)

Successfully processed 1 files; Failed processing 0 files
"""

UNLABELLED_ICACLS = """\
E:\\primary\\.cache\\cargo\\bin\\cargo.exe S-1-5-21-1:(I)(M)
                                             BUILTIN\\Users:(I)(RX)

Successfully processed 1 files; Failed processing 0 files
"""


@pytest.fixture(autouse=True)
def _isolated_cache(monkeypatch: pytest.MonkeyPatch, tmp_path: Path) -> None:
    """Point the shared cache lookup at an empty directory, so no host cargo shim is probed.

    The checkout lookup points at a stand-in checkout with no ``.venv``, so the checkout
    check probes no host environment either.
    """
    monkeypatch.setattr(dataroot, "cache_root", lambda: tmp_path / "cache")
    monkeypatch.setattr(dataroot, "REPO_ROOT", tmp_path / "checkout")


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


def _fake_icacls(
    output: str, returncode: int = 0
) -> Callable[..., subprocess.CompletedProcess[str]]:
    """A ``subprocess.run`` stand-in that reports *output* for ``icacls``."""

    def run(argv: list[str], **_kwargs: object) -> subprocess.CompletedProcess[str]:
        assert argv[0] == "icacls"
        return subprocess.CompletedProcess(argv, returncode, output, "")

    return run


def _fake_icacls_low_only(
    *paths: Path,
) -> Callable[..., subprocess.CompletedProcess[str]]:
    """A ``subprocess.run`` stand-in reporting a Low label only for *paths*."""
    low = {str(path) for path in paths}

    def run(argv: list[str], **_kwargs: object) -> subprocess.CompletedProcess[str]:
        assert argv[0] == "icacls"
        output = LOW_ICACLS if argv[1] in low else MEDIUM_ICACLS
        return subprocess.CompletedProcess(argv, 0, output, "")

    return run


def _checkout_paths(tmp_path: Path) -> dict[str, Path]:
    """Create the three probed checkout paths under *tmp_path* and return them by name."""
    paths = {
        "root": tmp_path,
        "uv_cache": tmp_path / ".cache" / "uv",
        "venv": tmp_path / "checkout" / ".venv",
    }
    paths["uv_cache"].mkdir(parents=True)
    paths["venv"].mkdir(parents=True)
    return paths


def _shared_shim(tmp_path: Path) -> Path:
    """Create the shared cache's cargo shim file and return its path."""
    shim = tmp_path / "cache" / "cargo" / "bin" / "cargo.exe"
    shim.parent.mkdir(parents=True)
    shim.write_text("", encoding="utf-8")
    return shim


def test_low_mandatory_label_parser() -> None:
    assert doctor.low_mandatory_label(LOW_ICACLS)
    assert not doctor.low_mandatory_label(MEDIUM_ICACLS)
    assert not doctor.low_mandatory_label(UNLABELLED_ICACLS)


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
    monkeypatch.setattr(doctor, "check_wasm_bindgen", lambda: None)
    monkeypatch.setattr(shutil, "which", lambda name: f"/usr/bin/{name}")
    monkeypatch.setattr(doctor, "find_icd", lambda: _icd(tmp_path))
    monkeypatch.setattr(doctor, "IS_WINDOWS", True)
    monkeypatch.setattr(subprocess, "run", _fake_icacls(MEDIUM_ICACLS))
    _use_data_root(monkeypatch, _data_root(tmp_path))

    assert doctor.main(["--cloud"]) == 0

    assert capsys.readouterr().out.splitlines() == [
        "ok dsh",
        "ok blender",
        "ok vulkan-icd",
        "ok uv",
        "ok wasm-bindgen",
        "ok cargo: /usr/bin/cargo",
        "ok checkout",
        "ok archives",
    ]


def test_a_low_integrity_shared_cargo_shim_exits_1(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str]
) -> None:
    shim = _shared_shim(tmp_path)
    monkeypatch.setattr(doctor, "IS_WINDOWS", True)
    monkeypatch.setattr(subprocess, "run", _fake_icacls(LOW_ICACLS))
    monkeypatch.setattr(shutil, "which", lambda name: f"/usr/bin/{name}")
    monkeypatch.setattr(doctor, "find_icd", lambda: _icd(tmp_path))
    _use_data_root(monkeypatch, _data_root(tmp_path))

    assert doctor.main(["--cloud"]) == 1

    lines = capsys.readouterr().out.splitlines()
    assert (
        f"missing cargo: /usr/bin/cargo cannot use shared shim {shim} "
        "(Mandatory Label\\Low Mandatory Level); repair: docs/windows-acl.md"
    ) in lines


def test_a_low_integrity_shared_rustup_shim_exits_1(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str]
) -> None:
    rustup = tmp_path / "cache" / "cargo" / "bin" / "rustup.exe"
    rustup.parent.mkdir(parents=True)
    rustup.write_text("", encoding="utf-8")
    monkeypatch.setattr(doctor, "IS_WINDOWS", True)
    monkeypatch.setattr(subprocess, "run", _fake_icacls(LOW_ICACLS))
    monkeypatch.setattr(shutil, "which", lambda name: f"/usr/bin/{name}")
    monkeypatch.setattr(doctor, "find_icd", lambda: _icd(tmp_path))
    _use_data_root(monkeypatch, _data_root(tmp_path))

    assert doctor.main(["--cloud"]) == 1

    lines = capsys.readouterr().out.splitlines()
    assert (
        f"missing cargo: /usr/bin/cargo cannot use shared shim {rustup} "
        "(Mandatory Label\\Low Mandatory Level); repair: docs/windows-acl.md"
    ) in lines


def test_a_low_integrity_shared_cargo_shim_fails_without_cloud(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str]
) -> None:
    _shared_shim(tmp_path)
    monkeypatch.setattr(doctor, "IS_WINDOWS", True)
    monkeypatch.setattr(subprocess, "run", _fake_icacls(LOW_ICACLS))
    monkeypatch.setattr(shutil, "which", lambda name: f"/usr/bin/{name}")

    assert doctor.main([]) == 1

    assert any(line.startswith("missing cargo:") for line in capsys.readouterr().out.splitlines())


def test_non_low_or_unreadable_shared_shim_passes(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str]
) -> None:
    _shared_shim(tmp_path)
    root = _data_root(tmp_path)
    for output, returncode in (
        (MEDIUM_ICACLS, 0),
        (UNLABELLED_ICACLS, 0),
        ("Access is denied.\n", 1),
    ):
        monkeypatch.setattr(doctor, "IS_WINDOWS", True)
        monkeypatch.setattr(subprocess, "run", _fake_icacls(output, returncode=returncode))
        monkeypatch.setattr(shutil, "which", lambda name: f"/usr/bin/{name}")
        monkeypatch.setattr(doctor, "find_icd", lambda: _icd(tmp_path))
        _use_data_root(monkeypatch, root)

        assert doctor.main(["--cloud"]) == 0
        assert "ok cargo: /usr/bin/cargo" in capsys.readouterr().out.splitlines()


def test_an_unavailable_icacls_does_not_fail_cargo(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str]
) -> None:
    _shared_shim(tmp_path)

    def missing_icacls(argv: list[str], **_kwargs: object) -> subprocess.CompletedProcess[str]:
        raise FileNotFoundError(argv[0])

    monkeypatch.setattr(doctor, "IS_WINDOWS", True)
    monkeypatch.setattr(subprocess, "run", missing_icacls)
    monkeypatch.setattr(shutil, "which", lambda name: f"/usr/bin/{name}")
    monkeypatch.setattr(doctor, "find_icd", lambda: _icd(tmp_path))
    _use_data_root(monkeypatch, _data_root(tmp_path))

    assert doctor.main(["--cloud"]) == 0
    assert "ok cargo: /usr/bin/cargo" in capsys.readouterr().out.splitlines()


def test_a_missing_shared_cargo_shim_passes(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str]
) -> None:
    monkeypatch.setattr(doctor, "IS_WINDOWS", True)
    monkeypatch.setattr(subprocess, "run", _fake_icacls(MEDIUM_ICACLS))
    monkeypatch.setattr(shutil, "which", lambda name: f"/usr/bin/{name}")
    monkeypatch.setattr(doctor, "find_icd", lambda: _icd(tmp_path))
    _use_data_root(monkeypatch, _data_root(tmp_path))

    assert doctor.main(["--cloud"]) == 0

    assert "ok cargo: /usr/bin/cargo" in capsys.readouterr().out.splitlines()


def test_a_non_windows_host_does_not_probe_the_shared_shim(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str]
) -> None:
    _shared_shim(tmp_path)
    monkeypatch.setattr(doctor, "IS_WINDOWS", False)
    monkeypatch.setattr(shutil, "which", lambda name: f"/usr/bin/{name}")
    monkeypatch.setattr(doctor, "find_icd", lambda: _icd(tmp_path))
    _use_data_root(monkeypatch, _data_root(tmp_path))

    assert doctor.main(["--cloud"]) == 0

    assert "ok cargo: /usr/bin/cargo" in capsys.readouterr().out.splitlines()


def test_a_missing_cargo_is_informational_even_in_cloud(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str]
) -> None:
    monkeypatch.setattr(
        shutil,
        "which",
        lambda name: None if name == "cargo" else f"/usr/bin/{name}",
    )
    monkeypatch.setattr(doctor, "find_icd", lambda: _icd(tmp_path))
    _use_data_root(monkeypatch, _data_root(tmp_path))

    assert doctor.main(["--cloud"]) == 0

    lines = capsys.readouterr().out.splitlines()
    assert "missing cargo: cargo is not on PATH" in lines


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
    assert "missing cargo: cargo is not on PATH" in lines
    assert "ok uv" in lines


@pytest.mark.parametrize("low_name", ["root", "uv_cache", "venv"])
@pytest.mark.parametrize("argv", [[], ["--cloud"]])
def test_a_low_labelled_checkout_path_exits_1(
    tmp_path: Path,
    monkeypatch: pytest.MonkeyPatch,
    capsys: pytest.CaptureFixture[str],
    low_name: str,
    argv: list[str],
) -> None:
    paths = _checkout_paths(tmp_path)
    monkeypatch.setattr(doctor, "IS_WINDOWS", True)
    monkeypatch.setattr(subprocess, "run", _fake_icacls_low_only(paths[low_name]))
    monkeypatch.setattr(shutil, "which", lambda name: f"/usr/bin/{name}")
    monkeypatch.setattr(doctor, "find_icd", lambda: _icd(tmp_path))
    _use_data_root(monkeypatch, _data_root(tmp_path))

    assert doctor.main(argv) == 1

    lines = capsys.readouterr().out.splitlines()
    assert (
        f"missing checkout: {paths[low_name]} carries "
        "Mandatory Label\\Low Mandatory Level; repair: docs/windows-acl.md"
    ) in lines


def test_an_unlabelled_checkout_passes(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str]
) -> None:
    _checkout_paths(tmp_path)
    monkeypatch.setattr(doctor, "IS_WINDOWS", True)
    monkeypatch.setattr(subprocess, "run", _fake_icacls(UNLABELLED_ICACLS))
    monkeypatch.setattr(shutil, "which", lambda name: f"/usr/bin/{name}")
    monkeypatch.setattr(doctor, "find_icd", lambda: _icd(tmp_path))
    _use_data_root(monkeypatch, _data_root(tmp_path))

    assert doctor.main(["--cloud"]) == 0

    assert "ok checkout" in capsys.readouterr().out.splitlines()


def test_an_icacls_error_on_the_checkout_passes(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str]
) -> None:
    _checkout_paths(tmp_path)
    monkeypatch.setattr(doctor, "IS_WINDOWS", True)
    monkeypatch.setattr(subprocess, "run", _fake_icacls("Access is denied.\n", returncode=1))
    monkeypatch.setattr(shutil, "which", lambda name: f"/usr/bin/{name}")
    monkeypatch.setattr(doctor, "find_icd", lambda: _icd(tmp_path))
    _use_data_root(monkeypatch, _data_root(tmp_path))

    assert doctor.main(["--cloud"]) == 0

    assert "ok checkout" in capsys.readouterr().out.splitlines()


def test_an_icacls_timeout_on_the_checkout_passes(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str]
) -> None:
    _checkout_paths(tmp_path)

    def stalled(argv: list[str], **_kwargs: object) -> subprocess.CompletedProcess[str]:
        raise subprocess.TimeoutExpired(argv, timeout=10)

    monkeypatch.setattr(doctor, "IS_WINDOWS", True)
    monkeypatch.setattr(subprocess, "run", stalled)
    monkeypatch.setattr(shutil, "which", lambda name: f"/usr/bin/{name}")
    monkeypatch.setattr(doctor, "find_icd", lambda: _icd(tmp_path))
    _use_data_root(monkeypatch, _data_root(tmp_path))

    assert doctor.main(["--cloud"]) == 0

    assert "ok checkout" in capsys.readouterr().out.splitlines()


def test_a_non_windows_host_does_not_probe_the_checkout(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str]
) -> None:
    _checkout_paths(tmp_path)

    def forbidden(argv: list[str], **_kwargs: object) -> subprocess.CompletedProcess[str]:
        raise AssertionError(f"icacls probed off Windows: {argv}")

    monkeypatch.setattr(doctor, "IS_WINDOWS", False)
    monkeypatch.setattr(subprocess, "run", forbidden)
    monkeypatch.setattr(shutil, "which", lambda name: f"/usr/bin/{name}")
    monkeypatch.setattr(doctor, "find_icd", lambda: _icd(tmp_path))
    _use_data_root(monkeypatch, _data_root(tmp_path))

    assert doctor.main(["--cloud"]) == 0

    assert "ok checkout" in capsys.readouterr().out.splitlines()


@pytest.mark.parametrize(
    ("found", "line"),
    [
        ("0.2.131", "ok wasm-bindgen"),
        (
            "0.2.129",
            (
                "missing wasm-bindgen: wasm-bindgen CLI mismatch: Cargo.toml pins 0.2.131, "
                "wasm-bindgen on PATH reports 0.2.129; install the pinned CLI with: "
                "cargo install --locked wasm-bindgen-cli --version 0.2.131"
            ),
        ),
        (
            None,
            "install it with: cargo install --locked wasm-bindgen-cli --version 0.2.131",
        ),
    ],
)
def test_wasm_bindgen_is_compared_with_the_pin_and_is_informational(
    found: str | None,
    line: str,
    monkeypatch: pytest.MonkeyPatch,
    capsys: pytest.CaptureFixture[str],
    tmp_path: Path,
) -> None:
    checkout = tmp_path / "checkout"
    checkout.mkdir()
    (checkout / "Cargo.toml").write_text(
        '[workspace.dependencies]\nwasm-bindgen = "=0.2.131"\n', encoding="utf-8"
    )

    def run(argv: list[str], **_kwargs: object) -> subprocess.CompletedProcess[str]:
        if found is None:
            raise FileNotFoundError(argv[0])
        return subprocess.CompletedProcess(argv, 0, f"wasm-bindgen {found}\n", "")

    check = wasm_build.check_bindgen_cli
    monkeypatch.setattr(wasm_build, "check_bindgen_cli", lambda pin: check(pin, run))
    monkeypatch.setattr(shutil, "which", lambda name: name)
    monkeypatch.setattr(doctor, "IS_WINDOWS", False)
    monkeypatch.setattr(doctor, "find_icd", lambda: _icd(tmp_path))
    _use_data_root(monkeypatch, _data_root(tmp_path))

    assert doctor.main(["--cloud"]) == 0

    assert line in capsys.readouterr().out
