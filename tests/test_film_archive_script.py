"""The film-archive command: which script each subcommand runs, and the old task names."""

from __future__ import annotations

import sys
import tomllib
from pathlib import Path

import pytest

REPO = Path(__file__).resolve().parent.parent
SCRIPTS_DIR = REPO / "python" / "scripts"
if str(SCRIPTS_DIR) not in sys.path:
    sys.path.insert(0, str(SCRIPTS_DIR))

import film_archive  # noqa: E402

#: Old task name -> the subcommand its wrapper runs.
OLD_NAMES = {
    "make-all": "make",
    "pad-all": "pad",
    "superset-all": "superset",
    "stub-sound-samples": "stub-sounds",
}


@pytest.mark.parametrize("command", film_archive.SUBCOMMANDS)
def test_help_names_the_subcommand(command: str, capsys: pytest.CaptureFixture[str]) -> None:
    with pytest.raises(SystemExit) as exit_:
        film_archive.main([command, "--help"])
    assert exit_.value.code == 0
    assert f"usage: film_archive.py {command} " in capsys.readouterr().out


@pytest.mark.parametrize("argv", [[], ["unpack"]])
def test_a_missing_or_unknown_subcommand_is_refused(argv: list[str]) -> None:
    with pytest.raises(SystemExit) as exit_:
        film_archive.main(argv)
    assert exit_.value.code == 2


def test_each_old_task_name_runs_its_subcommand() -> None:
    tasks = tomllib.loads((REPO / "mise.toml").read_text(encoding="utf-8"))["tasks"]
    assert sorted(OLD_NAMES.values()) == sorted(film_archive.SUBCOMMANDS)
    for name, command in OLD_NAMES.items():
        assert tasks[name]["hide"] is True, name
        assert tasks[name]["run"] == f"{tasks['film:archive']['run']} {command}", name
