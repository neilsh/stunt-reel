"""One labelled contact sheet of every mapped stand-in prop beside its original shape.

Usage::

    uv run python python/scripts/prop_sheet.py --out build/scratch/prop-sheet/sheet.png

``data/open/prop_assets.toml`` maps a prop id, or every prop of a class, to a model under
``assets/packs/``; ``data/open/props.toml`` lists the props. For each mapped prop the sheet
runs ``stuntreel shape-views`` twice with that shape id: once with ``--open-models`` for the
stand-in the kit draws, and once without it for the original game shape. The two renders sit
side by side in one cell, under a label naming the prop id, model path, family and the mapping
row that supplied the model (an id row, or a class row for the prop's class).

A class row never replaces a prop's own generator, and an id row wins over a class row, as
``crates/stunt-cli/src/prop_assets.rs`` applies the file. The prop's ``class`` is the family
this sheet labels it with.
"""

from __future__ import annotations

import argparse
import shutil
import sys
import tomllib
from dataclasses import dataclass
from pathlib import Path
from typing import Any, cast

from PIL import Image, ImageDraw

from stunt_reel import parity_pipeline
from stunt_reel.dataroot import REPO_ROOT
from stunt_reel.link import binary_locked, binary_path

#: The archive of every stock shape that ``mise run superset-all`` writes.
SUPERSET = Path("target") / "linked" / "superset" / "SUPERSET.ALL"
#: The committed mapping and prop files this sheet reads.
ASSETS = Path("data") / "open" / "prop_assets.toml"
PROPS = Path("data") / "open" / "props.toml"
#: The checkout's gitignored scratch folder, where the default sheet goes.
SHEET_DIR = Path("build") / "scratch" / "prop-sheet"
#: The views drawn for each render, and the edge of one square view tile.
DEFAULT_VIEWS = "top,side,front"
DEFAULT_TILE = 256

#: Sheet drawing: background, text, gap, margins and strip heights, in pixels.
BACKGROUND = (24, 24, 24)
TEXT = (235, 235, 235)
DIM = (140, 140, 140)
GAP = 4
MARGIN = 4
TITLE_HEIGHT = 16
LABEL_HEIGHT = 16
#: A missing render's placeholder, when every panel of a cell is missing.
EMPTY_PANEL = (64, 48)


@dataclass(frozen=True)
class AssetRow:
    """One ``[[asset]]`` row: an id or class mapping to one or more models."""

    prop_id: int | None
    class_name: str | None
    models: tuple[str, ...]


@dataclass(frozen=True)
class Prop:
    """One ``[[prop]]`` row: its id, family (``class``) and generator, when it has one."""

    id: int
    family: str
    generator: str | None

    @property
    def hex_id(self) -> str:
        """The prop id as ``props.toml`` and ``prop_assets.toml`` spell it."""
        return f"0x{self.id:04X}"


@dataclass(frozen=True)
class Cell:
    """One prop's sheet cell: its identity and the stand-in model a mapping row gave it."""

    prop_id: int
    family: str
    source: str
    model: str

    @property
    def hex_id(self) -> str:
        """The prop id as ``props.toml`` and ``prop_assets.toml`` spell it."""
        return f"0x{self.prop_id:04X}"

    def label(self) -> str:
        """The cell's text: id, model path, family and the mapping row's source."""
        return f"{self.hex_id} | {self.model} | {self.family} | {self.source}"


@dataclass(frozen=True)
class RenderedCell:
    """A :class:`Cell` with the PNGs of its two renders, either absent when not drawn."""

    cell: Cell
    standin: Path | None
    original: Path | None


class RenderError(RuntimeError):
    """A ``shape-views`` run failed."""


def _table(value: object, what: str) -> dict[str, Any]:
    """``value`` as a TOML table, or a ``TypeError`` naming ``what``."""
    if not isinstance(value, dict):
        raise TypeError(f"{what} must be a table")
    return cast("dict[str, Any]", value)


def _prop_id(value: object, what: str) -> int:
    """``value`` as a 16-bit integer id, or a ``ValueError`` naming ``what``."""
    if not isinstance(value, int) or isinstance(value, bool) or not 0 <= value <= 0xFFFF:
        raise ValueError(f"{what}: id must be a 16-bit integer")
    return value


def _class_name(value: object, what: str) -> str:
    """``value`` as a non-empty class name, or a ``ValueError`` naming ``what``."""
    if not isinstance(value, str) or not value:
        raise ValueError(f"{what}: class must be a non-empty string")
    return value


def _models(value: object, what: str) -> tuple[str, ...]:
    """``value`` as a non-empty list of model paths, or a ``ValueError`` naming ``what``."""
    if not isinstance(value, list) or not value or not all(isinstance(item, str) for item in value):
        raise ValueError(f"{what}: models must be a non-empty list of paths")
    return tuple(cast("list[str]", value))


def _asset_row(value: object, path: Path, number: int) -> AssetRow:
    """One ``[[asset]]`` row, rejecting a row that names both an id and a class or neither."""
    what = f"{path}: asset row {number}"
    row = _table(value, what)
    prop_id = row.get("id")
    class_name = row.get("class")
    if (prop_id is None) == (class_name is None):
        raise ValueError(f"{what} needs exactly one of id or class")
    return AssetRow(
        None if prop_id is None else _prop_id(prop_id, what),
        None if class_name is None else _class_name(class_name, what),
        _models(row.get("models"), what),
    )


def _prop_row(value: object, path: Path, number: int) -> Prop:
    """One ``[[prop]]`` row with the fields the sheet labels and the mapping reads."""
    what = f"{path}: prop row {number}"
    row = _table(value, what)
    generator = row.get("generator")
    if generator is not None and not isinstance(generator, str):
        raise ValueError(f"{what}: generator must be a string")
    return Prop(
        _prop_id(row.get("id"), what),
        _class_name(row.get("class"), what),
        generator or None,
    )


def read_assets(path: Path) -> list[AssetRow]:
    """``path``'s ``[[asset]]`` rows in file order; ``[[district]]`` rows are not prop mappings."""
    data = tomllib.loads(path.read_text(encoding="utf-8"))
    rows = data.get("asset", [])
    if not isinstance(rows, list):
        raise TypeError(f"{path}: asset must be an array of tables")
    return [_asset_row(row, path, number) for number, row in enumerate(rows, 1)]


def read_props(path: Path) -> list[Prop]:
    """``path``'s ``[[prop]]`` rows in file order, rejecting an id given twice."""
    data = tomllib.loads(path.read_text(encoding="utf-8"))
    rows = data.get("prop", [])
    if not isinstance(rows, list):
        raise TypeError(f"{path}: prop must be an array of tables")
    props: list[Prop] = []
    seen: set[int] = set()
    for number, row in enumerate(rows, 1):
        prop = _prop_row(row, path, number)
        if prop.id in seen:
            raise ValueError(f"{path}: prop {prop.hex_id} appears twice")
        seen.add(prop.id)
        props.append(prop)
    return props


def _cell(prop: Prop, model: str, source: str) -> Cell:
    """A cell for ``prop``, drawing ``model`` because the mapping row ``source`` supplied it."""
    return Cell(prop.id, prop.family, source, model)


def mapped_cells(assets: list[AssetRow], props: list[Prop]) -> list[Cell]:
    """Every prop the two files map, ascending by id.

    An id row wins over a class row, and a class row skips a prop whose own ``generator``
    supplies its mesh. A class row with several models picks ``prop.id % len(models)``, as
    ``prop_assets.rs`` does.
    """
    by_id: dict[int, Prop] = {}
    for prop in props:
        if prop.id in by_id:
            raise ValueError(f"prop {prop.hex_id} appears twice")
        by_id[prop.id] = prop
    id_rows: dict[int, AssetRow] = {}
    class_rows: dict[str, AssetRow] = {}
    for row in assets:
        if row.prop_id is not None:
            id_rows.setdefault(row.prop_id, row)
        elif row.class_name is not None:
            class_rows.setdefault(row.class_name, row)
    cells: list[Cell] = []
    mapped: set[int] = set()
    for prop_id, id_row in id_rows.items():
        mapped_prop = by_id.get(prop_id)
        if mapped_prop is None:
            continue
        model = id_row.models[prop_id % len(id_row.models)]
        cells.append(_cell(mapped_prop, model, "id"))
        mapped.add(prop_id)
    for prop in props:
        if prop.id in mapped or prop.generator is not None:
            continue
        class_row = class_rows.get(prop.family)
        if class_row is None:
            continue
        model = class_row.models[prop.id % len(class_row.models)]
        cells.append(_cell(prop, model, f"class:{prop.family}"))
    cells.sort(key=lambda cell: cell.prop_id)
    return cells


def views_argv(
    archive: Path,
    shape_ids: list[int],
    out: Path,
    *,
    open_models: bool,
    views: str = DEFAULT_VIEWS,
    tile: int | None = DEFAULT_TILE,
) -> list[str]:
    """The ``stuntreel shape-views`` command line for one set of shape ids."""
    argv = [
        str(binary_path()),
        "shape-views",
        "--archive",
        str(archive),
        "--shapes",
        ",".join(f"{shape_id:04X}" for shape_id in shape_ids),
        "--out",
        str(out),
        "--views",
        views,
    ]
    if open_models:
        argv.append("--open-models")
    if tile is not None:
        argv += ["--tile", str(tile)]
    return argv


def render_views(
    cells: list[Cell],
    archive: Path,
    out: Path,
    *,
    open_models: bool,
    views: str = DEFAULT_VIEWS,
    tile: int | None = DEFAULT_TILE,
) -> dict[int, Path | None]:
    """Runs shape-views once for every cell's shape, returning each one's PNG when drawn."""
    what = "stand-in models" if open_models else "original shapes"
    code, tail = parity_pipeline.run_command(
        views_argv(
            archive,
            [cell.prop_id for cell in cells],
            out,
            open_models=open_models,
            views=views,
            tile=tile,
        )
    )
    if code != 0:
        raise RenderError(f"shape-views for the {what} exited {code}:\n{tail.strip()}")
    images: dict[int, Path | None] = {}
    for cell in cells:
        png = out / f"{cell.prop_id:04X}.png"
        images[cell.prop_id] = png if png.is_file() else None
    return images


def render_cells(
    cells: list[Cell],
    archive: Path,
    work: Path,
    *,
    views: str = DEFAULT_VIEWS,
    tile: int | None = DEFAULT_TILE,
) -> list[RenderedCell]:
    """Runs shape-views for the stand-ins and the originals, pairing each cell's two PNGs."""
    standin = render_views(
        cells, archive, work / "stand-in", open_models=True, views=views, tile=tile
    )
    original = render_views(
        cells, archive, work / "original", open_models=False, views=views, tile=tile
    )
    return [RenderedCell(cell, standin[cell.prop_id], original[cell.prop_id]) for cell in cells]


def _load_rgb(path: Path | None) -> Image.Image | None:
    """``path`` read into memory as RGB, its file closed; ``None`` when it was not drawn."""
    if path is None or not path.is_file():
        return None
    with Image.open(path) as image:
        return image.convert("RGB")


def _panel_size(
    rendered: list[RenderedCell],
) -> tuple[int, int]:
    """The largest panel across every cell, or the placeholder when no render was drawn."""
    sizes = [
        image.size
        for row in rendered
        for path in (row.standin, row.original)
        if (image := _load_rgb(path)) is not None
    ]
    if not sizes:
        return EMPTY_PANEL
    return max(width for width, _ in sizes), max(height for _, height in sizes)


def draw_sheet(rendered: list[RenderedCell], out: Path) -> None:
    """Writes every cell as a row: its label, then the stand-in and the original side by side."""
    panel_width, panel_height = _panel_size(rendered)
    text_width = max(len(row.cell.label()) * 6 + 2 * MARGIN for row in rendered)
    width = max(2 * panel_width + GAP, text_width) + 2 * MARGIN
    height = TITLE_HEIGHT + len(rendered) * (LABEL_HEIGHT + panel_height + GAP) + MARGIN
    sheet = Image.new("RGB", (width, height), BACKGROUND)
    draw = ImageDraw.Draw(sheet)
    draw.fontmode = "1"
    draw.text((MARGIN, 1), "stand-in model", fill=TEXT)
    draw.text((MARGIN + panel_width + GAP, 1), "original shape", fill=TEXT)
    top = TITLE_HEIGHT
    for row in rendered:
        draw.text((MARGIN, top), row.cell.label(), fill=TEXT)
        image_top = top + LABEL_HEIGHT
        for column, path in enumerate((row.standin, row.original)):
            left = MARGIN + column * (panel_width + GAP)
            image = _load_rgb(path)
            if image is None:
                draw.rectangle(
                    (left, image_top, left + panel_width - 1, image_top + panel_height - 1),
                    fill=(0, 0, 0),
                    outline=DIM,
                )
                draw.text((left + MARGIN, image_top + MARGIN), "no render", fill=DIM)
            else:
                sheet.paste(image, (left, image_top))
        top += LABEL_HEIGHT + panel_height + GAP
    sheet.save(out)


def default_out() -> Path:
    """The default sheet, under the checkout's scratch folder."""
    return REPO_ROOT / SHEET_DIR / "sheet.png"


def parse_args(argv: list[str] | None = None) -> argparse.Namespace:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument(
        "--out",
        type=Path,
        default=None,
        help="sheet PNG (default: build/scratch/prop-sheet/sheet.png)",
    )
    parser.add_argument("--no-build", action="store_true", help="reuse the release binary")
    parser.add_argument(
        "--archive", type=Path, default=REPO_ROOT / SUPERSET, help="archive holding the shapes"
    )
    parser.add_argument(
        "--assets", type=Path, default=REPO_ROOT / ASSETS, help="prop_assets.toml to read"
    )
    parser.add_argument("--props", type=Path, default=REPO_ROOT / PROPS, help="props.toml to read")
    parser.add_argument("--views", default=DEFAULT_VIEWS, help="views to draw, left to right")
    parser.add_argument(
        "--tile", type=int, default=DEFAULT_TILE, help="edge of one square view tile, in pixels"
    )
    return parser.parse_args(argv)


def main(argv: list[str] | None = None) -> int:
    args = parse_args(argv)
    out = args.out or default_out()
    try:
        cells = mapped_cells(read_assets(args.assets), read_props(args.props))
    except (OSError, TypeError, ValueError) as err:
        print(f"prop_sheet: {err}", file=sys.stderr)
        return 2
    if not cells:
        print("prop_sheet: no mapped props", file=sys.stderr)
        return 1
    if not args.archive.is_file():
        print(
            f"prop_sheet: no archive {args.archive} (run mise run superset-all)",
            file=sys.stderr,
        )
        return 2
    if not args.no_build:
        if binary_locked(binary_path()):
            print("prop_sheet: release binary is in use; rerun with --no-build", file=sys.stderr)
            return 2
        try:
            parity_pipeline.build_release()
        except parity_pipeline.CommandError as err:
            print(f"prop_sheet: {err}", file=sys.stderr)
            return 1
    out.parent.mkdir(parents=True, exist_ok=True)
    work = out.parent / f"{out.stem}-work"
    shutil.rmtree(work, ignore_errors=True)
    work.mkdir(parents=True)
    try:
        rendered = render_cells(cells, args.archive, work, views=args.views, tile=args.tile)
    except RenderError as err:
        print(f"prop_sheet: {err}", file=sys.stderr)
        return 1
    draw_sheet(rendered, out)
    print(f"{len(rendered)} mapped props -> {out}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
