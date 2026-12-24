"""The map-contacts command: what it refuses, and the films and paths it hands the CLI."""

from __future__ import annotations

import importlib.util
from pathlib import Path
from typing import Any

import pytest

from stunt_reel import dataroot

SCRIPTS = Path(__file__).resolve().parent.parent / "python" / "scripts"


def _load() -> Any:
    spec = importlib.util.spec_from_file_location("map_contacts", SCRIPTS / "map_contacts.py")
    assert spec is not None
    assert spec.loader is not None
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


map_contacts = _load()


def _corpus(tmp_path: Path) -> Path:
    corpus = tmp_path / "corpus"
    (corpus / "stuntisl" / "RES").mkdir(parents=True)
    vault = corpus / "stuntisl" / "VAULT"
    vault.mkdir()
    (vault / "CTRY.FLM").write_bytes(b"vault film")
    films = corpus / "siarchive" / "Films"
    films.mkdir(parents=True)
    # A distinct path and distinct bytes, since discover keeps one copy by hash.
    (films / "EXTRA.FLM").write_bytes(b"archive film")
    (corpus / map_contacts.SIDATA).mkdir(parents=True)
    return corpus


def test_both_film_sources_reach_the_film_list(tmp_path: Path) -> None:
    corpus = _corpus(tmp_path)
    game, sidata, films = map_contacts.inputs(corpus)
    out = tmp_path / "out"
    film_list = map_contacts.write_film_list(out, films)
    lines = film_list.read_text(encoding="utf-8").splitlines()
    assert {Path(line).name for line in lines} == {"CTRY.FLM", "EXTRA.FLM"}
    argv = map_contacts.command(game, sidata, films, out, "abc")
    assert argv[argv.index("map-contacts") + 1 : argv.index("map-contacts") + 3] == [
        "--game",
        str(game),
    ]
    assert argv[argv.index("--film-list") + 1] == str(film_list)
    assert argv[argv.index("--sidata") + 1] == str(sidata)
    assert argv[argv.index("--out") + 1] == str(out)
    assert argv[-2:] == ["--commit", "abc"]


def test_vault_only_drops_the_archive_film(tmp_path: Path) -> None:
    corpus = _corpus(tmp_path)
    _, _, films = map_contacts.inputs(corpus, vault_only=True)
    assert [film.name for film in films] == ["CTRY.FLM"]


def test_films_replaces_the_discovered_list(tmp_path: Path) -> None:
    corpus = _corpus(tmp_path)
    extra = corpus / "siarchive" / "Films" / "EXTRA.FLM"
    _, _, films = map_contacts.inputs(corpus, films=[extra])
    assert films == [extra]


def test_limit_keeps_the_first_films(tmp_path: Path) -> None:
    corpus = _corpus(tmp_path)
    _, _, films = map_contacts.inputs(corpus, limit=1)
    assert len(films) == 1
    assert films[0].name in {"CTRY.FLM", "EXTRA.FLM"}


def test_a_corpus_without_the_full_game_exits_2(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    corpus = tmp_path / "corpus"
    (corpus / "stisldem").mkdir(parents=True)
    monkeypatch.setattr(dataroot, "require_corpus_or_report", lambda _program, _root=None: corpus)
    assert map_contacts.main(["--data-root", str(tmp_path)]) == 2
    with pytest.raises(map_contacts.MapContactsError, match="stuntisl"):
        map_contacts.inputs(corpus)


def test_a_game_without_sidata_exits_2(tmp_path: Path, monkeypatch: pytest.MonkeyPatch) -> None:
    corpus = _corpus(tmp_path)
    (corpus / map_contacts.SIDATA).rmdir()
    monkeypatch.setattr(dataroot, "require_corpus_or_report", lambda _program, _root=None: corpus)
    assert map_contacts.main(["--data-root", str(tmp_path), "--vault-only"]) == 2
    with pytest.raises(map_contacts.MapContactsError, match="SIDATA"):
        map_contacts.inputs(corpus, vault_only=True)
