"""Tests for the modern-look frame-time bench's variants, spans, table and margin check."""

from __future__ import annotations

import json

import pytest

from stunt_reel import modern_bench


def _doc(ms: dict[str, float], span: tuple[int, int] = (0, 299)) -> dict[str, object]:
    frames = span[1] - span[0] + 1
    runs = {"ctry": {v: [m * frames] * 3 for v, m in ms.items()}}
    return modern_bench.figures({"adapter": "lavapipe"}, {"ctry": span}, runs)


def test_variants_start_with_defaults_and_switch_one_effect_each() -> None:
    names = [v.name for v in modern_bench.VARIANTS]
    assert names[0] == "defaults"
    assert modern_bench.VARIANTS[0].flags == ()
    assert all(len(v.flags) == 1 for v in modern_bench.VARIANTS[1:])
    assert {"--clouds", "--sun-shadows", "--no-detail"} <= {
        v.flags[0] for v in modern_bench.VARIANTS[1:]
    }


def test_pick_variants_keeps_bench_order_and_refuses_unknown() -> None:
    picked = modern_bench.pick_variants(["clouds", "defaults"])
    assert [v.name for v in picked] == ["defaults", "clouds"]
    assert modern_bench.pick_variants([]) == modern_bench.VARIANTS
    with pytest.raises(ValueError, match="fog"):
        modern_bench.pick_variants(["fog"])


def test_span_is_centred_in_the_captured_range() -> None:
    assert modern_bench.span_of([100, 1099]) == (450, 749)
    assert modern_bench.span_of([5, 50, 9]) == (5, 50)
    with pytest.raises(ValueError, match="no ticks"):
        modern_bench.span_of([])


def test_figures_hold_the_median_per_frame() -> None:
    doc = modern_bench.figures({}, {"land": (0, 9)}, {"land": {"defaults": [100.0, 300.0, 200.0]}})
    assert doc["films"]["land"]["ms_per_frame"] == {"defaults": 20.0}
    assert modern_bench.read_figures(json.dumps(doc)) == doc
    with pytest.raises(ValueError, match="version"):
        modern_bench.read_figures('{"version": 0}')


def test_table_has_a_row_per_film_and_a_column_per_variant() -> None:
    text = modern_bench.table(_doc({"defaults": 12.0, "clouds": 15.5}))
    assert "| Film | Span | `defaults` | `clouds` |" in text
    assert "| ctry | `0..=299` | 12.0 | 15.5 |" in text


def test_a_planted_slowdown_past_the_margin_is_a_regression() -> None:
    base = _doc({"defaults": 10.0, "clouds": 12.0})
    slower = _doc({"defaults": 12.5, "clouds": 12.0})
    found = modern_bench.regressions(base, slower, 0.20)
    assert len(found) == 1
    assert found[0].startswith("ctry defaults")


def test_a_change_within_the_margin_passes() -> None:
    base = _doc({"defaults": 10.0})
    assert modern_bench.regressions(base, _doc({"defaults": 11.9}), 0.20) == []
    assert modern_bench.regressions(base, _doc({"defaults": 8.0}), 0.20) == []


def test_a_different_span_is_reported_not_compared() -> None:
    found = modern_bench.regressions(
        _doc({"defaults": 10.0}), _doc({"defaults": 10.0}, (0, 99)), 0.2
    )
    assert found == ["ctry: span [0, 99] differs from the baseline's [0, 299]"]
