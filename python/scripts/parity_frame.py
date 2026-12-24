"""Render a list of film ticks and show each beside its reference capture frame.

Usage::

    mise run frame -- --film (intro | PATH [--open-models]) --ticks 48,92,1009
        [--look mode13h|modern|both] [--crop x0,y0,x1,y1] [--scale N] [--no-build]
        [--software-only] [--var DBG_NAME=v1,v2] [-- <modern-look flags>]

One ``stuntreel --at-ticks`` process renders every tick (process startup is almost all of a
single frame's cost), into the render store ``build/scratch/frame/<film>/store``. For each tick
the capture holds, ``build/scratch/frame/<film>/<film>_<tick>.png`` is the capture frame left
of ours with a magenta divider, each named over it (raise ``--scale`` if a narrow ``--crop``
cuts a name off); the path is printed. A tick the capture lacks is still
rendered and its nearest captured ticks are printed instead; one past the film's end is
named as not rendered. Each run replaces the store and the film's earlier PNGs.

With ``--var DBG_NAME=v1,v2`` the film is rendered once per value, with that variable in the
environment, into ``store_<n>_<value>`` (``n`` its position, so two values never share one); each PNG is then the capture followed by one panel per
value, in the order given (the before-and-after picture for a candidate change).

``--look modern`` renders the ticks in the modern look instead, as ``tick_NNNNN.png`` stills in
``<film>/modern`` (the arguments after ``--`` go to that render, such as ``--clouds``), and
writes ``<film>_<tick>_looks.png``: the capture, then ours. ``--look both`` renders both looks
and writes the Mode 13h strip and the looks sheet, whose panels are the capture, ours in
Mode 13h and ours in the modern look. ``--film`` also takes a ``.FLM``'s path, which renders any
film, such as one on the stand-in island (``--open-models``), instead of a reference film: its
sheets have no capture panel, and it takes no ``--var``.
"""

from __future__ import annotations

import argparse
import os
import re
import shutil
import sys
from pathlib import Path
lazy from collections.abc import Sequence

import numpy as np
from numpy.typing import NDArray
from PIL import Image

from stunt_reel import cli_args, dataroot, parity_pipeline, parity_probe
from stunt_reel.dataroot import REPO_ROOT
from stunt_reel.images import ORIGINAL_LABEL, OURS_LABEL, label_band
from stunt_reel.link import binary_path
from stunt_reel.parity_artifacts import RenderStore, read_capture
from stunt_reel.parity_artifacts.capture import read_capture_palette
from stunt_reel.parity_cli import parse_var
from stunt_reel.parity_probe import locate, parse_ticks

#: Where renders and their side-by-side PNGs go, relative to the checkout.
FRAME_DIR = Path("build") / "scratch" / "frame"
#: The divider drawn between two panels, as in :func:`parity_probe.make_strip`.
DIVIDER = (255, 0, 255)
#: The rows of the page the scene fills, as ``parity_pipeline.RENDER_FLAGS`` sets them.
VIEWPORT_ROWS = int(parity_pipeline.RENDER_FLAGS[-1])

type Picture = NDArray[np.uint8]


def parse_box(text: str) -> tuple[int, int, int, int]:
    """A crop box from ``x0,y0,x1,y1``."""
    try:
        x0, y0, x1, y1 = (int(part) for part in text.split(","))
    except ValueError:
        raise ValueError(f"--crop wants x0,y0,x1,y1, got {text!r}") from None
    return x0, y0, x1, y1


def clear_previous(out: Path, film: str) -> None:
    """Deletes ``film``'s PNGs and render stores from an earlier run, so none outlives its store."""
    for png in out.glob(f"{film}_*.png"):
        png.unlink()
    for store in [*out.glob("store*"), out / "modern"]:
        shutil.rmtree(store, ignore_errors=True)


def looks_of(look: str) -> tuple[bool, bool]:
    """Whether ``--look`` asks for the Mode 13h render, and whether for the modern one."""
    return look in ("mode13h", "both"), look in ("modern", "both")


def tick_png(directory: Path, tick: int) -> Path:
    """The still a viewer-only ``--at-ticks`` render writes for film tick ``tick``."""
    return directory / f"tick_{tick:05d}.png"


def flm_argv(
    flm: Path,
    out: Path,
    ticks: Sequence[int],
    *,
    look: str,
    open_models: bool,
    software_only: bool,
    extra: Sequence[str] = (),
) -> list[str]:
    """The ``stuntreel`` command rendering ``ticks`` of ``flm`` into ``out`` in ``look``.

    Mode 13h fills a render store; a viewer-only look writes :func:`tick_png` stills and takes
    ``extra``.
    """
    argv = [
        str(binary_path()),
        "--headless",
        str(flm),
        "--at-ticks",
        ",".join(str(tick) for tick in ticks),
        "--out-dir",
        str(out),
        *parity_pipeline.RENDER_FLAGS,
    ]
    if open_models:
        argv.append("--open-models")
    if look != "mode13h":
        argv += ["--look", look, *extra]
    if software_only:
        argv.append("--software-only")
    return argv


def store_picture(store: RenderStore, tick: int) -> Picture:
    """Film tick ``tick`` of ``store`` in its own palette, full raster."""
    frame = store.frame(tick)
    palette = np.frombuffer(frame.palette, dtype=np.uint8).reshape(256, 3)
    indices = np.frombuffer(frame.indices, dtype=np.uint8).reshape(-1, store.record.geometry.width)
    return palette[indices]


def capture_picture(reference: Path, ordinal: int, width: int) -> Picture:
    """Capture ordinal ``ordinal`` in its palette, full raster ``width`` pixels wide."""
    frame = next(f for f in read_capture(reference).frames if f.ordinal == ordinal)
    palette = np.array(read_capture_palette(reference / frame.palette_file), dtype=np.uint8)
    indices = np.frombuffer((reference / frame.frame_file).read_bytes(), dtype=np.uint8)
    return palette[indices.reshape(-1, width)]


def png_picture(path: Path) -> Picture:
    """A PNG's RGB pixels."""
    with Image.open(path) as image:
        return np.asarray(image.convert("RGB"), dtype=np.uint8)


def write_sheet(
    pictures: Sequence[Picture],
    labels: Sequence[str],
    box: tuple[int, int, int, int],
    scale: int,
    out: Path,
) -> None:
    """Writes ``box`` of each picture at ``scale`` under its label, left to right with a divider
    between them."""
    x0, y0, x1, y1 = box
    parts: list[Picture] = []
    for picture in pictures:
        crop = picture[y0:y1, x0:x1]
        if parts:
            parts.append(np.full((crop.shape[0] * scale, 2, 3), DIVIDER, dtype=np.uint8))
        parts.append(np.repeat(np.repeat(crop, scale, axis=0), scale, axis=1))
    width = (x1 - x0) * scale
    band = label_band([width] * len(pictures), labels, 2)
    Image.fromarray(np.concatenate([np.asarray(band), np.concatenate(parts, axis=1)])).save(out)


def render_env(override: dict[str, str] | None) -> dict[str, str] | None:
    """The renderer's environment: ours plus ``override``, since a given one replaces ours."""
    return None if override is None else {**os.environ, **override}


def variant_stores(out: Path, var: str | None) -> list[tuple[str, dict[str, str] | None, Path]]:
    """Label, environment and store directory of each render: one per ``--var`` value, or one."""
    if var is None:
        return [("ours", None, out / "store")]
    name, values = parse_var(var)
    if len(set(values)) != len(values):
        raise ValueError(f"--var {name} repeats a value")
    return [
        (
            f"{name}={value}",
            {name: value},
            out / f"store_{i}_{re.sub(r'[^0-9A-Za-z.-]', '_', value)}",
        )
        for i, value in enumerate(values)
    ]


def describe_missing(tick: int, nearest: tuple[int | None, int | None], *, rendered: bool) -> str:
    """The line for a tick with no capture frame; one past the film's end was not rendered."""
    before, after = nearest
    if not rendered:
        last = "" if before is None else f" (last captured: {before})"
        return f"tick {tick}: past the film's end, not rendered{last}"
    return f"tick {tick}: not in the capture (nearest captured: {before}, {after})"


def parse_args(argv: list[str] | None) -> argparse.Namespace:
    argv = sys.argv[1:] if argv is None else argv
    extra: list[str] = []
    if "--" in argv:
        at = argv.index("--")
        argv, extra = argv[:at], argv[at + 1 :]
    parser = argparse.ArgumentParser(
        description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter
    )
    cli_args.add_renamed(
        parser,
        "--film",
        old="--flm",
        type=cli_args.film_arg,
        required=True,
        help="a reference film's name, or a .FLM's path to render with no capture panel",
    )
    parser.add_argument("--ticks", required=True, help="comma list of 0-based film ticks")
    parser.add_argument(
        "--look",
        choices=("mode13h", "modern", "both"),
        default="mode13h",
        help="mode13h: the parity strip; modern: capture | ours-modern; both: both sheets",
    )
    parser.add_argument(
        "--open-models", action="store_true", help="with a .FLM's path: play it with open models"
    )
    parser.add_argument("--crop", default=None, help="x0,y0,x1,y1 (default: the whole viewport)")
    parser.add_argument("--scale", type=int, default=1)
    parser.add_argument("--no-build", action="store_true", help="reuse the release binary")
    parser.add_argument(
        "--software-only",
        action="store_true",
        help="render on the software adapter (lavapipe), even when a GPU is available",
    )
    parser.add_argument(
        "--var", default=None, help="DBG_NAME=v1,v2: one panel per value after the capture"
    )
    args = parser.parse_args(argv)
    args.extra = extra
    if extra and args.look == "mode13h":
        parser.error("arguments after -- go to the modern render; add --look modern or both")
    if args.var is not None and (args.film.path is not None or args.look != "mode13h"):
        parser.error("--var takes a reference --film in --look mode13h")
    if args.open_models and args.film.path is None:
        parser.error("--open-models takes a .FLM's path as --film")
    return args


def main(argv: list[str] | None = None) -> int:
    args = parse_args(argv)
    name = args.film.stem
    try:
        ticks = parse_ticks(args.ticks)
        box = parse_box(args.crop) if args.crop else None
        variants = variant_stores(REPO_ROOT / FRAME_DIR / name, args.var)
    except ValueError as err:
        print(f"parity_frame: {err}", file=sys.stderr)
        return 2
    if args.film.path is not None:
        if not args.film.path.is_file():
            print(f"parity_frame: {args.film.path} is not a file", file=sys.stderr)
            return 2
        if not args.no_build:
            parity_pipeline.build_release()
        return _draw_flm(args, name, ticks, box)
    root = dataroot.data_root()
    problems = parity_pipeline.preflight(root, [name], build_required=not args.no_build)
    if problems:
        print("parity_frame: " + "\n  ".join(problems), file=sys.stderr)
        return 2
    if not args.no_build:
        parity_pipeline.build_release()
    with parity_pipeline.reference_job(root, name) as job:
        return _draw(job, args, ticks, box, variants)


def _crop_box(
    box: tuple[int, int, int, int] | None, width: int, height: int, scale: int
) -> tuple[int, int, int, int]:
    """``box``, or the whole viewport of a ``width`` x ``height`` page, checked against it.

    The viewport is the page's top :data:`VIEWPORT_ROWS`, as every render here draws it.
    """
    box = box or (0, 0, width, min(VIEWPORT_ROWS, height))
    parity_probe.check_crop(box, scale, width=width, height=height)
    return box


def _draw_flm(
    args: argparse.Namespace,
    name: str,
    ticks: list[int],
    box: tuple[int, int, int, int] | None,
) -> int:
    """Render a ``.FLM`` path's ticks in each asked look and write one sheet per tick; the exit code."""
    out = REPO_ROOT / FRAME_DIR / name
    clear_previous(out, name)
    want_13h, want_modern = looks_of(args.look)
    runs = [("mode13h", out / "store")] * want_13h + [("modern", out / "modern")] * want_modern
    for look, directory in runs:
        argv = flm_argv(
            args.film.path,
            directory,
            ticks,
            look=look,
            open_models=args.open_models,
            software_only=args.software_only,
            extra=args.extra,
        )
        code, tail = parity_pipeline.run_command(argv)
        if code != 0:
            print(f"parity_frame: {look} render failed ({code}):\n{tail}", file=sys.stderr)
            return 1
    store = (
        RenderStore(out / "store")
        if want_13h and (out / "store" / "render.json").exists()
        else None
    )
    status = 0
    for tick in ticks:
        pictures: list[Picture] = []
        labels: list[str] = []
        if store is not None and store.holds(tick):
            pictures.append(store_picture(store, tick))
            labels.append(f"{OURS_LABEL}, Mode 13h")
        still = tick_png(out / "modern", tick)
        if want_modern and still.exists():
            pictures.append(png_picture(still))
            labels.append(f"{OURS_LABEL}, modern")
        if len(pictures) < want_13h + want_modern:
            print(f"tick {tick}: past the film's end, not rendered")
            status = 1
            continue
        height, width = pictures[0].shape[:2]
        try:
            crop = _crop_box(box, width, height, args.scale)
        except ValueError as err:
            print(f"parity_frame: {err}", file=sys.stderr)
            return 2
        png = out / f"{name}_{tick}.png"
        write_sheet(pictures, labels, crop, args.scale, png)
        print(png)
    print("panels: " + " | ".join(look for look, _ in runs))
    return status


def _draw(
    job: parity_pipeline.FilmJob,
    args: argparse.Namespace,
    ticks: list[int],
    box: tuple[int, int, int, int] | None,
    variants: list[tuple[str, dict[str, str] | None, Path]],
) -> int:
    """Render the job's ticks once per variant and look, and write each tick's sheets; the exit
    code.

    The sheets are this checkout's scratch output, so they go under its ``build/`` even when
    the films and captures come from a data root elsewhere.
    """
    reference = job.capture
    found, missing = locate(read_capture(reference), ticks)

    film = args.film.reference
    out = REPO_ROOT / FRAME_DIR / film
    clear_previous(out, film)
    paired = parity_probe.paired_ticks(read_capture(reference), ticks)
    wanted = sorted({*paired.values(), *ticks})
    want_13h, want_modern = looks_of(args.look)
    if want_13h:
        for _, env, variant_dir in variants:
            parity_pipeline.render_film(
                job, variant_dir, render_env(env), ticks=wanted, software_only=args.software_only
            )
    modern_dir = out / "modern"
    if want_modern:
        parity_pipeline.render_film(
            job,
            modern_dir,
            ticks=wanted,
            software_only=args.software_only,
            look="modern",
            extra=args.extra,
        )
    store_dir = variants[0][2]
    stores = [variant_dir for _, _, variant_dir in variants]
    store = RenderStore(store_dir) if want_13h and (store_dir / "render.json").exists() else None

    if want_13h and store is None:
        # Every tick was past the film's end, so the renderer wrote no store.
        for tick in ticks:
            print(describe_missing(tick, missing.get(tick, (None, None)), rendered=False))
        return 1
    geometry = read_capture(reference).geometry
    try:
        box = _crop_box(box, geometry.width, geometry.height, args.scale)
    except ValueError as err:
        print(f"parity_frame: {err}", file=sys.stderr)
        return 2
    for tick, ordinal in found.items():
        shown = paired[tick]
        still = tick_png(modern_dir, shown)
        if (store is not None and not store.holds(shown)) or (want_modern and not still.exists()):
            print(describe_missing(tick, (None, None), rendered=False))
            continue
        if store is not None:
            png = out / f"{film}_{tick}.png"
            names = None if args.var is None else [label for label, _, _ in variants]
            parity_probe.make_strip(reference, stores, ordinal, shown, box, args.scale, png, names)
            print(png)
        if want_modern:
            pictures = [capture_picture(reference, ordinal, geometry.width)]
            labels = [ORIGINAL_LABEL]
            if store is not None:
                pictures.append(store_picture(store, shown))
                labels.append(f"{OURS_LABEL}, Mode 13h")
            pictures.append(png_picture(still))
            labels.append(f"{OURS_LABEL}, modern")
            png = out / f"{film}_{tick}_looks.png"
            write_sheet(pictures, labels, box, args.scale, png)
            print(png)
    for tick, nearest in missing.items():
        rendered = store.holds(tick) if store is not None else tick_png(modern_dir, tick).exists()
        print(describe_missing(tick, nearest, rendered=rendered))
    if store is not None:
        print("panels: capture | " + " | ".join(label for label, _, _ in variants))
        print("render stores: " + ", ".join(str(path) for path in stores))
    if want_modern:
        looks = " | ours-13h" if store is not None else ""
        print(f"looks panels: capture{looks} | ours-modern")
    return 0


if __name__ == "__main__":
    sys.exit(main())
