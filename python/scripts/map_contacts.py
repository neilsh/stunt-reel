"""Survey which island placements each corpus film touches, passes near or frames.

Runs ``stuntreel map-contacts`` over ``corpus/stuntisl``'s ``RES\\`` and every distinct ``.FLM``
the corpus holds, with FreeFlight's ``SIDATA`` for the island, and writes ``contacts.json`` and
four CSVs to ``<data root>/catalog/map-contacts/``. The output holds placement ids, positions,
sizes and counts, so it stays in the data root and is never committed (``NOTICE.md``).

``--vault-only`` reads only ``corpus/stuntisl/VAULT``, sorted by upper-case name, which is a
cloud session's corpus; a whole-corpus run also needs ``corpus/siarchive/Films``.

Usage: ``mise run map-contacts -- [--vault-only] [--limit N] [--out DIR] [--data-root DIR]``
"""

from __future__ import annotations

import argparse
import shutil
import subprocess
import sys
from pathlib import Path

from stunt_reel import batch_films, dataroot
from stunt_reel.parity_pipeline import SIDATA

#: The full game, under the corpus.
GAME = Path("stuntisl")
#: Where the survey goes, under the data root.
OUT = Path("catalog/map-contacts")
#: The command that builds and runs the CLI.
STUNTREEL = ("cargo", "run", "--release", "--locked", "-p", "stunt-cli", "--bin", "stuntreel", "--")


class MapContactsError(RuntimeError):
    """The data root lacks what the survey reads."""


def _find(directory: Path, name: str) -> Path | None:
    """The entry of *directory* named *name* in any case (`[I8]`), or ``None``."""
    if not directory.is_dir():
        return None
    return next((p for p in directory.iterdir() if p.name.upper() == name.upper()), None)


def _vault_films(game: Path) -> list[Path]:
    """The ``.FLM`` files of *game*'s ``VAULT`` directory, sorted by upper-case name."""
    vault = _find(game, "VAULT")
    if vault is None:
        return []
    return sorted(
        (p for p in vault.iterdir() if p.is_file() and p.suffix.upper() == ".FLM"),
        key=lambda p: p.name.upper(),
    )


def inputs(
    corpus: Path,
    vault_only: bool = False,
    limit: int | None = None,
    films: list[Path] | None = None,
) -> tuple[Path, Path, list[Path]]:
    """The game tree, the ``SIDATA`` directory and the films under *corpus*.

    Raises :class:`MapContactsError` naming each one missing. ``vault_only`` takes the vault's
    films instead of :func:`stunt_reel.batch_films.discover`; ``limit`` keeps the first *limit*
    films after that filter. *films*, when given, replaces discovery and ``vault_only``.
    """
    game = corpus / GAME
    sidata = corpus / SIDATA
    missing = [str(p) for p in (game, sidata) if not p.is_dir()]
    if _find(game, "RES") is None:
        missing.append(str(game / "RES"))
    if films is not None:
        pass
    elif vault_only:
        films = _vault_films(game)
        if not films:
            missing.append(f"{game / 'VAULT'}/*.FLM")
    else:
        films = [film.flm for film in batch_films.discover(corpus)] if game.is_dir() else []
        if not films:
            missing.append(f"{corpus}/**/*.FLM")
    if missing:
        raise MapContactsError(
            "missing " + ", ".join(missing) + "; fetch corpus-stuntisl and corpus-freeflight "
            "(mise run cloud-assets -- fetch corpus-stuntisl corpus-freeflight)"
        )
    if limit is not None:
        films = films[:limit]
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


def write_film_list(out: Path, films: list[Path]) -> Path:
    """Write *films* to ``<out>/films.txt``, one path per line, and return that path."""
    out.mkdir(parents=True, exist_ok=True)
    path = out / "films.txt"
    lines = "".join(f"{film}\n" for film in films)
    path.write_text(lines, encoding="utf-8")
    return path


def command(
    game: Path, sidata: Path, films: list[Path], out: Path, commit: str | None
) -> list[str]:
    """Write the film list and return the ``stuntreel map-contacts`` argv for these inputs."""
    film_list = write_film_list(out, films)
    argv = [
        *STUNTREEL,
        "map-contacts",
        "--game",
        str(game),
        "--sidata",
        str(sidata),
        "--film-list",
        str(film_list),
        "--out",
        str(out),
    ]
    if commit:
        argv += ["--commit", commit]
    return argv


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(
        description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter
    )
    parser.add_argument(
        "--vault-only", action="store_true", help="survey only corpus/stuntisl/VAULT's films"
    )
    parser.add_argument("--limit", type=int, help="keep the first N films after the filter")
    parser.add_argument(
        "--out", type=Path, help="output directory (default <data root>/catalog/map-contacts)"
    )
    parser.add_argument("--data-root", type=Path, help="data root (default the configured one)")
    args = parser.parse_args(argv)
    root = dataroot.data_root_flag(args.data_root)
    corpus = dataroot.require_corpus_or_report("map-contacts", root)
    if corpus is None:
        return 2
    try:
        game, sidata, films = inputs(corpus, args.vault_only, args.limit)
    except MapContactsError as err:
        sys.stderr.write(f"map-contacts: {err}\n")
        return 2
    out = args.out or root / OUT
    try:
        argv_run = command(game, sidata, films, out, _commit())
    except OSError as err:
        sys.stderr.write(f"map-contacts: cannot write {out / 'films.txt'}: {err}\n")
        return 2
    cargo = shutil.which(argv_run[0]) or argv_run[0]
    return subprocess.run([cargo, *argv_run[1:]], check=False, cwd=dataroot.REPO_ROOT).returncode  # noqa: S603


if __name__ == "__main__":
    sys.exit(main())
