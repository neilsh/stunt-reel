"""The open-model-score command's per-film summary of the CLI's CSV."""

from __future__ import annotations

import importlib.util
from pathlib import Path
from typing import Any

import pytest

from stunt_reel import dataroot

SCRIPTS = Path(__file__).resolve().parent.parent / "python" / "scripts"


def _load() -> Any:
    spec = importlib.util.spec_from_file_location(
        "open_model_score", SCRIPTS / "open_model_score.py"
    )
    assert spec is not None
    assert spec.loader is not None
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


open_model_score = _load()

HEADER = "film,contact_ticks,matched_ticks,recall,actor_in_rock,missed_solid,framing_jaccard\n"


def test_summary_prints_each_film_and_a_tick_weighted_total(tmp_path: Path) -> None:
    path = tmp_path / "open-model-score.csv"
    path.write_text(
        HEADER + '"A.FLM",10,9,0.9000,1,0,0.5000\n"B.FLM",0,0,,0,2,\n', encoding="utf-8"
    )
    lines = open_model_score.summary(path)
    assert len(lines) == 3
    assert lines[0].startswith("A.FLM")
    assert " 90.0%" in lines[0]
    assert " 50.0%" in lines[0]
    assert "recall     -" in lines[1]
    assert lines[2].startswith("TOTAL")
    assert "(9/10)" in lines[2]
    assert "films 2" in lines[2]
    assert "missed_solid   2" in lines[2]


def _corpus(tmp_path: Path) -> Path:
    corpus = tmp_path / "corpus"
    (corpus / "stuntisl" / "RES").mkdir(parents=True)
    (corpus / "siarchive" / "Developer" / "FreeFlight" / "SIDATA").mkdir(parents=True)
    for folder, name, data in (
        ("ALPHA", "ONE.FLM", b"one"),
        ("BETA", "TWO.FLM", b"two"),
        ("GAMMA", "SAME.FLM", b"gamma"),
        ("DELTA", "SAME.FLM", b"delta"),
    ):
        directory = corpus / "siarchive" / "Films" / folder
        directory.mkdir(parents=True)
        (directory / name).write_bytes(data)
    return corpus


def test_summary_names_the_slug_and_hash_of_a_selected_film(tmp_path: Path) -> None:
    path = tmp_path / "open-model-score.csv"
    path.write_text(HEADER + '"A.FLM",10,9,0.9000,1,0,0.5000\n', encoding="utf-8")
    identities = {"A.FLM": ("x-a", "a" * 64), "B.FLM": ("x-b", "b" * 64)}
    lines = open_model_score.summary(path, identities)
    assert lines[0].startswith("A.FLM")
    assert lines[0].endswith(f"slug x-a  sha256 {'a' * 64}")
    assert lines[1] == f"B.FLM          no score  slug x-b  sha256 {'b' * 64}"
    assert "films 1" in lines[2]


def test_selected_films_resolve_to_their_paths_and_identities(tmp_path: Path) -> None:
    corpus = _corpus(tmp_path)
    films = open_model_score.select_films(corpus, ["beta-two", "alpha-one"])
    assert [film.slug for film in films] == ["alpha-one", "beta-two"]


@pytest.mark.parametrize(
    ("slugs", "fragment"),
    [
        (["alpha-one", "nope"], "unknown slug(s): nope"),
        (["gamma-same", "delta-same"], "SAME.FLM"),
        ([], "names no film"),
    ],
)
def test_selection_refuses_unknown_slugs_and_repeated_file_names(
    tmp_path: Path, slugs: list[str], fragment: str
) -> None:
    with pytest.raises(
        open_model_score.SelectionError, match=fragment.replace("(", r"\(").replace(")", r"\)")
    ):
        open_model_score.select_films(_corpus(tmp_path), slugs)


@pytest.mark.parametrize("other", [["--vault-only"], ["--limit", "1"]])
def test_films_excludes_the_other_selectors(other: list[str]) -> None:
    with pytest.raises(SystemExit):
        open_model_score.main(["--films", "alpha-one", *other])


def test_an_unknown_slug_exits_2_before_running_the_cli(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str]
) -> None:
    corpus = _corpus(tmp_path)
    monkeypatch.setattr(dataroot, "require_corpus_or_report", lambda _program, _root=None: corpus)
    assert open_model_score.main(["--data-root", str(tmp_path), "--films", "nope"]) == 2
    assert "unknown slug(s): nope" in capsys.readouterr().err
