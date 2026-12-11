"""The ``sand3d`` shape pack's rules (ADR 0069; ``work/2026-12/2394_shape-packs/plan.md``).

``budget`` is R7's triangle budget for a model standing in for one stock shape; its inputs
are ``data/open/shapes.csv``'s ``tris`` (``stuntreel shape-boxes``) and ``near``
(``mise run island-shapes -- --update-near``) columns, which ``budget_inputs`` reads.
"""

import csv
lazy from pathlib import Path

#: Budget per original triangle.
SCALE = 10
#: Least budget, whatever the original.
FLOOR = 200
#: Most budget, unless the original holds more.
CEILING = 2000
#: Near island placements from which a shape's budget halves (Q-C).
HEAVY = 500


def budget(tris: int, near: int) -> int:
    """Most triangles a model of a shape with `tris` triangles and `near` placements may hold.

    ``clamp(10 x tris, 200, 2000)``, halved from ``HEAVY`` placements; never below `tris`.
    A shape of lines and dots alone (`tris` 0) gets the floor, halved when heavy.
    """
    full = min(max(SCALE * tris, FLOOR), CEILING)
    if near >= HEAVY:
        full //= 2
    return max(full, tris)


def budget_inputs(shapes_csv: Path) -> dict[int, tuple[int, int]]:
    """``(tris, near)`` by shape id from `shapes_csv`, for every row with a ``tris`` count."""
    with shapes_csv.open(newline="") as f:
        return {
            int(row["id"], 16): (int(row["tris"]), int(row["near"] or 0))
            for row in csv.DictReader(f)
            if row["tris"]
        }
