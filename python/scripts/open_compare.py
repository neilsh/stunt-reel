"""Game-vs-open film-frame sheets for an open-model PR, at each shape's catalogued peak frame.

Usage::

    mise run open-compare -- (--group G[,G] | --ids 0x..[,0x..]) [--catalog DIR]
        [--per-group N] [--out DIR] [--open-models DIR] [--packs P,..] [--no-build]
        [-- <extra stuntreel args>]

The shape catalog (``mise run shape-catalog``, schema 2) records, for every shape and film, the
page to show it at: the one with most of its pixels among pages where its box is clear of the
viewport's edges, else among all. For each sheet's ``--per-group`` ids with most screen coverage,
this script takes the film whose page shows the shape whole, then biggest, renders that tick
twice in the modern look at detail 1 with no grade or vignette, once with the game's shapes and
once with ``--force-open-models``, and draws the two side by side, the game's on the left, with the
catalogued box in magenta on both. One sheet per group (``<out>/<group>.png``, or ``ids.png`` for ``--ids``) holds
those rows, most screen coverage first, then ``prop-sheet`` writes the group's per-shape views
beside it as ``<group>-views.png``. Each PNG's path is printed, one per line. Labels hold the id, the film's
file name and the catalog figures, never a shape's game name (``NOTICE.md``).
"""

from __future__ import annotations

import argparse
import functools
import importlib.util
import json
import os
import shutil
import sys
from collections import defaultdict
from concurrent import futures
from dataclasses import dataclass
from pathlib import Path
from typing import Any

from PIL import Image, ImageDraw

from stunt_reel import (
    batch_films,
    cli_args,
    dataroot,
    open_props,
    parity_pipeline,
    public_assets,
)
from stunt_reel.dataroot import REPO_ROOT
from stunt_reel.images import ORIGINAL_LABEL, OURS_LABEL, label_band, load_rgb
from stunt_reel.link import binary_locked, binary_path

#: The catalog schema that first records each film's path and each shape's peak page.
MIN_SCHEMA = 2
#: Where the catalog sits under the data root.
CATALOG = Path("catalog/shapes")
#: The game tree the catalog drew its shapes from, under the corpus.
GAME = Path("stuntisl")
#: The committed open models.
OPEN = REPO_ROOT / "data" / "open"
#: Where the sheets go by default, relative to the checkout.
OUT = Path("build") / "scratch" / "open-compare"
#: How many times larger the panels are than the catalog's 320x200 page (185 viewport rows).
SCALE = 2
#: The panel page: twice the catalog page, so its boxes scale by :data:`SCALE`.
PAGE = ("--width", "640", "--height", "400", "--viewport-rows", "370")
#: The look of both panels, so only the models differ (Neil, #2251 decision 2).
LOOK = ("--look", "modern", "--scenery-detail", "1", "--no-grade", "--no-vignette")
#: Box colour and line width.
BOX = (255, 0, 255)
BOX_WIDTH = 2
#: Gap between the two panels, in pixels.
GAP = 4
#: Height of each row's label strip, in pixels.
LABEL = 16
#: The sheet name for ``--ids``.
IDS_SHEET = "ids"
#: What a missing kit needs fetched.
KIT_FETCH = "mise run public-assets -- fetch"
#: What an old or missing catalog needs.
CATALOG_RUN = "mise run shape-catalog -- --films all"


@dataclass(frozen=True)
class Pick:
    """The frame one shape is shown at: its film, tick and box on the catalog page."""

    film: Path
    tick: int
    bounds: tuple[int, int, int, int]
    pixels: int
    whole: bool
    pixel_ticks: int


@functools.cache
def _scene_compare() -> Any:
    """The sibling ``scene_compare`` script, whose argv split this one reuses."""
    spec = importlib.util.spec_from_file_location(
        "scene_compare", Path(__file__).resolve().parent / "scene_compare.py"
    )
    if spec is None or spec.loader is None:
        raise ImportError("scene_compare.py not found beside open_compare.py")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def _film_path(text: str) -> Path:
    """A catalog film path, resolved against the checkout the catalog ran from when relative."""
    path = Path(text)
    return path if path.is_absolute() else REPO_ROOT / path


def pick_frames(catalogs: list[dict[str, Any]], ids: set[int]) -> dict[int, Pick]:
    """Each id's frame over *catalogs*: the film whose shown page has it whole, then biggest.

    Each film's shown page is the catalog's ``peak_tick``. The first catalog and film win a tie.
    An id no catalogued film shows is absent. Raises ``ValueError`` for a catalog older than
    :data:`MIN_SCHEMA`.
    """
    best: dict[int, Pick] = {}
    totals: dict[int, int] = defaultdict(int)
    for catalog in catalogs:
        schema = int(catalog.get("schema", 0))
        if schema < MIN_SCHEMA:
            raise ValueError(f"catalog schema {schema} has no peak frames; need {MIN_SCHEMA}")
        paths = {film["name"]: film["path"] for film in catalog.get("films", [])}
        for row in catalog.get("shapes", []):
            shape = int(row["id"], 16)
            if shape not in ids:
                continue
            for seen in row.get("films", []):
                totals[shape] += int(seen.get("pixel_ticks") or 0)
                tick, box = seen.get("peak_tick"), seen.get("peak_bounds")
                if tick is None or box is None or seen["film"] not in paths:
                    continue
                pixels = int(seen.get("peak_tick_pixels") or 0)
                whole = bool(seen.get("peak_whole"))
                held = best.get(shape)
                if held is not None and (held.whole, held.pixels) >= (whole, pixels):
                    continue
                x0, y0, x1, y1 = (int(v) for v in box)
                film = _film_path(paths[seen["film"]])
                best[shape] = Pick(film, int(tick), (x0, y0, x1, y1), pixels, whole, 0)
    return {
        shape: Pick(p.film, p.tick, p.bounds, p.pixels, p.whole, totals[shape])
        for shape, p in best.items()
    }


def shown_tick(tick: int) -> int:
    """The ``--at-ticks`` value that draws the page a catalog names ``tick``.

    The catalog draws the scene at its tick, and ``stuntreel`` draws ``--at-ticks T`` one tick
    behind, as a capture's page lags the film clock (``stunt_scene::clock::capture_tick``).
    """
    return tick + 1


def scale_box(bounds: tuple[int, int, int, int], factor: int = SCALE) -> tuple[int, int, int, int]:
    """Inclusive catalog-page *bounds* as inclusive bounds on a page *factor* times larger."""
    x0, y0, x1, y1 = bounds
    return (x0 * factor, y0 * factor, (x1 + 1) * factor - 1, (y1 + 1) * factor - 1)


def side_argv(
    binary: Path,
    film: Path,
    ticks: list[int],
    out_dir: Path,
    extra: list[str],
    *,
    open_models: bool,
    corpus: Path,
    kit: Path,
    open_dir: Path | None = None,
    packs: str | None = None,
    look: tuple[str, ...] = LOOK,
    page: tuple[str, ...] = PAGE,
) -> list[str]:
    """One side's ``stuntreel --at-ticks`` command, writing ``out_dir/tick_NNNNN.png``.

    The game side plays the film's own ``.ALL`` when one sits beside it, else the stock shapes
    of ``<corpus>/stuntisl``, so a VAULT film never falls back to open models. The open side
    adds ``--force-open-models`` (from *open_dir* when given) and, given *packs*, that pack order.
    *extra* goes last.
    """
    argv = [str(binary), str(film)]
    if open_models:
        argv.append("--force-open-models")
        if open_dir is not None:
            argv.append(f"--open-models={open_dir}")
        if packs is not None:
            argv += ["--packs", packs]
    elif not batch_films.has_sibling_all(film):
        argv += ["--game", str(corpus / GAME)]
    argv += ["--headless", *look, *page, "--player", str(kit / "PLAYONE.EXE")]
    argv += ["--at-ticks", ",".join(str(t) for t in sorted(set(ticks))), "--out-dir", str(out_dir)]
    return argv + extra


def label(shape: int, pick: Pick) -> str:
    """A row's label: id, film file name, tick, pixels on that page, and whether it is cut off."""
    cut = "" if pick.whole else "  (cut off)"
    return f"0x{shape:04X}  {pick.film.name} tick {pick.tick}  pixels {pick.pixels}{cut}"


def draw_group_sheet(
    rows: list[tuple[Path, Path, tuple[int, int, int, int], str]], out: Path
) -> None:
    """Writes one row per ``(game, open, box, label)``: the two panels side by side, boxed.

    The box is inclusive panel bounds, drawn on both panels; the label sits in a black strip over
    the row, and a band at the top names the two columns. Creates ``out``'s parent.
    """
    loaded = [(load_rgb(game), load_rgb(opened), box, text) for game, opened, box, text in rows]
    panel_w = max(max(g.width, o.width) for g, o, _, _ in loaded)
    panel_h = max(max(g.height, o.height) for g, o, _, _ in loaded)
    width = 2 * panel_w + GAP
    names = label_band((panel_w, panel_w), (ORIGINAL_LABEL, OURS_LABEL), GAP)
    sheet = Image.new("RGB", (width, names.height + len(loaded) * (LABEL + panel_h)), (0, 0, 0))
    sheet.paste(names, (0, 0))
    draw = ImageDraw.Draw(sheet)
    draw.fontmode = "1"
    for row, (game, opened, box, text) in enumerate(loaded):
        top = names.height + row * (LABEL + panel_h)
        draw.text((2, top + 2), text, fill=(255, 255, 255))
        for column, panel in enumerate((game, opened)):
            left = column * (panel_w + GAP)
            sheet.paste(panel, (left, top + LABEL))
            x0, y0, x1, y1 = box
            draw.rectangle(
                (left + x0, top + LABEL + y0, left + x1, top + LABEL + y1),
                outline=BOX,
                width=BOX_WIDTH,
            )
    out.parent.mkdir(parents=True, exist_ok=True)
    sheet.save(out)


def group_ids(open_dir: Path, groups: list[str]) -> dict[str, set[int]]:
    """The prop ids of each group file stem of *open_dir*; raises ValueError for an unknown one."""
    found: dict[str, set[int]] = {group: set() for group in groups}
    for path, row in open_props.read_rows(open_dir):
        ident = row.get("id")
        if path.stem in found and isinstance(ident, int):
            found[path.stem].add(ident)
    unknown = sorted(group for group, ids in found.items() if not ids)
    if unknown:
        raise ValueError(f"no prop rows in group {', '.join(unknown)} under {open_dir / 'props'}")
    return found


def load_catalogs(directory: Path) -> list[dict[str, Any]]:
    """The VAULT catalog and every extra film's under *directory*, in path order."""
    paths = sorted(
        p for p in [directory / "shapes.json", *directory.glob("films/*/shapes.json")] if p.exists()
    )
    return [json.loads(p.read_text(encoding="utf-8")) for p in paths]


def run_sides(
    film: Path, ticks: list[int], folder: Path, side: functools.partial[list[str]]
) -> tuple[Path, Path] | None:
    """Renders *film* at ``--at-ticks`` *ticks* on both sides into an emptied *folder*.

    Returns the game and open directories, or ``None`` after one stderr line per failed side.
    """
    shutil.rmtree(folder, ignore_errors=True)
    dirs = (folder / "game", folder / "open")
    argvs = [
        side(film=film, ticks=ticks, out_dir=d, open_models=o)
        for d, o in zip(dirs, (False, True), strict=True)
    ]
    with futures.ThreadPoolExecutor(max_workers=2) as pool:
        jobs = [pool.submit(parity_pipeline.run_command, argv, dict(os.environ)) for argv in argvs]
        results = [job.result() for job in jobs]
    failed = [
        (name, code, tail)
        for name, (code, tail) in zip(("game", "open"), results, strict=True)
        if code != 0
    ]
    for name, code, tail in failed:
        last = tail.strip().splitlines()[-1:] or [""]
        sys.stderr.write(f"open_compare: {film.name} {name} side exited {code}: {last[0]}\n")
    return None if failed else dirs


def render_films(
    picks: dict[int, Pick],
    work: Path,
    side: functools.partial[list[str]],
) -> dict[tuple[Path, int], tuple[Path, Path]]:
    """Renders every picked film's frames on both sides; the panel PNGs by ``(film, tick)``.

    ``tick`` is the pick's catalog tick. A film either side fails on is left out.
    """
    by_film: dict[Path, set[int]] = defaultdict(set)
    for pick in picks.values():
        by_film[pick.film].add(pick.tick)
    panels: dict[tuple[Path, int], tuple[Path, Path]] = {}
    for number, (film, ticks) in enumerate(sorted(by_film.items())):
        folder = work / f"{number:03d}-{film.stem.lower()}"
        dirs = run_sides(film, sorted(shown_tick(t) for t in ticks), folder, side)
        if dirs is None:
            continue
        for tick in ticks:
            pair = tuple(d / f"tick_{shown_tick(tick):05d}.png" for d in dirs)
            if all(p.is_file() for p in pair):
                panels[(film, tick)] = (pair[0], pair[1])
            else:
                sys.stderr.write(f"open_compare: {film.name} tick {tick}: no panel PNG\n")
    return panels


def parse_args(argv: list[str]) -> argparse.Namespace:
    """The ``open-compare`` arguments, with the extra stuntreel args in ``args.extra``."""
    head, extra = _scene_compare().split_argv(argv)
    parser = argparse.ArgumentParser(
        description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter
    )
    which = parser.add_mutually_exclusive_group(required=True)
    which.add_argument("--group", help="G[,G]: group file stems under data/open/props")
    which.add_argument("--ids", help="0x..[,0x..]: shape ids")
    parser.add_argument(
        "--catalog", type=Path, help="catalog directory (default <data root>/catalog/shapes)"
    )
    parser.add_argument("--per-group", type=int, default=6, help="shapes per sheet (6)")
    cli_args.add_renamed(
        parser,
        "--out",
        old="--out-dir",
        dest="out_dir",
        type=Path,
        help=f"sheet directory (default {OUT})",
    )
    parser.add_argument(
        "--open-models", type=Path, help="open models directory (default data/open)"
    )
    parser.add_argument(
        "--packs",
        default=None,
        help=(
            "PACK[,PACK]: shape-pack order for the open-model side and the views sheet "
            "(default the shared order)"
        ),
    )
    parser.add_argument("--no-build", action="store_true", help="reuse the release binary")
    parser.add_argument("--data-root", type=Path, help="data root (default the configured one)")
    args = parser.parse_args(head)
    args.extra = extra
    return args


def _sheets(args: argparse.Namespace, open_dir: Path) -> dict[str, set[int]]:
    """Sheet name to ids: one per ``--group``, or :data:`IDS_SHEET` for ``--ids``."""
    if args.group is not None:
        return group_ids(open_dir, [g.strip() for g in args.group.split(",") if g.strip()])
    return {IDS_SHEET: {int(token.strip(), 16) for token in args.ids.split(",") if token.strip()}}


def main(argv: list[str] | None = None) -> int:
    """Writes each sheet and prints its path; 0 when every sheet was written, 2 on bad input."""
    args = parse_args(sys.argv[1:] if argv is None else argv)
    open_dir = args.open_models or OPEN
    try:
        sheets = _sheets(args, open_dir)
    except (OSError, TypeError, ValueError) as err:
        sys.stderr.write(f"open_compare: {err}\n")
        return 2
    root = dataroot.data_root_flag(args.data_root)
    catalogs = load_catalogs(args.catalog or root / CATALOG)
    if not catalogs:
        sys.stderr.write(
            f"open_compare: no shapes.json under {args.catalog or root / CATALOG}; run {CATALOG_RUN}\n"
        )
        return 2
    try:
        picks = pick_frames(catalogs, set().union(*sheets.values()))
    except ValueError as err:
        sys.stderr.write(f"open_compare: {err}; run {CATALOG_RUN}\n")
        return 2
    kit = root / public_assets.INTO
    if not (kit / "PLAYONE.EXE").is_file():
        sys.stderr.write(f"open_compare: no kit at {kit}; {KIT_FETCH}\n")
        return 2
    corpus = dataroot.require_corpus_or_report("open_compare", root)
    if corpus is None:
        return 2
    chosen: dict[str, list[int]] = {}
    for name, ids in sheets.items():
        shown = sorted((s for s in ids if s in picks), key=lambda s: (-picks[s].pixel_ticks, s))
        chosen[name] = shown[: args.per_group]
        unseen = sorted(ids - picks.keys())
        if unseen:
            listed = ", ".join(f"0x{s:04X}" for s in unseen)
            print(f"{name}: not on screen in catalogued films: {listed}", file=sys.stderr)
    if not args.no_build:
        if binary_locked(binary_path()):
            sys.stderr.write("open_compare: release binary is in use; rerun with --no-build\n")
            return 2
        parity_pipeline.build_release()
    out_dir = args.out_dir or REPO_ROOT / OUT
    side = functools.partial(
        side_argv,
        binary_path(),
        extra=args.extra,
        corpus=corpus,
        kit=kit,
        open_dir=args.open_models,
        packs=args.packs,
    )
    wanted = {s: picks[s] for shown in chosen.values() for s in shown}
    panels = render_films(wanted, out_dir / "panels", side)
    missing = 0
    for name, shown in chosen.items():
        rows = [
            (
                *panels[(picks[s].film, picks[s].tick)],
                scale_box(picks[s].bounds),
                label(s, picks[s]),
            )
            for s in shown
            if (picks[s].film, picks[s].tick) in panels
        ]
        if rows:
            sheet = out_dir / f"{name}.png"
            draw_group_sheet(rows, sheet)
            print(sheet)
        else:
            missing += 1
            sys.stderr.write(f"open_compare: {name}: no film frame rendered\n")
        views = out_dir / f"{name}-views.png"
        which = ["--group", name] if args.group is not None else ["--ids", args.ids]
        views_args = [*which, "--out", str(views), "--no-build", "--props", str(open_dir)]
        if args.packs is not None:
            views_args += ["--packs", args.packs]
        if _prop_sheet().main(views_args) == 0:
            print(views)
        else:
            missing += 1
    return 0 if missing == 0 else 1


@functools.cache
def _prop_sheet() -> Any:
    """The sibling ``prop_sheet`` script, which draws the per-shape views."""
    spec = importlib.util.spec_from_file_location(
        "prop_sheet", Path(__file__).resolve().parent / "prop_sheet.py"
    )
    if spec is None or spec.loader is None:
        raise ImportError("prop_sheet.py not found beside open_compare.py")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


if __name__ == "__main__":
    sys.exit(main())
