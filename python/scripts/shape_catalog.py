"""Catalog every stock shape of the full game and what each retail vault film shows of it.

Runs ``stuntreel shape-catalog`` over ``corpus/stuntisl``'s ``RES\\`` and every film of its
``VAULT\\``, with FreeFlight's ``SIDATA`` for the island, and writes ``shapes.json`` and
``shapes.md`` to ``<data root>/catalog/shapes/``. The catalog holds the game's own shape names,
so it stays in the data root and is never committed (``NOTICE.md``); the committed summary is
``research/formats/stock-shapes.md``.

Usage: ``mise run shape-catalog -- [--frame-step N] [--top N] [--out DIR] [--data-root DIR]``
"""

from __future__ import annotations

import argparse
import shutil
import subprocess
import sys
from pathlib import Path

from stunt_reel import dataroot
from stunt_reel.parity_pipeline import SIDATA

#: The full game, under the corpus; the demo holds two vault films, not ten.
GAME = Path("stuntisl")
#: Where the catalog goes, under the data root.
OUT = Path("catalog/shapes")
#: The command that builds and runs the CLI.
STUNTREEL = ("cargo", "run", "--release", "--locked", "-p", "stunt-cli", "--bin", "stuntreel", "--")


class CatalogError(RuntimeError):
    """The data root lacks what the catalog reads."""


def _find(directory: Path, name: str) -> Path | None:
    """The entry of *directory* named *name* in any case (`[I8]`), or ``None``."""
    if not directory.is_dir():
        return None
    return next((p for p in directory.iterdir() if p.name.upper() == name.upper()), None)


def inputs(corpus: Path) -> tuple[Path, Path, list[Path]]:
    """The game tree, the ``SIDATA`` directory and the vault films, sorted, under *corpus*.

    Raises :class:`CatalogError` naming each one missing.
    """
    game = corpus / GAME
    sidata = corpus / SIDATA
    vault = _find(game, "VAULT")
    missing = [str(p) for p in (game, sidata) if not p.is_dir()]
    if _find(game, "RES") is None:
        missing.append(str(game / "RES"))
    films = (
        sorted(
            (p for p in vault.iterdir() if p.suffix.upper() == ".FLM"), key=lambda p: p.name.upper()
        )
        if vault is not None
        else []
    )
    if not films:
        missing.append(f"{game / 'VAULT'}/*.FLM")
    if missing:
        raise CatalogError(
            "missing " + ", ".join(missing) + "; fetch corpus-stuntisl and corpus-freeflight "
            "(mise run cloud-assets -- fetch corpus-stuntisl corpus-freeflight)"
        )
    return game, sidata, films


def _commit() -> str | None:
    """``HEAD``'s full hash, or ``None`` outside git."""
    git = shutil.which("git")
    if git is None:
        return None
    done = subprocess.run(  # noqa: S603
        [git, "rev-parse", "HEAD"],
        capture_output=True,
        text=True,
        check=False,
        cwd=dataroot.REPO_ROOT,
    )
    return done.stdout.strip() or None


def command(
    game: Path,
    sidata: Path,
    films: list[Path],
    out: Path,
    frame_step: int,
    top: int,
    commit: str | None,
) -> list[str]:
    """The ``stuntreel shape-catalog`` argv for these inputs."""
    argv = [*STUNTREEL, "shape-catalog", "--game", str(game), "--sidata", str(sidata)]
    for film in films:
        argv += ["--film", str(film)]
    argv += ["--out", str(out), "--frame-step", str(frame_step), "--top", str(top)]
    if commit:
        argv += ["--commit", commit]
    return argv


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--frame-step", type=int, default=1, help="render every N-th tick")
    parser.add_argument("--top", type=int, default=40, help="rows of the ranking in shapes.md")
    parser.add_argument(
        "--out", type=Path, help="output directory (default <data root>/catalog/shapes)"
    )
    parser.add_argument("--data-root", type=Path, help="data root (default the configured one)")
    args = parser.parse_args(argv)
    root = dataroot.data_root_flag(args.data_root)
    corpus = dataroot.require_corpus_or_report("shape-catalog", root)
    if corpus is None:
        return 2
    try:
        game, sidata, films = inputs(corpus)
    except CatalogError as err:
        sys.stderr.write(f"shape-catalog: {err}\n")
        return 2
    out = args.out or root / OUT
    argv_run = command(game, sidata, films, out, args.frame_step, args.top, _commit())
    cargo = shutil.which(argv_run[0]) or argv_run[0]
    return subprocess.run([cargo, *argv_run[1:]], check=False, cwd=dataroot.REPO_ROOT).returncode  # noqa: S603


if __name__ == "__main__":
    sys.exit(main())
