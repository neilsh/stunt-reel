"""The commands that run one script per subcommand, and the old task names they took over."""

from __future__ import annotations

import contextlib
import subprocess
import sys
import tomllib
from pathlib import Path
from typing import override
lazy from types import ModuleType

import pytest

REPO = Path(__file__).resolve().parent.parent
SCRIPTS_DIR = REPO / "python" / "scripts"
if str(SCRIPTS_DIR) not in sys.path:
    sys.path.insert(0, str(SCRIPTS_DIR))

import capture_pin  # noqa: E402
import exe_scene  # noqa: E402
import film_archive  # noqa: E402
import label_tool  # noqa: E402
import shape_tables  # noqa: E402

#: Command module -> its task, and each old task name with the subcommand its wrapper runs.
COMMANDS = {
    film_archive: (
        "film:archive",
        {
            "make-all": "make",
            "pad-all": "pad",
            "superset-all": "superset",
            "stub-sound-samples": "stub-sounds",
        },
    ),
    exe_scene: (
        "exe:scene",
        {
            "scene-ground": "ground",
            "scene-patches": "patches",
            "scene-walk": "walk",
            "gvpoly-stream": "polygons",
        },
    ),
    shape_tables: (
        "shape:tables",
        {"films-create": "created", "far-shapes": "far", "island-shapes": "island"},
    ),
    label_tool: ("labels", {"label-audit": "audit", "label-sync": "sync"}),
    capture_pin: ("capture:pin", {"capture-digest": "digest", "capture-swap": "swap"}),
}


@pytest.mark.parametrize(
    ("module", "command"),
    [(module, command) for module in COMMANDS for command in module.SUBCOMMANDS],
)
def test_a_subcommand_runs_its_script(
    module: ModuleType, command: str, capfd: pytest.CaptureFixture[str]
) -> None:
    assert module.main([command, "--help"]) == 0
    assert f"usage: {module.SUBCOMMANDS[command]}.py " in capfd.readouterr().out


@pytest.mark.parametrize("module", COMMANDS)
def test_a_subcommand_passes_its_arguments_and_exit_code_on(
    module: ModuleType, monkeypatch: pytest.MonkeyPatch
) -> None:
    ran: list[list[str]] = []

    class Child(contextlib.AbstractContextManager["Child"]):
        interrupted = False

        def __init__(self, command: list[str]) -> None:
            ran.append(command)

        @override
        def __exit__(self, *_: object) -> None:
            pass

        def wait(self) -> int:
            # Ctrl-C once: the dispatcher keeps waiting for the script's own cleanup.
            if not self.interrupted:
                self.interrupted = True
                raise KeyboardInterrupt
            return 3

    monkeypatch.setattr(subprocess, "Popen", Child)
    command, script = next(iter(module.SUBCOMMANDS.items()))
    assert module.main([command, "-x", "y z"]) == 3
    assert ran == [[sys.executable, str(SCRIPTS_DIR / f"{script}.py"), "-x", "y z"]]


@pytest.mark.parametrize("module", COMMANDS)
@pytest.mark.parametrize("argv", [[], ["unpack"]])
def test_a_missing_or_unknown_subcommand_is_refused(module: ModuleType, argv: list[str]) -> None:
    with pytest.raises(SystemExit) as exit_:
        module.main(argv)
    assert exit_.value.code == 2


@pytest.mark.parametrize("module", COMMANDS)
def test_each_old_task_name_runs_its_subcommand(module: ModuleType) -> None:
    task, old_names = COMMANDS[module]
    tasks = tomllib.loads((REPO / "mise.toml").read_text(encoding="utf-8"))["tasks"]
    assert sorted(old_names.values()) == sorted(module.SUBCOMMANDS)
    for name, command in old_names.items():
        assert tasks[name]["hide"] is True, name
        assert tasks[name]["run"] == f"{tasks[task]['run']} {command}", name
