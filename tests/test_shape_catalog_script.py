"""The shape-catalog command: what it refuses, and the films and paths it hands the CLI."""

from __future__ import annotations

import hashlib
import importlib.util
import json
import shutil
import tomllib
from dataclasses import dataclass
from pathlib import Path
from typing import Any

import pytest

from stunt_reel import dataroot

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


def _sha(data: bytes) -> str:
    return hashlib.sha256(data).hexdigest()


def test_the_film_set_digest_is_one_sorted_line_per_film(tmp_path: Path) -> None:
    vault = tmp_path / "ctry.flm"
    vault.write_bytes(b"v")
    extra = tmp_path / "x.flm"
    extra.write_bytes(b"e")
    lines = f"extra\tvault-x\t{_sha(b'e')}\nvault\tCTRY.FLM\t{_sha(b'v')}\n"
    assert shape_catalog.film_set_sha256([vault], [("vault-x", extra)]) == _sha(lines.encode())


class Run:
    """A stand-in for ``stuntreel shape-catalog``: writes ``shapes.json``, failing named films."""

    def __init__(self, res: dict[str, str]) -> None:
        self.res = res
        self.failing: set[str] = set()
        self.films: list[str] = []

    def __call__(self, argv: list[str]) -> int:
        films = [Path(argv[i + 1]) for i, a in enumerate(argv) if a == "--film"]
        if len(films) == 1 and films[0].name in self.failing:
            return 101
        self.films += [film.name for film in films]
        out = Path(argv[argv.index("--out") + 1])
        out.mkdir(parents=True, exist_ok=True)
        data = {
            "schema": 2,
            "frame_step": int(argv[argv.index("--frame-step") + 1]),
            "res_sha256": self.res,
            "films": [{"sha256": _sha(film.read_bytes())} for film in films],
        }
        (out / "shapes.json").write_text(json.dumps(data), encoding="utf-8")
        return 0


@dataclass
class Root:
    path: Path
    run: Run

    def main(self, *args: str) -> int:
        base = ["--data-root", str(self.path), "--frame-step", "5", "--jobs", "2"]
        code: int = shape_catalog.main([*base, *args])
        return code

    @property
    def out(self) -> Path:
        return self.path / "catalog" / "shapes"

    def record(self) -> dict[str, Any]:
        return tomllib.loads((self.out / "provenance.toml").read_text(encoding="utf-8"))


@pytest.fixture
def data_root(tmp_path: Path, monkeypatch: pytest.MonkeyPatch) -> Root:
    corpus = _corpus(tmp_path, ["A.FLM"])
    (corpus / "stuntisl" / "VAULT" / "A.FLM").write_bytes(b"vault")
    (corpus / "stuntisl" / "RES" / "X.RES").write_bytes(b"res")
    for folder, name, data in (
        (corpus / "siarchive" / "Films" / "set", "B.FLM", b"community"),
        (tmp_path / "playone-dist" / "VAULT", "C.FLM", b"kit"),
    ):
        folder.mkdir(parents=True, exist_ok=True)
        (folder / name).write_bytes(data)
    run = Run({"X.RES": _sha(b"res")})
    monkeypatch.setattr(shape_catalog, "_run", run)
    monkeypatch.setattr(shape_catalog, "_commit", lambda: "c" * 40)
    monkeypatch.setattr(dataroot, "require_corpus_or_report", lambda _tool, _root: corpus)
    return Root(tmp_path, run)


@pytest.mark.parametrize(
    ("folder", "command"),
    [("playone-dist", "public-assets"), ("corpus/siarchive/Films", "corpus-community-films")],
)
def test_all_refuses_a_missing_corpus(
    data_root: Root, folder: str, command: str, capsys: pytest.CaptureFixture[str]
) -> None:
    shutil.rmtree(data_root.path / folder)
    assert data_root.main("--films", "all") == 2
    assert command in capsys.readouterr().err
    assert data_root.run.films == []


def test_kit_films_in_a_subfolder_only_count_as_missing(
    data_root: Root, capsys: pytest.CaptureFixture[str]
) -> None:
    kit = data_root.path / shape_catalog.KIT
    films = [p for p in kit.iterdir() if p.suffix.upper() == ".FLM"]
    (kit / "sub").mkdir()
    for film in films:
        film.rename(kit / "sub" / film.name)
    assert data_root.main("--films", "kit") == 2
    assert "public-assets" in capsys.readouterr().err


def test_all_writes_the_record_and_a_failed_film_exits_1(data_root: Root) -> None:
    assert data_root.main("--films", "all") == 0
    record = data_root.record()
    assert (record["vault_films"], record["expected_films"], record["catalogued_films"]) == (
        1,
        3,
        3,
    )
    assert record["failed_films"] == []
    assert (record["frame_step"], record["built_from_commit"]) == (5, "c" * 40)

    shutil.rmtree(data_root.out)
    data_root.run.failing = {"B.FLM"}
    assert data_root.main("--films", "all") == 1
    record = data_root.record()
    assert record["failed_films"] == ["set-b"]
    assert record["catalogued_films"] == record["expected_films"] - 1


def test_a_stale_film_folder_breaks_the_count(data_root: Root) -> None:
    stale = data_root.out / "films" / "gone"
    stale.mkdir(parents=True)
    (stale / "shapes.json").write_text("{}", encoding="utf-8")
    assert data_root.main("--films", "all") == 0
    record = data_root.record()
    assert record["catalogued_films"] == record["expected_films"] + 1


def test_a_run_drops_the_fetch_marks_and_old_record_and_only_all_writes_one(
    data_root: Root,
) -> None:
    data_root.out.mkdir(parents=True)
    names = (".cloud-assets-pin", ".cloud-assets-hashes", "provenance.toml")
    for name in names:
        (data_root.out / name).write_text("old", encoding="utf-8")
    assert data_root.main("--films", "community") == 0
    assert not any((data_root.out / name).exists() for name in names)
    assert data_root.main("--films", "all", "--limit", "1") == 0
    assert not (data_root.out / "provenance.toml").exists()


def test_a_film_reruns_only_when_its_catalog_is_stale(data_root: Root) -> None:
    assert data_root.main("--films", "community") == 0
    data_root.run.films.clear()
    assert data_root.main("--films", "community") == 0
    assert data_root.run.films == []

    target = data_root.out / "films" / "set-b" / "shapes.json"
    for key, value in (("schema", 1), ("frame_step", 1), ("res_sha256", {}), ("films", [])):
        data = json.loads(target.read_text(encoding="utf-8"))
        target.write_text(json.dumps(data | {key: value}), encoding="utf-8")
        data_root.run.films.clear()
        assert data_root.main("--films", "community") == 0
        assert data_root.run.films == ["B.FLM"], key
