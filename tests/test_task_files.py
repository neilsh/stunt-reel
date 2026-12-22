"""The task files under mise-tasks/ and the loader that reads mise's listing of them."""

from __future__ import annotations

import tomllib
from pathlib import Path

from stunt_reel import mise_tasks

ROOT = Path(__file__).resolve().parent.parent
TASK_FILES = sorted((ROOT / "mise-tasks").glob("*.toml"))


def test_mise_toml_includes_every_task_file_and_holds_no_task() -> None:
    """With ``includes`` set, mise reads no file the list leaves out."""
    config = tomllib.loads((ROOT / "mise.toml").read_text(encoding="utf-8"))
    assert config["task_config"]["includes"] == [f"mise-tasks/{path.name}" for path in TASK_FILES]
    assert "tasks" not in config


def test_mise_lists_every_task_the_files_define_once() -> None:
    names = [
        name for path in TASK_FILES for name in tomllib.loads(path.read_text(encoding="utf-8"))
    ]
    assert len(names) == len(set(names))
    assert set(mise_tasks.load()) == set(names)


def test_a_loaded_task_is_shaped_like_its_table() -> None:
    tables = {
        name: table
        for path in TASK_FILES
        for name, table in tomllib.loads(path.read_text(encoding="utf-8")).items()
    }
    loaded = mise_tasks.load()
    for name in ("init", "deny", "lint"):
        expected = {key: value for key, value in tables[name].items() if key != "run_windows"}
        assert loaded[name] == expected, name
