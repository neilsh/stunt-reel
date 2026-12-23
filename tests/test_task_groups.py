"""Tests for the grouped task listing behind `mise run help`."""

from __future__ import annotations

import sys
import tomllib
from pathlib import Path

import pytest

ROOT = Path(__file__).resolve().parent.parent
SCRIPTS_DIR = ROOT / "python" / "scripts"
if str(SCRIPTS_DIR) not in sys.path:
    sys.path.insert(0, str(SCRIPTS_DIR))

import task_help  # noqa: E402

from stunt_reel import mise_tasks  # noqa: E402

TASKS: dict[str, dict[str, object]] = {
    "site-build": {"description": "Build the site", "tags": ["site"]},
    "zebra": {"description": "Zebra: last", "tags": ["gate"]},
    "apple": {"description": "Apple; first", "tags": ["gate"]},
    "hidden-one": {"description": "Hidden one", "tags": ["gate"], "hide": True},
    "untagged": {"description": "No tag here"},
}


def test_every_real_task_is_tagged_with_its_files_name() -> None:
    loaded = mise_tasks.load()
    for path in (ROOT / "mise-tasks").glob("*.toml"):
        for name in tomllib.loads(path.read_text(encoding="utf-8")):
            assert loaded[name].get("tags") == [path.stem], name


def test_the_groups_are_the_task_files() -> None:
    assert set(task_help.GROUPS) == {path.stem for path in (ROOT / "mise-tasks").glob("*.toml")}


def test_every_description_is_one_short_sentence() -> None:
    """Usage belongs in the script's ``--help``; `mise run help` prints a description whole."""
    for name, task in mise_tasks.load().items():
        text = str(task.get("description", ""))
        assert text, name
        assert len(text) <= 100, name
        assert "mise run" not in text, name
        assert ". " not in text, name


@pytest.mark.parametrize("tags", [None, [], ["nope"], ["gate", "site"]])
def test_a_task_without_exactly_one_known_tag_has_no_group(tags: list[str] | None) -> None:
    assert task_help.group_of({"tags": tags}) is None


def test_render_lists_the_groups_in_display_order() -> None:
    text = task_help.render(TASKS, None, False)
    assert text == (
        "gate: Quality gate and its steps\n"
        "  apple  Apple; first\n"
        "  zebra  Zebra: last\n"
        "\n"
        "site: Research site and web player\n"
        "  site-build  Build the site"
    )
    assert "untagged" not in text


def test_render_hides_a_hidden_task_until_asked() -> None:
    assert "hidden-one" not in task_help.render(TASKS, "gate", False)
    assert "  hidden-one  Hidden one" in task_help.render(TASKS, "gate", True)


def test_render_takes_one_group_when_named() -> None:
    assert task_help.render(TASKS, "site", False) == (
        "site: Research site and web player\n  site-build  Build the site"
    )


def test_main_reports_an_untagged_task(capsys: pytest.CaptureFixture[str]) -> None:
    assert task_help.main([], {"foo": {"description": "No tag here"}}) == 1
    assert "untagged task: foo" in capsys.readouterr().err
