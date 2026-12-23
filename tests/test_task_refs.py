"""``task_refs.py`` finds and rewrites each ``mise run`` of an old or unknown task name."""

from __future__ import annotations

import subprocess
import sys
from pathlib import Path

import pytest

SCRIPTS_DIR = Path(__file__).resolve().parent.parent / "python" / "scripts"
if str(SCRIPTS_DIR) not in sys.path:
    sys.path.insert(0, str(SCRIPTS_DIR))

import task_refs  # noqa: E402

#: Split so the real check, which reads this file too, sees no mention in the cases below.
RUN = "mise " + "run"

TASKS: dict[str, dict[str, object]] = {
    "labels": {"run": "py label_tool.py", "tags": ["work"]},
    "shape:views": {"run": "py views.py", "tags": ["model"], "aliases": ["views"]},
    "label-sync": {"run": "py label_tool.py sync", "tags": ["old-names"]},
}
OLD = task_refs.old_names(TASKS)


def test_an_old_name_is_an_alias_or_a_hidden_wrapper() -> None:
    assert OLD == {"views": ("shape:views", ""), "label-sync": ("labels", "sync")}


def test_a_wrapper_no_task_runs_is_refused() -> None:
    with pytest.raises(ValueError, match="label-sync"):
        task_refs.old_names({"label-sync": TASKS["label-sync"]})


@pytest.mark.parametrize(
    ("text", "expected"),
    [
        ("`{run} views`", "`{run} shape:views`"),
        ("{run} views -- --ids 1", "{run} shape:views -- --ids 1"),
        ("{run} -q views.", "{run} -q shape:views."),
        ("`{run} label-sync`", "`{run} labels -- sync`"),
        ("{run} label-sync -- --yes", "{run} labels -- sync --yes"),
        ("{run} label-sync --yes", "{run} labels -- sync --yes"),
        ("{run} views-more, {run} labels", "{run} views-more, {run} labels"),
    ],
)
def test_rewrite(text: str, expected: str) -> None:
    assert task_refs.rewrite(text.format(run=RUN), OLD) == expected.format(run=RUN)


@pytest.mark.parametrize(
    ("text", "expected"),
    [
        ("``{run}\nviews``", "``{run}\nshape:views``"),
        ("/// `{run}\n/// views`", "/// `{run}\n/// shape:views`"),
        ("#: `{run}\n#: views`", "#: `{run}\n#: shape:views`"),
        ("{run} \\\n  views", "{run} \\\n  shape:views"),
        ('["{mise}", "run", "views"]', '["{mise}", "run", "shape:views"]'),
        ("['{mise}',\n 'run', '-q',\n 'views']", "['{mise}',\n 'run', '-q',\n 'shape:views']"),
    ],
)
def test_rewrite_reads_a_wrapped_or_listed_command(text: str, expected: str) -> None:
    text, expected = (s.replace("{run}", RUN).replace("{mise}", "mise") for s in (text, expected))
    assert task_refs.rewrite(text, OLD) == expected
    assert [name for _, name in task_refs.mentions(text)] == ["views"]


def test_a_listed_wrapper_with_arguments_is_left_for_the_check() -> None:
    text = '["{mise}", "run", "label-sync"]'.replace("{mise}", "mise")
    assert task_refs.rewrite(text, OLD) == text
    assert list(task_refs.mentions(text)) == [(1, "label-sync")]


def test_rewrite_leaves_a_kept_name() -> None:
    text = f"{RUN} views"
    assert task_refs.rewrite(text, OLD, frozenset({"views"})) == text


@pytest.fixture
def tree(tmp_path: Path) -> Path:
    subprocess.run(["git", "init", "-q", str(tmp_path)], check=True)  # noqa: S603, S607
    (tmp_path / "live.md").write_text(f"{RUN} views\n{RUN} <name>\na `views` job\n")
    (tmp_path / "gone.md").write_text(f"{RUN} nothing\n")
    (tmp_path / "work").mkdir()
    (tmp_path / "work" / "dated.md").write_text(f"{RUN} views\n")
    return tmp_path


def test_check_names_old_and_unknown_mentions_and_skips_dated_trees(
    tree: Path, capsys: pytest.CaptureFixture[str]
) -> None:
    assert task_refs.main(["--check"], tree, TASKS) == 1
    out = capsys.readouterr().out
    assert f"live.md:1: {RUN} views: now `{RUN} shape:views`" in out
    assert f"gone.md:1: {RUN} nothing: no such task" in out
    assert "  live.md:3: views" in out
    assert "dated.md" not in out


def test_write_rewrites_old_names_and_still_fails_on_an_unknown_one(tree: Path) -> None:
    assert task_refs.main(["--write"], tree, TASKS) == 1
    assert (tree / "live.md").read_text() == f"{RUN} shape:views\n{RUN} <name>\na `views` job\n"
    assert (tree / "work" / "dated.md").read_text() == f"{RUN} views\n"
    (tree / "gone.md").unlink()
    assert task_refs.main(["--check"], tree, TASKS) == 0


@pytest.mark.docs
def test_no_live_file_runs_a_task_by_an_old_or_unknown_name() -> None:
    """Fix with ``mise run tasks:refs -- --write``; list a dated mention in ``ALLOWED``."""
    assert task_refs.main(["--check"]) == 0
