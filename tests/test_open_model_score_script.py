"""The open-model-score command's per-film summary of the CLI's CSV."""

from __future__ import annotations

import importlib.util
from pathlib import Path
from typing import Any

SCRIPTS = Path(__file__).resolve().parent.parent / "python" / "scripts"


def _load() -> Any:
    spec = importlib.util.spec_from_file_location(
        "open_model_score", SCRIPTS / "open_model_score.py"
    )
    assert spec is not None
    assert spec.loader is not None
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


open_model_score = _load()

HEADER = "film,contact_ticks,matched_ticks,recall,actor_in_rock,missed_solid,framing_jaccard\n"


def test_summary_prints_each_film_and_a_tick_weighted_total(tmp_path: Path) -> None:
    path = tmp_path / "open-model-score.csv"
    path.write_text(
        HEADER + '"A.FLM",10,9,0.9000,1,0,0.5000\n"B.FLM",0,0,,0,2,\n', encoding="utf-8"
    )
    lines = open_model_score.summary(path)
    assert len(lines) == 3
    assert lines[0].startswith("A.FLM")
    assert " 90.0%" in lines[0]
    assert " 50.0%" in lines[0]
    assert "recall     -" in lines[1]
    assert lines[2].startswith("TOTAL")
    assert "(9/10)" in lines[2]
    assert "films 2" in lines[2]
    assert "missed_solid   2" in lines[2]
