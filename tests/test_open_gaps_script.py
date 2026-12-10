"""The open-gaps ranking: which shapes it keeps, their order, and that names never reach output (#2252)."""

from __future__ import annotations

import importlib.util
import json
from pathlib import Path
from typing import Any

lazy import pytest

SCRIPTS = Path(__file__).resolve().parent.parent / "python" / "scripts"


def _load() -> Any:
    spec = importlib.util.spec_from_file_location("open_gaps", SCRIPTS / "open_gaps.py")
    assert spec is not None
    assert spec.loader is not None
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


open_gaps = _load()


def _catalog(path: Path, films: list[dict[str, str]], shapes: list[dict[str, Any]]) -> Path:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps({"films": films, "shapes": shapes}), encoding="utf-8")
    return path


def _shape(shape_id: str, name: str, *films: dict[str, Any]) -> dict[str, Any]:
    return {"id": shape_id, "name": name, "films": list(films)}


def _film(
    name: str, role: str, pixel_ticks: int, visible: int = 1, peak: int = 1
) -> dict[str, Any]:
    return {
        "film": name,
        "role": role,
        "pixel_ticks": pixel_ticks,
        "ticks_visible": visible,
        "peak_pixels": peak,
    }


def test_ranking_drops_models_and_orders_gaps(tmp_path: Path) -> None:
    films = [{"name": "A.FLM", "sha256": "aa"}, {"name": "B.FLM", "sha256": "bb"}]
    one = _catalog(
        tmp_path / "shapes.json",
        films,
        [
            _shape("0x0010", "SECRETNAME", _film("A.FLM", "scenery", 100)),
            _shape("0x0011", "SECRETNAME", _film("A.FLM", "scenery", 500)),
            _shape("0x0012", "SECRETNAME", _film("B.FLM", "scenery", 500)),
            _shape("0x0013", "SECRETNAME", _film("B.FLM", "scenery", 900)),
        ],
    )
    # The same film twice (kit copy, same sha) counts once.
    two = _catalog(
        tmp_path / "films" / "kit" / "shapes.json",
        [{"name": "CTRY.FLM", "sha256": "aa"}],
        [_shape("0x0010", "SECRETNAME", _film("CTRY.FLM", "scenery", 100))],
    )
    figures = open_gaps.load_catalogs([one, two])
    assert figures[0x10].pixel_ticks == 100
    status = {0x10: "box", 0x11: "model", 0x12: "none", 0x13: "box"}
    rows = open_gaps.gap_rows(figures, status, {}, {}, {0x13: "structures"})
    assert [r["shape"] for r in rows] == ["0x0013", "0x0012", "0x0010"]
    assert rows[0]["group"] == "structures"


def test_sprite_path_shapes_are_not_gaps(tmp_path: Path) -> None:
    catalog = _catalog(
        tmp_path / "shapes.json",
        [{"name": "A.FLM", "sha256": "aa"}],
        [{"id": "0x0106", "file": "GAME", "films": [_film("A.FLM", "actor", 900)]}],
    )
    rows = open_gaps.gap_rows(open_gaps.load_catalogs([catalog]), {}, {}, {}, {})
    assert rows == []


def test_census_only_shapes_join_and_output_has_no_names(tmp_path: Path) -> None:
    catalog = _catalog(tmp_path / "shapes.json", [], [_shape("0x0020", "SECRETNAME")])
    figures = open_gaps.load_catalogs([catalog])
    rows = open_gaps.gap_rows(figures, {}, {0x21: {"films": "3"}}, {0x21: {"near": "5"}}, {})
    assert [r["shape"] for r in rows] == ["0x0021"]
    out = tmp_path / "out"
    open_gaps.write(rows, out, 20)
    text = (out / "gaps.csv").read_text() + (out / "gaps.md").read_text()
    assert "SECRETNAME" not in text


def test_main_refuses_without_a_catalog(tmp_path: Path, capsys: pytest.CaptureFixture[str]) -> None:
    assert open_gaps.main(["--catalog", str(tmp_path / "missing"), "--out", str(tmp_path)]) == 2
    assert "shape-catalog" in capsys.readouterr().err
