"""Shape atlas: each stock shape's game original, open models, film frames and notes on one page.

Usage::

    mise run shape-atlas -- (--ids 0x..,.. | --group G,.. | --all) [--packs P,..] [--films N]
        [--catalog DIR] [--out DIR] [--redraw] [--ref REF ..] [--pr N ..]
        [--no-build] [--archive X.ALL] [--sidata DIR]

Writes ``index.html``, and per id ``<ID>.html`` and the card ``<ID>.png``, under ``--out``
(default ``<data root>/catalog/atlas/``). The output holds renders of game shapes and, from a
local catalogue, their game names: never commit or publish it (``NOTICE.md``).

A film frame is kept only when it shows the shape: not mid-fade, drawn by the game side, and
not hidden on ours. A prop is found by its id; an actor, whose id a render does not record, by
the catalogued box and pixel count. The next film is tried instead, and the page says why each
was passed over. Each candidate is checked on a Mode 13h render of its two sides.

A lane or frame is redrawn when its ``shape-views --hash-only`` hashes differ from the last run's
under ``--out``; ``--redraw`` draws everything, for changes the hashes do not cover.

``--ref`` and ``--pr`` add one lane per commit: the shape as that commit's ``data/open`` and
binary draw it.
That builds and runs the commit's own code, a pull request's included
(:mod:`stunt_reel.worktree_version`).
"""

from __future__ import annotations

import argparse
import csv
import functools
import hashlib
import html
import importlib
import json
import re
import shutil
import struct
import sys
import tempfile
import textwrap
import tomllib
from collections import Counter
from dataclasses import dataclass, field
from pathlib import Path
from typing import Any
lazy from collections.abc import Sequence

from PIL import Image, ImageDraw, ImageFont

from stunt_reel import (
    dataroot,
    open_packs,
    open_props,
    parity_pipeline,
    public_assets,
    worktree_version,
)
from stunt_reel.dataroot import REPO_ROOT
from stunt_reel.images import load_rgb
from stunt_reel.link import binary_locked, binary_path
from stunt_reel.parity_artifacts import (
    LAYER_FIRST_ACTOR,
    LAYER_PROP,
    RenderStore,
    read_page,
)

gh_api: Any = importlib.import_module("gh_api")
open_compare: Any = importlib.import_module("open_compare")
open_gaps: Any = importlib.import_module("open_gaps")
prop_sheet: Any = importlib.import_module("prop_sheet")

#: The open-model tables, which ``shape-views`` reads from the checkout.
OPEN = REPO_ROOT / "data" / "open"
#: The island and film census CSVs.
CENSUS = REPO_ROOT / "work" / "2026-12" / "1928_playone-island-models"
#: The open-model sheet audit's verdicts.
AUDIT = REPO_ROOT / "work" / "2026-12" / "2272_open-model-audit" / "findings.csv"
#: One row per corpus film, with the shape ids it uses.
CORPUS_FILMS = REPO_ROOT / "data" / "films" / "catalogue.csv"
#: The stunt-gen recipe sources, for their doc comments.
RECIPES = REPO_ROOT / "crates" / "stunt-gen" / "src" / "recipes"
#: The default output, under the data root.
OUT = Path("catalog") / "atlas"
#: The views of every lane, and the edge of one view tile.
VIEWS = "top,side,front,back,iso"
TILE = 192
#: Film frames per shape unless ``--films`` says otherwise.
FILMS = 3
#: Ranked films tried for each frame wanted.
TRIES = 3
#: The page a candidate frame is checked on: the catalogue's own, so its boxes compare.
PROBE_PAGE = ("--width", "320", "--height", "200", "--viewport-rows", "185")
#: Full palette brightness in ``render.json``; a page under a quarter of it is mid-fade.
FULL_BRIGHT = 0x8000
FADED = FULL_BRIGHT // 4
#: The least overlap (intersection over union) of a draw's box with the catalogued one for the
#: draw to be the shape, and the least share of the catalogued pixels it must have.
OVERLAP = 0.5
MATCHED = 0.25
#: The least share of the game side's pixels of the shape that ours must show.
SHOWN = 0.1
#: The issues and pull requests listed on a card; its page lists them all.
CARD_ISSUES = 12
#: A table row's longer list is shown as its length.
LIST_SHOWN = 4
#: A card's colours and margins.
BACKGROUND = (24, 24, 24)
TEXT = (235, 235, 235)
HEADING = (255, 200, 90)
MARGIN = 8
LINE = 17
#: A shape id as issue and PR text spells it: ``0x3A80``, ``MODEL_3A80``, or bare ``3A80`` when
#: it has both a digit and a letter, so that a plain number is not read as an id.
MENTION = re.compile(
    r"(?<![0-9A-Za-z])(?:(?:0[xX]|(?i:MODEL_))([0-9A-Fa-f]{4})|"
    r"((?=[0-9A-Fa-f]{0,3}[0-9])(?=[0-9A-Fa-f]{0,3}[A-Fa-f])[0-9A-Fa-f]{4}))(?![0-9A-Za-z])"
)


@dataclass(frozen=True)
class Run:
    """One ``shape-views`` configuration: a lane's slug, and the packs it draws from."""

    slug: str
    open_models: bool
    packs: tuple[str, ...] | None = None
    #: The commit whose binary and ``data/open`` draw the lane, else the current tree's.
    checkout: worktree_version.Checkout | None = None


@dataclass(frozen=True)
class Mapping:
    """A commit's open-model tables, and whether they could be read."""

    checkout: worktree_version.Checkout
    props: dict[int, Any]
    shapes: dict[int, dict[str, str]]
    packs: list[tuple[str, list[Any]]]
    unreadable: bool = False


@dataclass(frozen=True)
class Lane:
    """One shape's lane: what it is called, its run, and why it has no picture when it has none."""

    run: Run
    title: str
    missing: str = ""


@dataclass
class Sighting:
    """What the catalogued films show of a shape."""

    name: str = ""
    films: set[str] = field(default_factory=set)
    #: Each film's best frame, by the film's sha256, in catalogue order.
    frames: dict[str, Any] = field(default_factory=dict)


@dataclass
class Sources:
    """The repository's facts about shapes."""

    props: dict[int, Any]
    prop_rows: dict[int, dict[str, Any]]
    groups: dict[int, str]
    packs: list[tuple[str, list[Any]]]
    pack_rows: dict[str, list[dict[str, Any]]]
    shapes: dict[int, dict[str, str]]
    island: dict[int, dict[str, str]]
    film_census: dict[int, dict[str, str]]
    corpus_films: Counter[int]
    audit: dict[int, list[dict[str, str]]]
    notes: list[str]


@dataclass
class Page:
    """Everything one shape's page and card show."""

    shape: int
    name: str
    lanes: list[tuple[Lane, Path | None]]
    frames: list[tuple[Path, str]]
    frame_note: str
    sections: list[tuple[str, list[str]]]
    issues: list[dict[str, Any]]

    @property
    def ours(self) -> str:
        """What the current lane is: the pack that draws it, ``box`` or ``no open model``."""
        current = next(lane for lane, _ in self.lanes if lane.run.slug == "current")
        return current.title.removeprefix("current: ")

    @property
    def stem(self) -> str:
        """The file stem of the shape's page and card."""
        return f"{self.shape:04X}"


class AtlasError(RuntimeError):
    """A ``shape-views`` run failed."""


def _key(*parts: object) -> str:
    """A cache key over ``parts``."""
    return hashlib.sha256(json.dumps(parts).encode("utf-8")).hexdigest()


class Cache:
    """The keys of what the last runs drew, and each shape's index row, in ``<out>/cache.json``."""

    def __init__(self, out: Path, *, redraw: bool) -> None:
        self.out = out
        self.redraw = redraw
        self.slots: dict[str, Any] = {}
        self.rows: dict[str, Any] = {}
        #: Why each checked frame does not show its shape, ``""`` when it does, by key.
        self.verdicts: dict[str, str] = {}
        try:
            data = json.loads((out / "cache.json").read_text(encoding="utf-8"))
            self.slots = dict(data["slots"])
            self.rows = dict(data["rows"])
            self.verdicts = dict(data.get("verdicts", {}))
        except OSError, ValueError, KeyError, TypeError:
            pass

    def current(self, slot: str, key: str) -> bool:
        """Whether ``slot``, a path under ``out``, already holds what ``key`` names."""
        held = self.slots.get(slot)
        if self.redraw or not isinstance(held, dict) or held.get("key") != key:
            return False
        return not held.get("drawn") or (self.out / slot).is_file()

    def put(self, slot: str, key: str) -> None:
        """Records that ``slot`` was drawn under ``key``, whether or not a file came of it."""
        self.slots[slot] = {"key": key, "drawn": (self.out / slot).is_file()}

    def save(self) -> None:
        """Writes the cache."""
        data = {"slots": self.slots, "rows": self.rows, "verdicts": self.verdicts}
        text = json.dumps(data, sort_keys=True)
        (self.out / "cache.json").write_text(text, encoding="utf-8")


def _shape_id(text: str) -> int:
    """A hex shape id, ``0x`` optional."""
    return int(text.strip(), 16)


def _read_csv(path: Path, key: str, notes: list[str]) -> list[dict[str, str]]:
    """``path``'s rows that have a ``key``; a missing file adds a note and reads as empty."""
    try:
        with path.open(newline="", encoding="utf-8") as handle:
            return [row for row in csv.DictReader(handle) if row.get(key)]
    except OSError:
        notes.append(f"missing {path.name}")
        return []


def default_order(open_dir: Path | None = None) -> list[str]:
    """The shared pack order, less any pack with no table: ``shape-views`` skips those too."""
    packs = (open_dir or OPEN) / "packs"
    return [
        name
        for name in prop_sheet.DEFAULT_PACKS
        if name == prop_sheet.GENERATED or open_packs.pack_files(packs, name)
    ]


def read_mapping(checkout: worktree_version.Checkout, order: list[str] | None) -> Mapping:
    """The tables a commit's lane is labelled from, read with this checkout's readers and default pack order."""
    open_dir = checkout.root / "data" / "open"
    try:
        return Mapping(
            checkout,
            {prop.id: prop for prop in prop_sheet.read_props(open_dir)},
            open_props.read_shapes(open_dir),
            prop_sheet.read_packs(open_dir / "packs", order or default_order(open_dir)),
        )
    except (OSError, TypeError, ValueError, KeyError) as err:
        sys.stderr.write(f"shape-atlas: {checkout.label}: tables unreadable: {err}\n")
        return Mapping(checkout, {}, {}, [], unreadable=True)


def read_sources(order: list[str]) -> Sources:
    """The open-model tables and census files; raises ``ValueError`` on a bad table."""
    notes: list[str] = []
    props = {prop.id: prop for prop in prop_sheet.read_props(OPEN)}
    rows = open_props.read_rows(OPEN)
    census: dict[str, dict[int, dict[str, str]]] = {}
    for name in ("island-shapes.csv", "film-shapes.csv"):
        census[name] = open_gaps.read_census(CENSUS / name)
        if not census[name]:
            notes.append(f"missing {name}")
    corpus_films: Counter[int] = Counter()
    for row in _read_csv(CORPUS_FILMS, "shapes", notes):
        corpus_films.update({_shape_id(token) for token in row["shapes"].split()})
    audit: dict[int, list[dict[str, str]]] = {}
    for row in _read_csv(AUDIT, "id", notes):
        audit.setdefault(_shape_id(row["id"]), []).append(row)
    pack_rows: dict[str, list[dict[str, Any]]] = {}
    for name in order:
        table = open_packs.read_pack(OPEN / "packs", name)
        pack_rows[name] = [*table.get("asset", []), *table.get("recipe", [])]
    return Sources(
        props=props,
        prop_rows={int(row["id"]): row for _, row in rows},
        groups={int(row["id"]): path.stem for path, row in rows},
        packs=prop_sheet.read_packs(OPEN / "packs", order),
        pack_rows=pack_rows,
        shapes=open_props.read_shapes(OPEN),
        island=census["island-shapes.csv"],
        film_census=census["film-shapes.csv"],
        corpus_films=corpus_films,
        audit=audit,
        notes=notes,
    )


def covering(prop: Any, packs: list[tuple[str, list[Any]]]) -> list[tuple[str, str]]:
    """``(pack, model)`` of each pack that covers ``prop``, in order: the first one draws it."""
    found = []
    for name, rows in packs:
        cell = prop_sheet.mapped_cells([(name, rows)], [prop])[0]
        if cell.source != "box":
            found.append((name, cell.model))
        elif name == prop_sheet.GENERATED and (prop.sprite or prop.flat):
            found.append((name, "sprite" if prop.sprite else "flat"))
    return found


def mapped(
    shape: int,
    props: dict[int, Any],
    shapes: dict[int, dict[str, str]],
    packs: list[tuple[str, list[Any]]],
) -> tuple[str, str]:
    """What the tables draw a shape as, and why its lane has no picture when it has none.

    An id with no ``props/`` row is never called an open model: ``shape-views`` draws it as its
    ``shapes.csv`` box, or keeps the game shape.
    """
    prop = props.get(shape)
    if prop is None:
        if shapes.get(shape, {}).get("min_x"):
            return "box (the shapes.csv catch-all)", ""
        return "no open model", "no open model"
    found = covering(prop, packs)
    if not found:
        return "box (no pack draws this row)", ""
    return f"{found[0][0]} ({found[0][1]})", ""


def shape_lanes(
    shape: int,
    sources: Sources,
    order: tuple[str, ...] | None,
    versions: list[Mapping] | None = None,
) -> list[Lane]:
    """The game lane, the current open model's, one per commit and one per covering pack."""
    game = Lane(Run("game", open_models=False), "game original")
    label, missing = mapped(shape, sources.props, sources.shapes, sources.packs)
    run = Run("current", open_models=True, packs=order)
    lanes = [game, Lane(run, f"current: {label}", missing)]
    for version in versions or []:
        theirs, absent = mapped(shape, version.props, version.shapes, version.packs)
        if version.unreadable:
            theirs, absent = "tables unreadable by this checkout", ""
        checkout = version.checkout
        run = Run(checkout.slug, open_models=True, packs=order, checkout=checkout)
        lanes.append(Lane(run, f"{checkout.label}: {theirs}", absent))
    prop = sources.props.get(shape)
    if prop is None:
        return lanes
    return lanes + [
        Lane(Run(f"pack-{name}", open_models=True, packs=(name,)), f"pack {name} ({model})")
        for name, model in covering(prop, sources.packs)
    ]


def _views(
    archive: Path,
    ids: list[int],
    run: Run,
    out: Path,
    sidata: Path | None,
    *,
    hash_only: bool,
) -> dict[str, Any]:
    """Runs ``shape-views`` for ``ids`` (all of the archive when empty) and reads its manifest."""
    if ids:
        argv = prop_sheet.views_argv(
            archive,
            ids,
            out,
            open_models=run.open_models,
            packs=run.packs,
            views=VIEWS,
            tile=TILE,
            sidata=sidata,
        )
    else:
        argv = [str(binary_path()), "shape-views", "--archive", str(archive), "--out", str(out)]
        if sidata is not None:
            argv += ["--sidata", str(sidata)]
    if hash_only:
        argv.append("--hash-only")
    if run.checkout is None:
        code, tail = parity_pipeline.run_command(argv)
    else:
        # The working directory is what makes the binary read that commit's data/open.
        argv[0] = str(run.checkout.binary)
        code, tail = worktree_version.run(argv, run.checkout.root)
    if code != 0:
        raise AtlasError(f"shape-views for the {run.slug} lane exited {code}:\n{tail.strip()}")
    manifest: dict[str, Any] = json.loads((out / "manifest.json").read_text(encoding="utf-8"))
    return manifest


def draw_lanes(
    lanes: dict[int, list[Lane]],
    archive: Path,
    universe: dict[str, Any],
    cache: Cache,
    work: Path,
    sidata: Path | None,
) -> tuple[dict[tuple[int, str], str], int, dict[str, str]]:
    """Draws every lane whose hashes changed.

    Returns each lane's key by ``(shape, slug)``, how many lanes were drawn, and the error of
    each commit's lane that ``shape-views`` failed on, by slug. ``universe`` is the game run's
    manifest rows of every archive shape, by hex id.
    A commit's lane is keyed by its SHA and the game shape's hash, not by hashes of its own:
    the commit fixes its models, and its binary may predate ``--hash-only``.
    """
    wanted: dict[Run, list[int]] = {}
    for shape, own in lanes.items():
        for lane in own:
            if not lane.missing and f"{shape:04X}" in universe:
                wanted.setdefault(lane.run, []).append(shape)
    keys: dict[tuple[int, str], str] = {}
    drawn = 0
    failures: dict[str, str] = {}
    for run, ids in wanted.items():
        shapes, palette = universe, None
        commit = run.checkout.version.sha if run.checkout else None
        if run.open_models and commit is None:
            folder = work / f"hash-{run.slug}"
            manifest = _views(archive, ids, run, folder, sidata, hash_only=True)
            shapes = {row["id"]: row for row in manifest["shapes"]}
            palette = manifest.get("island_palette_hash")
        todo = []
        for shape in ids:
            row = shapes.get(f"{shape:04X}", {})
            key = _key(
                run.slug,
                run.packs,
                VIEWS,
                TILE,
                row.get("geometry_hash"),
                row.get("error"),
                palette,
                commit,
            )
            keys[shape, run.slug] = key
            if not cache.current(lane_slot(shape, run.slug), key):
                todo.append(shape)
        if not todo:
            continue
        print(f"shape-atlas: drawing {len(todo)} shapes of the {run.slug} lane", flush=True)
        folder = work / f"draw-{run.slug}"
        try:
            _views(archive, todo, run, folder, sidata, hash_only=False)
        except AtlasError as err:
            if run.checkout is None:
                raise
            failures[run.slug] = str(err)
            for shape in todo:
                (cache.out / lane_slot(shape, run.slug)).unlink(missing_ok=True)
            continue
        for shape in todo:
            slot = lane_slot(shape, run.slug)
            target = cache.out / slot
            png = folder / f"{shape:04X}.png"
            if png.is_file():
                target.parent.mkdir(exist_ok=True)
                shutil.copyfile(png, target)
            else:
                target.unlink(missing_ok=True)
            cache.put(slot, keys[shape, run.slug])
        drawn += len(todo)
        cache.save()
    return keys, drawn, failures


def lane_slot(shape: int, slug: str) -> str:
    """Where a lane's picture sits under the output."""
    return f"lanes/{shape:04X}-{slug}.png"


def read_catalogue(directory: Path, ids: set[int]) -> tuple[dict[int, Sighting], str, bool]:
    """What the catalogues under ``directory`` (vault and ``films/*``) show of ``ids``.

    Returns the sightings, a note that is empty unless a catalogue is missing or unreadable, and
    whether any catalogue was read.
    Each film counts once, by content hash, and keeps its frame that shows the shape whole, then
    biggest.
    """
    paths = sorted(
        p for p in [directory / "shapes.json", *directory.glob("films/*/shapes.json")] if p.exists()
    )
    if not paths:
        return {}, f"no shape catalogue under {directory} (mise run shape-catalog)", False
    seen: dict[int, Sighting] = {}
    bad = 0
    for path in paths:
        try:
            catalog = json.loads(path.read_text(encoding="utf-8"))
            if int(catalog.get("schema", 0)) < open_compare.MIN_SCHEMA:
                bad += 1
                continue
            _add_catalogue(catalog, ids, seen)
        except OSError, ValueError, KeyError, TypeError:
            bad += 1
    note = f"{bad} of {len(paths)} shape catalogues unreadable or too old" if bad else ""
    return seen, note, bad < len(paths)


def catalogue_commit(directory: Path) -> str:
    """A note naming the commit in the catalogue's ``provenance.toml`` (HEAD at its last run), or ``""``."""
    try:
        record = tomllib.loads((directory / "provenance.toml").read_text(encoding="utf-8"))
        commit = str(record["built_from_commit"])
    except OSError, ValueError, KeyError:
        return ""
    return f"shape catalogue last recorded at commit {commit[:12]}" if commit else ""


def _add_catalogue(catalog: dict[str, Any], ids: set[int], seen: dict[int, Sighting]) -> None:
    """Folds one catalogue into ``seen``."""
    films = {film["name"]: film for film in catalog.get("films", [])}
    for row in catalog.get("shapes", []):
        shape = int(row["id"], 16)
        if shape not in ids:
            continue
        sighting = seen.setdefault(shape, Sighting())
        sighting.name = sighting.name or str(row.get("name") or "")
        for shown in row.get("films", []):
            film = films.get(shown["film"])
            if film is None or not (shown.get("pixel_ticks") or shown.get("ticks_visible")):
                continue
            sha = str(film.get("sha256") or film["path"])
            sighting.films.add(sha)
            tick, box = shown.get("peak_tick"), shown.get("peak_bounds")
            if tick is None or box is None:
                continue
            pixels = int(shown.get("peak_tick_pixels") or 0)
            whole = bool(shown.get("peak_whole"))
            held = sighting.frames.get(sha)
            if held is not None and (held.whole, held.pixels) >= (whole, pixels):
                continue
            path = Path(film["path"])
            x0, y0, x1, y1 = (int(v) for v in box)
            sighting.frames[sha] = open_compare.Pick(
                path if path.is_absolute() else REPO_ROOT / path,
                int(tick),
                (x0, y0, x1, y1),
                pixels,
                whole,
                0,
            )


def top_frames(sighting: Sighting, count: int) -> tuple[list[tuple[str, Any]], int]:
    """The ``count`` best ``(sha, frame)`` of films on this machine: whole first, then pixels.

    Also how many better films were passed over because their file is missing.
    """
    ranked = sorted(sighting.frames.items(), key=lambda item: (not item[1].whole, -item[1].pixels))
    chosen: list[tuple[str, Any]] = []
    absent = 0
    for sha, pick in ranked:
        if len(chosen) == count:
            break
        if pick.film.is_file():
            chosen.append((sha, pick))
        else:
            absent += 1
    return chosen, absent


def frame_slot(shape: int, rank: int) -> str:
    """Where a shape's ``rank``-th film frame pair sits under the output."""
    return f"frames/{shape:04X}-{rank}.png"


@dataclass(frozen=True)
class Probe:
    """One side's Mode 13h page: its palette brightness and its planes, a value per pixel."""

    brightness: int
    width: int
    layers: Sequence[int]
    words: Sequence[int]
    indices: bytes


def read_probe(folder: Path, tick: int) -> Probe:
    """The page of ``--at-ticks`` *tick* in the render store at *folder*."""
    store = RenderStore(folder)
    page = read_page(store, tick)
    return Probe(
        next(e.palette.brightness for e in store.record.ticks if e.tick == tick),
        page.geometry.width,
        page.layers,
        struct.unpack(f"<{len(page.indices)}H", store.shapes(tick)),
        page.indices,
    )


def shape_draws(probe: Probe, shape: int) -> dict[tuple[int, int], list[int]]:
    """The draws on a page that could be *shape*: ``[x0, y0, x1, y1, pixels]`` by (layer, word).

    A prop names its shape in the word. An actor's layer is its draw number, which does not say
    the shape, so every actor is listed; its index 0 pixels are its shadow and are left out.
    """
    draws: dict[tuple[int, int], list[int]] = {}
    planes = zip(probe.layers, probe.words, probe.indices, strict=True)
    for pixel, (layer, word, index) in enumerate(planes):
        if layer == LAYER_PROP and word == shape + 1:
            key = (layer, word)
        elif layer >= LAYER_FIRST_ACTOR and index:
            key = (layer, 0)
        else:
            continue
        y, x = divmod(pixel, probe.width)
        box = draws.setdefault(key, [x, y, x, y, 0])
        box[0], box[1] = min(box[0], x), min(box[1], y)
        box[2], box[3] = max(box[2], x), max(box[3], y)
        box[4] += 1
    return draws


def _overlap(a: Sequence[int], b: Sequence[int]) -> float:
    """Intersection over union of two inclusive boxes."""

    def area(x0: int, y0: int, x1: int, y1: int) -> int:
        return max(x1 - x0 + 1, 0) * max(y1 - y0 + 1, 0)

    both = area(max(a[0], b[0]), max(a[1], b[1]), min(a[2], b[2]), min(a[3], b[3]))
    return both / (area(*a[:4]) + area(*b[:4]) - both)


def match_draws(
    draws: dict[tuple[int, int], list[int]], bounds: Sequence[int], pixels: int
) -> tuple[list[tuple[int, int]], int]:
    """The draws that are the catalogued shape, and their pixels; none when no draw fits.

    The catalogue's box and pixel count cover every instance of a shape, so the draws inside
    the box are also tried together.
    """
    x0, y0, x1, y1 = bounds
    inside = [
        key
        for key, (a, b, c, d, _) in draws.items()
        if a >= x0 - 1 and b >= y0 - 1 and c <= x1 + 1 and d <= y1 + 1
    ]
    fits = []
    for group in [[key] for key in draws] + ([inside] if len(inside) > 1 else []):
        boxes = [draws[key] for key in group]
        union = [
            *(min(box[i] for box in boxes) for i in (0, 1)),
            *(max(box[i] for box in boxes) for i in (2, 3)),
        ]
        total = sum(box[4] for box in boxes)
        if total >= pixels * MATCHED and _overlap(union, bounds) >= OVERLAP:
            fits.append((abs(total - pixels), group, total))
    if not fits:
        return [], 0
    _, group, total = min(fits, key=lambda fit: fit[0])
    return group, total


def why_unshown(shape: int, pick: Any, game: Probe, ours: Probe) -> str:
    """Why the pages at *pick* do not show *shape*, or ``""`` when they do."""
    if game.brightness < FADED:
        return "the film is mid-fade"
    keys, pixels = match_draws(shape_draws(game, shape), pick.bounds, pick.pixels)
    if not keys:
        return "the game side does not draw it where the catalogue does"
    theirs = shape_draws(ours, shape)
    if sum(theirs[key][4] for key in keys if key in theirs) < pixels * SHOWN:
        return "ours hides it (another open model is in front, or nothing is drawn)"
    return ""


def choose_frames(
    candidates: dict[int, list[tuple[str, Any]]],
    lane_keys: dict[tuple[int, str], str],
    cache: Cache,
    work: Path,
    side: Any,
    count: int,
) -> tuple[dict[int, list[tuple[str, Any]]], dict[int, list[str]], Counter[int]]:
    """The first *count* of each shape's ranked frames that show it.

    Also each shape's passed-over frames with their reason, and its count of frames that failed
    to render; ``passed``, ``failed`` and the chosen are the frames walked, a prefix of
    *candidates*. A verdict is cached under the shape's own lane keys.
    """
    probe_side = functools.partial(side, look=(), page=PROBE_PAGE)
    chosen: dict[int, list[tuple[str, Any]]] = {shape: [] for shape in candidates}
    passed: dict[int, list[str]] = {shape: [] for shape in candidates}
    failed: Counter[int] = Counter()
    queue = dict(candidates)
    rounds = 0
    while True:
        batch: list[tuple[int, str, Any, str]] = []
        for shape, rest in queue.items():
            take = count - len(chosen[shape])
            queue[shape] = rest[take:]
            for sha, pick in rest[:take]:
                key = _key(
                    sha,
                    shape,
                    pick.tick,
                    pick.bounds,
                    pick.pixels,
                    lane_keys.get((shape, "game")),
                    lane_keys.get((shape, "current")),
                )
                batch.append((shape, sha, pick, key))
        if not batch:
            return chosen, passed, failed
        rounds += 1
        todo: dict[Path, list[tuple[int, Any, str]]] = {}
        for shape, _, pick, key in batch:
            if cache.redraw or key not in cache.verdicts:
                todo.setdefault(pick.film, []).append((shape, pick, key))
        for number, (film, wanted) in enumerate(sorted(todo.items()), 1):
            print(f"shape-atlas: checking film {number} of {len(todo)}: {film.name}", flush=True)
            ticks = sorted({open_compare.shown_tick(pick.tick) for _, pick, _ in wanted})
            folder = work / f"probe-{rounds}-{number}"
            dirs = open_compare.run_sides(film, ticks, folder, probe_side)
            for shape, pick, key in wanted:
                if dirs is None:
                    cache.verdicts.pop(key, None)
                    continue
                tick = open_compare.shown_tick(pick.tick)
                pages = [read_probe(folder, tick) for folder in dirs]
                cache.verdicts[key] = why_unshown(shape, pick, *pages)
            shutil.rmtree(folder, ignore_errors=True)
        cache.save()
        for shape, sha, pick, key in batch:
            reason = cache.verdicts.get(key)
            if reason is None:
                failed[shape] += 1
            elif reason:
                passed[shape].append(f"{pick.film.name} tick {pick.tick}: {reason}")
            else:
                chosen[shape].append((sha, pick))


def _frame_setup(root: Path, packs: str | None) -> tuple[Any, str]:
    """The side renderer for film frames, or ``None`` and why frames cannot be drawn."""
    kit = root / public_assets.INTO
    if not (kit / "PLAYONE.EXE").is_file():
        return None, f"film frames need the kit at {kit} ({open_compare.KIT_FETCH})"
    try:
        corpus = dataroot.require_corpus(root)
    except dataroot.SharedDataError as err:
        return None, f"film frames need the corpus: {err}"
    side = functools.partial(
        open_compare.side_argv,
        binary_path(),
        extra=[],
        corpus=corpus,
        kit=kit,
        packs=packs,
    )
    return side, ""


def draw_frames(
    chosen: dict[int, list[tuple[str, Any]]],
    lane_keys: dict[tuple[int, str], str],
    cache: Cache,
    work: Path,
    side: Any,
) -> tuple[int, set[str], Counter[int]]:
    """Draws each chosen frame whose film, caption or lane keys changed, one film at a time.

    ``side`` is ``None`` when frames cannot be drawn. Returns how many pairs were drawn, the
    slots that are current, and each shape's count of frames that failed to render.
    """
    todo: dict[Path, list[tuple[str, str, int, Any]]] = {}
    current: set[str] = set()
    failed: Counter[int] = Counter()
    for shape, frames in chosen.items():
        for rank, (sha, pick) in enumerate(frames):
            slot = frame_slot(shape, rank)
            key = _key(
                sha,
                open_compare.label(shape, pick),
                open_compare.shown_tick(pick.tick),
                pick.bounds,
                lane_keys.get((shape, "game")),
                lane_keys.get((shape, "current")),
                VIEWS,
                TILE,
            )
            if cache.current(slot, key):
                current.add(slot)
            elif side is not None:
                todo.setdefault(pick.film, []).append((slot, key, shape, pick))
    drawn = 0
    for number, (film, wanted) in enumerate(sorted(todo.items()), 1):
        print(f"shape-atlas: film {number} of {len(todo)}: {film.name}", flush=True)
        picks = dict(enumerate(pick for _, _, _, pick in wanted))
        panels = open_compare.render_films(picks, work / "panels", side)
        for slot, key, shape, pick in wanted:
            pair = panels.get((pick.film, pick.tick))
            if pair is None:
                failed[shape] += 1
                (cache.out / slot).unlink(missing_ok=True)
                continue
            row = (*pair, open_compare.scale_box(pick.bounds), open_compare.label(shape, pick))
            open_compare.draw_group_sheet([row], cache.out / slot)
            cache.put(slot, key)
            current.add(slot)
            drawn += 1
        cache.save()
    return drawn, current, failed


def issue_listing(out: Path) -> tuple[list[dict[str, Any]], str]:
    """Every issue and pull request with its body, from one listing cached in ``out``.

    Returns them and a note, empty unless ``gh`` failed.
    """
    cached = out / "issues.json"
    try:
        items: list[dict[str, Any]] = []
        page = 1
        while True:
            batch = gh_api.gh_json(
                "api",
                f"repos/{{owner}}/{{repo}}/issues?state=all&per_page=100&page={page}",
                cwd=REPO_ROOT,
            )
            items += [
                {
                    "number": item["number"],
                    "title": item["title"],
                    "state": item["state"],
                    "pr": "pull_request" in item,
                    "url": item["html_url"],
                    "body": item.get("body") or "",
                }
                for item in batch
            ]
            if len(batch) < 100:
                break
            page += 1
    except (gh_api.GhError, OSError, KeyError, TypeError) as err:
        try:
            return json.loads(cached.read_text(encoding="utf-8")), (
                f"issues and PRs are from an earlier run; gh failed: {err}"
            )
        except OSError, ValueError:
            return [], f"no issue or PR listing; gh failed: {err}"
    cached.write_text(json.dumps(items), encoding="utf-8")
    return items, ""


def mentions(items: list[dict[str, Any]], ids: set[int]) -> dict[int, list[dict[str, Any]]]:
    """The issues and PRs whose title or body spells each of ``ids``, newest first."""
    found: dict[int, list[dict[str, Any]]] = {}
    for item in sorted(items, key=lambda entry: -entry["number"]):
        text = f"{item['title']}\n{item['body']}"
        named = {int(a or b, 16) for a, b in MENTION.findall(text)}
        for shape in named & ids:
            found.setdefault(shape, []).append(item)
    return found


def _doc_block(lines: list[str], end: int) -> list[str]:
    """The ``///`` lines directly above ``lines[end]``, attributes skipped."""
    block: list[str] = []
    for line in reversed(lines[:end]):
        text = line.strip()
        if text.startswith("///"):
            block.append(text.removeprefix("///").strip())
        elif not text.startswith("#["):
            break
    return block[::-1]


def recipe_docs(recipe: str, kind: str | None) -> list[str]:
    """The recipe module's ``//!`` header and its ``Kind`` variant's ``///`` comment."""
    folder = RECIPES / recipe
    files = sorted(folder.glob("*.rs")) if folder.is_dir() else [RECIPES / f"{recipe}.rs"]
    head = folder / "mod.rs" if folder.is_dir() else files[0]
    if not head.is_file():
        return [f"no recipe source for {recipe}"]
    docs = []
    for line in head.read_text(encoding="utf-8").splitlines():
        if not line.startswith("//!"):
            break
        docs.append(line.removeprefix("//!").strip())
    if kind is None:
        return docs
    variant = "".join(word.capitalize() for word in kind.split("_"))
    opening = re.compile(r"\s*pub enum Kind\b")
    named = re.compile(rf"\s+{variant}\b")
    for path in [head, *files]:
        lines = path.read_text(encoding="utf-8").splitlines()
        inside = False
        for number, line in enumerate(lines):
            if opening.match(line):
                inside = True
            elif inside and line.startswith("}"):
                break
            elif inside and named.match(line):
                return [*docs, "", f"{kind}: {' '.join(_doc_block(lines, number))}"]
    return docs


def _fields(row: dict[str, Any]) -> str:
    """A table row's set fields as ``key=value``; ids in hex."""
    shown = []
    for key, value in row.items():
        if value in ("", None):
            continue
        if key == "id" and isinstance(value, int):
            shown.append(f"id=0x{value:04X}")
        elif key == "ids" or (isinstance(value, list) and len(value) > LIST_SHOWN):
            shown.append(f"{key}: {len(value)} entries")
        else:
            shown.append(f"{key}={value}")
    return ", ".join(shown)


def _audit_line(row: dict[str, str]) -> str:
    """One audit verdict: who gave it, and what the grader saw of the game shape and of ours."""
    by = [
        f"grader {row['grader']}",
        row["checked"],
        f"issue #{row['issue']}" if row["issue"] else "",
    ]
    return (
        f"{row['verdict']} ({', '.join(part for part in by if part)}); "
        f"game: {row['game_shape']}; ours: {row['ours']}"
    )


def sections(
    shape: int, sources: Sources, sighting: Sighting, catalogue_note: str, *, catalogued: bool
) -> list[tuple[str, list[str]]]:
    """The derived text of one shape: its rows, docs, census figures and audit."""
    rows: list[str] = []
    docs: list[str] = []
    prop_row = sources.prop_rows.get(shape)
    if prop_row is None:
        rows.append("no props/ row")
    else:
        rows.append(f"props/{sources.groups[shape]}.toml: {_fields(prop_row)}")
    for pack, pack_rows in sources.pack_rows.items():
        for row in pack_rows:
            if row.get("dress") or shape not in (row.get("id"), *row.get("ids", [])):
                continue
            rows.append(f"pack {pack}: {_fields(row)}")
            if "recipe" in row:
                docs += recipe_docs(row["recipe"], row.get("params", {}).get("kind"))
    census = []
    if catalogue_note:
        census.append(catalogue_note)
    if sighting.films:
        census.append(f"shape catalogue: on screen in {len(sighting.films)} film(s)")
    elif catalogued:
        census.append("shape catalogue: not on screen in catalogued films")
    if CORPUS_FILMS.is_file():
        census.append(
            "corpus .FLM files that create it (data/films/catalogue.csv): "
            f"{sources.corpus_films[shape]}"
        )
    for title, table in (
        ("shapes.csv", sources.shapes),
        ("island census", sources.island),
        ("film census", sources.film_census),
    ):
        entry = table.get(shape)
        shown = (
            _fields({k: v for k, v in entry.items() if k not in ("id", "shape")}) if entry else ""
        )
        census.append(f"{title}: {shown or 'no row'}")
    audit = [_audit_line(row) for row in sources.audit.get(shape, [])]
    found = [
        ("Open-model rows", rows),
        ("Recipe", docs),
        ("Census", census),
        ("Audit (#2272 sheets; may predate the current model)", audit or ["no audit verdict"]),
    ]
    return [(title, lines) for title, lines in found if lines]


def _issue_line(item: dict[str, Any]) -> str:
    """One issue or PR as a text line."""
    kind = "PR" if item["pr"] else "issue"
    return f"{kind} #{item['number']} ({item['state']}): {item['title']}"


def _title(page: Page) -> str:
    """The page's heading: id, and the game's name when the local catalogue has it."""
    return f"0x{page.stem}  {page.name or '(game name not in the local catalogue)'}"


def draw_card(page: Page, out: Path) -> None:
    """Writes ``<out>/<ID>.png``: the page as one picture."""
    width = TILE * len(VIEWS.split(","))
    font = ImageFont.load_default(size=13)
    blocks: list[tuple[str, tuple[int, int, int]] | Image.Image] = []

    def text(line: str, colour: tuple[int, int, int] = TEXT) -> None:
        wrapped = textwrap.wrap(line, (width - 2 * MARGIN) // 7, subsequent_indent="    ")
        blocks.extend((part, colour) for part in wrapped or [""])

    text(_title(page), HEADING)
    for lane, png in page.lanes:
        text(f"{lane.title}   [{VIEWS.replace(',', ', ')}]", HEADING)
        if png is None:
            text(lane.missing or "no picture")
        else:
            blocks.append(load_rgb(png))
    text(f"Film frames: game (left), ours (right): {page.ours}", HEADING)
    if page.frame_note:
        text(page.frame_note)
    for png, _ in page.frames:
        image = load_rgb(png)
        height = image.height * width // image.width
        blocks.append(image.resize((width, height), Image.Resampling.LANCZOS))
    listed = [_issue_line(item) for item in page.issues[:CARD_ISSUES]]
    if len(page.issues) > CARD_ISSUES:
        listed.append(f"+{len(page.issues) - CARD_ISSUES} more on the page")
    for heading, lines in [*page.sections, ("Issues and PRs", listed or ["none name this id"])]:
        text(heading, HEADING)
        for line in lines:
            text(line)

    heights = [b.height + 4 if isinstance(b, Image.Image) else LINE for b in blocks]
    card = Image.new("RGB", (width, sum(heights) + 2 * MARGIN), BACKGROUND)
    draw = ImageDraw.Draw(card)
    top = MARGIN
    for block, height in zip(blocks, heights, strict=True):
        if isinstance(block, Image.Image):
            card.paste(block, (0, top))
        else:
            draw.text((MARGIN, top), block[0], font=font, fill=block[1])
        top += height
    card.save(out / f"{page.stem}.png")


_STYLE = """<style>
body{background:#181818;color:#ebebeb;font:14px sans-serif;margin:16px}
a{color:#8cc8ff} h2,h3{color:#ffc85a} img{max-width:100%;image-rendering:pixelated}
table{border-collapse:collapse} td,th{border:1px solid #444;padding:4px 8px;vertical-align:middle}
.thumb{width:96px;height:96px;background-size:480px auto;background-position:-384px 0}
input{font-size:14px;padding:4px;width:30em} li{margin:2px 0}
</style>"""


def write_page(page: Page, out: Path) -> None:
    """Writes ``<out>/<ID>.html``."""
    e = html.escape
    parts = [
        f"<!doctype html><meta charset=utf-8><title>0x{page.stem}</title>{_STYLE}",
        f"<p><a href=index.html>index</a> | <a href={page.stem}.png>card</a></p>",
        f"<h2>{e(_title(page))}</h2>",
    ]
    for lane, png in page.lanes:
        parts.append(f"<h3>{e(lane.title)}</h3><p>views: {VIEWS.replace(',', ', ')}</p>")
        if png is None:
            parts.append(f"<p>{e(lane.missing or 'no picture')}</p>")
        else:
            parts.append(f'<img src="{png.relative_to(out).as_posix()}">')
    parts.append(f"<h3>Film frames: game, ours: {e(page.ours)}</h3>")
    if page.frame_note:
        parts.append(f"<p>{e(page.frame_note)}</p>")
    parts += [
        f'<figure><img src="{png.relative_to(out).as_posix()}">'
        f"<figcaption>{e(caption)}</figcaption></figure>"
        for png, caption in page.frames
    ]
    for heading, lines in page.sections:
        items = "".join(f"<li>{e(line)}</li>" for line in lines if line)
        parts.append(f"<h3>{e(heading)}</h3><ul>{items}</ul>")
    links = "".join(
        f'<li><a href="{e(item["url"])}">{e(_issue_line(item))}</a></li>' for item in page.issues
    )
    parts.append(f"<h3>Issues and PRs</h3><ul>{links or '<li>none name this id</li>'}</ul>")
    (out / f"{page.stem}.html").write_text("\n".join(parts) + "\n", encoding="utf-8")


def index_row(
    page: Page, sources: Sources, sighting: Sighting, *, catalogued: bool
) -> dict[str, Any]:
    """The index's row for ``page``."""
    prop = sources.props.get(page.shape)
    island = sources.island.get(page.shape, {})
    pictures = {lane.run.slug: png for lane, png in page.lanes if png is not None}
    return {
        "group": sources.groups.get(page.shape, ""),
        "generator": page.ours,
        "family": prop.family if prop is not None else "",
        "films": str(len(sighting.films)) if catalogued else "?",
        "island": f"{island['near']} near, {island['far']} far" if island else "",
        "audit": ", ".join(row["verdict"] for row in sources.audit.get(page.shape, [])),
        "issues": [
            [item["number"], item["url"]]
            for item in page.issues
            if item["state"] == "open" and not item["pr"]
        ],
        "thumbs": [
            png.relative_to(png.parents[1]).as_posix() if (png := pictures.get(slug)) else ""
            for slug in ("game", "current")
        ],
    }


def write_index(rows: dict[str, Any], out: Path, notes: list[str]) -> None:
    """Writes ``<out>/index.html``: a filterable row for every shape generated into ``out``."""
    e = html.escape
    columns = ("group", "generator", "family", "films", "island", "audit")
    parts = [
        f"<!doctype html><meta charset=utf-8><title>shape atlas</title>{_STYLE}",
        f"<h2>Shape atlas ({len(rows)} shapes)</h2>",
        *(f"<p>{e(note)}</p>" for note in notes),
        '<p><input id=q placeholder="filter: words that must all appear in a row"></p>',
        "<table><thead><tr><th>id</th><th>game</th><th>ours</th><th>group</th><th>generator</th>",
        "<th>family</th><th>films</th><th>island placements</th><th>audit</th>",
        "<th>open issues</th></tr></thead><tbody>",
    ]
    for stem, row in sorted(rows.items()):
        thumbs = "".join(
            f"<td><div class=thumb style=\"background-image:url('{path}')\"></div></td>"
            if path
            else "<td></td>"
            for path in row["thumbs"]
        )
        cells = "".join(f"<td>{e(row[name])}</td>" for name in columns)
        issues = " ".join(f'<a href="{e(url)}">#{number}</a>' for number, url in row["issues"])
        parts.append(
            f"<tr><td><a href={stem}.html>0x{stem}</a></td>{thumbs}{cells}<td>{issues}</td></tr>"
        )
    parts.append(
        "</tbody></table><script>"
        "document.getElementById('q').oninput=function(){"
        "const words=this.value.toLowerCase().split(/\\s+/);"
        "for(const r of document.querySelectorAll('tbody tr')){"
        "const t=r.textContent.toLowerCase();"
        "r.hidden=!words.every(w=>t.includes(w))}}</script>"
    )
    (out / "index.html").write_text("\n".join(parts) + "\n", encoding="utf-8")


def parse_args(argv: list[str] | None = None) -> argparse.Namespace:
    """The ``shape-atlas`` arguments."""

    def names(text: str) -> list[str]:
        return [item.strip() for item in text.split(",") if item.strip()]

    def ids(text: str) -> list[int]:
        try:
            return [_shape_id(item) for item in names(text)]
        except ValueError as err:
            raise argparse.ArgumentTypeError(f"ids are hex like 0x7F08: {err}") from err

    parser = argparse.ArgumentParser(
        description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter
    )
    which = parser.add_mutually_exclusive_group(required=True)
    which.add_argument("--ids", type=ids, help="0x..[,0x..]: shape ids")
    which.add_argument("--group", type=names, help="G[,G]: group file stems under data/open/props")
    which.add_argument(
        "--all", action="store_true", help="every open-model row and every other archive shape"
    )
    parser.add_argument("--packs", type=names, help="shape-pack order (default the shared order)")
    parser.add_argument("--films", type=int, default=FILMS, help=f"film frames per shape ({FILMS})")
    parser.add_argument(
        "--catalog", type=Path, help="shape catalogue (default <data root>/catalog/shapes)"
    )
    parser.add_argument("--out", type=Path, help="output (default <data root>/catalog/atlas)")
    parser.add_argument("--redraw", action="store_true", help="draw everything again")
    parser.add_argument(
        "--ref",
        nargs="+",
        action="extend",
        default=[],
        help="add a lane per commit; builds and runs that commit's code",
    )
    parser.add_argument(
        "--pr",
        nargs="+",
        action="extend",
        default=[],
        type=int,
        help="add a lane per pull request head; builds and runs the pull request's code",
    )
    parser.add_argument("--no-build", action="store_true", help="reuse the release binary")
    parser.add_argument("--archive", type=Path, default=REPO_ROOT / prop_sheet.SUPERSET)
    parser.add_argument("--sidata", type=Path, help="directory searched first for ANCHORPT.DAT")
    parser.add_argument("--data-root", type=Path, help="data root (default the configured one)")
    return parser.parse_args(argv)


def main(argv: list[str] | None = None) -> int:
    """Writes the atlas; 0 on success, 1 on a failed build or render, 2 on bad input."""
    args = parse_args(argv)
    root = dataroot.data_root_flag(args.data_root)
    out = (args.out or root / OUT).resolve()
    archive = args.archive.resolve()
    sidata = args.sidata.resolve() if args.sidata else None
    try:
        order = args.packs or default_order()
        sources = read_sources(order)
        if args.group:
            ids = set().union(*open_compare.group_ids(OPEN, args.group).values())
        else:
            ids = set(args.ids or ())
    except (OSError, TypeError, ValueError) as err:
        sys.stderr.write(f"shape-atlas: {err}\n")
        return 2
    if not archive.is_file():
        sys.stderr.write(
            f"shape-atlas: no archive {archive} (run mise run film:archive -- superset)\n"
        )
        return 2
    try:
        commits = worktree_version.resolve(REPO_ROOT, args.ref, args.pr)
    except dataroot.SharedDataError as err:
        sys.stderr.write(f"shape-atlas: {err}\n")
        return 2
    if not args.no_build:
        if binary_locked(binary_path()):
            sys.stderr.write("shape-atlas: release binary is in use; rerun with --no-build\n")
            return 2
        try:
            parity_pipeline.build_release()
        except parity_pipeline.CommandError as err:
            sys.stderr.write(f"shape-atlas: {err}\n")
            return 1
    packs = tuple(args.packs) if args.packs else None
    versions = []
    try:
        for commit in commits:
            print(
                f"shape-atlas: preparing {commit.name} ({commit.sha[:7]}); "
                "this runs that commit's code",
                flush=True,
            )
            checkout = worktree_version.prepare(REPO_ROOT, commit, build=not args.no_build)
            versions.append(read_mapping(checkout, args.packs))
    except dataroot.SharedDataError as err:
        sys.stderr.write(f"shape-atlas: {err}\n")
        return 2
    except worktree_version.BuildError as err:
        sys.stderr.write(f"shape-atlas: {err}\n")
        return 1
    out.mkdir(parents=True, exist_ok=True)
    cache = Cache(out, redraw=args.redraw)
    try:
        with tempfile.TemporaryDirectory(prefix="shape-atlas-") as temp:
            work = Path(temp)
            game = Run("game", open_models=False)
            manifest = _views(archive, [], game, work / "hash-game", sidata, hash_only=True)
            universe = {row["id"]: row for row in manifest["shapes"]}
            if args.all:
                ids = set(sources.props) | {int(stem, 16) for stem in universe}
            lanes = {shape: shape_lanes(shape, sources, packs, versions) for shape in sorted(ids)}
            lane_keys, drawn, broken = draw_lanes(lanes, archive, universe, cache, work, sidata)
            catalog = args.catalog or root / open_compare.CATALOG
            sightings, catalogue_note, catalogued = read_catalogue(catalog, ids)
            count = max(args.films, 0)
            candidates: dict[int, list[tuple[str, Any]]] = {}
            absent: dict[int, int] = {}
            for shape in lanes:
                sighting = sightings.get(shape, Sighting())
                absent[shape] = top_frames(sighting, count)[1]
                candidates[shape] = top_frames(sighting, count * TRIES)[0]
            side, frame_note = None, ""
            if any(candidates.values()):
                side, frame_note = _frame_setup(root, ",".join(packs) if packs else None)
            chosen = {shape: ranked[:count] for shape, ranked in candidates.items()}
            passed: dict[int, list[str]] = {}
            unprobed: Counter[int] = Counter()
            if side is not None:
                chosen, passed, unprobed = choose_frames(
                    candidates, lane_keys, cache, work, side, count
                )
                for shape, kept in chosen.items():
                    # A missing film counts when it ranks above a frame walked, or above the
                    # next one when the shape is still short.
                    walked = len(kept) + len(passed[shape]) + unprobed[shape]
                    walked += len(kept) < count
                    absent[shape] = top_frames(sightings.get(shape, Sighting()), walked)[1]
            frames_drawn, current, failed = draw_frames(chosen, lane_keys, cache, work, side)
            failed += unprobed
    except (AtlasError, parity_pipeline.CommandError) as err:
        sys.stderr.write(f"shape-atlas: {err}\n")
        return 1
    items, issue_note = issue_listing(out)
    named = mentions(items, ids)
    built = catalogue_commit(catalog)
    found = (catalogue_note, built, issue_note, frame_note, *sources.notes)
    notes = [note for note in found if note]
    for version in versions:
        if error := broken.get(version.checkout.slug):
            lines = error.strip().splitlines()
            notes.append(f"{version.checkout.label}: {' | '.join(lines[:1] + lines[1:][-1:])}")
    for note in notes:
        sys.stderr.write(f"shape-atlas: {note}\n")
    for shape, own in lanes.items():
        sighting = sightings.get(shape, Sighting())
        pictures = []
        for lane in own:
            png = out / lane_slot(shape, lane.run.slug)
            reason = lane.missing
            if f"{shape:04X}" not in universe:
                reason = reason or "no such shape in the archive"
            elif error := universe[f"{shape:04X}"].get("error"):
                # shape-views swaps open models into decoded shapes only, so every lane is empty.
                reason = reason or f"not drawn, the game shape does not decode: {error}"
            shown = png if not reason and png.is_file() else None
            if shown is None and not reason:
                reason = "nothing to draw: the shape has no geometry"
                if lane.run.slug in broken:
                    reason = "shape-views failed at this commit (see Notes)"
                elif lane.run.checkout:
                    reason = "shape-views at this commit drew nothing for this shape"
            pictures.append((Lane(lane.run, lane.title, reason), shown))
        frames = [
            (out / frame_slot(shape, rank), open_compare.label(shape, pick))
            for rank, (_, pick) in enumerate(chosen[shape])
            if frame_slot(shape, rank) in current
        ]
        remarks = [frame_note] if chosen[shape] and frame_note else []
        if absent[shape]:
            better = "better " if chosen[shape] else ""
            remarks.append(f"{absent[shape]} {better}film(s) are not on this machine")
        if failed[shape]:
            remarks.append(f"{failed[shape]} film frame(s) failed to render")
        if passed.get(shape):
            why = "; ".join(passed[shape])
            if chosen[shape]:
                remarks.append(f"passed over: {why}")
            else:
                line = f"none of the {len(passed[shape])} film frame(s) checked shows it: {why}"
                remarks.append(line)
                print(f"shape-atlas: 0x{shape:04X}: {line}")
        if catalogued and not sighting.films:
            remarks.append("not on screen in catalogued films")
        page = Page(
            shape=shape,
            name=sighting.name,
            lanes=pictures,
            frames=frames,
            frame_note="; ".join(remarks),
            sections=sections(shape, sources, sighting, catalogue_note, catalogued=catalogued),
            issues=named.get(shape, []),
        )
        if notes:
            page.sections.append(("Notes", notes))
        draw_card(page, out)
        write_page(page, out)
        cache.rows[page.stem] = index_row(page, sources, sighting, catalogued=catalogued)
    cache.save()
    write_index(cache.rows, out, notes)
    print(f"shape-atlas: drew {drawn} lane pictures and {frames_drawn} film frames")
    print(f"shape-atlas: {len(lanes)} shapes -> {out / 'index.html'}")
    if len(lanes) <= 20:
        for shape in lanes:
            print(out / f"{shape:04X}.png")
    return 1 if failed or broken else 0


if __name__ == "__main__":
    sys.exit(main())
