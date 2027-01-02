"""``fuzz/Cargo.lock`` under the dependency policy (#2615): the stale check and its refresh.

The check runs real cargo on a synthetic two-crate workspace of path dependencies, offline.
"""

from __future__ import annotations

import re
import shutil
import subprocess
import sys
import tomllib
from pathlib import Path
from typing import Any

import pytest

from stunt_reel import mise_tasks

ROOT = Path(__file__).resolve().parent.parent
SCRIPTS_DIR = ROOT / "python" / "scripts"
if str(SCRIPTS_DIR) not in sys.path:
    sys.path.insert(0, str(SCRIPTS_DIR))

import fuzz_lock  # noqa: E402

_PACKAGE = '[package]\nname = "{name}"\nversion = "0.0.0"\nedition = "2024"\n'


def _crate(path: Path, name: str, tail: str = "") -> None:
    (path / "src").mkdir(parents=True)
    (path / "src" / "lib.rs").write_text("", encoding="utf-8")
    (path / "Cargo.toml").write_text(_PACKAGE.format(name=name) + tail, encoding="utf-8")


@pytest.fixture
def workspace(tmp_path: Path, monkeypatch: pytest.MonkeyPatch) -> Path:
    """A root workspace of crates ``a`` and ``b``, and a ``fuzz`` workspace that uses ``a``."""
    cargo = shutil.which("cargo")
    if cargo is None:
        pytest.skip("cargo is not on PATH")
    monkeypatch.setenv("CARGO_NET_OFFLINE", "true")
    (tmp_path / "Cargo.toml").write_text(
        '[workspace]\nresolver = "3"\nmembers = ["libs/*"]\nexclude = ["fuzz"]\n',
        encoding="utf-8",
    )
    _crate(tmp_path / "libs" / "a", "a")
    _crate(tmp_path / "libs" / "b", "b")
    _crate(tmp_path / "fuzz", "a-fuzz", '[dependencies]\na = { path = "../libs/a" }\n[workspace]\n')
    subprocess.run(  # noqa: S603 - fixed argv, cargo resolved from PATH
        [cargo, "generate-lockfile", "--offline"], cwd=tmp_path, check=True
    )
    return tmp_path


def test_a_stale_fuzz_lockfile_fails_the_check_and_names_the_refresh(
    workspace: Path, capfd: pytest.CaptureFixture[str]
) -> None:
    assert fuzz_lock.refresh(workspace) == 0
    assert fuzz_lock.check(workspace) == 0
    with (workspace / "libs" / "a" / "Cargo.toml").open("a", encoding="utf-8") as manifest:
        manifest.write('[dependencies]\nb = { path = "../b" }\n')
    capfd.readouterr()

    assert fuzz_lock.check(workspace) != 0
    assert "`mise run fuzz-lock`" in capfd.readouterr().err

    assert fuzz_lock.refresh(workspace) == 0
    assert fuzz_lock.check(workspace) == 0


def test_a_failed_refresh_keeps_the_old_lockfile(workspace: Path) -> None:
    assert fuzz_lock.refresh(workspace) == 0
    lock = workspace / "fuzz" / "Cargo.lock"
    before = lock.read_bytes()
    (workspace / "libs" / "a" / "Cargo.toml").unlink()

    assert fuzz_lock.refresh(workspace) != 0
    assert lock.read_bytes() == before


def test_the_deny_task_checks_both_graphs_locked() -> None:
    tasks: dict[str, Any] = mise_tasks.load()
    assert tasks["deny"]["run"] == [
        "cargo deny --locked check -A license-not-encountered",
        "python python/scripts/fuzz_lock.py --check",
        (
            "cargo deny --locked --manifest-path fuzz/Cargo.toml --config deny.toml check "
            "-A license-not-encountered -A unmatched-skip"
        ),
    ]
    assert fuzz_lock.REFRESH == "mise run fuzz-lock"
    assert tasks["fuzz-lock"]["run"] == "python python/scripts/fuzz_lock.py"


def test_duplicate_versions_are_denied_and_every_exemption_pins_one_version() -> None:
    bans = tomllib.loads((ROOT / "deny.toml").read_text(encoding="utf-8"))["bans"]
    assert bans["multiple-versions"] == "deny"
    assert "skip-tree" not in bans
    assert [
        spec for spec in bans["skip"] if not re.fullmatch(r"[a-z0-9_-]+@\d+\.\d+\.\d+", spec)
    ] == []
