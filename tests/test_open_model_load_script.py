"""The browser load history's comparison (#2510, D2), without a browser."""

from __future__ import annotations

import json
import sys
from pathlib import Path
from typing import Any

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "python" / "scripts"))

from open_model_load import WINDOW, baseline, compare, main  # noqa: E402


def _entry(ms: int, film: str = "CTRY") -> dict[str, Any]:
    return {"sha": "x", "films": {film: {"openFitMs": ms}}}


def test_the_baseline_is_the_median_of_the_last_runs() -> None:
    history = [_entry(9999)] + [_entry(ms) for ms in (100, 300, 200, 250, 150)]
    assert len(history) == WINDOW + 1
    assert baseline(history, "CTRY", "openFitMs") == 200


def test_a_film_or_figure_never_seen_has_no_baseline() -> None:
    assert baseline([_entry(100)], "INTRO", "openFitMs") is None
    assert baseline([], "CTRY", "openFitMs") is None


def test_growth_past_the_threshold_warns_and_less_does_not() -> None:
    history = [_entry(100)]
    rows, warnings = compare(history, _entry(110), 10.0)
    assert warnings == []
    assert "| CTRY | openFitMs | 100 | 110 | +10.0% |" in rows
    _, warnings = compare(history, _entry(111), 10.0)
    assert len(warnings) == 1
    assert warnings[0].startswith("CTRY openFitMs grew 11.0%")


def test_main_appends_to_the_history_and_never_fails_on_growth(tmp_path: Path) -> None:
    results = tmp_path / "results.json"
    history = tmp_path / "history.json"
    results.write_text(json.dumps({"browser": "1", "films": {"CTRY": {"openFitMs": 900}}}))
    history.write_text(json.dumps([_entry(100)]))
    assert (
        main(
            [
                "--results",
                str(results),
                "--history",
                str(history),
                "--sha",
                "abc",
                "--root",
                str(ROOT),
            ]
        )
        == 0
    )
    saved = json.loads(history.read_text())
    assert [e["sha"] for e in saved] == ["x", "abc"]


def test_main_starts_a_history_and_rejects_bad_results(tmp_path: Path) -> None:
    results = tmp_path / "results.json"
    history = tmp_path / "new" / "history.json"
    results.write_text(json.dumps({"films": {"CTRY": {"openFitMs": 1}}}))
    args = ["--results", str(results), "--history", str(history), "--sha", "a", "--root", str(ROOT)]
    assert main(args) == 0
    assert history.is_file()
    for bad in ("{}", "[]", '{"films": []}', '{"films": {"CTRY": {"openFitMs": "x"}}}'):
        results.write_text(bad)
        assert main(args) == 2, bad
    results.write_text(json.dumps({"films": {"CTRY": {"openFitMs": 1}}}))
    for bad in ("{}", '[{"films": []}]', '[{"films": {"A": {"x": "q"}}}]'):
        history.write_text(bad)
        assert main(args) == 2, bad
