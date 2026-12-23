"""Catalog every stock shape of the full game and what each retail vault film shows of it.

Runs ``stuntreel shape-catalog`` over ``corpus/stuntisl``'s ``RES\\`` and every film of its
``VAULT\\``, with FreeFlight's ``SIDATA`` for the island, and writes ``shapes.json`` and
``shapes.md`` to ``<data root>/catalog/shapes/``. The catalog holds the game's own shape names,
so it stays in the data root and is never committed (``NOTICE.md``); the committed summary is
``research/formats/stock-shapes.md``.

``--films`` adds more films beyond the ten VAULT films, one ``stuntreel`` process each, so one
broken film cannot stop the rest: ``kit`` is ``<data root>/playone-dist/VAULT/*.FLM``, ``community``
is every other distinct film under the corpus, ``all`` is both. A set whose films are absent exits
2. Each extra film writes to ``<out>/films/<slug>/`` and is skipped when its ``shapes.json`` was
made from the same film, ``.RES`` files, schema and frame step (resumable); ``--jobs N`` runs N of
them at once.

Each run first removes ``out``'s fetch pin, hash record and ``provenance.toml``. A ``--films all``
run without ``--limit`` then writes ``<out>/provenance.toml``, the record that
``mise run cloud-assets -- pack catalog-shapes`` checks, and exits 1 when any extra film failed.

Usage: ``mise run shape-catalog -- [--frame-step N] [--top N] [--out DIR] [--data-root DIR]
[--films vault|kit|community|all] [--limit N] [--jobs N]``
"""

from __future__ import annotations

import argparse
import hashlib
import json
import re
import shutil
import subprocess
import sys
from concurrent import futures
from pathlib import Path

from stunt_reel import batch_films, cloud_assets, dataroot
from stunt_reel.parity_pipeline import SIDATA

#: The film sets ``--films`` accepts; ``vault`` is the ten retail films alone.
FILM_SETS = ("vault", "kit", "community", "all")
#: The kit's own films, under the data root (its ``VAULT`` folder, as the demo kit ships it).
KIT = Path("playone-dist/VAULT")
#: The community films, under the corpus.
COMMUNITY = Path("siarchive/Films")
#: The catalog's ``schema``, as ``crates/stunt-cli/src/shape_catalog/report.rs`` writes it; a stale
#: copy here only reruns films.
SCHEMA = 2
#: The provenance record, beside the catalog.
RECORD = "provenance.toml"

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


def _films(directory: Path) -> list[Path]:
    """Every ``.FLM`` under *directory*, sorted; empty when it is not one."""
    return sorted(p for p in directory.rglob("*") if p.suffix.upper() == ".FLM")


def _kit_films(root: Path) -> list[Path]:
    """The ``.FLM`` files at the top of the kit folder, sorted; empty when it is not one."""
    kit = root / KIT
    return sorted(p for p in kit.iterdir() if p.suffix.upper() == ".FLM") if kit.is_dir() else []


def check_corpora(root: Path, corpus: Path, which: str) -> None:
    """Raises :class:`CatalogError` when the films ``--films which`` adds are not there."""
    if which in ("kit", "all") and not _kit_films(root):
        raise CatalogError(f"no films under {root / KIT} (mise run public-assets -- fetch)")
    if which in ("community", "all") and not _films(corpus / COMMUNITY):
        raise CatalogError(
            f"no films under {corpus / COMMUNITY} "
            "(mise run cloud-assets -- fetch corpus-community-films)"
        )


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
        candidates += _kit_films(root)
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


def res_sha256(game: Path) -> dict[str, str]:
    """The SHA-256 of every ``.RES`` file the catalog reads, by file name."""
    directory = _find(game, "RES")
    if directory is None:
        return {}
    return {
        p.name: _sha256(p)
        for p in directory.iterdir()
        if p.suffix.upper() == ".RES" and p.is_file()
    }


def is_current(catalog: Path, film: Path, frame_step: int, res: dict[str, str]) -> bool:
    """Whether the ``shapes.json`` at *catalog* was made from *film* and these inputs."""
    try:
        data = json.loads(catalog.read_text(encoding="utf-8"))
        return (
            data["schema"] == SCHEMA
            and data["frame_step"] == frame_step
            and data["res_sha256"] == res
            and [entry["sha256"] for entry in data["films"]] == [_sha256(film)]
        )
    except OSError, ValueError, KeyError, TypeError:
        return False


def film_set_sha256(vault: list[Path], extra: list[tuple[str, Path]]) -> str:
    """One digest of the expected films: a ``role<TAB>name<TAB>sha256`` line each, sorted."""
    lines = [f"vault\t{film.name.upper()}\t{_sha256(film)}\n" for film in vault]
    lines += [f"extra\t{slug}\t{_sha256(film)}\n" for slug, film in extra]
    return hashlib.sha256(b"".join(sorted(line.encode("utf-8") for line in lines))).hexdigest()


def write_record(
    out: Path,
    vault: list[Path],
    extra: list[tuple[str, Path]],
    failed: list[str],
    frame_step: int,
    commit: str | None,
) -> None:
    """Writes ``<out>/provenance.toml``: figures and digests, no film path or shape name."""
    on_disk = len(list(out.glob("films/*/shapes.json")))
    fields: dict[str, object] = {
        "archive": "catalog-shapes",
        "schema": SCHEMA,
        "frame_step": frame_step,
        "film_set_sha256": film_set_sha256(vault, extra),
        "vault_films": len(vault),
        "expected_films": len(vault) + len(extra),
        "catalogued_films": len(vault) + on_disk,
        "failed_films": sorted(failed),
        "built_from_commit": commit or "",
    }
    text = "".join(f"{key} = {json.dumps(value)}\n" for key, value in fields.items())
    out.mkdir(parents=True, exist_ok=True)
    (out / RECORD).write_text(text, encoding="utf-8", newline="\n")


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
    parser.add_argument("--jobs", type=int, default=1, help="extra films run at once (default 1)")
    args = parser.parse_args(argv)
    if args.jobs < 1:
        parser.error("--jobs must be at least 1")
    root = dataroot.data_root_flag(args.data_root)
    corpus = dataroot.require_corpus_or_report("shape-catalog", root)
    if corpus is None:
        return 2
    try:
        game, sidata, films = inputs(corpus)
        check_corpora(root, corpus, args.films)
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
    for name in (cloud_assets.PIN_FILE, cloud_assets.HASHES_FILE, RECORD):
        (out / name).unlink(missing_ok=True)
    commit = _commit()
    if args.films in ("vault", "all"):
        argv_run = command(game, sidata, films, out, args.frame_step, args.top, commit)
        code = _run(argv_run)
        if code != 0 or args.films == "vault":
            return code
    res = res_sha256(game)

    def catalogue(item: tuple[str, Path]) -> str | None:
        """Catalogs one extra film unless it is current; its slug if it failed."""
        slug, film = item
        target = out / "films" / slug
        if is_current(target / "shapes.json", film, args.frame_step, res):
            return None
        (target / "shapes.json").unlink(missing_ok=True)
        argv_run = command(game, sidata, [film], target, args.frame_step, args.top, commit)
        if _run(argv_run) == 0:
            return None
        sys.stderr.write(f"shape-catalog: {slug}: failed, going on\n")
        return slug

    with futures.ThreadPoolExecutor(max_workers=args.jobs) as pool:
        failed = [slug for slug in pool.map(catalogue, extra) if slug is not None]
    print(f"shape-catalog: {len(extra) - len(failed)} of {len(extra)} extra films catalogued")
    if args.films == "all":
        if args.limit is None:
            write_record(out, films, extra, failed, args.frame_step, commit)
        return 1 if failed else 0
    return 1 if extra and len(failed) == len(extra) else 0


def _run(argv_run: list[str]) -> int:
    """Run one ``stuntreel shape-catalog`` argv from the repository root; its exit code."""
    cargo = shutil.which(argv_run[0]) or argv_run[0]
    return subprocess.run([cargo, *argv_run[1:]], check=False, cwd=dataroot.REPO_ROOT).returncode  # noqa: S603


if __name__ == "__main__":
    sys.exit(main())
