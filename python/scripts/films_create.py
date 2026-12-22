"""Rewrite ``data/open/shapes.csv``'s ``films_create`` column from the film catalogue.

``films_create`` is how many distinct films of ``data/films/catalogue.csv`` create the shape id,
custom overrides of it included. Ids and counts only (``NOTICE.md``).

Exit status: 0 written or already current, 1 ``--check`` found a difference, 2 the catalogue or
``shapes.csv`` cannot be read.

Usage: ``mise run shape:tables -- created [--check]``
"""

from __future__ import annotations

import argparse
import csv
import io
import sys
from collections import Counter
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
CATALOGUE = ROOT / "data/films/catalogue.csv"
SHAPES = ROOT / "data/open/shapes.csv"
COLUMN = "films_create"


def counts(catalogue_text: str) -> dict[int, int]:
    """How many of the catalogue's films list each id in ``shapes``, once per film.

    Raises ValueError without a ``shapes`` column or on an id that is not a number.
    """
    reader = csv.DictReader(io.StringIO(catalogue_text))
    if "shapes" not in (reader.fieldnames or []):
        raise ValueError("catalogue: no shapes column")
    total: Counter[int] = Counter()
    for row in reader:
        total.update({int(token, 0) for token in (row["shapes"] or "").split()})
    return dict(total)


def with_films_create(text: str, films: dict[int, int]) -> str:
    """``shapes.csv`` text with ``films_create`` set from `films` (0 when absent).

    The column is inserted before ``tris`` when absent; only its fields change.
    Raises ValueError on a missing column or a row with the wrong field count.
    """
    lines = text.splitlines(keepends=True)
    header = lines[0].rstrip("\r\n").split(",") if lines else []
    present = COLUMN in header
    if not present and "tris" not in header:
        raise ValueError("shapes.csv: no tris column")
    at = header.index(COLUMN if present else "tris")
    out = []
    for n, line in enumerate(lines):
        body = line.rstrip("\r\n")
        if not body:
            out.append(line)
            continue
        fields = body.split(",")
        if len(fields) != len(header):
            raise ValueError(
                f"shapes.csv: {fields[0]} has {len(fields)} columns, not {len(header)}"
            )
        value = COLUMN if n == 0 else str(films.get(int(fields[0], 0), 0))
        fields[at : at + present] = [value]
        out.append(",".join(fields) + line[len(body) :])
    return "".join(out)


def parse_args(argv: list[str] | None = None, prog: str | None = None) -> argparse.Namespace:
    """Parse command-line arguments."""
    parser = argparse.ArgumentParser(prog=prog, description=__doc__.splitlines()[0])
    parser.add_argument("--check", action="store_true", help="write nothing; fail if stale")
    return parser.parse_args(argv)


def main(argv: list[str] | None = None, prog: str | None = None) -> int:
    """Command-line entry point; returns the exit code."""
    args = parse_args(argv, prog)
    try:
        films = counts(CATALOGUE.read_text(encoding="utf-8"))
        text = SHAPES.read_bytes().decode()
        new = with_films_create(text, films)
    except (OSError, ValueError) as err:
        # Never a column of zeros for a catalogue that could not be read.
        print(f"[films-create] warning: {err}; shapes.csv left alone", file=sys.stderr)
        return 2
    if new == text:
        print(f"[films-create] {SHAPES.name} is current")
        return 0
    if args.check:
        print(
            f"[films-create] {SHAPES.name} is stale: run mise run shape:tables -- created",
            file=sys.stderr,
        )
        return 1
    SHAPES.write_bytes(new.encode())
    print(f"[films-create] wrote {SHAPES}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
