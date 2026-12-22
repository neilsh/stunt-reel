"""Offline tests for `python/scripts/pr_sections.py` (tiny fixtures, no cargo)."""

from __future__ import annotations

import json
import os
import subprocess
import sys
from pathlib import Path

import pytest

SCRIPTS_DIR = Path(__file__).resolve().parent.parent / "python" / "scripts"
if str(SCRIPTS_DIR) not in sys.path:
    sys.path.insert(0, str(SCRIPTS_DIR))

import pr_sections  # noqa: E402

from stunt_reel.git_env import isolated_env  # noqa: E402
from stunt_reel.pr_body import budget_waivers  # noqa: E402

ROW = "crates/stunt-gen/src/lib.rs"


@pytest.fixture
def root(tmp_path: Path, monkeypatch: pytest.MonkeyPatch) -> Path:
    """A checkout with a budget baseline, one drawing file and a graded two-row round."""
    rules = tmp_path / "data/open/rules"
    rules.mkdir(parents=True)
    (rules / "budget.toml").write_text(
        "threshold_percent = 10\n[gate]\nzip = true\ntriangles = true\n", encoding="utf-8"
    )
    (rules / "baseline.json").write_text(
        json.dumps({"zip_bytes": 100, "placed_triangles": 100}), encoding="utf-8"
    )
    source = tmp_path / ROW
    source.parent.mkdir(parents=True)
    source.write_text("", encoding="utf-8")
    os.utime(source, (1, 1))
    blind_dir = tmp_path / "build/scratch/blind"
    blind_dir.mkdir(parents=True)
    (blind_dir / "key.csv").write_text(
        "# seed 1\nrow,sheet,id,group,family,source,model\n"
        "1,1,0x0001,g,f,s,m\n2,1,0x0002,g,f,s,m\n",
        encoding="utf-8",
    )
    (blind_dir / "grades.csv").write_text(
        "row,verdict,game,ours\n1,too-close,a,b\n2,unsure,a,b\n", encoding="utf-8"
    )
    monkeypatch.setattr(pr_sections, "pack_counts", lambda _: "stunt-gen: 2\ntotal: 2")
    monkeypatch.setattr(
        pr_sections.budget,
        "figures",
        lambda *_, **__: {"zip_bytes": 150, "placed_triangles": 100},
    )
    return tmp_path


def test_sections_carry_each_producers_figures_and_what_needs_a_waiver(root: Path) -> None:
    text, status = pr_sections.sections(root, [ROW], "")
    assert status == 0
    assert "stunt-gen: 2\ntotal: 2" in text
    assert "| Figure | baseline.json (undated), not main | this | change |" in text
    assert "open-assets base zip bytes grew 50.0%" in text
    assert "2 rows: 0 ok" in text
    assert "- 0x0001 is too-close: fix it or add its `Waived:` line (only Neil's" in text
    assert "- 0x0002 is unsure: fix it" in text
    assert "wasm load not measured" in text
    assert "grade again" not in text


def test_nothing_printed_waives_anything(root: Path) -> None:
    text, _ = pr_sections.sections(root, [ROW], "")
    assert budget_waivers(text) == frozenset()
    assert not [line for line in text.splitlines() if line.startswith("Waived:")]


def test_a_waiver_in_the_body_drops_its_item_and_a_placeholder_does_not(root: Path) -> None:
    body = "Waived: budget zip (new trees)\nWaived: 0x0002 unsure — thin\n"
    body += "Waived: 0x0001 too-close — <why>\n"
    text, _ = pr_sections.sections(root, [ROW], body)
    assert "grew" not in text
    assert "0x0002 is unsure" not in text
    assert "0x0001 is too-close" in text


def test_a_drawing_file_changed_after_the_draw_makes_the_round_stale(root: Path) -> None:
    os.utime(root / "build/scratch/blind/key.csv", (0, 0))
    text, _ = pr_sections.sections(root, [ROW], "")
    assert f"{ROW} changed after this round was drawn; grade again" in text


def test_a_failed_producer_is_listed_and_exits_2(
    root: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    (root / "build/scratch/blind/grades.csv").write_text(
        "row,verdict,game,ours\n1,ok,a,b\n", encoding="utf-8"
    )
    monkeypatch.undo()
    monkeypatch.setattr(pr_sections, "gate_input_note", lambda _: [])
    monkeypatch.setattr(
        subprocess,
        "run",
        lambda *_, **__: subprocess.CompletedProcess([], 101, "", "no such test"),
    )
    monkeypatch.setattr(
        pr_sections.budget,
        "figures",
        lambda *_, **__: {"zip_bytes": 100, "placed_triangles": 100},
    )
    text, status = pr_sections.sections(root, [ROW], "")
    assert status == 2
    assert "- pack counts: no such test" in text
    assert "- blind grades: row 2 not graded" in text
    assert "## Pack counts" not in text


def test_a_branch_with_no_model_path_runs_no_producer(tmp_path: Path) -> None:
    text, status = pr_sections.sections(tmp_path, ["README.md"], "")
    assert status == 0
    assert "so it generated no figure" in text
    assert "##" not in text.split("## Still to do")[0]


def test_grades_older_than_the_key_are_not_joined(root: Path) -> None:
    os.utime(root / "build/scratch/blind/grades.csv", (2, 2))
    text, _ = pr_sections.sections(root, [ROW], "")
    assert "grades.csv is older than key.csv" in text
    assert "2 rows" not in text
    assert "## Blind grades" not in text


def test_a_key_with_no_row_is_not_a_round(root: Path) -> None:
    folder = root / "build/scratch/blind"
    (folder / "key.csv").write_text("# seed 1\nrow,sheet,id,group,family,source,model\n", "utf-8")
    (folder / "grades.csv").write_text("row,verdict,game,ours\n", encoding="utf-8")
    text, _ = pr_sections.sections(root, [ROW], "")
    assert "key.csv lists no row" in text
    assert "0 rows" not in text


def test_a_deleted_drawing_path_leaves_the_rounds_age_unchecked(root: Path) -> None:
    gone = "crates/stunt-gen/src/gone.rs"
    text, _ = pr_sections.sections(root, [ROW, gone], "")
    assert f"such as {gone}, so the round's age is not checked" in text


def test_a_round_never_claims_to_cover_the_diff(root: Path) -> None:
    folder = root / "build/scratch/blind"
    (folder / "grades.csv").write_text("row,verdict,game,ours\n1,ok,a,b\n2,ok,a,b\n", "utf-8")
    text, _ = pr_sections.sections(root, [ROW], "")
    assert "coverage not checked: confirm these 2 ids" in text
    assert "0x0001, 0x0002" in text


def test_too_close_needs_a_link_and_the_link_is_reported_unopened(root: Path) -> None:
    body = "Waived: 0x0001 too-close — looks fine\n"
    text, _ = pr_sections.sections(root, [ROW], body)
    assert "0x0001 is too-close: fix it" in text
    body = "Waived: 0x0001 too-close — https://github.com/o/r/issues/1#issuecomment-2\n"
    text, _ = pr_sections.sections(root, [ROW], body)
    assert "0x0001 is too-close: fix it" not in text
    assert "0x0001 is too-close, waived by a link not opened here" in text


def test_a_fenced_waiver_waives_no_blind_row_and_no_wasm(root: Path) -> None:
    body = "```text\nWaived: 0x0002 unsure — example\nWaived: wasm load — example\n```\n"
    text, _ = pr_sections.sections(root, [ROW], body)
    assert "0x0002 is unsure" in text
    assert "wasm load not measured" in text


@pytest.mark.parametrize(
    "line",
    [
        "Waived: 0x0002 unsure — wasm <why>",
        "Waived: R9 — no wasm work here",
        "Waived: wasm load — <why>",
    ],
)
def test_only_a_wasm_load_waiver_with_a_reason_clears_wasm(root: Path, line: str) -> None:
    text, _ = pr_sections.sections(root, [ROW], line)
    assert "wasm load not measured: run `mise run wasm-player`" in text
    text, _ = pr_sections.sections(root, [ROW], f"{line}\nWaived: wasm load — no model changed")
    assert "wasm load not measured" not in text


def test_timed_wasm_and_a_given_baseline_are_reported_unchecked(root: Path) -> None:
    main = root / "main.json"
    main.write_text(json.dumps({"zip_bytes": 150, "placed_triangles": 100}), encoding="utf-8")
    text, _ = pr_sections.sections(root, [ROW], "", baseline=main, wasm=True)
    assert "not checked that it is built from this tree" in text
    assert "not checked that those are current main's figures" in text


@pytest.mark.parametrize(
    "committed", ["{}", '{"zip_bytes": "1", "placed_triangles": 1}', "[1]", None]
)
def test_an_invalid_committed_baseline_fails_as_in_ci(root: Path, committed: str | None) -> None:
    path = root / "data/open/rules/baseline.json"
    if committed is None:
        path.unlink()
    else:
        path.write_text(committed, encoding="utf-8")
    text, status = pr_sections.sections(root, [ROW], "")
    assert status == 2
    assert "- budget: trusted baseline" in text
    assert "## Budget" not in text


def test_an_invalid_given_baseline_or_head_figure_fails(
    root: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    main = root / "main.json"
    main.write_text("[1]", encoding="utf-8")
    text, status = pr_sections.sections(root, [ROW], "", baseline=main)
    assert (status, "not a figures object" in text) == (2, True)
    monkeypatch.setattr(pr_sections.budget, "figures", lambda *_, **__: {"zip_bytes": 100})
    text, status = pr_sections.sections(root, [ROW], "")
    assert status == 2
    assert "gated figure placed_triangles is missing" in text


def test_a_gate_input_unlike_the_bases_is_named(root: Path) -> None:
    def git(*args: str) -> None:
        command = ["git", "-c", "user.name=t", "-c", "user.email=t@t", "-c", "commit.gpgsign=false"]
        subprocess.run(  # noqa: S603 - fixed git arguments
            [*command, "-c", "core.hooksPath=none", *args],
            cwd=root,
            env=isolated_env(keep_index=False),
            check=True,
            capture_output=True,
        )

    for path in pr_sections.GATE_INPUTS:
        if not (root / path).is_file():
            (root / path).parent.mkdir(parents=True, exist_ok=True)
            (root / path).write_text("x = 1\n", encoding="utf-8")
    git("init", "-q", "-b", "main")
    git("add", *(path.as_posix() for path in pr_sections.GATE_INPUTS))
    git("commit", "-q", "-m", "base")
    assert pr_sections.gate_input_note(root) == []
    (root / "data/open/rules/baseline.json").write_text("{}", encoding="utf-8")
    text, _ = pr_sections.sections(root, [ROW], "")
    assert "budget gate: baseline.json not verified equal to main's" in text


@pytest.mark.parametrize(
    "path",
    ["python/stunt_reel/open_assets.py", "python/scripts/open_model_budget.py"],
)
def test_a_budget_producer_change_gets_the_budget_table(root: Path, path: str) -> None:
    text, _ = pr_sections.sections(root, [path], "")
    assert "## Budget" in text
