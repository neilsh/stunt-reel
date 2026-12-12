"""The open-model budget's comparison and gate (#2510), without building anything."""

from __future__ import annotations

import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "python" / "scripts"))

from open_model_budget import gate_failures, growth, table  # noqa: E402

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
