"""Render one film tick once per named variant, plus the game frame, side by side.

Usage::

    mise run scene-compare -- <FILM.FLM> <TICK> --variant NAME[:ENV=VAL[,ENV=VAL...]]
        [--variant ...] [--no-game] [--no-build] [--out PNG] [-- <extra stuntreel args>]

Every panel is one headless ``stuntreel`` render of the same film tick: ``game`` plays the
film with its own archive, and each named variant adds its ``ENV=VAL`` pairs to the
environment and opens the game's models. The panels run in parallel, then a black strip
names them over a single sheet, magenta between them, at
``build/scratch/scene-compare/<film stem lower>_<tick>.png`` by default. Each panel's PNG
lives in the sibling directory named after the sheet.
"""

from __future__ import annotations

import argparse
import os
import re
import shutil
import sys
from concurrent import futures
from dataclasses import dataclass
from pathlib import Path

from PIL import Image, ImageDraw

from stunt_reel import parity_pipeline
from stunt_reel.dataroot import REPO_ROOT
from stunt_reel.link import binary_locked, binary_path

#: Where the panels and the sheet go, relative to the checkout.
COMPARE_DIR = Path("build") / "scratch" / "scene-compare"
#: The divider between panels.
DIVIDER = (255, 0, 255)
#: Divider width in pixels.
GAP = 2
#: Height in pixels of the strip naming each panel.
HEADER = 14
#: The shape of a variant's environment variable name.
VARIABLE = re.compile(r"[A-Za-z_][A-Za-z0-9_]*\Z")


@dataclass(frozen=True)
class Variant:
    """One named render: its label and the variables it adds to the environment."""

    name: str
    env: dict[str, str]

    @property
    def label(self) -> str:
        """This variant's panel label."""
        return self.name


def parse_variant(spec: str) -> Variant:
    """``NAME[:KEY=VALUE[,KEY=VALUE...]]`` as a :class:`Variant`; raises ValueError if malformed."""
    name, colon, pairs = spec.partition(":")
    if not name:
        raise ValueError(f"--variant {spec!r} needs a name before ':'")
    if not colon:
        return Variant(name, {})
    env: dict[str, str] = {}
    for pair in pairs.split(","):
        key, equals, value = pair.partition("=")
        if not equals:
            raise ValueError(f"--variant {name} expected KEY=VALUE, got {pair!r}")
        if not VARIABLE.fullmatch(key):
            raise ValueError(f"--variant {name} has a bad variable name {key!r}")
        env[key] = value
    return Variant(name, env)


def parse_variants(specs: list[str]) -> list[Variant]:
    """One :class:`Variant` per spec, in order; raises ValueError when a name repeats."""
    variants: list[Variant] = []
    seen: set[str] = set()
    for spec in specs:
        variant = parse_variant(spec)
        if variant.name in seen:
            raise ValueError(f"--variant repeats the name {variant.name}")
        seen.add(variant.name)
        variants.append(variant)
    return variants


def split_argv(argv: list[str]) -> tuple[list[str], list[str]]:
    """The arguments before the first literal ``--`` and the extra stuntreel ones after it."""
    if "--" not in argv:
        return list(argv), []
    index = argv.index("--")
    return argv[:index], argv[index + 1 :]


def render_argv(
    binary: Path,
    film: Path,
    tick: int,
    png: Path,
    extra: list[str],
    *,
    open_models: bool,
) -> list[str]:
    """One headless render's command line; ``extra`` goes last, ``open_models`` after the film."""
    argv = [str(binary), str(film)]
    if open_models:
        argv.append("--force-open-models")
    argv += ["--headless", "--tick-range", f"{tick}..={tick}", "-o", str(png)]
    return argv + extra


def _load_rgb(png: Path) -> Image.Image:
    """``png`` read into memory as RGB, its file closed."""
    with Image.open(png) as image:
        return image.convert("RGB")


def draw_sheet(pngs: list[Path], labels: list[str], out: Path) -> None:
    """Writes ``pngs`` left to right under ``labels``, magenta between, and creates ``out``'s parent.

    Each cell is as large as the biggest panel; a smaller image sits at its top-left over black.
    The caller passes one label per PNG, in panel order.
    """
    panels = [_load_rgb(png) for png in pngs]
    panel_width = max(image.width for image in panels)
    panel_height = max(image.height for image in panels)
    width = panel_width * len(panels) + GAP * (len(panels) - 1)
    sheet = Image.new("RGB", (width, HEADER + panel_height), DIVIDER)
    sheet.paste((0, 0, 0), (0, 0, width, HEADER))
    draw = ImageDraw.Draw(sheet)
    draw.fontmode = "1"
    for column, (panel, label) in enumerate(zip(panels, labels, strict=True)):
        left = column * (panel_width + GAP)
        cell = Image.new("RGB", (panel_width, panel_height))
        cell.paste(panel, (0, 0))
        sheet.paste(cell, (left, HEADER))
        draw.text((left + 2, 1), label, fill=(255, 255, 255))
    out.parent.mkdir(parents=True, exist_ok=True)
    sheet.save(out)


def parse_args(argv: list[str]) -> argparse.Namespace:
    """The ``scene-compare`` arguments, with the extra stuntreel args in ``args.extra``."""
    head, extra = split_argv(argv)
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("film", type=Path, help="the .FLM to render")
    parser.add_argument("tick", help="the film tick to render")
    parser.add_argument(
        "--variant",
        action="append",
        required=True,
        help="NAME[:ENV=VAL[,ENV=VAL...]]: one render each, names distinct",
    )
    parser.add_argument("--no-game", action="store_true", help="draw only the variants")
    parser.add_argument("--no-build", action="store_true", help="reuse the release binary")
    parser.add_argument("--out", type=Path, default=None, help="the sheet PNG")
    args = parser.parse_args(head)
    args.extra = extra
    return args


def main(argv: list[str] | None = None) -> int:
    """Runs every panel in parallel and writes the sheet; returns the process exit code."""
    args = parse_args(sys.argv[1:] if argv is None else argv)
    film: Path = args.film
    try:
        tick = int(args.tick)
    except ValueError:
        print(f"scene_compare: tick {args.tick!r} is not an integer", file=sys.stderr)
        return 2
    if tick < 0:
        print(f"scene_compare: tick {tick} is negative", file=sys.stderr)
        return 2
    if not film.is_file():
        print(f"scene_compare: no film {film}", file=sys.stderr)
        return 2
    try:
        variants = parse_variants(args.variant)
    except ValueError as err:
        print(f"scene_compare: {err}", file=sys.stderr)
        return 2
    if not args.no_build:
        if binary_locked(binary_path()):
            print("scene_compare: release binary is in use; rerun with --no-build", file=sys.stderr)
            return 2
        parity_pipeline.build_release()
    stem = film.stem.lower()
    out = args.out if args.out is not None else REPO_ROOT / COMPARE_DIR / f"{stem}_{tick}.png"
    panels_dir = REPO_ROOT / COMPARE_DIR / f"{stem}_{tick}"
    shutil.rmtree(panels_dir, ignore_errors=True)
    panels_dir.mkdir(parents=True)
    binary = binary_path()
    tasks: list[tuple[str, Path, list[str], dict[str, str]]] = []
    if not args.no_game:
        png = panels_dir / "game.png"
        tasks.append(
            (
                "game",
                png,
                render_argv(binary, film, tick, png, args.extra, open_models=False),
                dict(os.environ),
            )
        )
    for index, variant in enumerate(variants):
        png = panels_dir / f"variant_{index}.png"
        tasks.append(
            (
                variant.name,
                png,
                render_argv(binary, film, tick, png, args.extra, open_models=True),
                {**os.environ, **variant.env},
            )
        )
    with futures.ThreadPoolExecutor(max_workers=len(tasks)) as pool:
        pending: list[futures.Future[tuple[int, str]]] = [
            pool.submit(parity_pipeline.run_command, argv, env) for _, _, argv, env in tasks
        ]
        results = [job.result() for job in pending]
    failed = False
    for (label, png, _, _), (code, tail) in zip(tasks, results, strict=True):
        if code == 0 and png.is_file():
            continue
        failed = True
        report = tail if code != 0 else f"{tail}\nno PNG at {png}".lstrip("\n")
        print(f"scene_compare: {label} exited {code}:\n{report}", file=sys.stderr)
    if failed:
        return 1
    draw_sheet([png for _, png, _, _ in tasks], [label for label, _, _, _ in tasks], out)
    print(out)
    print("panels: " + " | ".join(label for label, _, _, _ in tasks))
    return 0


if __name__ == "__main__":
    sys.exit(main())
