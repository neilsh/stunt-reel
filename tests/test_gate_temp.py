"""The gate gives its steps a temp directory they can use (#3907)."""

from __future__ import annotations

import os
import shutil
import subprocess
import sys
from pathlib import Path

import pytest

SCRIPTS_DIR = Path(__file__).resolve().parents[1] / "python" / "scripts"
if str(SCRIPTS_DIR) not in sys.path:
    sys.path.insert(0, str(SCRIPTS_DIR))

import gate  # noqa: E402

pytestmark = pytest.mark.windows

_VARIABLES = ("TMPDIR", "TEMP", "TMP")


@pytest.fixture
def root(tmp_path: Path) -> Path:
    """A checkout that ignores ``target/``."""
    checkout = (tmp_path / "checkout").resolve()
    checkout.mkdir()
    git = shutil.which("git")
    assert git is not None
    env = {k: v for k, v in os.environ.items() if not k.startswith("GIT_")}
    subprocess.run([git, "init", "-q"], cwd=checkout, env=env, check=True)  # noqa: S603
    (checkout / ".gitignore").write_text("target/\n", encoding="utf-8")
    return checkout


def _use(monkeypatch: pytest.MonkeyPatch, directory: Path) -> None:
    for name in _VARIABLES:
        monkeypatch.setenv(name, str(directory))


def _fallback(root: Path) -> dict[str, str]:
    return dict.fromkeys(_VARIABLES, str(root / "target" / "tmp"))


@pytest.mark.parametrize("where", ["../outside", "target/tmp"])
def test_a_usable_directory_is_kept(
    root: Path, monkeypatch: pytest.MonkeyPatch, where: str
) -> None:
    directory = (root / where).resolve()
    directory.mkdir(parents=True)
    _use(monkeypatch, directory)
    assert gate.temp_env(root) == {}


@pytest.mark.parametrize("where", [".", "scratch"])
def test_a_directory_git_would_list_is_replaced(
    root: Path, monkeypatch: pytest.MonkeyPatch, where: str
) -> None:
    directory = root / where
    directory.mkdir(exist_ok=True)
    _use(monkeypatch, directory)
    assert gate.temp_env(root) == _fallback(root)
    assert (root / "target" / "tmp").is_dir()


def test_a_failing_probe_is_replaced(root: Path, monkeypatch: pytest.MonkeyPatch) -> None:
    monkeypatch.setattr(gate, "_TEMP_PROBE", "raise PermissionError(13, 'Access is denied')")
    assert gate.temp_env(root) == _fallback(root)


def _stub_steps(monkeypatch: pytest.MonkeyPatch, root: Path) -> list[str]:
    """Make ``gate.main`` run no real step, from *root*; return each step's ``TEMP``."""
    seen: list[str] = []

    def step(_mise: str, task: str, _timeout: float, _extra: object) -> tuple[int, str, float]:
        seen.append(os.environ["TEMP"])
        return 0, task, 0.0

    monkeypatch.chdir(root)
    monkeypatch.setattr(gate, "_mise", lambda: "mise")
    monkeypatch.setattr(gate, "_check_uv", lambda: None)
    monkeypatch.setattr(gate, "_step", step)
    _use(monkeypatch, root)  # also makes monkeypatch restore what main sets
    return seen


def test_main_hands_the_variables_to_a_step(
    root: Path, monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str]
) -> None:
    seen = _stub_steps(monkeypatch, root)
    assert gate.main(["docs"]) == 0
    assert seen == [str(root / "target" / "tmp")]
    assert "[gate] temp:" in capsys.readouterr().out


def test_main_fails_without_a_traceback_when_the_fallback_cannot_be_made(
    root: Path, monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str]
) -> None:
    seen = _stub_steps(monkeypatch, root)
    (root / "target").write_text("a file where the directory goes", encoding="utf-8")
    assert gate.main(["docs"]) == 1
    assert seen == []
    assert "[gate] FAIL before any step: no usable temp directory" in capsys.readouterr().out
