"""``data/open/shapes.csv`` agrees with the hand-made ``props/`` boxes it measures."""

import csv
from pathlib import Path

from stunt_reel import open_props

ROOT = Path(__file__).resolve().parents[1]
OPEN = ROOT / "data" / "open"
AXES = ("x", "y", "z")
# props/ boxes were rounded outward by hand, up to 0.2 m.
SLACK = 0.21
# Hand boxes kept after shapes.csv gained their measured rows (#2837), until #2523 replaces the rows;
# 0x0353, the far pines, light towers, chimney, pillar, bent, portal, rock, transformer, tower card,
# hill, bridge, ramp, goat, cable and pylon stand-ins, drawn in their near version's box (#2358, #2948,
# #3070, #3109, #3120), the far pole rows in a pole-wide box (#3133); 0x0578 and 0x4050, an oil rig
# whose derrick and crane reach past the game's box, with its far version 0x0579 (#2338); and the red
# bridge's far cable spans and towers, drawn in their near version's box, its near cable spans, their boxes
# turned about x, and its decks, widened under the cables (#3027); the far slip roads and the far
# airfield, drawn in their near versions' boxes or laid flat on the ground (#3198).
HAND_BOXES = {
    0x0456,
    0x045E,
    0x0739,
    0x073D,
    0x0741,
    *range(0x0272, 0x0282),
    *range(0x02B4, 0x02B8),
    *range(0x02BB, 0x02C7),
    *range(0x02E8, 0x02F8),
    *range(0x0292, 0x0297),
    *range(0x0303, 0x0307),
    0x03CF,
    0x03D8,
    0x03D9,
    0x0215,
    0x023A,
    0x0241,
    0x0247,
    0x0311,
    0x0317,
    0x0353,
    0x03A3,
    0x03A4,
    0x03A7,
    0x03A8,
    0x03AB,
    0x03AC,
    0x03AF,
    0x03B0,
    0x03B3,
    0x03B4,
    0x03DF,
    0x03F2,  # a far hedge given its near version's thickness (#3136)
    0x040C,
    0x040D,
    0x0451,
    0x0453,
    0x0578,
    0x0579,
    0x0590,
    0x0591,
    0x05A9,
    0x05B0,
    0x05B1,
    0x05B2,
    0x05BC,
    0x05DA,
    0x05E1,
    0x0611,
    0x0614,
    0x0617,
    0x061A,
    0x061D,
    0x0620,
    0x0622,
    0x0625,
    0x0628,
    0x062B,
    0x062E,
    0x0631,
    0x0634,
    0x0637,
    0x063A,
    0x0651,
    0x0653,
    0x0655,
    0x0656,
    0x0660,
    0x0662,
    0x4050,
    0x411E,
    0x411F,
    0x416A,
    0x416D,
}


def _shapes() -> dict[int, dict[str, str]]:
    with (OPEN / "shapes.csv").open(newline="") as f:
        return {int(row["id"], 16): row for row in csv.DictReader(f)}


def test_ids_are_unique_and_boxes_ordered() -> None:
    with (OPEN / "shapes.csv").open(newline="") as f:
        rows = list(csv.DictReader(f))
    assert len({r["id"] for r in rows}) == len(rows)
    for r in rows:
        if r["min_x"]:
            for a in AXES:
                assert float(r[f"min_{a}"]) <= float(r[f"max_{a}"]), r["id"]


def test_each_props_row_holds_its_measured_extent_plus_lift() -> None:
    shapes = _shapes()
    props = [row for _, row in open_props.read_rows(OPEN)]
    checked = 0
    for prop in props:
        row = shapes.get(prop["id"])
        if row is None or not row["min_x"] or "min" not in prop or prop["id"] in HAND_BOXES:
            continue
        checked += 1
        lift = float(row["lift"])
        for i, a in enumerate(AXES):
            lo = float(row[f"min_{a}"]) + (lift if a == "y" else 0.0)
            hi = float(row[f"max_{a}"]) + (lift if a == "y" else 0.0)
            ident = (hex(prop["id"]), a)
            assert prop["min"][i] <= lo + SLACK, ident
            assert lo - SLACK <= prop["min"][i], ident
            assert prop["max"][i] >= hi - SLACK, ident
            assert hi + SLACK >= prop["max"][i], ident
    assert checked >= 90


def test_committed_shapes_csv_holds_every_budget_input() -> None:
    """Every measured row of ``data/open/shapes.csv`` has a triangle and a placement count."""
    with (OPEN / "shapes.csv").open(newline="") as f:
        rows = list(csv.DictReader(f))
    assert {r["id"] for r in rows if r["min_x"]} == {r["id"] for r in rows if r["tris"]}
    assert all(r["near"] for r in rows)
    # some shape is placed often enough for the budget's placement share to bite
    assert any(int(r["near"]) > 50 for r in rows)
