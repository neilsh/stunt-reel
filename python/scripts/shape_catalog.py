"""Catalog every stock shape of the full game and what each retail vault film shows of it.

Runs ``stuntreel shape-catalog`` over ``corpus/stuntisl``'s ``RES\\`` and every film of its
``VAULT\\``, with FreeFlight's ``SIDATA`` for the island, and writes ``shapes.json`` and
``shapes.md`` to ``<data root>/catalog/shapes/``. The catalog holds the game's own shape names,
so it stays in the data root and is never committed (``NOTICE.md``); the committed summary is
``research/formats/stock-shapes.md``.

``--films`` adds more films beyond the ten VAULT films, one ``stuntreel`` process each, so one
broken film cannot stop the rest: ``kit`` is ``<data root>/playone-dist/VAULT/*.FLM``, ``community``
is every other distinct film under the corpus, ``all`` is both. Each extra film writes to
``<out>/films/<slug>/`` and is skipped when its ``shapes.json`` already exists (resumable).

Usage: ``mise run shape-catalog -- [--frame-step N] [--top N] [--out DIR] [--data-root DIR]
[--films vault|kit|community|all] [--limit N]``
"""

from __future__ import annotations

import argparse
import hashlib
import re
import shutil
import subprocess
import sys
from pathlib import Path

from stunt_reel import batch_films, dataroot
from stunt_reel.parity_pipeline import SIDATA

#: The film sets ``--films`` accepts; ``vault`` is the ten retail films alone.
FILM_SETS = ("vault", "kit", "community", "all")
#: The kit's own films, under the data root (its ``VAULT`` folder, as the demo kit ships it).
KIT = Path("playone-dist/VAULT")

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


def _sha256(path: Path) -> str:
    """The SHA-256 of ``path``'s bytes."""
    return hashlib.sha256(path.read_bytes()).hexdigest()


def extra_films(root: Path, corpus: Path, which: str) -> list[tuple[str, Path]]:
    """The ``(slug, film)`` pairs ``--films which`` adds to the VAULT run, by content.

    A film whose bytes match a VAULT film is left out, so the kit's CTRY and INTRO (copies of the
    retail films) are not catalogued twice. Slugs are unique, derived from the folder and name.
    """
    if which not in FILM_SETS:
        raise CatalogError(f"--films must be one of {', '.join(FILM_SETS)}")
    if which == "vault":
        return []
    _, _, vault = inputs(corpus)
    taken = {_sha256(film) for film in vault}
    candidates: list[Path] = []
    if which in ("kit", "all"):
        kit = root / KIT
        if kit.is_dir():
            candidates += sorted(p for p in kit.iterdir() if p.suffix.upper() == ".FLM")
    if which in ("community", "all"):
        candidates += [film.flm for film in batch_films.discover(corpus)]
    found: list[tuple[str, Path]] = []
    used: set[str] = set()
    for film in candidates:
        digest = _sha256(film)
        if digest in taken:
            continue
        taken.add(digest)
        slug = re.sub(r"[^a-z0-9]+", "-", f"{film.parent.name}-{film.stem}".lower()).strip("-")
        if slug in used:
            slug = f"{slug}-{digest[:8]}"
        used.add(slug)
        found.append((slug, film))
    return found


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
    parser = argparse.ArgumentParser(
        description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter
    )
    parser.add_argument("--frame-step", type=int, default=1, help="render every N-th tick")
    parser.add_argument("--top", type=int, default=40, help="rows of the ranking in shapes.md")
    parser.add_argument(
        "--out", type=Path, help="output directory (default <data root>/catalog/shapes)"
    )
    parser.add_argument("--data-root", type=Path, help="data root (default the configured one)")
    parser.add_argument(
        "--films",
        choices=FILM_SETS,
        default="vault",
        help="films beyond the VAULT run: kit, community or all (default vault only)",
    )
    parser.add_argument("--limit", type=int, default=None, help="at most N extra films")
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
    try:
        extra = extra_films(root, corpus, args.films)
    except CatalogError as err:
        sys.stderr.write(f"shape-catalog: {err}\n")
        return 2
    if args.limit is not None:
        extra = extra[: args.limit]
    commit = _commit()
    if args.films in ("vault", "all"):
        argv_run = command(game, sidata, films, out, args.frame_step, args.top, commit)
        code = _run(argv_run)
        if code != 0 or args.films == "vault":
            return code
    failed = 0
    for slug, film in extra:
        target = out / "films" / slug
        if (target / "shapes.json").exists():
            continue
        argv_run = command(game, sidata, [film], target, args.frame_step, args.top, commit)
        if _run(argv_run) != 0:
            failed += 1
            sys.stderr.write(f"shape-catalog: {slug}: failed, going on\n")
    print(f"shape-catalog: {len(extra) - failed} of {len(extra)} extra films catalogued")
    return 1 if extra and failed == len(extra) else 0


def _run(argv_run: list[str]) -> int:
    """Run one ``stuntreel shape-catalog`` argv from the repository root; its exit code."""
    cargo = shutil.which(argv_run[0]) or argv_run[0]
    return subprocess.run([cargo, *argv_run[1:]], check=False, cwd=dataroot.REPO_ROOT).returncode  # noqa: S603


if __name__ == "__main__":
    sys.exit(main())
