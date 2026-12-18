"""Open-model coverage: which stock ids draw a model, a box, or nothing (#2252)."""

from __future__ import annotations

import importlib.util
from pathlib import Path
from typing import Any

from stunt_reel import open_coverage

REPO = Path(__file__).resolve().parent.parent
OPEN = REPO / "data" / "open"


def _prop(prop_id: int, **extra: Any) -> dict[str, Any]:
    return {"id": prop_id, "class": "other", **extra}


def test_generator_and_plane_rows_are_models() -> None:
    status = open_coverage.coverage_from(
        [_prop(1, generator="hill:peak"), _prop(2, plane="plane:x"), _prop(3)], [], []
    )
    assert status == {1: "model", 2: "model", 3: "box"}


def test_id_and_class_rows_map_their_props() -> None:
    props = [
        _prop(4, **{"class": "rock"}),
        _prop(5, **{"class": "rock"}),
        _prop(6, **{"class": "tree"}),
    ]
    assets: list[dict[str, Any]] = [
        {"class": "rock", "models": ["a.glb"]},
        {"ids": [6], "models": ["b.glb"]},
    ]
    assert open_coverage.coverage_from(props, assets, []) == {4: "model", 5: "model", 6: "model"}


def test_skip_overrides_and_absent_ids_stay_out() -> None:
    assert open_coverage.coverage_from([_prop(7)], [], [7, 8]) == {7: "skip", 8: "skip"}


def test_a_dress_row_does_not_map_its_id() -> None:
    assets: list[dict[str, Any]] = [
        {"id": 1, "dress": True, "models": ["a.glb"]},
        {"id": 2, "class": "rock", "dress": True, "models": ["b.glb"]},
    ]
    assert open_coverage.coverage_from([_prop(1), _prop(2)], assets, []) == {1: "box", 2: "box"}


def test_a_pack_recipe_row_maps_its_id(tmp_path: Path) -> None:
    (tmp_path / "packs").mkdir()
    (tmp_path / "props.toml").write_text('[[prop]]\nid = 9\nclass = "other"\n', encoding="utf-8")
    (tmp_path / "packs" / "stunt-gen").mkdir()
    (tmp_path / "packs" / "stunt-gen" / "pack.toml").write_text(
        "[pack]\nkeep_orientation = true\n", encoding="utf-8"
    )
    (tmp_path / "packs" / "stunt-gen" / "tree.toml").write_text(
        '[[recipe]]\nid = 9\nrecipe = "tree"\nparams = { species = "round" }\n',
        encoding="utf-8",
    )
    assert open_coverage.read_coverage(tmp_path) == {9: "model"}


def test_real_open_data_matches_prop_sheet() -> None:
    spec = importlib.util.spec_from_file_location(
        "prop_sheet", REPO / "python/scripts/prop_sheet.py"
    )
    assert spec is not None
    assert spec.loader is not None
    prop_sheet = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(prop_sheet)
    cells = prop_sheet.mapped_cells(
        prop_sheet.read_packs(OPEN / "packs", prop_sheet.DEFAULT_PACKS),
        prop_sheet.read_props(OPEN),
    )
    expected = {c.prop_id: ("box" if c.source == "box" else "model") for c in cells}
    status = open_coverage.read_coverage(OPEN)
    for prop_id, state in expected.items():
        assert status[prop_id] == state, f"0x{prop_id:04X}"
