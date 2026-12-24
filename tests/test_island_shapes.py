"""Tests for ``island_shapes.py``: the placement census and its join."""

from __future__ import annotations

from collections import Counter

import island_shapes

from stunt_reel.scene_tree import Placement


def test_census_counts_near_and_far_by_cell() -> None:
    """Near and far placements count apart, and a cell is ``CELL`` tree units wide."""
    cell = island_shapes.CELL
    placed = [
        Placement(0x0391, 0, 0, 0, stand_in=False),
        Placement(0x0391, cell - 1, 0, -1, stand_in=False),
        Placement(0x0391, cell, 5, 0, stand_in=True),
        Placement(0x0402, 0, 0, 0, stand_in=True),
    ]
    stats = island_shapes.census(placed)
    cells, near, far = stats[0x0391]
    assert (near, far) == (2, 1)
    assert cells == Counter({(0, 0): 1, (0, -1): 1, (1, 0): 1})
    assert stats[0x0402][1:] == (0, 1)


def test_where_lists_the_busiest_cells_then_the_rest() -> None:
    """The text names the top cells by count and how many it left out."""
    cells = Counter({(i, 0): 10 - i for i in range(8)})
    text = island_shapes.where(cells)
    assert text.startswith("0:0=10;1:0=9;")
    assert text.endswith(";+2")
    assert island_shapes.where(Counter({(-1, 2): 3})) == "-1:2=3"


def test_rows_join_placed_film_and_unused_ids() -> None:
    """An id placed, one a film creates and one neither each get a row, placed first."""
    stats = island_shapes.census([Placement(0x0391, 0, 0, 0, stand_in=False)])
    films = {0x3A26: {"res": "PRODTOOL", "films": "5", "films_in_scope": "4", "creates": "9"}}
    shapes = {0x4006: {"res": "STRUCTUR", "family": "gray"}}
    table = island_shapes.rows(stats, films, shapes, {0x3A26})
    assert [r["shape"] for r in table] == ["0x0391", "0x3A26", "0x4006"]
    assert (table[1]["row"], table[1]["films"]) == ("yes", "5")
    assert (table[2]["near"], table[2]["films"], table[2]["row"]) == (0, "0", "")


def test_with_near_sets_only_the_near_column() -> None:
    """Each row's near count is written, 0 for an id not placed; other bytes stay."""
    text = "id,res,tris,near\n0x0391,GAME,12,\n0x4006,STRUCTUR,,7\n"
    assert island_shapes.with_near(text, {0x0391: 640}) == (
        "id,res,tris,near\n0x0391,GAME,12,640\n0x4006,STRUCTUR,,0\n"
    )
