"""The gate fails fast on a stale uv and never waits forever on a hung step.

A stale uv earlier on PATH (`~/.local/bin`, from a standalone install) once failed `test-py` with
uv's own "Required uv version" error, after the other steps had run. A hung `test-rust` once held
the gate until the whole task was stopped by hand.
"""

from __future__ import annotations

import ast
import os
import shutil
import subprocess
import sys
import threading
import time
from pathlib import Path

import pytest

from stunt_reel import uv

ROOT = Path(__file__).resolve().parent.parent
SCRIPTS_DIR = ROOT / "python" / "scripts"
if str(SCRIPTS_DIR) not in sys.path:
    sys.path.insert(0, str(SCRIPTS_DIR))

import gate  # noqa: E402

# The process-tree kill differs by platform, so the Windows job runs this module too.
pytestmark = pytest.mark.windows


@pytest.fixture(autouse=True)
def _no_temp_probe(monkeypatch: pytest.MonkeyPatch) -> None:
    """``main`` must not probe or rewrite this process's temp variables."""
    monkeypatch.setattr(gate, "temp_env", lambda _root: {})


#: The modules ``gate.py scope`` loads: CI's ``scope`` job runs them on the runner's stock Python,
#: older than 3.15, before any handoff to the pinned one (ADR 0047).
_SCOPE_MODULES = (
    SCRIPTS_DIR / "gate.py",
    SCRIPTS_DIR / "python_pin.py",
    ROOT / "python" / "stunt_reel" / "changed_paths.py",
)


@pytest.mark.parametrize("path", _SCOPE_MODULES, ids=lambda p: p.name)
def test_scope_modules_use_no_lazy_import(path: Path) -> None:
    """A ``lazy`` import (Python 3.15) in a module ``scope`` loads fails CI's ``scope`` job."""
    lazy = [
        node.lineno
        for node in ast.walk(ast.parse(path.read_text(encoding="utf-8")))
        if isinstance(node, (ast.Import, ast.ImportFrom)) and node.is_lazy
    ]
    assert lazy == [], f"{path.name}: lazy import on line(s) {lazy}"


def test_importing_the_gate_does_not_run_the_guard(tmp_path: Path) -> None:
    """An importer on an old interpreter must not hand the gate its own argv at import."""
    probe = tmp_path / "probe.py"
    probe.write_text(
        "import sys\n"
        f"sys.path.insert(0, {str(Path(gate.__file__).parent)!r})\n"
        "import python_pin\n"
        "def guard(*_args):\n"
        "    raise AssertionError('the guard ran at import')\n"
        "python_pin.guard = guard\n"
        "import gate\n",
        encoding="utf-8",
    )

    done = subprocess.run(  # noqa: S603 - a fixed child of this test's interpreter
        [sys.executable, str(probe)], capture_output=True, text=True, check=False
    )

    assert done.returncode == 0, done.stderr


def test_main_runs_scope_without_the_guard(
    monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str]
) -> None:
    """``scope`` prints its two flags on CI's stock interpreter, so main skips the guard."""
    monkeypatch.setattr(gate, "_guard", lambda *_argv: pytest.fail("the guard ran for scope"))
    monkeypatch.setattr(gate._changed(), "default_base", lambda _cwd: "main")
    monkeypatch.setattr(gate._changed(), "changed_paths", lambda _cwd, _base: [])
    monkeypatch.setattr(gate, "msrv_differs", lambda: False)

    assert gate.main(["scope"]) == 0

    assert capsys.readouterr().out.splitlines() == ["docs_only=false", "msrv_differs=false"]


def test_the_uv_pin_is_read_from_mise_toml() -> None:
    pin = gate.uv_pin(ROOT / "mise.toml")
    assert pin.count(".") == 2, pin


def test_a_matching_uv_passes() -> None:
    assert gate.uv_problem("0.13.1", "/mise/uv", "uv 0.13.1 (62faed335 2026-10-13)", []) is None


def test_a_stale_uv_is_named_with_every_uv_on_path() -> None:
    problem = gate.uv_problem(
        "0.13.1",
        "/home/u/.local/bin/uv",
        "uv 0.10.9 (f675560f3 2026-03-06)",
        ["/home/u/.local/bin/uv", "/mise/installs/uv/0.13.1/uv"],
    )
    assert problem is not None
    assert "0.10.9" in problem
    assert "0.13.1" in problem
    assert "/home/u/.local/bin/uv" in problem
    assert "/mise/installs/uv/0.13.1/uv" in problem


def test_no_uv_on_path_is_a_problem() -> None:
    problem = gate.uv_problem("0.13.1", None, "", [])
    assert problem is not None
    assert "not on PATH" in problem


def test_the_shared_uv_check_reads_the_pin_and_the_uv_on_path(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    """The gate, init and ensure share one check, so a shadowed uv is named the same way."""
    (tmp_path / "mise.toml").write_text('[tools]\nuv = "0.13.1"\n', encoding="utf-8")
    monkeypatch.setattr(shutil, "which", lambda _name, **_kwargs: "/stale/uv")
    monkeypatch.setattr(
        subprocess,
        "run",
        lambda *_args, **_kwargs: subprocess.CompletedProcess([], 0, "uv 0.10.9 (x)\n", ""),
    )
    problem = uv.check_uv(tmp_path / "mise.toml")
    assert problem is not None
    assert "0.10.9" in problem
    assert "0.13.1" in problem

    monkeypatch.setattr(
        subprocess,
        "run",
        lambda *_args, **_kwargs: subprocess.CompletedProcess([], 0, "uv 0.13.1 (x)\n", ""),
    )
    assert uv.check_uv(tmp_path / "mise.toml") is None


def test_the_shared_uv_check_needs_the_pin(tmp_path: Path) -> None:
    """The gate cannot check the first uv without a pin, so it raises as it did inline."""
    with pytest.raises(FileNotFoundError):
        uv.check_uv(tmp_path / "missing.toml")


def _fake_uv(folder: Path, version: str) -> Path:
    """An executable uv that prints *version* for --version."""
    folder.mkdir(parents=True, exist_ok=True)
    if os.name == "nt":
        path = folder / "uv.cmd"
        path.write_text(f"@echo uv {version} (fake)\r\n", encoding="ascii")
    else:
        path = folder / "uv"
        path.write_text(f"#!/bin/sh\necho 'uv {version} (fake)'\n", encoding="utf-8")
        path.chmod(0o755)
    return path


def _recording_uv(folder: Path, version: str, log: Path) -> Path:
    """An executable uv that records each run in *log* and prints *version*."""
    folder.mkdir(parents=True, exist_ok=True)
    if os.name == "nt":
        path = folder / "uv.cmd"
        path.write_text(f'@echo called>>"{log}"\r\n@echo uv {version} (fake)\r\n', encoding="ascii")
    else:
        path = folder / "uv"
        path.write_text(
            f"#!/bin/sh\nprintf 'called\\n' >> '{log}'\nprintf 'uv {version} (fake)\\n'\n",
            encoding="utf-8",
        )
        path.chmod(0o755)
    return path


def test_a_stale_uv_outside_mise_is_named_when_the_pinned_uv_is_first(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    """Under mise the pin is first; a stale uv further along PATH still runs outside mise."""
    pinned = _fake_uv(tmp_path / "mise" / "installs" / "uv" / "0.13.1", "0.13.1")
    stale = _fake_uv(tmp_path / "local" / "bin", "0.10.9")
    monkeypatch.setenv("PATH", os.pathsep.join((str(pinned.parent), str(stale.parent))))
    mise = tmp_path / "mise.toml"
    mise.write_text('[tools]\nuv = "0.13.1"\n', encoding="utf-8")

    assert uv.check_uv(mise) is None
    problem = uv.check_uv(mise, shadowed=True)
    assert problem is not None
    assert "0.10.9" in problem
    assert "0.13.1" in problem
    assert str(stale.parent) in problem


def test_a_matching_uv_outside_mise_is_quiet(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    pinned = _fake_uv(tmp_path / "mise" / "installs" / "uv" / "0.13.1", "0.13.1")
    other = _fake_uv(tmp_path / "local" / "bin", "0.13.1")
    monkeypatch.setenv("PATH", os.pathsep.join((str(pinned.parent), str(other.parent))))
    mise = tmp_path / "mise.toml"
    mise.write_text('[tools]\nuv = "0.13.1"\n', encoding="utf-8")

    assert uv.check_uv(mise, shadowed=True) is None


def test_a_mise_shim_first_on_path_is_not_spawned_or_named(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    """A shim resolves the pin, so checking it must not start mise through it."""
    data = tmp_path / "mise"
    log = tmp_path / "shim-calls.log"
    shim = _recording_uv(data / "shims", "0.10.9", log)
    _fake_uv(data / "installs" / "uv" / "0.13.1", "0.13.1")
    monkeypatch.setenv("PATH", str(shim.parent))
    mise = tmp_path / "mise.toml"
    mise.write_text('[tools]\nuv = "0.13.1"\n', encoding="utf-8")

    assert uv.check_uv(mise, shadowed=True) is None
    assert not log.exists()


def test_a_mise_shim_later_on_path_is_skipped_without_spawning(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    """A shim further along PATH is not a stale uv to spawn and name."""
    data = tmp_path / "mise"
    log = tmp_path / "shim-calls.log"
    shim = _recording_uv(data / "shims", "0.10.9", log)
    _fake_uv(data / "installs" / "uv" / "0.13.1", "0.13.1")
    first = _fake_uv(tmp_path / "local" / "bin", "0.13.1")
    monkeypatch.setenv("PATH", os.pathsep.join((str(first.parent), str(shim.parent))))
    mise = tmp_path / "mise.toml"
    mise.write_text('[tools]\nuv = "0.13.1"\n', encoding="utf-8")

    assert uv.check_uv(mise, shadowed=True) is None
    assert not log.exists()


def test_a_uv_version_that_times_out_is_unknown(monkeypatch: pytest.MonkeyPatch) -> None:
    """A uv that hangs on --version is unknown, not a hang in the gate."""
    calls: list[object] = []

    def hang(*_args: object, **kwargs: object) -> None:
        calls.append(kwargs.get("timeout"))
        raise subprocess.TimeoutExpired([], 5)

    monkeypatch.setattr(subprocess, "run", hang)
    assert uv._version("/fake/uv") == ""
    assert calls == [5]


def test_a_hung_command_times_out_with_a_note() -> None:
    """The tree kill itself is covered in `test_process_tree.py`; the gate adds the note."""
    started = time.monotonic()
    code, output = gate.run_bounded(
        [sys.executable, "-c", "import time; time.sleep(60)"], env=None, timeout=2.0
    )
    assert time.monotonic() - started < 30
    assert code == gate._modules().timeout_exit
    assert "timed out after 2s" in output


def test_a_finished_command_keeps_its_exit_code_and_output() -> None:
    code, output = gate.run_bounded(
        [sys.executable, "-c", "import sys; print('out'); sys.exit(3)"], env=None, timeout=30.0
    )
    assert code == 3
    assert "out" in output


def test_the_step_timeout_fits_a_cold_ci_build() -> None:
    assert gate.STEP_TIMEOUT_S >= 1200


def test_a_uv_problem_stops_the_gate_before_any_step(
    monkeypatch: pytest.MonkeyPatch, tmp_path: Path, capsys: pytest.CaptureFixture[str]
) -> None:
    ran: list[str] = []

    def step(_mise: str, task: str, _timeout: float, _extra: object) -> tuple[int, str, float]:
        ran.append(task)
        return 0, "", 0.0

    monkeypatch.setattr(gate, "LOG_PATH", tmp_path / "check.log")
    monkeypatch.setattr(gate, "_mise", lambda: "mise")
    monkeypatch.setattr(gate, "_check_uv", lambda: "uv 0.10.9 at /stale/uv runs")
    monkeypatch.setattr(gate, "_step", step)
    assert gate.main(["py"]) == 1
    assert ran == []
    assert "FAIL before any step: uv 0.10.9 at /stale/uv runs" in capsys.readouterr().out


def test_the_rust_half_needs_no_uv(monkeypatch: pytest.MonkeyPatch, tmp_path: Path) -> None:
    def no_uv_check() -> str:
        raise AssertionError("the rust half ran the uv check")

    monkeypatch.setattr(gate, "LOG_PATH", tmp_path / "check.log")
    monkeypatch.setattr(gate, "_mise", lambda: "mise")
    monkeypatch.setattr(gate, "_check_uv", no_uv_check)
    monkeypatch.setattr(gate, "_step", lambda _m, _t, _s, _e: (0, "", 0.0))
    assert gate.main(["rust"]) == 0


def test_cancel_kills_a_running_step(monkeypatch: pytest.MonkeyPatch) -> None:
    # Steps run in their own session on POSIX, where Ctrl-C does not reach them: an interrupted
    # gate must kill them itself rather than wait out the step timeout.
    monkeypatch.setattr(gate, "_CANCEL", threading.Event())
    done: list[tuple[int, str]] = []
    worker = threading.Thread(
        target=lambda: done.append(
            gate.run_bounded([sys.executable, "-c", "import time; time.sleep(60)"], None, 600.0)
        )
    )
    worker.start()
    deadline = time.monotonic() + 10
    while not gate._ACTIVE and time.monotonic() < deadline:
        time.sleep(0.05)
    assert gate._ACTIVE, "the step never registered as running"
    gate.cancel_steps()
    worker.join(timeout=15)
    assert not worker.is_alive()
    assert done
    assert done[0][0] != 0
    assert not gate._ACTIVE


def test_a_cancelled_lane_starts_no_further_step(
    monkeypatch: pytest.MonkeyPatch, tmp_path: Path
) -> None:
    ran: list[str] = []

    def step(_mise: str, task: str, _timeout: float, _extra: object) -> tuple[int, str, float]:
        ran.append(task)
        return 0, "", 0.0

    cancel = threading.Event()
    cancel.set()
    monkeypatch.setattr(gate, "_CANCEL", cancel)
    monkeypatch.setattr(gate, "_step", step)
    results: dict[str, tuple[int, str, float]] = {}
    with (tmp_path / "log").open("w", encoding="utf-8") as log:
        gate._run_lane("mise", ["lint-rust", "doc"], log, threading.Lock(), results, 600.0)
    assert ran == []
    assert results == {}


def test_a_step_started_after_a_cancel_is_killed_at_once(
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    # A lane can pass its cancel check just before Ctrl-C lands; the step it then starts must
    # not run on to the timeout.
    cancel = threading.Event()
    cancel.set()
    monkeypatch.setattr(gate, "_CANCEL", cancel)
    started = time.monotonic()
    code, _ = gate.run_bounded([sys.executable, "-c", "import time; time.sleep(60)"], None, 600.0)
    assert time.monotonic() - started < 30
    assert code != 0
