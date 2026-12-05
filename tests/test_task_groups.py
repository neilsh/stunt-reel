"""Tests for the grouped task listing behind `mise run help`."""

from __future__ import annotations

import sys
from pathlib import Path

import pytest

SCRIPTS_DIR = Path(__file__).resolve().parent.parent / "python" / "scripts"
if str(SCRIPTS_DIR) not in sys.path:
    sys.path.insert(0, str(SCRIPTS_DIR))

import task_help  # noqa: E402

REPO = Path(__file__).resolve().parent.parent
TASKS: dict[str, dict[str, object]] = {
    "site-build": {"description": "[site] Build the site (fast)"},
    "zebra": {"description": "[gate] Zebra: last"},
    "apple": {"description": "[gate] Apple; first"},
    "hidden-one": {"description": "[gate] Hidden one (not shown)", "hide": True},
    "untagged": {"description": "No tag here"},
}


def test_every_real_task_has_a_group() -> None:
    tasks = task_help.load_tasks(REPO / "mise.toml")
    for name, task in tasks.items():
        description = task.get("description")
        assert isinstance(description, str), name
        tag = task_help.group_of(description)
        assert tag is not None, name
        assert tag[0] in task_help.GROUPS, name


def test_every_group_has_at_least_one_task() -> None:
    tasks = task_help.load_tasks(REPO / "mise.toml")
    counts = dict.fromkeys(task_help.GROUPS, 0)
    for task in tasks.values():
        description = task.get("description")
        if isinstance(description, str):
            tag = task_help.group_of(description)
            if tag is not None:
                counts[tag[0]] += 1
    assert all(counts[group] > 0 for group in task_help.GROUPS)


@pytest.mark.parametrize(
    ("text", "expected"),
    [
        ("A (b) c (mise run x)", "A (b) c"),
        ("A; b", "A"),
        ("A: b", "A: b"),
        ("A", "A"),
        ("word " * 30, ("word " * 16).strip() + " …"),
    ],
)
def test_first_clause(text: str, expected: str) -> None:
    assert task_help.first_clause(text) == expected


def test_render_lists_the_groups_in_display_order() -> None:
    text = task_help.render(TASKS, None, False)
    assert text == (
        "gate: Quality gate and its steps\n"
        "  apple  Apple\n"
        "  zebra  Zebra: last\n"
        "\n"
        "site: Research site\n"
        "  site-build  Build the site (fast)"
    )
    assert "untagged" not in text


def test_render_hides_a_hidden_task_until_asked() -> None:
    assert "hidden-one" not in task_help.render(TASKS, "gate", False)
    assert "  hidden-one  Hidden one" in task_help.render(TASKS, "gate", True)


def test_render_takes_one_group_when_named() -> None:
    assert task_help.render(TASKS, "site", False) == (
        "site: Research site\n  site-build  Build the site (fast)"
    )


def test_main_reports_an_untagged_task(tmp_path: Path, capsys: pytest.CaptureFixture[str]) -> None:
    path = tmp_path / "mise.toml"
    path.write_text('[tasks.foo]\ndescription = "No tag here"\nrun = "true"\n', encoding="utf-8")
    assert task_help.main(["--file", str(path)]) == 1
    assert "untagged task: foo" in capsys.readouterr().err
