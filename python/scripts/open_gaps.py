"""Rank the stock shapes still without an open model by how much screen they fill (#2252).

Joins the shape catalogs (``mise run shape-catalog``: ``shapes.json`` for the VAULT films, and one
``films/<slug>/shapes.json`` per extra film) with the open-model coverage (``data/open``) and the
island and film census CSVs (``work/2026-12/1928_playone-island-models``). Each shape that is
still a ``box`` or has no open row (``none``, a wireframe in the game) is ranked by its body
pixel-ticks over the catalogued films, then by census films, then by near placements, then id.
Each film counts once per role, by content hash, so a kit copy of a retail film adds nothing.

Writes ``gaps.csv`` and ``gaps.md`` to ``<data root>/catalog/open-gaps/`` and prints the top rows.
The output holds ids and figures only: the catalog's game names stay in the data root.

Usage: ``mise run open-gaps -- [--catalog DIR] [--out DIR] [--top N] [--data-root DIR]``
"""

from __future__ import annotations

import argparse
import csv
import json
import sys
from dataclasses import dataclass, field
from pathlib import Path
from typing import Any
lazy from collections.abc import Iterable

from stunt_reel import dataroot, open_coverage, open_props

ROOT = dataroot.REPO_ROOT
OPEN = ROOT / "data/open"
WORK = ROOT / "work/2026-12/1928_playone-island-models"
CATALOG = Path("catalog/shapes")
OUT = Path("catalog/open-gaps")
COLUMNS = (
    "shape",
    "status",
    "pixel_ticks",
    "ticks_visible",
    "peak_pixels",
    "catalog_films",
    "census_films",
    "near",
    "group",
)
GAP_STATUSES = (open_coverage.BOX, "none")
#: Shapes the game draws on the sprite path, not as props: the GAME file's actor cels (PR 1941)
#: and the Smoke sprite 0x3A80 (#2252 audit). They are never open-model gaps.
SPRITE_FILE = "GAME"
SPRITE_IDS = frozenset({0x3A80})


@dataclass
class Figures:
    """One shape's screen figures over the films counted once each."""

    pixel_ticks: int = 0
    ticks_visible: int = 0
    peak_pixels: int = 0
    films: set[str] = field(default_factory=set)
    file: str = ""


def _int(value: Any) -> int:
    """``value`` as an int, ``0`` when absent or empty."""
    return int(value) if value not in (None, "") else 0


def _shape_id(text: str) -> int:
    """A ``0xNNNN`` (or decimal) shape id as an int."""
    return int(text, 0)


def load_catalogs(paths: Iterable[Path]) -> dict[int, Figures]:
    """The figures of every shape over the catalogs at ``paths``, each film once per role."""
    figures: dict[int, Figures] = {}
    seen: dict[int, set[tuple[str, str]]] = {}
    for path in paths:
        data = json.loads(path.read_text(encoding="utf-8"))
        sha_of = {entry["name"]: entry["sha256"] for entry in data.get("films", [])}
        for row in data.get("shapes", []):
            shape = _shape_id(row["id"])
            entry = figures.setdefault(shape, Figures())
            entry.file = row.get("file", "") or entry.file
            keys = seen.setdefault(shape, set())
            for film in row.get("films", []):
                sha = sha_of.get(film["film"], film["film"])
                key = (sha, str(film.get("role", "")))
                if key in keys:
                    continue
                keys.add(key)
                entry.pixel_ticks += _int(film.get("pixel_ticks"))
                entry.ticks_visible += _int(film.get("ticks_visible"))
                entry.peak_pixels = max(entry.peak_pixels, _int(film.get("peak_pixels")))
                if _int(film.get("pixel_ticks")) or _int(film.get("ticks_visible")):
                    entry.films.add(sha)
    return figures


def read_census(path: Path) -> dict[int, dict[str, str]]:
    """A census CSV's rows by shape id, or an empty mapping when the file is missing."""
    if not path.exists():
        return {}
    with path.open(newline="", encoding="utf-8") as f:
        return {_shape_id(r["shape"]): r for r in csv.DictReader(f)}


def gap_rows(
    figures: dict[int, Figures],
    status: dict[int, str],
    film_census: dict[int, dict[str, str]],
    island: dict[int, dict[str, str]],
    groups: dict[int, str],
) -> list[dict[str, str]]:
    """The gap rows, ranked: boxes and wireframes that some film or placement uses."""
    universe = set(figures) | set(film_census) | set(island)
    rows: list[dict[str, Any]] = []
    for shape in universe:
        state = status.get(shape, "none")
        fig = figures.get(shape, Figures())
        if state not in GAP_STATUSES or fig.file == SPRITE_FILE or shape in SPRITE_IDS:
            continue
        census_films = _int((film_census.get(shape) or {}).get("films"))
        near = _int((island.get(shape) or {}).get("near"))
        if not (fig.pixel_ticks or census_films or near):
            continue
        rows.append(
            {
                "shape": f"0x{shape:04X}",
                "status": state,
                "pixel_ticks": fig.pixel_ticks,
                "ticks_visible": fig.ticks_visible,
                "peak_pixels": fig.peak_pixels,
                "catalog_films": len(fig.films),
                "census_films": census_films,
                "near": near,
                "group": groups.get(shape, ""),
                "_id": shape,
            }
        )
    rows.sort(key=lambda r: (-r["pixel_ticks"], -r["census_films"], -r["near"], r["_id"]))
    return [{k: str(v) for k, v in r.items() if k != "_id"} for r in rows]


def prop_groups(open_dir: Path) -> dict[int, str]:
    """The group file each box-drawn prop id belongs in, for the ``group`` column."""
    shapes = open_props.read_shapes(open_dir)
    groups: dict[int, str] = {}
    for _, row in open_props.read_rows(open_dir):
        prop_id = int(row["id"])
        groups[prop_id] = open_props.group_of(row, shapes.get(prop_id))
    return groups


def write(rows: list[dict[str, str]], out: Path, top: int) -> None:
    """Write ``gaps.csv`` and ``gaps.md`` into ``out``."""
    out.mkdir(parents=True, exist_ok=True)
    with (out / "gaps.csv").open("w", newline="", encoding="utf-8") as f:
        writer = csv.DictWriter(f, fieldnames=COLUMNS)
        writer.writeheader()
        writer.writerows(rows)
    lines = [
        "# Open-model gaps ranked by screen coverage",
        "",
        "Body pixel-ticks over the catalogued films (each film once per role), then census films,",
        "then near placements. `box` draws a 1 m box; `none` has no open row (a wireframe).",
        "",
        "| " + " | ".join(COLUMNS) + " |",
        "|" + "---|" * len(COLUMNS),
    ]
    lines.extend("| " + " | ".join(row[c] for c in COLUMNS) + " |" for row in rows[:top])
    (out / "gaps.md").write_text("\n".join(lines) + "\n", encoding="utf-8")


def main(argv: list[str] | None = None) -> int:
    """Write the gap ranking and print its top rows; 0 on success, 2 without a catalog."""
    parser = argparse.ArgumentParser(
        description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter
    )
    parser.add_argument(
        "--catalog", type=Path, help="catalog directory (default <data root>/catalog/shapes)"
    )
    parser.add_argument(
        "--out", type=Path, help="output directory (default <data root>/catalog/open-gaps)"
    )
    parser.add_argument("--top", type=int, default=20, help="rows to print and to put in gaps.md")
    parser.add_argument("--data-root", type=Path, help="data root (default the configured one)")
    args = parser.parse_args(argv)
    root = dataroot.data_root_flag(args.data_root)
    catalog = args.catalog or root / CATALOG
    out = args.out or root / OUT
    paths = sorted(
        p for p in [catalog / "shapes.json", *catalog.glob("films/*/shapes.json")] if p.exists()
    )
    if not paths:
        sys.stderr.write(f"open-gaps: no shapes.json under {catalog}; run mise run shape-catalog\n")
        return 2
    figures = load_catalogs(paths)
    status = open_coverage.read_coverage(OPEN)
    rows = gap_rows(
        figures,
        status,
        read_census(WORK / "film-shapes.csv"),
        read_census(WORK / "island-shapes.csv"),
        prop_groups(OPEN),
    )
    write(rows, out, args.top)
    print(f"open-gaps: {len(rows)} gaps over {len(paths)} catalogs -> {out}")
    for row in rows[: args.top]:
        print(f"{row['shape']} {row['status']} {row['pixel_ticks']} {row['census_films']}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
