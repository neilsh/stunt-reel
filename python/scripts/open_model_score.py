"""Score each corpus film's island contacts and framing as drawn with open models.

Runs ``stuntreel map-contacts --score-open-models data/open`` over the same films and island
as ``mise run map-contacts`` and prints ``open-model-score.csv``: per film, contact recall,
actor-in-rock and missed-solid placements, and framing Jaccard
(``research/parity/measurement/open-models.md``). Output goes to
``<data root>/catalog/open-model-score/`` and is never committed (``NOTICE.md``).

``--films`` scores the named corpus slugs and prints each one's slug and ``.FLM`` SHA-256.

Usage: ``mise run open-model-score -- [--films SLUG,... | --vault-only] [--limit N] [--out DIR]
[--data-root DIR]``
"""

from __future__ import annotations

import argparse
import csv
import importlib.util
import shutil
import subprocess
import sys
from pathlib import Path
from typing import Any

from stunt_reel import batch_films, dataroot

#: Where the score goes, under the data root.
OUT = Path("catalog/open-model-score")
#: The open-model directory scored, under the repository.
OPEN_MODELS = Path("data/open")


def _map_contacts() -> Any:
    """The sibling ``map_contacts`` script, whose inputs and argv this one reuses."""
    spec = importlib.util.spec_from_file_location(
        "map_contacts", Path(__file__).resolve().parent / "map_contacts.py"
    )
    if spec is None or spec.loader is None:
        raise ImportError("map_contacts.py not found beside open_model_score.py")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


class SelectionError(ValueError):
    """``--films`` names no film, an unknown slug or a repeated file name."""


def select_films(corpus: Path, slugs: list[str]) -> list[batch_films.BatchFilm]:
    """The films of *corpus* named by *slugs*, sorted by slug.

    Raises :class:`SelectionError`; a repeated file name is refused because the CSV names a
    film by its file name only.
    """
    if not slugs:
        raise SelectionError("--films names no film")
    by_slug = {film.slug: film for film in batch_films.discover(corpus)}
    unknown = sorted(set(slugs) - set(by_slug))
    if unknown:
        raise SelectionError(f"unknown slug(s): {', '.join(unknown)}")
    films = [by_slug[slug] for slug in sorted(set(slugs))]
    seen: dict[str, str] = {}
    for film in films:
        other = seen.setdefault(film.flm.name, film.slug)
        if other != film.slug:
            raise SelectionError(
                f"{other} and {film.slug} share the file name {film.flm.name}; "
                "score them in separate runs"
            )
    return films


def _ratio(text: str) -> str:
    """A CSV ratio as a percentage, or ``-`` when empty."""
    return f"{float(text) * 100:5.1f}%" if text else "    -"


def summary(csv_path: Path, identities: dict[str, tuple[str, str]] | None = None) -> list[str]:
    """One line per film of *csv_path* (``open-model-score.csv``) and a total line.

    *identities* maps a selected film's file name to its slug and SHA-256; a selected film the
    CSV lacks gets a ``no score`` line.
    """
    identities = identities or {}

    def identity(name: str) -> str:
        if name not in identities:
            return ""
        slug, sha256 = identities[name]
        return f"  slug {slug}  sha256 {sha256}"

    with csv_path.open(encoding="utf-8", newline="") as handle:
        rows = list(csv.DictReader(handle))
    lines = []
    contact = matched = rock = missed = 0
    for row in rows:
        lines.append(
            f"{row['film']:<14} recall {_ratio(row['recall'])} "
            f"({row['matched_ticks']}/{row['contact_ticks']})  "
            f"actor_in_rock {row['actor_in_rock']:>3}  missed_solid {row['missed_solid']:>3}  "
            f"framing {_ratio(row['framing_jaccard'])}{identity(row['film'])}"
        )
        contact += int(row["contact_ticks"])
        matched += int(row["matched_ticks"])
        rock += int(row["actor_in_rock"])
        missed += int(row["missed_solid"])
    scored = {row["film"] for row in rows}
    lines += [f"{name:<14} no score{identity(name)}" for name in identities if name not in scored]
    total = _ratio(str(matched / contact)) if contact else "    -"
    lines.append(
        f"{'TOTAL':<14} recall {total} ({matched}/{contact})  "
        f"actor_in_rock {rock:>3}  missed_solid {missed:>3}  films {len(rows)}"
    )
    return lines


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(
        description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter
    )
    which = parser.add_mutually_exclusive_group()
    which.add_argument("--vault-only", action="store_true", help="score only VAULT's films")
    which.add_argument("--films", help="comma list of corpus slugs to score")
    parser.add_argument("--limit", type=int, help="keep the first N films after the filter")
    parser.add_argument("--out", type=Path, help=f"output directory (default <data root>/{OUT})")
    parser.add_argument("--data-root", type=Path, help="data root (default the configured one)")
    args = parser.parse_args(argv)
    if args.films is not None and args.limit is not None:
        parser.error("argument --limit: not allowed with argument --films")
    map_contacts = _map_contacts()
    root = dataroot.data_root_flag(args.data_root)
    corpus = dataroot.require_corpus_or_report("open-model-score", root)
    if corpus is None:
        return 2
    try:
        selected = None
        if args.films is not None:
            slugs = [slug.strip() for slug in args.films.split(",") if slug.strip()]
            selected = select_films(corpus, slugs)
        game, sidata, films = map_contacts.inputs(
            corpus,
            args.vault_only,
            args.limit,
            None if selected is None else [film.flm for film in selected],
        )
    except (map_contacts.MapContactsError, SelectionError) as err:
        sys.stderr.write(f"open-model-score: {err}\n")
        return 2
    out = args.out or root / OUT
    argv_run = [
        *map_contacts.command(game, sidata, films, out, map_contacts._commit()),
        "--score-open-models",
        str(dataroot.REPO_ROOT / OPEN_MODELS),
    ]
    cargo = shutil.which(argv_run[0]) or argv_run[0]
    done = subprocess.run([cargo, *argv_run[1:]], check=False, cwd=dataroot.REPO_ROOT)  # noqa: S603
    if done.returncode != 0:
        return done.returncode
    identities = {film.flm.name: (film.slug, film.sha256) for film in selected or []}
    print("\n".join(summary(out / "open-model-score.csv", identities)))
    return 0


if __name__ == "__main__":
    sys.exit(main())
