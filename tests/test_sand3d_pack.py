"""Tests for ``stunt_reel.sand3d_pack``: the triangle budget and its inputs."""

import csv
from pathlib import Path

from stunt_reel import sand3d_pack

ROOT = Path(__file__).resolve().parents[1]


def test_budget() -> None:
    """Ten times the original, clamped to 200..2,000, halved when heavy, never below the original."""
    budget = sand3d_pack.budget
    assert budget(31, 0) == 310
    assert budget(5, 0) == 200
    assert budget(300, 0) == 2000
    assert budget(2676, 0) == 2676
    assert budget(31, 499) == 310
    assert budget(31, 500) == 155
    assert budget(5, 1400) == 100
    assert budget(1500, 1400) == 1500


def test_budget_inputs_read_from_shapes_csv(tmp_path: Path) -> None:
    """Rows with a triangle count give ``(tris, near)``; a blank row gives none."""
    table = tmp_path / "shapes.csv"
    table.write_text("id,res,tris,near\n0x03A5,GAME,32,1814\n0x0105,GAME,,0\n0x0102,GAME,74,\n")
    assert sand3d_pack.budget_inputs(table) == {0x03A5: (32, 1814), 0x0102: (74, 0)}


def test_committed_shapes_csv_holds_every_input() -> None:
    """Every measured row of ``data/open/shapes.csv`` has a triangle and a placement count."""
    shapes = ROOT / "data/open/shapes.csv"
    inputs = sand3d_pack.budget_inputs(shapes)
    with shapes.open(newline="") as f:
        rows = list(csv.DictReader(f))
    assert {int(r["id"], 16) for r in rows if r["min_x"]} == set(inputs)
    assert all(r["near"] for r in rows)
    assert any(near >= sand3d_pack.HEAVY for _, near in inputs.values())
