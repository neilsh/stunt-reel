"""The commands that run one script per subcommand, and the old task names they took over."""

from __future__ import annotations

import sys
import tomllib
from pathlib import Path
lazy from types import ModuleType

import pytest

REPO = Path(__file__).resolve().parent.parent
SCRIPTS_DIR = REPO / "python" / "scripts"
if str(SCRIPTS_DIR) not in sys.path:
    sys.path.insert(0, str(SCRIPTS_DIR))

import exe_scene  # noqa: E402
import film_archive  # noqa: E402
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
}


@pytest.mark.parametrize(
    ("module", "command"),
    [(module, command) for module in COMMANDS for command in module.SUBCOMMANDS],
)
def test_help_names_the_subcommand(
    module: ModuleType, command: str, capsys: pytest.CaptureFixture[str]
) -> None:
    with pytest.raises(SystemExit) as exit_:
        module.main([command, "--help"])
    assert exit_.value.code == 0
    assert f"usage: {module.__name__}.py {command} " in capsys.readouterr().out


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
