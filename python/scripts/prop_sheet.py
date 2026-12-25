"""One labelled contact sheet of every prop beside its original shape.

Usage::

    uv run python python/scripts/prop_sheet.py [--sidata DIR] --out build/scratch/prop-sheet/sheet.png

``data/open/packs/<name>`` maps a prop id to a model under ``assets/packs/``; the built-in
``generated`` pack covers a prop whose row sets ``generator``, ``plane``, ``sprite`` or ``flat``;
``data/open/props/`` lists the props. The packs are tried in ``--packs`` order, first covering
pack wins (default ``stunt-gen,people,picks,generated,kenney``), and a prop no pack covers draws a wireframe of its box, labelled ``box``.
For each prop the sheet runs ``stuntreel shape-views`` twice with that shape id: once with
``--open-models`` for the stand-in the kit draws, and once without it for the original game
shape. The two renders sit side by side in one cell, the original on the left and ours on the
right, under a label naming the prop id, model
path, family and where the model came from. ``--group`` and ``--ids`` keep only the props of
those group files and ids.

The prop's ``class`` is the family this sheet labels it with.
"""

from __future__ import annotations

import argparse
import shutil
import sys
import tomllib
from dataclasses import dataclass
from pathlib import Path
from typing import TYPE_CHECKING, Any, cast

from PIL import Image, ImageDraw

from stunt_reel import open_props, parity_pipeline
from stunt_reel.dataroot import REPO_ROOT
from stunt_reel.images import ORIGINAL_LABEL, OURS_LABEL
from stunt_reel.link import binary_locked, binary_path
from stunt_reel.open_packs import pack_files

if TYPE_CHECKING:
    from collections.abc import Sequence

#: The archive of every stock shape that ``mise run film:archive -- superset`` writes.
SUPERSET = Path("target") / "linked" / "superset" / "SUPERSET.ALL"
#: The default pack order (ADR 0069): stunt-gen, people and picks, the built-in generated pack, then kenney.
DEFAULT_PACKS = ("stunt-gen", "people", "picks", "generated", "kenney")
#: The built-in pack covering a prop's own generator, plane, sprite or flat shape.
GENERATED = "generated"
#: The open model folder whose ``props/`` group files (or one ``props.toml``) list the props.
OPEN = Path("data") / "open"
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
    """One ``[[asset]]`` row: a prop id mapping to one or more models."""

    prop_id: int
    models: tuple[str, ...]


@dataclass(frozen=True)
class Prop:
    """One ``[[prop]]`` row: its id, family (``class``), shapes, flags and group file."""

    id: int
    family: str
    generator: str | None
    plane: str | None
    group: str
    sprite: bool = False
    flat: bool = False

    @property
    def hex_id(self) -> str:
        """The prop id as the open-model tables spell it."""
        return f"0x{self.id:04X}"


@dataclass(frozen=True)
class Cell:
    """One prop's sheet cell: its identity, the model drawn and where that model came from."""

    prop_id: int
    family: str
    source: str
    model: str

    @property
    def hex_id(self) -> str:
        """The prop id as the open-model tables spell it."""
        return f"0x{self.prop_id:04X}"

    def label(self) -> str:
        """The cell's text: id, model path, family and the model's source."""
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


def _flag(value: object, what: str, key: str) -> bool:
    """``value`` as a bool, or a ``ValueError`` naming ``what`` and ``key``."""
    if value is True or value is False:
        return value
    raise ValueError(f"{what}: {key} must be a bool")


def _asset_rows(value: object, path: Path, number: int) -> list[AssetRow]:
    """The mapping rows one ``[[asset]]`` row makes: one per prop id for an ``ids`` row (#2164),
    else the row itself; a dress row makes none, and a class key is rejected."""
    what = f"{path}: asset row {number}"
    row = _table(value, what)
    if row.get("dress") is True:
        return []
    prop_id = row.get("id")
    prop_ids = row.get("ids")
    if "class" in row or sum(x is not None for x in (prop_id, prop_ids)) != 1:
        raise ValueError(f"{what} needs exactly one of id or ids")
    models = _models(row.get("models"), what)
    if prop_ids is not None:
        if not isinstance(prop_ids, list) or not prop_ids:
            raise ValueError(f"{what}: ids must be a non-empty list")
        return [AssetRow(_prop_id(i, what), models) for i in prop_ids]
    return [AssetRow(_prop_id(prop_id, what), models)]


def _prop_row(value: object, path: Path, number: int, group: str) -> Prop:
    """One ``[[prop]]`` row with the fields the sheet labels and the mapping reads."""
    what = f"{path}: prop row {number}"
    row = _table(value, what)
    generator = row.get("generator")
    if generator is not None and not isinstance(generator, str):
        raise ValueError(f"{what}: generator must be a string")
    plane = row.get("plane")
    if plane is not None and not isinstance(plane, str):
        raise ValueError(f"{what}: plane must be a string")
    sprite = _flag(row.get("sprite", False), what, "sprite")
    flat = _flag(row.get("flat", False), what, "flat")
    return Prop(
        id=_prop_id(row.get("id"), what),
        family=_class_name(row.get("class", "other"), what),
        generator=generator or None,
        plane=plane or None,
        group=group,
        sprite=sprite,
        flat=flat,
    )


def read_assets(path: Path) -> list[AssetRow]:
    """``path``'s non-dress ``[[asset]]`` rows in file order, then its ``[[recipe]]`` rows
    (ADR 0069, #2449), each labelled ``recipe:<name>``; a ``[[district]]`` row is not one."""
    data = tomllib.loads(path.read_text(encoding="utf-8"))
    rows = data.get("asset", [])
    if not isinstance(rows, list):
        raise TypeError(f"{path}: asset must be an array of tables")
    recipes = data.get("recipe", [])
    if not isinstance(recipes, list):
        raise TypeError(f"{path}: recipe must be an array of tables")
    mapped = [r for number, row in enumerate(rows, 1) for r in _asset_rows(row, path, number)]
    for number, value in enumerate(recipes, 1):
        what = f"{path}: recipe row {number}"
        row = _table(value, what)
        name = row.get("recipe")
        if not isinstance(name, str) or not name:
            raise ValueError(f"{what}: recipe must be a name")
        mapped.append(AssetRow(_prop_id(row.get("id"), what), (f"recipe:{name}",)))
    return mapped


def read_packs(packs_dir: Path, order: Sequence[str]) -> list[tuple[str, list[AssetRow]]]:
    """The pack tables ``order`` names, in that order; ``generated`` is built in and has no rows.

    A table pack with no file raises ``ValueError`` naming it.
    """
    packs: list[tuple[str, list[AssetRow]]] = []
    for name in order:
        if name == GENERATED:
            packs.append((GENERATED, []))
            continue
        files = pack_files(packs_dir, name)
        if not files:
            path = packs_dir / f"{name}.toml"
            raise ValueError(f"no shape pack {name!r}: {path} is missing")
        packs.append((name, [row for path in files for row in read_assets(path)]))
    return packs


def read_props(open_dir: Path) -> list[Prop]:
    """``open_dir``'s ``[[prop]]`` rows in file order, rejecting an id given twice."""
    return [
        _prop_row(row, path, number, path.stem)
        for number, (path, row) in enumerate(open_props.read_rows(open_dir), 1)
    ]


def _cell(prop: Prop, model: str, source: str) -> Cell:
    """A cell for ``prop``, drawing ``model`` from ``source``."""
    return Cell(prop.id, prop.family, source, model)


def _generated_cell(prop: Prop) -> Cell:
    """The cell the built-in ``generated`` pack gives ``prop``."""
    if prop.generator is not None:
        return _cell(prop, prop.generator, f"generator:{prop.generator}")
    if prop.plane is not None:
        return _cell(prop, prop.plane, f"plane:{prop.plane}")
    return _cell(prop, "box", "box")


def mapped_cells(packs: list[tuple[str, list[AssetRow]]], props: list[Prop]) -> list[Cell]:
    """Every prop's cell, ascending by id.

    The first pack that covers a prop draws it. ``generated`` covers a prop with a
    ``generator``, ``plane``, ``sprite`` or ``flat``; a table pack covers a prop whose id its
    first such row names, picking ``prop.id % len(models)``. A prop no pack covers draws a wireframe of its box, labelled ``box``.
    """
    by_id: dict[int, Prop] = {}
    for prop in props:
        if prop.id in by_id:
            raise ValueError(f"prop {prop.hex_id} appears twice")
        by_id[prop.id] = prop
    cells: list[Cell] = []
    for prop in by_id.values():
        for name, rows in packs:
            if name == GENERATED:
                if prop.generator is not None or prop.plane is not None or prop.sprite or prop.flat:
                    cells.append(_generated_cell(prop))
                    break
                continue
            row = next((r for r in rows if r.prop_id == prop.id), None)
            if row is not None:
                cells.append(_cell(prop, row.models[prop.id % len(row.models)], name))
                break
        else:
            cells.append(_cell(prop, "box", "box"))
    cells.sort(key=lambda cell: cell.prop_id)
    return cells


def select_cells(
    cells: list[Cell], props: list[Prop], *, groups: set[str] | None, ids: set[int] | None
) -> list[Cell]:
    """The cells whose prop is in one of ``groups`` and one of ``ids``; ``None`` keeps every one."""
    by_id = {prop.id: prop for prop in props}
    return [
        cell
        for cell in cells
        if (groups is None or by_id[cell.prop_id].group in groups)
        and (ids is None or cell.prop_id in ids)
    ]


def views_argv(
    archive: Path,
    shape_ids: list[int],
    out: Path,
    *,
    open_models: bool,
    packs: Sequence[str] | None = None,
    views: str = DEFAULT_VIEWS,
    tile: int | None = DEFAULT_TILE,
    sidata: Path | None = None,
    look: str = "mode13h",
) -> list[str]:
    """The ``stuntreel shape-views`` command line for one set of shape ids.

    ``packs``, the pack order, goes to the open-model run only.
    ``sidata``, when set, goes to both runs so shapes needing ``ANCHORPT.DAT`` draw.
    ``look`` goes to both runs; the default ``mode13h`` passes no ``--look``.
    """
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
        if packs is not None:
            argv += ["--packs", ",".join(packs)]
    if tile is not None:
        argv += ["--tile", str(tile)]
    if sidata is not None:
        argv += ["--sidata", str(sidata)]
    if look != "mode13h":
        argv += ["--look", look]
    return argv


def render_views(
    cells: list[Cell],
    archive: Path,
    out: Path,
    *,
    open_models: bool,
    packs: Sequence[str] | None = None,
    views: str = DEFAULT_VIEWS,
    tile: int | None = DEFAULT_TILE,
    sidata: Path | None = None,
    look: str = "mode13h",
) -> dict[int, Path | None]:
    """Runs shape-views once for every cell's shape, returning each one's PNG when drawn."""
    what = "stand-in models" if open_models else "original shapes"
    code, tail = parity_pipeline.run_command(
        views_argv(
            archive,
            [cell.prop_id for cell in cells],
            out,
            open_models=open_models,
            packs=packs,
            views=views,
            tile=tile,
            sidata=sidata,
            look=look,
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
    packs: Sequence[str] | None = None,
    views: str = DEFAULT_VIEWS,
    tile: int | None = DEFAULT_TILE,
    sidata: Path | None = None,
    look: str = "mode13h",
) -> list[RenderedCell]:
    """Runs shape-views for the stand-ins and the originals, pairing each cell's two PNGs."""
    standin = render_views(
        cells,
        archive,
        work / "stand-in",
        open_models=True,
        packs=packs,
        views=views,
        tile=tile,
        sidata=sidata,
        look=look,
    )
    original = render_views(
        cells,
        archive,
        work / "original",
        open_models=False,
        views=views,
        tile=tile,
        sidata=sidata,
        look=look,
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


def draw_sheet(
    rendered: list[RenderedCell], out: Path, labels: Sequence[str] | None = None
) -> None:
    """Writes every cell as a row: its label, then the original on the left and ours on the right.

    ``labels[i]``, when given, replaces row ``i``'s :meth:`Cell.label`.
    """
    if labels is None:
        labels = [row.cell.label() for row in rendered]
    elif len(labels) != len(rendered):
        raise ValueError(f"{len(labels)} labels for {len(rendered)} rows")
    panel_width, panel_height = _panel_size(rendered)
    text_width = max(len(label) * 6 + 2 * MARGIN for label in labels)
    width = max(2 * panel_width + GAP, text_width) + 2 * MARGIN
    height = TITLE_HEIGHT + len(rendered) * (LABEL_HEIGHT + panel_height + GAP) + MARGIN
    sheet = Image.new("RGB", (width, height), BACKGROUND)
    draw = ImageDraw.Draw(sheet)
    draw.fontmode = "1"
    draw.text((MARGIN, 1), ORIGINAL_LABEL, fill=TEXT)
    draw.text((MARGIN + panel_width + GAP, 1), OURS_LABEL, fill=TEXT)
    top = TITLE_HEIGHT
    for row, label in zip(rendered, labels, strict=True):
        draw.text((MARGIN, top), label, fill=TEXT)
        image_top = top + LABEL_HEIGHT
        for column, path in enumerate((row.original, row.standin)):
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


def add_shared_args(parser: argparse.ArgumentParser, *, tile: int = DEFAULT_TILE) -> None:
    """Adds the options ``prop_sheet`` and ``blind_sheet`` share: which props, from which packs
    and archive, drawn in which views at which tile edge."""

    def groups(text: str) -> set[str]:
        return {item.strip() for item in text.split(",") if item.strip()}

    def ids(text: str) -> set[int]:
        parsed: set[int] = set()
        for item in text.split(","):
            token = item.strip()
            try:
                parsed.add(int(token, 16))
            except ValueError:
                parser.error(f"invalid id {token!r}; expected hex like 0x7F08")
        return parsed

    def packs(text: str) -> list[str]:
        names = [item.strip() for item in text.split(",") if item.strip()]
        if not names:
            parser.error("--packs needs at least one pack name")
        return names

    parser.add_argument("--no-build", action="store_true", help="reuse the release binary")
    parser.add_argument(
        "--archive", type=Path, default=REPO_ROOT / SUPERSET, help="archive holding the shapes"
    )
    parser.add_argument(
        "--packs-dir",
        type=Path,
        default=REPO_ROOT / OPEN / "packs",
        help=(
            "folder of the pack tables read for the labels only; the binary always reads "
            "data/open/packs (default: data/open/packs)"
        ),
    )
    parser.add_argument(
        "--packs",
        type=packs,
        default=None,
        help=(
            "comma-separated pack order, first wins (default: the binary's own, which the labels "
            f"read as {','.join(DEFAULT_PACKS)})"
        ),
    )
    parser.add_argument(
        "--props",
        type=Path,
        default=REPO_ROOT / OPEN,
        help="open model folder whose props/ (or props.toml) to read",
    )
    parser.add_argument(
        "--group",
        type=groups,
        default=None,
        help="comma-separated group stems to keep, e.g. vehicles-air,planes",
    )
    parser.add_argument(
        "--ids",
        type=ids,
        default=None,
        help="comma-separated hex prop ids to keep, e.g. 0x7F08,0x3E12",
    )
    parser.add_argument(
        "--views",
        default=DEFAULT_VIEWS,
        help="views to draw, left to right: top, side, front, back (from -z) and iso (3/4 from +x,+y,+z)",
    )
    parser.add_argument(
        "--tile", type=int, default=tile, help="edge of one square view tile, in pixels"
    )
    parser.add_argument(
        "--sidata",
        type=Path,
        default=None,
        help="directory searched first for ANCHORPT.DAT, passed to shape-views (a SIDATA folder)",
    )


def parse_args(argv: list[str] | None = None) -> argparse.Namespace:
    parser = argparse.ArgumentParser(
        description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter
    )
    parser.add_argument(
        "--out",
        type=Path,
        default=None,
        help="sheet PNG (default: build/scratch/prop-sheet/sheet.png)",
    )
    parser.add_argument(
        "--look",
        choices=["mode13h", "modern"],
        default="mode13h",
        help="shading of both columns; modern is bare, without the film finish",
    )
    add_shared_args(parser)
    return parser.parse_args(argv)


def prepare(args: argparse.Namespace, prog: str = "prop_sheet") -> list[Cell] | int:
    """The cells ``args`` selects, after checking the archive and building the release binary
    unless ``--no-build``; or the exit code, with the reason on stderr prefixed ``prog``."""
    try:
        props = read_props(args.props)
        cells = mapped_cells(read_packs(args.packs_dir, args.packs or DEFAULT_PACKS), props)
    except (OSError, TypeError, ValueError) as err:
        print(f"{prog}: {err}", file=sys.stderr)
        return 2
    cells = select_cells(cells, props, groups=args.group, ids=args.ids)
    if not cells:
        print(f"{prog}: no props", file=sys.stderr)
        return 1
    if not args.archive.is_file():
        print(
            f"{prog}: no archive {args.archive} (run mise run film:archive -- superset)",
            file=sys.stderr,
        )
        return 2
    if not args.no_build:
        if binary_locked(binary_path()):
            print(f"{prog}: release binary is in use; rerun with --no-build", file=sys.stderr)
            return 2
        try:
            parity_pipeline.build_release()
        except parity_pipeline.CommandError as err:
            print(f"{prog}: {err}", file=sys.stderr)
            return 1
    return cells


def main(argv: list[str] | None = None) -> int:
    args = parse_args(argv)
    out = args.out or default_out()
    cells = prepare(args)
    if isinstance(cells, int):
        return cells
    out.parent.mkdir(parents=True, exist_ok=True)
    work = out.parent / f"{out.stem}-work"
    shutil.rmtree(work, ignore_errors=True)
    work.mkdir(parents=True)
    try:
        rendered = render_cells(
            cells,
            args.archive,
            work,
            packs=args.packs,
            views=args.views,
            tile=args.tile,
            sidata=args.sidata,
            look=args.look,
        )
    except RenderError as err:
        print(f"prop_sheet: {err}", file=sys.stderr)
        return 1
    draw_sheet(rendered, out)
    print(f"{len(rendered)} props -> {out}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
