"""Tests for staging and checking the community film scripts the site serves (ADR 0070)."""

from __future__ import annotations

import gzip
import hashlib
from typing import TYPE_CHECKING

import pytest

from stunt_reel import film_hosting
from stunt_reel.film_hosting import FilmHostingError, HostedFilm

if TYPE_CHECKING:
    from pathlib import Path

_HEADER = "id,sha256,flm_bytes,hosting,names\n"


def _film(data: bytes, name: str, hosting: str = "hosted") -> tuple[str, str]:
    """A catalogue row for *data* and its sha256."""
    sha = hashlib.sha256(data).hexdigest()
    return f"{sha[:16]},{sha},{len(data)},{hosting},{name}\n", sha


def _catalogue(tmp_path: Path, *rows: str) -> Path:
    path = tmp_path / "catalogue.csv"
    path.write_text(_HEADER + "".join(rows), encoding="utf-8")
    return path


def test_the_committed_catalogue_hosts_no_guarded_film() -> None:
    films = film_hosting.hosted_films()
    guarded = film_hosting.guarded_hashes()
    assert films
    assert "disney" in guarded.values()
    assert not {f.sha256 for f in films} & guarded.keys()


def test_every_held_id_names_a_catalogued_film() -> None:
    # A mistyped id in a takedown would otherwise hold nothing.
    with film_hosting.CATALOGUE_PATH.open(encoding="utf-8") as f:
        ids = {line.split(",", 1)[0] for line in f}
    assert set(film_hosting.read_held()) <= ids


def test_a_hosted_disney_hash_fails_whatever_its_name(tmp_path: Path) -> None:
    row, sha = _film(b"disney", "NewPLAY/Vault/DINTRO.FLM")
    with pytest.raises(FilmHostingError, match="is a disney film"):
        film_hosting.hosted_films(_catalogue(tmp_path, row), {}, {sha: "disney"})


def test_a_held_film_is_dropped_and_others_kept(tmp_path: Path) -> None:
    kept, _ = _film(b"kept", "FLMOnly/KEPT.FLM")
    dropped, sha = _film(b"dropped", "FLMOnly/DROP.FLM")
    unhosted, _ = _film(b"custom", "FLMOnly/CUSTOM.FLM", "held:custom-shapes")
    films = film_hosting.hosted_films(
        _catalogue(tmp_path, kept, dropped, unhosted), {sha[:16]: "author asked"}, {}
    )
    assert [f.names for f in films] == [("FLMOnly/KEPT.FLM",)]


def test_an_id_that_is_not_its_hash_prefix_fails(tmp_path: Path) -> None:
    row, _ = _film(b"x", "FLMOnly/X.FLM")
    with pytest.raises(FilmHostingError, match="prefix"):
        film_hosting.hosted_films(_catalogue(tmp_path, "0" + row[1:]), {}, {})


def test_read_held_checks_its_rows(tmp_path: Path) -> None:
    path = tmp_path / "held.toml"
    path.write_text('[[film]]\nid = "0123456789abcdef"\nwhy = "asked"\n', encoding="utf-8")
    assert film_hosting.read_held(path) == {"0123456789abcdef": "asked"}
    path.write_text('[[film]]\nid = "0123"\nwhy = "asked"\n', encoding="utf-8")
    with pytest.raises(FilmHostingError, match="16-hex"):
        film_hosting.read_held(path)
    path.write_text('[[film]]\nid = "0123456789abcdef"\n', encoding="utf-8")
    with pytest.raises(FilmHostingError, match="no why"):
        film_hosting.read_held(path)


def _hosted(data: bytes, *names: str) -> HostedFilm:
    sha = hashlib.sha256(data).hexdigest()
    return HostedFilm(sha[:16], sha, len(data), names)


def test_stage_writes_reproducible_gzip_from_any_path(tmp_path: Path) -> None:
    films_root = tmp_path / "Films"
    (films_root / "OldPLAY").mkdir(parents=True)
    (films_root / "OldPLAY" / "A.FLM").write_bytes(b"script")
    film = _hosted(b"script", "NewPLAY/A.FLM", "OldPLAY/A.FLM")
    assert film_hosting.stage([film], films_root, tmp_path / "site")[0] == 1
    packed = (tmp_path / "site" / film_hosting.object_path(film.id)).read_bytes()
    assert gzip.decompress(packed) == b"script"
    assert packed == film_hosting.gzip_bytes(b"script")


def test_stage_refuses_bytes_that_differ_from_the_hash(tmp_path: Path) -> None:
    films_root = tmp_path / "Films"
    films_root.mkdir()
    (films_root / "A.FLM").write_bytes(b"changed")
    with pytest.raises(FilmHostingError, match="differs"):
        film_hosting.stage([_hosted(b"script", "A.FLM")], films_root, tmp_path / "site")
    with pytest.raises(FilmHostingError, match="none of"):
        film_hosting.stage([_hosted(b"script", "B.FLM")], films_root, tmp_path / "site")


def test_check_site_reports_missing_and_wrong_objects() -> None:
    good, bad, gone = _hosted(b"good", "G.FLM"), _hosted(b"bad", "B.FLM"), _hosted(b"x", "X.FLM")
    served = {
        f"https://site.example/{film_hosting.object_path(good.id)}": gzip.compress(b"good"),
        f"https://site.example/{film_hosting.object_path(bad.id)}": gzip.compress(b"other"),
    }
    calls: list[str] = []

    def fetch(url: str) -> bytes:
        calls.append(url)
        if url not in served:
            raise OSError("HTTP Error 404")
        return served[url]

    waits: list[float] = []
    problems = film_hosting.check_site(
        [good, bad, gone], "https://site.example/", fetch=fetch, sleep=waits.append
    )
    assert len(problems) == 2
    assert problems[0].startswith(bad.id)
    assert "differ" in problems[0]
    assert problems[1].startswith(gone.id)
    assert "404" in problems[1]
    assert calls.count(next(u for u in calls if gone.id in u)) == 3
    assert waits == list(film_hosting.RETRY_DELAYS)


def test_check_site_reads_https_only() -> None:
    with pytest.raises(FilmHostingError, match="https"):
        film_hosting.check_site([], "http://site.example")
