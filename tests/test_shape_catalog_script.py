"""The shape-catalog command: what it refuses, and the films and paths it hands the CLI."""

from __future__ import annotations

import importlib.util
from pathlib import Path
from typing import Any

import pytest

SCRIPTS = Path(__file__).resolve().parent.parent / "python" / "scripts"


def _load() -> Any:
    spec = importlib.util.spec_from_file_location("shape_catalog", SCRIPTS / "shape_catalog.py")
    assert spec is not None
    assert spec.loader is not None
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


shape_catalog = _load()


def _corpus(tmp_path: Path, films: list[str]) -> Path:
    corpus = tmp_path / "corpus"
    (corpus / "stuntisl" / "RES").mkdir(parents=True)
    vault = corpus / "stuntisl" / "VAULT"
    vault.mkdir()
    for name in films:
        (vault / name).write_bytes(b"")
    (corpus / shape_catalog.SIDATA).mkdir(parents=True)
    return corpus


def test_the_vault_films_are_passed_sorted_and_only_films(tmp_path: Path) -> None:
    corpus = _corpus(tmp_path, ["TOD.FLM", "ctry.flm", "BOMB.FLM", "BOMB.TKE"])
    game, sidata, films = shape_catalog.inputs(corpus)
    assert [f.name for f in films] == ["BOMB.FLM", "ctry.flm", "TOD.FLM"]
    argv = shape_catalog.command(game, sidata, films, tmp_path / "out", 1, 40, "abc")
    assert argv[argv.index("shape-catalog") + 1 : argv.index("shape-catalog") + 3] == [
        "--game",
        str(game),
    ]
    assert [argv[i + 1] for i, a in enumerate(argv) if a == "--film"] == [str(f) for f in films]
    assert argv[-2:] == ["--commit", "abc"]


def test_a_corpus_without_the_full_game_is_refused_naming_it(tmp_path: Path) -> None:
    corpus = tmp_path / "corpus"
    (corpus / "stisldem").mkdir(parents=True)
    with pytest.raises(shape_catalog.CatalogError, match="stuntisl"):
        shape_catalog.inputs(corpus)


def test_a_game_without_sidata_is_refused_naming_it(tmp_path: Path) -> None:
    corpus = _corpus(tmp_path, ["CTRY.FLM"])
    (corpus / shape_catalog.SIDATA).rmdir()
    with pytest.raises(shape_catalog.CatalogError, match="SIDATA"):
        shape_catalog.inputs(corpus)


def test_extra_films_skip_vault_copies_and_keep_community(tmp_path: Path) -> None:
    corpus = _corpus(tmp_path, ["A.FLM"])
    sets = corpus / "stuntisl" / "SIFILMS"
    sets.mkdir()
    (sets / "SET.FLM").write_bytes(b"community")
    root = tmp_path / "root"
    kit = root / "playone-dist" / "VAULT"
    kit.mkdir(parents=True)
    (kit / "COPY.FLM").write_bytes((corpus / "stuntisl" / "VAULT" / "A.FLM").read_bytes())
    found = shape_catalog.extra_films(root, corpus, "all")
    assert [slug for slug, _ in found] == ["sifilms-set"]
    assert shape_catalog.extra_films(root, corpus, "vault") == []
