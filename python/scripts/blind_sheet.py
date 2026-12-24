"""Blind open-model sheets for a fresh grader, and the join of its grades back to prop ids.

Usage::

    uv run python python/scripts/blind_sheet.py draw [--sidata DIR] --group vehicles-air --rows 10
    uv run python python/scripts/blind_sheet.py join build/scratch/blind/key.csv grades.csv

``draw`` renders the selected props as ``prop_sheet`` does, then shuffles their rows and labels
each only ``row 01``, ``row 02``, ... so a grader judges the pictures without knowing the model.
It writes ``key.csv`` beside the sheets, mapping each row back to its prop id, group, family,
source and model, and an id-labelled copy of each sheet under ``labelled/`` for people, which
a grader must never get. ``join`` takes a grader's ``row,verdict,game,ours`` CSV, whose verdicts are
:data:`VERDICTS`, and returns the counts and a Markdown table keyed by prop id.
"""

from __future__ import annotations

import argparse
import csv
import importlib
import random
import shutil
import sys
from pathlib import Path
from typing import Any, Protocol

from PIL import Image

from stunt_reel import cli_args
from stunt_reel.dataroot import REPO_ROOT

#: The sibling script whose drawing and rendering this one reuses.
# Loaded dynamically because ``python/scripts`` scripts may not import one another (ADR 0061).
prop_sheet: Any = importlib.import_module("prop_sheet")


class Cell(Protocol):
    """The prop identity and model one blind row's key records."""

    @property
    def prop_id(self) -> int:
        """The prop's 16-bit id."""
        ...

    @property
    def family(self) -> str:
        """The prop's class."""
        ...

    @property
    def source(self) -> str:
        """Where the model came from."""
        ...

    @property
    def model(self) -> str:
        """The model path or generated shape name."""
        ...

    @property
    def hex_id(self) -> str:
        """The prop id as the open-model tables spell it."""
        ...


class RenderedCell(Protocol):
    """One cell's two render paths, either absent when not drawn."""

    @property
    def cell(self) -> Cell:
        """The row's cell."""
        ...

    @property
    def standin(self) -> Path | None:
        """The stand-in render, when drawn."""
        ...

    @property
    def original(self) -> Path | None:
        """The original-shape render, when drawn."""
        ...


#: The default blind sheet folder, under the checkout's scratch space.
BLIND_DIR = Path("build") / "scratch" / "blind"
#: The subfolder of the labelled copies (row number and prop id) posted for people.
LABELLED = "labelled"
#: The rows drawn on one sheet unless ``--rows`` says otherwise.
DEFAULT_ROWS = 10
#: The default edge of one square view tile, in pixels; ten rows fit at this size.
DEFAULT_TILE = 160
#: The height of the strip under each ``shape-views`` tile naming the shape id and view
#: (``LABEL_STRIP`` in ``crates/stunt-cli/src/shape_views/mod.rs``), cropped off before drawing.
CAPTION_STRIP = 14
#: The verdicts a grade may carry.
VERDICTS = ("ok", "wrong-look", "wrong-kind", "too-close", "same-lettering", "unsure")
#: The key's CSV columns, in order.
KEY_COLUMNS = ("row", "sheet", "id", "group", "family", "source", "model")
#: The grade's CSV columns, in order.
GRADE_COLUMNS = ("row", "verdict", "game", "ours")


def shuffle_cells(cells: list[Cell], seed: int) -> list[Cell]:
    """A shuffled copy of ``cells``, the order drawn from ``seed``."""
    shuffled = list(cells)
    random.Random(seed).shuffle(shuffled)  # noqa: S311 - reproducible shuffle, not security
    return shuffled


def row_label(row: int, width: int) -> str:
    """The label of ``row``, zero-padded to ``width`` digits."""
    return f"row {row:0{width}d}"


def strip_captions(rendered: list[RenderedCell]) -> None:
    """Crops the bottom :data:`CAPTION_STRIP` pixels, which name the shape id, off every render
    in place."""
    for row in rendered:
        for path in (row.standin, row.original):
            if path is None or not path.is_file():
                continue
            with Image.open(path) as image:
                width, height = image.size
                cropped = image.crop((0, 0, width, max(1, height - CAPTION_STRIP)))
            cropped.save(path)


def write_key(
    path: Path, seed: int, rows: list[tuple[int, int, Cell]], groups: dict[int, str]
) -> None:
    """Write ``path``: the seed line, then one CSV line per ``(row, sheet, cell)``."""
    with path.open("w", encoding="utf-8", newline="") as handle:
        handle.write(f"# seed {seed}\n")
        writer = csv.writer(handle, lineterminator="\n")
        writer.writerow(KEY_COLUMNS)
        for row, sheet, cell in rows:
            writer.writerow(
                [
                    row,
                    sheet,
                    cell.hex_id,
                    groups[cell.prop_id],
                    cell.family,
                    cell.source,
                    cell.model,
                ]
            )


def draw_blind(
    rendered: list[RenderedCell], out_dir: Path, rows_per_sheet: int
) -> list[tuple[Path, list[tuple[int, int, Cell]]]]:
    """Draw ``rendered`` in sheets of ``rows_per_sheet``, returning each sheet and its rows."""
    width = max(2, len(str(len(rendered))))
    sheets: list[tuple[Path, list[tuple[int, int, Cell]]]] = []
    for index in range(0, len(rendered), rows_per_sheet):
        sheet = index // rows_per_sheet + 1
        chunk = rendered[index : index + rows_per_sheet]
        rows = [(index + offset + 1, sheet, row.cell) for offset, row in enumerate(chunk)]
        path = out_dir / f"blind-{sheet:02d}.png"
        prop_sheet.draw_sheet(chunk, path, labels=[row_label(row, width) for row, _, _ in rows])
        sheets.append((path, rows))
    return sheets


def draw_labelled(
    rendered: list[RenderedCell],
    sheets: list[tuple[Path, list[tuple[int, int, Cell]]]],
    out_dir: Path,
) -> list[Path]:
    """Draws a copy of each blind sheet into ``out_dir``, every row labelled with its number and
    prop id, for people; a grader never sees these."""
    out_dir.mkdir(parents=True, exist_ok=True)
    width = max(2, len(str(len(rendered))))
    paths: list[Path] = []
    start = 0
    for path, rows in sheets:
        chunk = rendered[start : start + len(rows)]
        start += len(rows)
        labelled = out_dir / path.name
        labels = [f"{row_label(row, width)}  {cell.hex_id}" for row, _, cell in rows]
        prop_sheet.draw_sheet(chunk, labelled, labels=labels)
        paths.append(labelled)
    return paths


def read_key(path: Path) -> list[dict[str, str]]:
    """``path``'s key rows, its ``#`` comment lines skipped."""
    with path.open(encoding="utf-8", newline="") as handle:
        lines = [line for line in handle if not line.startswith("#")]
    return list(csv.DictReader(lines))


def read_grades(text: str) -> list[dict[str, str]]:
    """The ``row,verdict,game,ours`` rows in ``text``, a surrounding Markdown fence allowed."""
    lines = [line for line in text.splitlines() if not line.strip().startswith("```")]
    reader = csv.DictReader(lines)
    if tuple(reader.fieldnames or ()) != GRADE_COLUMNS:
        raise ValueError(f"grades header is {reader.fieldnames}, want {list(GRADE_COLUMNS)}")
    return list(reader)


def _escape(text: str) -> str:
    """``text`` with every ``|`` escaped for a Markdown table cell."""
    return text.replace("|", r"\|")


def join(key: list[dict[str, str]], grades: list[dict[str, str]], *, all_rows: bool = False) -> str:
    """The counts line and the Markdown table of non-ok rows; ``all_rows`` keeps every row."""
    key_rows = [int(row["row"]) for row in key]
    key_by_row = {int(row["row"]): row for row in key}
    graded: dict[int, dict[str, str]] = {}
    errors: list[str] = []
    for grade in grades:
        raw = grade["row"]
        try:
            row = int(raw)
        except ValueError:
            errors.append(f"row {raw!r}: not an integer")
            continue
        if row in graded:
            errors.append(f"row {row} graded twice")
        else:
            graded[row] = grade
        if row not in key_by_row:
            errors.append(f"row {row} not in the key")
        if any(grade.get(column) is None for column in GRADE_COLUMNS):
            errors.append(f"row {row}: fewer than {len(GRADE_COLUMNS)} columns")
            continue
        if grade["verdict"] not in VERDICTS:
            errors.append(f"row {row}: unknown verdict '{grade['verdict']}'")
    errors.extend(f"row {row} not graded" for row in key_rows if row not in graded)
    if errors:
        raise ValueError("\n".join(errors))

    counts = dict.fromkeys(VERDICTS, 0)
    for grade in graded.values():
        counts[grade["verdict"]] += 1
    lines = [
        f"{len(key)} rows: " + ", ".join(f"{counts[verdict]} {verdict}" for verdict in VERDICTS),
        "",
    ]
    selected = [row for row in key_rows if all_rows or graded[row]["verdict"] != "ok"]
    if not selected:
        lines.append("No rows other than ok.")
        return "\n".join(lines)
    lines.append("| id | verdict | game | ours | model |")
    lines.append("|---|---|---|---|---|")
    for row in selected:
        key_row = key_by_row[row]
        grade = graded[row]
        cells = (
            key_row["id"],
            grade["verdict"],
            grade["game"],
            grade["ours"],
            key_row["model"],
        )
        lines.append("| " + " | ".join(_escape(cell) for cell in cells) + " |")
    return "\n".join(lines)


def parse_args(argv: list[str] | None = None) -> argparse.Namespace:
    """The parsed ``draw`` or ``join`` command line."""
    parser = argparse.ArgumentParser(
        description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter
    )
    commands = parser.add_subparsers(dest="command", required=True)

    draw = commands.add_parser("draw", help="draw blind sheets and their key")
    prop_sheet.add_shared_args(draw, tile=DEFAULT_TILE)
    draw.add_argument(
        "--rows", type=int, default=DEFAULT_ROWS, help="rows drawn on one sheet (default: 10)"
    )
    draw.add_argument("--seed", type=int, default=None, help="shuffle seed (default: random)")
    cli_args.add_renamed(
        draw,
        "--out",
        old="--out-dir",
        dest="out_dir",
        type=Path,
        default=None,
        help="folder for the sheets, key.csv and labelled/ (default: build/scratch/blind)",
    )

    join_command = commands.add_parser("join", help="join a grader's CSV to the key")
    join_command.add_argument("key", type=Path, help="the key.csv written by draw")
    join_command.add_argument("grades", type=Path, help="the grader's row,verdict,game,ours CSV")
    join_command.add_argument(
        "--all", action="store_true", help="list every row in the table, not only the non-ok ones"
    )

    args = parser.parse_args(argv)
    if args.command == "draw" and args.rows < 1:
        parser.error("--rows must be at least 1")
    return args


def main(argv: list[str] | None = None) -> int:
    """Draw blind sheets or join grades, returning the process exit code."""
    args = parse_args(argv)
    if args.command == "draw":
        return _draw(args)

    try:
        key = read_key(args.key)
        text = args.grades.read_text(encoding="utf-8")
    except OSError as err:
        print(f"blind_sheet: {err}", file=sys.stderr)
        return 2
    try:
        report = join(key, read_grades(text), all_rows=args.all)
    except ValueError as err:
        print(f"blind_sheet: {err}", file=sys.stderr)
        return 1
    print(report)
    return 0


def _draw(args: argparse.Namespace) -> int:
    """Draw the sheets and key ``args`` selects, returning the process exit code."""
    cells = prop_sheet.prepare(args, prog="blind_sheet")
    if isinstance(cells, int):
        return cells
    seed = args.seed if args.seed is not None else random.SystemRandom().randrange(2**32)
    shuffled = shuffle_cells(cells, seed)
    out_dir = args.out_dir or REPO_ROOT / BLIND_DIR
    out_dir.mkdir(parents=True, exist_ok=True)
    for old in [*out_dir.glob("blind-*.png"), *(out_dir / LABELLED).glob("blind-*.png")]:
        old.unlink()
    (out_dir / "key.csv").unlink(missing_ok=True)
    work = out_dir / "work"
    shutil.rmtree(work, ignore_errors=True)
    work.mkdir(parents=True)
    try:
        try:
            rendered = prop_sheet.render_cells(
                shuffled,
                args.archive,
                work,
                packs=args.packs,
                views=args.views,
                tile=args.tile,
                sidata=args.sidata,
            )
        except prop_sheet.RenderError as err:
            print(f"blind_sheet: {err}", file=sys.stderr)
            shutil.rmtree(work, ignore_errors=True)
            return 1
        strip_captions(rendered)
        sheets = draw_blind(rendered, out_dir, args.rows)
        labelled = draw_labelled(rendered, sheets, out_dir / LABELLED)
    finally:
        shutil.rmtree(work, ignore_errors=True)
    rows = [entry for _, sheet_rows in sheets for entry in sheet_rows]
    groups = {prop.id: prop.group for prop in prop_sheet.read_props(args.props)}
    key_path = out_dir / "key.csv"
    write_key(key_path, seed, rows, groups)
    for path, _ in sheets:
        print(path)
    print(f"labelled copies for the project thread, never for the grader: {labelled[0].parent}")
    print(f"{len(rendered)} props on {len(sheets)} sheets, seed {seed} -> {key_path}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
