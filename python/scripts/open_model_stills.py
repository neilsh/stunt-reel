"""Render the game and the open models side by side at one tick of each reference film.

Usage::

    mise run open-model-stills [--out DIR] [--no-build] [--films NAME[,NAME]]
        [--packs P,..] [-- <extra stuntreel args>]

Each still is two headless ``stuntreel`` renders of one film tick on the kit's island:
``game`` plays the film with its own archive, and ``open models`` adds
``--force-open-models``. They run in parallel, then a labelled sheet goes to ``build/scratch/open-model-stills/<film>_<tick>.png``, one line
each. The four reference films come from ``references.toml``; ``INTRUD2`` comes from the
``corpus-community-films-all`` archive. ``--out`` writes elsewhere; only each still's own
sheet and panel folder are replaced.

The stills are LOCATION 2000, CTRY 1000, INTRO 1009, TRAINTNL 584 and INTRUD2 9700.
"""

from __future__ import annotations

import argparse
import functools
import importlib.util
import os
import shutil
import sys
from concurrent import futures
from pathlib import Path
from typing import Any

from stunt_reel import cli_args, dataroot, parity_pipeline, public_assets
from stunt_reel.dataroot import REPO_ROOT
from stunt_reel.link import binary_locked, binary_path

#: The reference films and the tick each is shown at.
REFERENCE_STILLS: tuple[tuple[str, int], ...] = (
    ("location", 2000),
    ("ctry", 1000),
    ("intro", 1009),
    ("traintnl", 584),
)
#: The corpus folder's name, read through dataroot so the table holds no cwd-relative path.
_CORPUS = dataroot.corpus_root().name
#: The community films, relative to the data root, and the tick each is shown at.
COMMUNITY_STILLS: tuple[tuple[str, int], ...] = (
    (f"{_CORPUS}/siarchive/Films/MultiFLM/Intruder/INTRUD2.FLM", 9700),
)
#: Where the sheets go, relative to the checkout.
STILLS_DIR = Path("build") / "scratch" / "open-model-stills"
#: What a missing community film needs fetched.
FETCH = "mise run cloud-assets -- fetch corpus-community-films-all"
#: What a missing playone-dist kit needs fetched.
KIT_FETCH = "mise run public-assets -- fetch"


@functools.cache
def _scene_compare() -> Any:
    """The sibling ``scene_compare`` script, whose render, sheet and argv helpers this one reuses."""
    spec = importlib.util.spec_from_file_location(
        "scene_compare", Path(__file__).resolve().parent / "scene_compare.py"
    )
    if spec is None or spec.loader is None:
        raise ImportError("scene_compare.py not found beside open_model_stills.py")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def film_label(flm: Path) -> str:
    """A still's label for *flm*: its stem, lower-cased."""
    return flm.stem.lower()


def still_argvs(
    binary: Path,
    flm: Path,
    tick: int,
    panels: Path,
    extra: list[str],
    *,
    packs: str | None = None,
) -> list[tuple[str, Path, list[str]]]:
    """One panel per task: its label, PNG under *panels*, and render command with *extra* last.

    *packs*, when given, is the open-model panel's pack order.
    """
    game = panels / "game.png"
    opened = panels / "open.png"
    extra_open = [*extra]
    if packs is not None:
        extra_open = ["--packs", packs, *extra_open]
    scene = _scene_compare()
    return [
        (
            "game",
            game,
            scene.render_argv(binary, flm, tick, game, extra, open_models=False),
        ),
        (
            "open models",
            opened,
            scene.render_argv(binary, flm, tick, opened, extra_open, open_models=True),
        ),
    ]


def render_still(
    binary: Path,
    flm: Path,
    tick: int,
    out_dir: Path,
    extra: list[str],
    *,
    packs: str | None = None,
) -> Path | str:
    """Renders both panels of *flm* at *tick* and writes their sheet under *out_dir*.

    Returns the sheet's path, or one error line per panel that failed or wrote no PNG.
    """
    label = film_label(flm)
    panels = out_dir / f"{label}_{tick}"
    shutil.rmtree(panels, ignore_errors=True)
    panels.mkdir(parents=True)
    tasks = still_argvs(binary, flm, tick, panels, extra, packs=packs)
    with futures.ThreadPoolExecutor(max_workers=2) as pool:
        pending = [
            pool.submit(parity_pipeline.run_command, argv, dict(os.environ)) for _, _, argv in tasks
        ]
        results = [job.result() for job in pending]
    problems: list[str] = []
    for (panel, png, _), (code, tail) in zip(tasks, results, strict=True):
        if code == 0 and png.is_file():
            continue
        report = tail if code != 0 else f"{tail}\nno PNG at {png}".lstrip("\n")
        problems.append(f"open_model_stills: {label} {panel} exited {code}:\n{report}")
    if problems:
        return "\n".join(problems)
    out = out_dir / f"{label}_{tick}.png"
    scene = _scene_compare()
    scene.draw_sheet([png for _, png, _ in tasks], [panel for panel, _, _ in tasks], out)
    return out


def parse_args(argv: list[str]) -> argparse.Namespace:
    """The ``open-model-stills`` arguments, with the extra stuntreel args in ``args.extra``."""
    head, extra = _scene_compare().split_argv(argv)
    parser = argparse.ArgumentParser(
        description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter
    )
    cli_args.add_renamed(
        parser, "--out", old="--out-dir", dest="out_dir", type=Path, help="the sheets' directory"
    )
    parser.add_argument("--no-build", action="store_true", help="reuse the release binary")
    cli_args.add_renamed(
        parser, "--films", old="--only", dest="only", help="NAME[,NAME]: the films to render"
    )
    parser.add_argument(
        "--packs",
        default=None,
        help="PACK[,PACK]: shape-pack order for the open-model panels (default the shared order)",
    )
    args = parser.parse_args(head)
    args.extra = extra
    return args


def _requested(only: str | None) -> set[str] | None:
    """The lower-cased labels *only* names, or ``None`` for every film."""
    if only is None:
        return None
    return {name.strip().lower() for name in only.split(",") if name.strip()}


def main(argv: list[str] | None = None) -> int:
    """Renders every asked still and prints its sheet path; returns the process exit code."""
    args = parse_args(sys.argv[1:] if argv is None else argv)
    requested = _requested(args.only)
    known = {name.lower() for name, _ in REFERENCE_STILLS}
    known |= {film_label(Path(film)) for film, _ in COMMUNITY_STILLS}
    if requested is not None:
        unknown = sorted(requested - known)
        if unknown:
            print(f"open_model_stills: --films names no film {', '.join(unknown)}", file=sys.stderr)
            return 2
    root = dataroot.data_root()
    kit = root / public_assets.INTO
    if not kit.is_dir():
        print(f"open_model_stills: no kit at {kit}; {KIT_FETCH}", file=sys.stderr)
        return 1
    # Without --player the game panel finds no island beside a corpus film and draws only sea.
    extra = ["--player", str(kit / "PLAYONE.EXE"), *args.extra]
    if not args.no_build:
        if binary_locked(binary_path()):
            print(
                "open_model_stills: release binary is in use; rerun with --no-build",
                file=sys.stderr,
            )
            return 2
        parity_pipeline.build_release()
    out_dir = args.out_dir if args.out_dir is not None else REPO_ROOT / STILLS_DIR
    out_dir.mkdir(parents=True, exist_ok=True)
    binary = binary_path()
    expected = written = 0
    for name, tick in REFERENCE_STILLS:
        if requested is not None and name.lower() not in requested:
            continue
        expected += 1
        with parity_pipeline.reference_job(root, name) as job:
            result = render_still(binary, job.flm, tick, out_dir, extra, packs=args.packs)
        if isinstance(result, str):
            print(result, file=sys.stderr)
        else:
            written += 1
            print(result)
    for path, tick in COMMUNITY_STILLS:
        film = Path(path)
        if requested is not None and film_label(film) not in requested:
            continue
        expected += 1
        flm = root / film
        if not flm.is_file():
            print(f"open_model_stills: no {flm}; {FETCH}", file=sys.stderr)
            continue
        result = render_still(binary, flm, tick, out_dir, extra, packs=args.packs)
        if isinstance(result, str):
            print(result, file=sys.stderr)
        else:
            written += 1
            print(result)
    print("panels: game | open models")
    return 0 if written == expected else 1


if __name__ == "__main__":
    sys.exit(main())
