"""The open-model budget's comparison and gate (#2510), without building anything."""

from __future__ import annotations

import json
import sys
from pathlib import Path
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    import pytest

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "python" / "scripts"))

import open_model_budget  # noqa: E402
from open_model_budget import gate_failures, growth, main, table  # noqa: E402

RULES = {"threshold_percent": 10, "gate": {"zip": True, "triangles": True}}
BASE = {"zip_bytes": 1000, "placed_triangles": 100, "fit_ms": 300.0, "peak_rss_bytes": 50}


def test_growth_is_percent_over_the_base() -> None:
    assert growth(100, 111) == 11.0
    assert growth(100, 90) == -10.0
    assert growth(0, 0) == 0.0
    assert growth(0, 1) == float("inf")


def test_growth_within_the_threshold_passes() -> None:
    head = BASE | {"zip_bytes": 1100, "placed_triangles": 110}
    assert gate_failures(BASE, head, RULES, frozenset()) == []


def test_growth_past_the_threshold_fails_naming_the_figure() -> None:
    head = BASE | {"placed_triangles": 111}
    [failure] = gate_failures(BASE, head, RULES, frozenset())
    assert "placed island triangles grew 11.0%" in failure
    assert "Waived: budget triangles" in failure


def test_a_waiver_passes_only_its_figure() -> None:
    head = BASE | {"zip_bytes": 2000, "placed_triangles": 200}
    [failure] = gate_failures(BASE, head, RULES, frozenset({"triangles"}))
    assert failure.startswith("open-assets base zip bytes")


def test_timings_and_a_switched_off_figure_never_gate() -> None:
    head = BASE | {"zip_bytes": 5000, "fit_ms": 9000.0, "peak_rss_bytes": 500}
    rules = RULES | {"gate": {"zip": False, "triangles": True}}
    assert gate_failures(BASE, head, rules, frozenset()) == []


def test_a_figure_main_lacks_does_not_gate() -> None:
    base = {"zip_bytes": 1000}
    assert gate_failures(base, BASE | {"placed_triangles": 10**9}, RULES, frozenset()) == []


def test_the_table_shows_main_this_and_the_change() -> None:
    head = BASE | {"placed_triangles": 120}
    text = table(BASE, head)
    assert "| placed island triangles | 100 | 120 | +20.0% |" in text
    assert "| native fit ms (best of 3) | 300 | 300 | +0.0% |" in text
    assert "wasm" not in text


def test_the_table_without_main_leaves_main_blank() -> None:
    assert "| open-assets base zip bytes |  | 1,000 |  |" in table(None, BASE)


def _budget_root(tmp_path: Path) -> Path:
    """A checkout holding only the rules the compare reads (a base checkout, #2656)."""
    rules = tmp_path / "data" / "open" / "rules"
    rules.mkdir(parents=True)
    (rules / "budget.toml").write_text(
        "threshold_percent = 10\n[gate]\nzip = true\ntriangles = true\n", encoding="utf-8"
    )
    return tmp_path


def _figures_file(path: Path, figures: object) -> Path:
    path.write_text(json.dumps(figures), encoding="utf-8")
    return path


def _no_measure(*_args: object, **_kwargs: object) -> dict[str, float | None]:
    raise AssertionError("compare mode measured")


def test_compare_mode_never_measures_and_reports_growth_as_advisory(
    monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str], tmp_path: Path
) -> None:
    """#2656: --compare-head reads head figures as data, applies the base rules, and exits 0
    on growth because the figures came from pull request code."""
    monkeypatch.setattr(open_model_budget, "figures", _no_measure)
    root = _budget_root(tmp_path)
    baseline = _figures_file(tmp_path / "baseline.json", BASE)
    head = _figures_file(tmp_path / "head.json", BASE | {"placed_triangles": 200})
    code = main(
        [
            "--root",
            str(root),
            "--compare-head",
            str(head),
            "--baseline",
            str(baseline),
            "--gate",
            "--require-baseline",
        ]
    )
    out = capsys.readouterr().out
    assert code == 0
    assert "advisory" in out
    assert "placed island triangles grew" in out


def test_compare_mode_applies_base_rules_even_when_head_rules_differ(
    monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str], tmp_path: Path
) -> None:
    """The thresholds come from the checkout the compare runs in (the base copy)."""
    monkeypatch.setattr(open_model_budget, "figures", _no_measure)
    root = _budget_root(tmp_path)
    baseline = _figures_file(tmp_path / "baseline.json", BASE)
    head = _figures_file(tmp_path / "head.json", BASE | {"placed_triangles": 105})
    assert (
        main(
            [
                "--root",
                str(root),
                "--compare-head",
                str(head),
                "--baseline",
                str(baseline),
                "--gate",
                "--require-baseline",
            ]
        )
        == 0
    )
    assert "Over budget" not in capsys.readouterr().out


def _compare_args(tmp_path: Path, baseline: Path, head: Path) -> list[str]:
    return [
        "--root",
        str(tmp_path),
        "--compare-head",
        str(head),
        "--baseline",
        str(baseline),
        "--gate",
        "--require-baseline",
    ]


def test_require_baseline_fails_distinctly_when_the_baseline_is_missing(
    monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str], tmp_path: Path
) -> None:
    monkeypatch.setattr(open_model_budget, "figures", _no_measure)
    _budget_root(tmp_path)
    head = _figures_file(tmp_path / "head.json", BASE)
    assert main(_compare_args(tmp_path, tmp_path / "absent.json", head)) == 2
    assert "trusted baseline" in capsys.readouterr().err


def test_require_baseline_fails_distinctly_on_a_non_object_baseline(
    monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str], tmp_path: Path
) -> None:
    monkeypatch.setattr(open_model_budget, "figures", _no_measure)
    _budget_root(tmp_path)
    baseline = _figures_file(tmp_path / "baseline.json", [1, 2, 3])
    head = _figures_file(tmp_path / "head.json", BASE)
    assert main(_compare_args(tmp_path, baseline, head)) == 2
    assert "trusted baseline" in capsys.readouterr().err


def test_require_baseline_fails_distinctly_when_a_gated_figure_is_missing(
    monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str], tmp_path: Path
) -> None:
    monkeypatch.setattr(open_model_budget, "figures", _no_measure)
    _budget_root(tmp_path)
    baseline = _figures_file(tmp_path / "baseline.json", {"zip_bytes": 1000})
    head_missing = _figures_file(tmp_path / "head.json", BASE)
    assert main(_compare_args(tmp_path, baseline, head_missing)) == 2
    assert "gated figure placed_triangles is missing" in capsys.readouterr().err
    good = _figures_file(tmp_path / "baseline.json", BASE)
    head_none = _figures_file(tmp_path / "head.json", BASE | {"zip_bytes": None})
    assert main(_compare_args(tmp_path, good, head_none)) == 2
    assert "head figures" in capsys.readouterr().err


def test_a_manual_run_without_a_baseline_still_passes_advisory(
    monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str], tmp_path: Path
) -> None:
    """Without --require-baseline the manual missing-baseline pass is unchanged (#2656)."""
    monkeypatch.setattr(open_model_budget, "figures", lambda _root, **_kwargs: dict(BASE))
    _budget_root(tmp_path)
    assert (
        main(["--root", str(tmp_path), "--baseline", str(tmp_path / "absent.json"), "--gate"]) == 0
    )
    assert "nothing gates" in capsys.readouterr().out
