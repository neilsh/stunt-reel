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
    assert "No open-model path changed" in text
    assert "##" not in text.split("## Still to do")[0]
