"""The community film scripts the project site serves (ADR 0070).

``data/films/catalogue.csv`` marks each film ``hosted`` or ``held:<why>``; ``data/films/held.toml``
keeps films off the site after the fact (a takedown request, a readme that forbids passing a film
on, unclear provenance) without regenerating the catalogue. :func:`hosted_films` reads both and
refuses a hosted film whose hash ``data/films/sources.toml`` sorts as anything but community:
Disney's films, matched by hash whatever their names, and the kit's. :func:`stage` writes each hosted script,
checked by hash, gzipped, as ``films/v1/<id>.flm.gz``; :func:`check_site` fetches each object
back from the deployed site.
"""

from __future__ import annotations

import csv
import gzip
import hashlib
import re
import time
import tomllib
import urllib.request
from concurrent.futures import ThreadPoolExecutor
from dataclasses import dataclass
from typing import TYPE_CHECKING
lazy from pathlib import Path

from stunt_reel.dataroot import REPO_ROOT

if TYPE_CHECKING:
    from collections.abc import Callable, Iterable, Mapping

__all__ = [
    "ARCHIVE",
    "CATALOGUE_PATH",
    "HELD_PATH",
    "OBJECT_DIR",
    "FilmHostingError",
    "HostedFilm",
    "check_site",
    "guarded_hashes",
    "gzip_bytes",
    "hosted_films",
    "object_path",
    "read_held",
    "stage",
]

FILMS_DIR: Path = REPO_ROOT / "data" / "films"

#: The committed catalogue, the allow-list (#2413).
CATALOGUE_PATH: Path = FILMS_DIR / "catalogue.csv"

#: The committed held list: films kept off the site whatever the catalogue says.
HELD_PATH: Path = FILMS_DIR / "held.toml"

#: Films sorted by hand; every row is guarded, since none is a community film.
SOURCES_PATH: Path = FILMS_DIR / "sources.toml"

#: The cloud archive the deploy stages from: every ``.FLM`` under ``siarchive/Films/``.
ARCHIVE = "corpus-community-films"

#: Where the objects sit under the site root.
OBJECT_DIR = "films/v1"

_ID = re.compile(r"[0-9a-f]{16}")
_SHA256 = re.compile(r"[0-9a-f]{64}")


class FilmHostingError(RuntimeError):
    """The catalogue, the held list or a staged file breaks a hosting rule."""


@dataclass(frozen=True)
class HostedFilm:
    """One script the site serves."""

    id: str
    sha256: str
    flm_bytes: int
    #: Its paths under ``siarchive/Films/``; any one holds the same bytes.
    names: tuple[str, ...]


def object_path(film_id: str) -> str:
    """The film's object path under the site root."""
    return f"{OBJECT_DIR}/{film_id}.flm.gz"


def read_held(path: Path = HELD_PATH) -> dict[str, str]:
    """The held list: film id to why it is held. Raises FilmHostingError on a malformed row."""
    try:
        rows = tomllib.loads(path.read_text(encoding="utf-8")).get("film", [])
    except (OSError, tomllib.TOMLDecodeError) as err:
        raise FilmHostingError(f"cannot read {path}: {err}") from err
    held: dict[str, str] = {}
    for row in rows:
        film_id, why = row.get("id"), row.get("why")
        if not isinstance(film_id, str) or not _ID.fullmatch(film_id):
            raise FilmHostingError(f"{path.name}: {film_id!r} is not a 16-hex film id")
        if not isinstance(why, str) or not why.strip():
            raise FilmHostingError(f"{path.name}: film {film_id} has no why")
        held[film_id] = why
    return held


def guarded_hashes(sources: Path = SOURCES_PATH) -> dict[str, str]:
    """Hashes never hosted, each to its ``sources.toml`` source (``disney``, ``kit``, ...)."""
    try:
        rows = tomllib.loads(sources.read_text(encoding="utf-8"))["film"]
        guarded = {row["sha256"]: row["source"] for row in rows}
    except (OSError, tomllib.TOMLDecodeError, KeyError, TypeError) as err:
        raise FilmHostingError(f"cannot read the guarded hashes: {err!r}") from err
    return guarded


def hosted_films(
    catalogue: Path = CATALOGUE_PATH,
    held: Mapping[str, str] | None = None,
    guarded: Mapping[str, str] | None = None,
) -> list[HostedFilm]:
    """The catalogue's hosted films less the held ones, in catalogue order.

    Raises FilmHostingError when a hosted row's hash is guarded, its id is not its hash's
    first 16 hex digits, it names no path, or an id repeats.
    """
    held = read_held() if held is None else held
    guarded = guarded_hashes() if guarded is None else guarded
    films: list[HostedFilm] = []
    seen: set[str] = set()
    try:
        with catalogue.open(encoding="utf-8", newline="") as f:
            rows = list(csv.DictReader(f))
    except OSError as err:
        raise FilmHostingError(f"cannot read {catalogue}: {err}") from err
    for row in rows:
        if row["hosting"] != "hosted":
            continue
        film_id, sha = row["id"], row["sha256"]
        if not _SHA256.fullmatch(sha) or film_id != sha[:16]:
            raise FilmHostingError(f"{catalogue.name}: id {film_id} is not its sha256's prefix")
        if sha in guarded:
            raise FilmHostingError(
                f"{catalogue.name}: hosted film {film_id} is a {guarded[sha]} film"
            )
        if film_id in seen:
            raise FilmHostingError(f"{catalogue.name}: film {film_id} appears twice")
        seen.add(film_id)
        names = tuple(name for name in row["names"].split(";") if name)
        if not names:
            raise FilmHostingError(f"{catalogue.name}: hosted film {film_id} names no file")
        if film_id not in held:
            films.append(HostedFilm(film_id, sha, int(row["flm_bytes"]), names))
    return films


def gzip_bytes(data: bytes) -> bytes:
    """*data* gzipped at level 9 with no name and no timestamp, so equal input gives equal bytes."""
    return gzip.compress(data, compresslevel=9, mtime=0)


def stage(films: Iterable[HostedFilm], films_root: Path, site: Path) -> tuple[int, int]:
    """Writes each film from *films_root* to ``site/films/v1/<id>.flm.gz``.

    Returns how many files and gzipped bytes it wrote. Raises FilmHostingError when no path of
    a film exists under *films_root* or its bytes differ from its hash.
    """
    out = site / OBJECT_DIR
    out.mkdir(parents=True, exist_ok=True)
    count = total = 0
    for film in films:
        source = next((films_root / n for n in film.names if (films_root / n).is_file()), None)
        if source is None:
            raise FilmHostingError(f"film {film.id}: none of {film.names} is in {films_root}")
        data = source.read_bytes()
        if hashlib.sha256(data).hexdigest() != film.sha256:
            raise FilmHostingError(f"film {film.id}: {source} differs from its catalogue hash")
        packed = gzip_bytes(data)
        (site / object_path(film.id)).write_bytes(packed)
        count += 1
        total += len(packed)
    return count, total


def _urlopen(url: str) -> bytes:
    with urllib.request.urlopen(url, timeout=30) as response:  # noqa: S310 - https only, below
        data: bytes = response.read()
        return data


#: Seconds to wait before each retry of a failed fetch: a fresh deploy can answer 404 briefly.
RETRY_DELAYS = (10.0, 30.0)


def _check_one(
    film: HostedFilm, base_url: str, fetch: Callable[[str], bytes], sleep: Callable[[float], None]
) -> str | None:
    url = f"{base_url.rstrip('/')}/{object_path(film.id)}"
    error = None
    for delay in (0.0, *RETRY_DELAYS):
        if delay:
            sleep(delay)
        try:
            data = gzip.decompress(fetch(url))
        except (OSError, EOFError) as err:  # urllib.error.URLError is an OSError
            error = f"{film.id}: cannot fetch {url}: {err}"
            continue
        if hashlib.sha256(data).hexdigest() != film.sha256:
            return f"{film.id}: {url} inflates to bytes that differ from its catalogue hash"
        return None
    return error


def check_site(
    films: Iterable[HostedFilm],
    base_url: str,
    *,
    fetch: Callable[[str], bytes] = _urlopen,
    sleep: Callable[[float], None] = time.sleep,
    jobs: int = 8,
) -> list[str]:
    """One line per film the site at *base_url* does not serve intact, retried after each of
    :data:`RETRY_DELAYS`."""
    if not base_url.startswith("https://"):
        raise FilmHostingError(f"check_site reads https URLs only, not {base_url}")
    with ThreadPoolExecutor(max_workers=jobs) as pool:
        results = pool.map(lambda film: _check_one(film, base_url, fetch, sleep), films)
        return [line for line in results if line is not None]
