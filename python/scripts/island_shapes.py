"""Census of every shape id the island's scene tree places, joined with the film-shapes census.

Walks ``SCENERY.scn`` (FreeFlight's ``SIDATA``, the same tree as ``PLAYONE.EXE``'s) with
``scene_tree.placements`` and writes one row per shape id the tree places, a film creates or ``shapes.csv`` lists:
near and far placement counts, the ``CELL``-unit grid cells it sits in, its ``shapes.csv``
family and category, whether ``data/open/props/*.toml`` or ``prop_assets.toml`` has a row for it,
and the film counts from the ``film-shapes`` census. Ids and counts only (``NOTICE.md``).
With ``--update-near`` it also rewrites ``shapes.csv``'s ``near`` column, the triangle budget's
placement count (``sand3d_pack.budget``), and leaves its other bytes as they were.
Evidence: ``work/2026-12/1928_playone-island-models/island-census.md``.

Usage: mise run shape:tables -- island [--scn SCENERY.scn] [--out island-shapes.csv] [--update-near]
"""

from __future__ import annotations

import argparse
import csv
import re
import sys
from collections import Counter, defaultdict
from pathlib import Path
lazy from collections.abc import Iterable

from stunt_reel import dataroot, scene_tree
from stunt_reel.open_packs import pack_files, pack_names

ROOT = Path(__file__).resolve().parents[2]
SHAPES = ROOT / "data/open/shapes.csv"
WORK = ROOT / "work/2026-12/1928_playone-island-models"
#: FreeFlight's ``SIDATA`` under the corpus.
SIDATA = Path("siarchive/Developer/FreeFlight/SIDATA")
#: Side of a grid cell in tree units (the tree spans about -7,700 to 8,000 on x and -7,900 to 8,400 on z).
CELL = 2048
#: Cells listed per id before the list is cut short.
CELLS_SHOWN = 6
COLUMNS = (
    "shape", "res", "family", "category", "near", "far", "cells", "where",
    "row", "films", "films_in_scope", "creates",
)  # fmt: skip


def census(
    placed: Iterable[scene_tree.Placement],
) -> dict[int, tuple[Counter[tuple[int, int]], int, int]]:
    """Per shape id: its cell counts, near placements and far (``SP_1NODE``) placements."""
    cells: dict[int, Counter[tuple[int, int]]] = defaultdict(Counter)
    near: Counter[int] = Counter()
    far: Counter[int] = Counter()
    for p in placed:
        if not p.obj:  # an empty SP_LEAF, not a shape
            continue
        cells[p.obj][(p.x // CELL, p.z // CELL)] += 1
        (far if p.stand_in else near)[p.obj] += 1
    return {obj: (cells[obj], near[obj], far[obj]) for obj in cells}


def where(cells: Counter[tuple[int, int]]) -> str:
    """The busiest cells as ``cx:cz=n`` joined by ``;``, then ``+k`` for the rest."""
    top = cells.most_common(CELLS_SHOWN)
    text = ";".join(f"{x}:{z}={n}" for (x, z), n in top)
    rest = len(cells) - len(top)
    return f"{text};+{rest}" if rest > 0 else text


def row_ids(root: Path) -> set[int]:
    """Every id with a ``[[prop]]`` or ``[[asset]]`` row, pack tables included, under ``data/open/``."""
    ids: set[int] = set()
    files = [
        *sorted((root / "data/open/props").glob("*.toml")),
        root / "data/open/prop_assets.toml",
        *[
            path
            for name in pack_names(root / "data/open/packs")
            for path in pack_files(root / "data/open/packs", name)
        ],
    ]
    for path in files:
        text = path.read_text()
        for m in re.finditer(r"^id\s*=\s*(0x[0-9A-Fa-f]+|\d+)", text, re.MULTILINE):
            ids.add(int(m.group(1), 0))
        for m in re.finditer(r"^ids\s*=\s*\[([^\]]*)\]", text, re.MULTILINE):
            ids.update(
                int(token, 0) for token in (t.strip() for t in m.group(1).split(",")) if token
            )
    return ids


def read_csv(path: Path) -> dict[int, dict[str, str]]:
    """Rows of a CSV keyed by the integer in its ``shape`` or ``id`` column."""
    with path.open(newline="") as f:
        return {int(r.get("shape") or r["id"], 0): r for r in csv.DictReader(f)}


def rows(
    stats: dict[int, tuple[Counter[tuple[int, int]], int, int]],
    films: dict[int, dict[str, str]],
    shapes: dict[int, dict[str, str]],
    with_rows: set[int],
) -> list[dict[str, object]]:
    """The joined table: every id placed, film-created or in `shapes.csv`, most placed first."""
    out: list[dict[str, object]] = []
    for obj in sorted(set(stats) | set(films) | set(shapes)):
        cells, near, far = stats.get(obj, (Counter(), 0, 0))
        film = films.get(obj, {})
        info = shapes.get(obj, {})
        out.append(
            {
                "shape": f"0x{obj:04X}",
                "res": info.get("res") or film.get("res", ""),
                "family": info.get("family", ""),
                "category": info.get("category", ""),
                "near": near,
                "far": far,
                "cells": len(cells),
                "where": where(cells),
                "row": "yes" if obj in with_rows else "",
                "films": film.get("films", "0"),
                "films_in_scope": film.get("films_in_scope", "0"),
                "creates": film.get("creates", "0"),
            }
        )
    out.sort(
        key=lambda r: (
            -int(str(r["near"])),
            -int(str(r["far"])),
            -int(str(r["films"])),
            str(r["shape"]),
        )
    )
    return out


def with_near(text: str, near: dict[int, int]) -> str:
    """``shapes.csv`` text with each row's ``near`` column set from `near` (0 when absent).

    Only that column changes; the column must be the last.
    """
    lines = text.splitlines(keepends=True)
    header = lines[0].rstrip("\r\n").split(",")
    if header[-1] != "near":
        raise ValueError("shapes.csv: near is not the last column")
    out = [lines[0]]
    for line in lines[1:]:
        body = line.rstrip("\r\n")
        if not body:
            out.append(line)
            continue
        fields = body.split(",")
        if len(fields) != len(header):
            raise ValueError(
                f"shapes.csv: {fields[0]} has {len(fields)} columns, not {len(header)}"
            )
        fields[-1] = str(near.get(int(fields[0], 0), 0))
        out.append(",".join(fields) + line[len(body) :])
    return "".join(out)


def parse_args(argv: list[str] | None = None, prog: str | None = None) -> argparse.Namespace:
    """Parse command-line arguments."""
    parser = argparse.ArgumentParser(prog=prog, description=__doc__.splitlines()[0])
    parser.add_argument("--scn", type=dataroot.data_path_arg, default=None, help="SCENERY.scn")
    parser.add_argument("--out", type=Path, default=WORK / "island-shapes.csv")
    parser.add_argument("--films", type=Path, default=WORK / "film-shapes.csv")
    parser.add_argument(
        "--update-near", action="store_true", help="also rewrite shapes.csv's near column"
    )
    return parser.parse_args(argv)


def main(argv: list[str] | None = None, prog: str | None = None) -> int:
    """Write the CSV and print the headline counts; 0 on success."""
    args = parse_args(argv, prog)
    scn_path = args.scn or dataroot.corpus_root() / SIDATA / "SCENERY.scn"
    data = dataroot.read_data_file_or_report("island_shapes", scn_path)
    if data is None:
        return 2
    try:
        segment = scene_tree.scn_segment(data)
        placed = scene_tree.placements(segment, link_bias=scene_tree.SCN_LINK_BIAS)
    except ValueError as exc:
        print(f"[island-shapes] {exc}", file=sys.stderr)
        return 1
    stats = census(placed)
    table = rows(stats, read_csv(args.films), read_csv(SHAPES), row_ids(ROOT))
    with args.out.open("w", newline="") as f:
        writer = csv.DictWriter(f, COLUMNS, lineterminator="\n")
        writer.writeheader()
        writer.writerows(table)
    if args.update_near:
        near = {obj: n for obj, (_, n, _) in stats.items()}
        SHAPES.write_text(with_near(SHAPES.read_text(), near))
        print(f"near counts -> {SHAPES}")
    near_ids = sum(1 for _, n, _ in stats.values() if n)
    print(
        f"{len(placed)} placements, {len(stats)} ids ({near_ids} near), "
        f"{len(table)} rows -> {args.out}"
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
