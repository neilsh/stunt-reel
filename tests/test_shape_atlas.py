"""Offline tests for `python/scripts/shape_atlas.py`.

Synthetic tables and catalogues; ``stuntreel`` and ``gh`` are stubbed to write fixed manifests,
PNGs and listings.
"""

from __future__ import annotations

import json
import sys
from dataclasses import dataclass, field
from pathlib import Path
from typing import Any

import pytest
from PIL import Image

SCRIPTS_DIR = Path(__file__).resolve().parent.parent / "python" / "scripts"
if str(SCRIPTS_DIR) not in sys.path:
    sys.path.insert(0, str(SCRIPTS_DIR))

import gh_api  # noqa: E402
import open_compare  # noqa: E402
import shape_atlas  # noqa: E402

from git_helpers import run_git  # noqa: E402
from stunt_reel import dataroot, parity_pipeline, worktree_version  # noqa: E402
from stunt_reel.git_env import git_location_vars  # noqa: E402
from stunt_reel.link import BUILD_ARGV, binary_path  # noqa: E402

PROPS = """\
[[prop]]
id = 0x1100
class = "building"
generator = "building:tower:grey"

[[prop]]
id = 0x1101
class = "car"

[[prop]]
id = 0x1102
class = "other"
"""

SHAPES = """\
id,res,min_x,min_y,min_z,max_x,max_y,max_z,lift,family,category
0x1100,SCENERY1,-1,0,-1,1,4,1,0,gray,building
0x1101,GAME,-1,0,-1,1,1,1,0,gray,
0x1200,SCENERY1,-2,0,0,2,3,0,0,grass,
0x1201,SCENERY1,,,,,,,,,
"""

KENNEY = """\
[[asset]]
id = 0x1100
models = ["kenney/tower.glb"]

[[asset]]
id = 0x1101
models = ["kenney/car.glb"]
"""

STUNT_GEN = """\
[[recipe]]
id = 0x1100
recipe = "bridge"
params = { kind = "truss_deck" }
"""

RECIPE = """\
//! Synthetic bridge recipes.
//!
//! Decks run along z.

/// Which structure a row names.
pub enum Kind {
    /// A deck between two trusses.
    TrussDeck,
    /// Two posts.
    PillarPair,
}
"""

#: The synthetic archive's shapes; 0x1300 is in no table.
ARCHIVE = ("1100", "1101", "1102", "1200", "1201", "1300")


@dataclass
class Stuntreel:
    """A stand-in for the release binary: fixed hashes, one-colour PNGs, and a log of draws."""

    hashes: dict[tuple[str, str], str] = field(default_factory=dict)
    palette: str = "island-1"
    #: Ids that fail to decode, so no lane draws them.
    broken: tuple[str, ...] = ()
    #: Whether every film render fails.
    films_fail: bool = False
    #: ``(lane, ids)`` of each drawing ``shape-views`` run.
    drawn: list[tuple[str, tuple[str, ...]]] = field(default_factory=list)
    #: The film of each frame render.
    films: list[str] = field(default_factory=list)
    #: The film of each Mode 13h check of a candidate frame.
    probes: list[str] = field(default_factory=list)
    #: ``(film, side)`` whose checked page is mid-fade or lacks the shape.
    faded: set[str] = field(default_factory=set)
    hidden: set[str] = field(default_factory=set)

    def lane(self, argv: list[str]) -> str:
        if "--open-models" not in argv:
            return "game"
        if "--packs" not in argv:
            return "current"
        return f"pack-{argv[argv.index('--packs') + 1]}"

    def __call__(self, argv: list[str], *_: object) -> tuple[int, str]:
        def value(flag: str) -> str:
            return argv[argv.index(flag) + 1]

        if argv[1] != "shape-views":
            if self.films_fail:
                return 1, "no adapter"
            out = Path(value("--out-dir"))
            if "--look" not in argv:
                self.probes.append(Path(argv[1]).name)
                _write(out / "film", Path(argv[1]).name)
                return 0, ""
            out.mkdir(parents=True, exist_ok=True)
            for tick in value("--at-ticks").split(","):
                Image.new("RGB", (64, 40), (0, 99, 0)).save(out / f"tick_{int(tick):05d}.png")
            self.films.append(Path(argv[1]).name)
            return 0, ""
        lane = self.lane(argv)
        ids = tuple(value("--shapes").split(",")) if "--shapes" in argv else ARCHIVE
        out = Path(value("--out"))
        out.mkdir(parents=True, exist_ok=True)
        rows: list[dict[str, Any]] = [
            {"id": i, "error": "stopped"}
            if i in self.broken
            else {"id": i, "geometry_hash": self.hashes.get((lane, i), f"{lane}-{i}")}
            for i in ids
        ]
        manifest: dict[str, Any] = {"shapes": rows}
        if lane != "game":
            manifest["island_palette_hash"] = self.palette
        (out / "manifest.json").write_text(json.dumps(manifest), encoding="utf-8")
        if "--hash-only" not in argv:
            for i in set(ids) - set(self.broken):
                Image.new("RGB", (40, 10), (99, 0, 0)).save(out / f"{i}.png")
            self.drawn.append((lane, ids))
        return 0, ""

    def draws(self) -> dict[str, set[str]]:
        """The ids each lane drew since the last call, and forgets them."""
        found: dict[str, set[str]] = {}
        for lane, ids in self.drawn:
            found.setdefault(lane, set()).update(ids)
        self.drawn.clear()
        return found


def _catalogue(
    films: list[tuple[str, Path]], shapes: dict[str, list[tuple[str, int, bool]]]
) -> dict[str, Any]:
    """A schema 2 catalogue: per shape, ``(film, pixels, whole)`` rows at tick ``pixels``."""
    return {
        "schema": 2,
        "films": [{"name": n, "path": str(p), "sha256": f"sha-{n}"} for n, p in films],
        "shapes": [
            {
                "id": shape,
                "name": "Synthetic Tower" if shape == "0x1100" else "",
                "films": [
                    {
                        "film": film,
                        "ticks_visible": 5,
                        "pixel_ticks": pixels,
                        "peak_tick": pixels,
                        "peak_bounds": [1, 2, 10, 12],
                        "peak_tick_pixels": pixels,
                        "peak_whole": whole,
                    }
                    for film, pixels, whole in rows
                ],
            }
            for shape, rows in shapes.items()
        ],
    }


@dataclass
class Atlas:
    """A synthetic checkout and data root, and the arguments to run the atlas over them."""

    tmp: Path
    stuntreel: Stuntreel

    @property
    def out(self) -> Path:
        return self.tmp / "out"

    def run(self, *args: str, ids: str | None = "0x1100,0x1102,0x1200,0x1201") -> int:
        which = ["--ids", ids] if ids is not None else []
        base = ["--no-build", "--archive", str(self.tmp / "X.ALL"), "--out", str(self.out)]
        return shape_atlas.main([*which, *base, "--catalog", str(self.tmp / "catalog"), *args])

    def page(self, stem: str) -> str:
        return (self.out / f"{stem}.html").read_text(encoding="utf-8")


def _probe(layer: int = 16, box: tuple[int, int, int, int] = (1, 2, 10, 12), **kwargs: Any) -> Any:
    """A 16x16 page with one draw filling ``box``; no draw when ``layer`` is 0."""
    x0, y0, x1, y1 = box
    inside = [x0 <= x <= x1 and y0 <= y <= y1 for y in range(16) for x in range(16)]
    values: dict[str, Any] = {
        "brightness": 0x8000,
        "width": 16,
        "layers": [layer if hit else 0 for hit in inside],
        "words": [0] * 256,
        "indices": bytes([1] * 256),
    }
    return shape_atlas.Probe(**(values | kwargs))


def _write(path: Path, text: str) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(text, encoding="utf-8")


def _listing(*_args: str, **_: Any) -> list[dict[str, Any]]:
    return [
        {
            "number": 7,
            "title": "The tower draws wrong",
            "state": "open",
            "html_url": "https://example.invalid/7",
            "body": "`0x1100` <b>",
        }
    ]


@pytest.fixture
def atlas(tmp_path: Path, monkeypatch: pytest.MonkeyPatch) -> Atlas:
    open_dir = tmp_path / "open"
    _write(open_dir / "props" / "structures.toml", PROPS)
    _write(open_dir / "shapes.csv", SHAPES)
    _write(open_dir / "packs" / "kenney.toml", KENNEY)
    _write(open_dir / "packs" / "stunt-gen.toml", STUNT_GEN)
    _write(tmp_path / "recipes" / "bridge.rs", RECIPE)
    _write(tmp_path / "census" / "island-shapes.csv", "shape,near,far\n0x1100,3,4\n")
    _write(tmp_path / "census" / "film-shapes.csv", "shape,films\n0x1101,2\n")
    _write(
        tmp_path / "findings.csv",
        "id,group,generator,films,game_shape,ours,verdict,grader,checked,issue\n"
        "0x1100,structures,x,1,a slab,a post,wrong-look,opus,,7\n",
    )
    _write(tmp_path / "films.csv", "id,shapes\na,0x1101 0x1100\n")
    _write(tmp_path / "X.ALL", "")

    root = tmp_path / "data"
    _write(root / "corpus" / "stuntisl" / "PLAYONE.EXE", "")
    _write(root / "playone-dist" / "PLAYONE.EXE", "")
    monkeypatch.setenv(dataroot.DATA_ENV, str(root))
    films = [(name, tmp_path / "films" / name) for name in ("A.FLM", "B.FLM")]
    for _, path in films:
        _write(path, "")
    shapes = {"0x1100": [("A.FLM", 50, True), ("B.FLM", 90, False)]}
    _write(tmp_path / "catalog" / "shapes.json", json.dumps(_catalogue(films, shapes)))

    for name, value in (
        ("OPEN", open_dir),
        ("CENSUS", tmp_path / "census"),
        ("AUDIT", tmp_path / "findings.csv"),
        ("CORPUS_FILMS", tmp_path / "films.csv"),
        ("RECIPES", tmp_path / "recipes"),
    ):
        monkeypatch.setattr(shape_atlas, name, value)
    stuntreel = Stuntreel()
    monkeypatch.setattr(parity_pipeline, "run_command", stuntreel)

    def read_probe(folder: Path, _tick: int) -> Any:
        film = (folder / "film").read_text(encoding="utf-8")
        if film in stuntreel.faded:
            return _probe(brightness=100)
        gone = folder.name == "open" and film in stuntreel.hidden
        return _probe(layer=0 if gone else 16)

    monkeypatch.setattr(shape_atlas, "read_probe", read_probe)
    monkeypatch.setattr(gh_api, "gh_json", _listing)
    return Atlas(tmp_path, stuntreel)


def test_a_run_writes_the_index_and_a_page_and_card_per_id(atlas: Atlas) -> None:
    assert atlas.run() == 0
    for stem in ("1100", "1102", "1200", "1201"):
        assert (atlas.out / f"{stem}.html").is_file()
        assert (atlas.out / f"{stem}.png").is_file()
    index = (atlas.out / "index.html").read_text(encoding="utf-8")
    assert "0x1100" in index
    assert "https://example.invalid/7" in index
    assert "3 near, 4 far" in index

    tower = atlas.page("1100")
    for expected in (
        "Synthetic Tower",
        "current: stunt-gen (recipe:bridge)",
        "pack stunt-gen (recipe:bridge)",
        "pack generated (building:tower:grey)",
        "pack kenney (kenney/tower.glb)",
        "Decks run along z.",
        "truss_deck: A deck between two trusses.",
        "wrong-look (grader opus, issue #7); game: a slab; ours: a post",
        "issue #7 (open): The tower draws wrong",
        "lanes/1100-pack-kenney.png",
        "frames/1100-0.png",
        "frames/1100-1.png",
        "on screen in 2 film(s)",
    ):
        assert expected in tower
    assert "<b>" not in tower
    assert atlas.stuntreel.films == ["A.FLM", "A.FLM", "B.FLM", "B.FLM"]


def test_an_id_with_no_props_row_is_a_box_or_no_open_model(atlas: Atlas) -> None:
    assert atlas.run() == 0
    assert "current: box (the shapes.csv catch-all)" in atlas.page("1200")
    assert "current: no open model" in atlas.page("1201")
    assert "current: box (no pack draws this row)" in atlas.page("1102")
    for stem in ("1102", "1200", "1201"):
        assert "<h3>pack " not in atlas.page(stem)
        assert "not on screen in catalogued films" in atlas.page(stem)
    draws = atlas.stuntreel.draws()
    assert draws["game"] == {"1100", "1102", "1200", "1201"}
    assert draws["current"] == {"1100", "1102", "1200"}, "1201 has no open model to draw"
    assert not (atlas.out / "lanes" / "1201-current.png").exists()


def test_a_shape_that_does_not_decode_says_so_in_every_lane(atlas: Atlas) -> None:
    atlas.stuntreel.broken = ("1100",)
    assert atlas.run(ids="0x1100") == 0
    page = atlas.page("1100")
    assert page.count("not drawn, the game shape does not decode: stopped") == 5
    assert "lanes/1100" not in page


def test_the_frames_of_an_id_with_no_props_row_are_not_captioned_as_an_open_model(
    atlas: Atlas,
) -> None:
    catalogue = atlas.tmp / "catalog" / "shapes.json"
    films = [(n, atlas.tmp / "films" / n) for n in ("A.FLM", "B.FLM")]
    shapes = {"0x1200": [("A.FLM", 5, True)], "0x1201": [("A.FLM", 5, True)]}
    _write(catalogue, json.dumps(_catalogue(films, shapes)))
    assert atlas.run(ids="0x1200,0x1201") == 0
    assert "game, ours: box (the shapes.csv catch-all)</h3>" in atlas.page("1200")
    assert "game, ours: no open model</h3>" in atlas.page("1201")
    for stem in ("1200", "1201"):
        assert "current open model" not in atlas.page(stem)


def test_a_failed_film_render_is_a_note_and_exit_1(atlas: Atlas) -> None:
    atlas.stuntreel.films_fail = True
    assert atlas.run(ids="0x1100") == 1
    assert "2 film frame(s) failed to render" in atlas.page("1100")
    atlas.stuntreel.films_fail = False
    assert atlas.run(ids="0x1100") == 0
    assert "failed to render" not in atlas.page("1100")


def test_a_failed_build_is_reported(
    atlas: Atlas, monkeypatch: pytest.MonkeyPatch, capsys: pytest.CaptureFixture[str]
) -> None:
    def fail() -> None:
        raise parity_pipeline.CommandError(["cargo"], 101, "error: no")

    monkeypatch.setattr(parity_pipeline, "build_release", fail)
    args = ["--ids", "0x1100", "--archive", str(atlas.tmp / "X.ALL"), "--out", str(atlas.out)]
    assert shape_atlas.main(args) == 1
    assert "shape-atlas: cargo exited 101" in capsys.readouterr().err


def test_a_catalogue_that_cannot_be_read_says_nothing_about_the_films(atlas: Atlas) -> None:
    (atlas.tmp / "catalog" / "shapes.json").write_text('{"schema": 1}', encoding="utf-8")
    assert atlas.run(ids="0x1100") == 0
    assert "1 of 1 shape catalogues unreadable or too old" in atlas.page("1100")
    assert "not on screen" not in atlas.page("1100")


def test_a_frame_is_redrawn_when_its_caption_figures_change(atlas: Atlas) -> None:
    assert atlas.run(ids="0x1100") == 0
    atlas.stuntreel.films.clear()
    catalogue = atlas.tmp / "catalog" / "shapes.json"
    text = catalogue.read_text(encoding="utf-8")
    catalogue.write_text(text.replace('"peak_tick_pixels": 50', '"peak_tick_pixels": 51'), "utf-8")
    assert atlas.run(ids="0x1100") == 0
    assert atlas.stuntreel.films == ["A.FLM", "A.FLM"]
    assert atlas.stuntreel.probes.count("A.FLM") == 4, "checked again for the new figures"


def test_a_rerun_redraws_only_what_changed(atlas: Atlas) -> None:
    stuntreel = atlas.stuntreel

    def rerun(*args: str) -> tuple[dict[str, set[str]], int]:
        stuntreel.films.clear()
        assert atlas.run(*args) == 0
        return stuntreel.draws(), len(stuntreel.films)

    first, renders = rerun()
    assert renders == 4, "two films, game and open sides"
    assert rerun() == ({}, 0)

    stuntreel.hashes["game", "1100"] = "moved"
    assert rerun() == ({"game": {"1100"}}, 4)

    stuntreel.hashes["current", "1100"] = "moved"
    assert rerun() == ({"current": {"1100"}}, 4)

    stuntreel.hashes["pack-kenney", "1100"] = "moved"
    assert rerun() == ({"pack-kenney": {"1100"}}, 0)

    (atlas.out / "lanes" / "1200-game.png").unlink()
    assert rerun() == ({"game": {"1200"}}, 0)

    stuntreel.palette = "island-2"
    draws, renders = rerun()
    assert "game" not in draws
    assert draws["current"] == {"1100", "1102", "1200"}
    assert renders == 4

    assert rerun("--redraw") == (first, 4)


def test_a_missing_catalogue_audit_and_listing_are_notes(
    atlas: Atlas, monkeypatch: pytest.MonkeyPatch
) -> None:
    def offline(*_args: str, **_: Any) -> Any:
        raise gh_api.GhError("no network")

    monkeypatch.setattr(gh_api, "gh_json", offline)
    (atlas.tmp / "catalog" / "shapes.json").unlink()
    (atlas.tmp / "findings.csv").unlink()
    (atlas.tmp / "films.csv").unlink()
    assert atlas.run() == 0
    page = atlas.page("1100")
    for note in (
        "no shape catalogue under",
        "missing findings.csv",
        "no issue or PR listing; gh failed: no network",
        "game name not in the local catalogue",
        "no audit verdict",
    ):
        assert note in page
    assert "not on screen" not in page, "an absent catalogue says nothing about the films"
    assert "corpus .FLM files" not in page, "an absent table gives no count"
    assert atlas.stuntreel.films == []


def test_a_failed_listing_falls_back_to_the_last_one(
    atlas: Atlas, monkeypatch: pytest.MonkeyPatch
) -> None:
    assert atlas.run() == 0

    def offline(*_args: str, **_: Any) -> Any:
        raise gh_api.GhError("no network")

    monkeypatch.setattr(gh_api, "gh_json", offline)
    assert atlas.run() == 0
    page = atlas.page("1100")
    assert "issue #7 (open)" in page
    assert "from an earlier run" in page


def test_all_takes_every_row_and_archive_shape_and_group_takes_a_file(atlas: Atlas) -> None:
    assert atlas.run("--group", "structures", ids=None) == 0
    assert sorted(p.stem for p in atlas.out.glob("*.png")) == ["1100", "1101", "1102"]
    assert atlas.run("--all", ids=None) == 0
    assert sorted(p.stem for p in atlas.out.glob("*.png")) == list(ARCHIVE)


def test_the_index_keeps_the_shapes_of_earlier_runs(atlas: Atlas) -> None:
    assert atlas.run(ids="0x1100") == 0
    assert atlas.run(ids="0x1200") == 0
    index = (atlas.out / "index.html").read_text(encoding="utf-8")
    assert "0x1100.html" not in index
    assert "href=1100.html" in index
    assert "href=1200.html" in index


def test_the_best_frames_are_whole_first_then_biggest_one_per_film(tmp_path: Path) -> None:
    films = {name: tmp_path / name for name in ("A.FLM", "B.FLM", "C.FLM", "GONE.FLM")}
    for name, path in films.items():
        if name != "GONE.FLM":
            path.write_text("", encoding="utf-8")
    vault = _catalogue(
        list(films.items()),
        {"0x1100": [("A.FLM", 10, True), ("B.FLM", 90, False), ("GONE.FLM", 99, True)]},
    )
    # The same film again in a community catalogue, and one more.
    extra = _catalogue(list(films.items()), {"0x1100": [("A.FLM", 10, True), ("C.FLM", 30, True)]})
    _write(tmp_path / "shapes.json", json.dumps(vault))
    _write(tmp_path / "films" / "x" / "shapes.json", json.dumps(extra))
    _write(tmp_path / "films" / "bad" / "shapes.json", "{")

    seen, note, loaded = shape_atlas.read_catalogue(tmp_path, {0x1100})

    assert note == "1 of 3 shape catalogues unreadable or too old"
    assert loaded
    assert len(seen[0x1100].films) == 4
    chosen, absent = shape_atlas.top_frames(seen[0x1100], 3)
    assert [pick.film.name for _, pick in chosen] == ["C.FLM", "A.FLM", "B.FLM"]
    assert absent == 1


def test_a_faded_or_hidden_frame_is_passed_over_and_said_why(atlas: Atlas) -> None:
    atlas.stuntreel.faded = {"A.FLM"}
    assert atlas.run(ids="0x1100") == 0
    assert "passed over: A.FLM tick 50: the film is mid-fade" in atlas.page("1100")
    assert "frames/1100-0.png" in atlas.page("1100"), "B.FLM still has the shape"


def test_no_frame_that_shows_the_shape_says_why(
    atlas: Atlas, capsys: pytest.CaptureFixture[str]
) -> None:
    atlas.stuntreel.hidden = {"A.FLM", "B.FLM"}
    assert atlas.run(ids="0x1100") == 0
    page = atlas.page("1100")
    assert "none of the 2 film frame(s) checked shows it: A.FLM tick 50: ours hides it" in page
    assert "B.FLM tick 90: ours hides it" in page
    assert "frames/1100" not in page
    assert "lanes/1100-current.png" in page, "the views stay"
    assert "0x1100: none of the 2 film frame(s) checked shows it" in capsys.readouterr().out
    atlas.stuntreel.probes.clear()
    assert atlas.run(ids="0x1100") == 0
    assert atlas.stuntreel.probes == [], "verdicts are cached"


def test_a_missing_film_ranked_below_the_frames_wanted_is_still_reported(atlas: Atlas) -> None:
    atlas.stuntreel.hidden = {"A.FLM"}
    (atlas.tmp / "films" / "B.FLM").unlink()
    assert atlas.run("--films", "1", ids="0x1100") == 0
    page = atlas.page("1100")
    assert "none of the 1 film frame(s) checked shows it: A.FLM" in page
    assert "1 film(s) are not on this machine" in page


def test_a_page_is_matched_to_the_catalogued_shape_by_box_and_pixels() -> None:
    pick = open_compare.Pick(Path("A.FLM"), 5, (1, 2, 10, 12), 110, True, 0)

    def why(game: Any, ours: Any) -> str:
        return shape_atlas.why_unshown(0x1100, pick, game, ours)

    actor = _probe()
    assert why(actor, actor) == ""
    assert "mid-fade" in why(_probe(brightness=0x1FFF), actor)
    assert why(_probe(brightness=0x2000), actor) == ""
    assert "does not draw it" in why(_probe(box=(12, 12, 15, 15)), actor)
    assert "ours hides it" in why(actor, _probe(layer=17))
    assert "ours hides it" in why(actor, _probe(box=(1, 2, 10, 2)))
    assert why(actor, _probe(box=(1, 2, 10, 3))) == ""
    assert "ours hides it" in why(actor, _probe(indices=bytes(256))), "a shadow does not show"
    prop = _probe(layer=3, words=[0x1101] * 256)
    assert why(prop, prop) == ""
    other = _probe(layer=3, words=[0x1234] * 256)
    assert "does not draw it" in why(other, other)


def test_draws_that_only_fit_the_box_together_are_matched() -> None:
    draws = {(16, 0): [0, 0, 3, 3, 16], (17, 0): [8, 0, 11, 3, 16], (18, 0): [0, 8, 1, 9, 4]}
    keys, pixels = shape_atlas.match_draws(draws, (0, 0, 11, 3), 32)
    assert (sorted(keys), pixels) == ([(16, 0), (17, 0)], 32)


def test_a_recorded_catalogue_says_which_commit_built_it(atlas: Atlas) -> None:
    record = atlas.tmp / "catalog" / "provenance.toml"
    _write(record, f'built_from_commit = "{"ab" * 20}"\n')
    assert atlas.run(ids="0x1100") == 0
    assert "shape catalogue last recorded at commit abababababab" in atlas.page("1100")


def test_an_id_is_named_by_its_hex_spellings_not_by_plain_numbers() -> None:
    def item(number: int, body: str) -> dict[str, Any]:
        return {"number": number, "title": "t", "body": body}

    items = [
        item(1, "shape 0x3a80 and MODEL_7F02.SOD"),
        item(2, "3A80, bare"),
        item(3, "issue 4096, commit 3a80f1c, x3A80y"),
    ]
    found = shape_atlas.mentions(items, {0x3A80, 0x7F02, 0x4096})
    assert {shape: [i["number"] for i in named] for shape, named in found.items()} == {
        0x3A80: [2, 1],
        0x7F02: [1],
    }


def _git(repo: Path, *args: str) -> str:
    return run_git(repo, *args, check=True).stdout.strip()


def _commit_tables(repo: Path, model: str) -> str:
    """Commits open-model tables whose kenney pack draws 0x1100 as ``model``."""
    open_dir = repo / "data" / "open"
    _write(open_dir / "features.toml", "")
    # With no generator, the kenney row is what draws 0x1100.
    rows = PROPS.replace('generator = "building:tower:grey"\n', "")
    _write(open_dir / "props" / "structures.toml", rows)
    _write(open_dir / "shapes.csv", SHAPES)
    _write(open_dir / "packs" / "kenney.toml", KENNEY.replace("kenney/tower.glb", model))
    _git(repo, "add", "data")
    _git(repo, "commit", "-qm", model)
    return _git(repo, "rev-parse", "HEAD")


@dataclass
class Commits:
    """A two-commit checkout with an origin holding PR 5, and a stand-in for cargo and the
    binary each commit builds, which draws from the tables in its working directory."""

    repo: Path
    old: str
    new: str
    #: The worktree of each build.
    builds: list[Path] = field(default_factory=list)
    #: The worktree of each drawing run.
    draws: list[Path] = field(default_factory=list)
    #: Exit codes of a build and of a drawing run.
    build_code: int = 0
    draw_code: int = 0

    def worktree(self, sha: str) -> Path:
        return self.repo / ".agents" / "worktrees" / f"shape-atlas-{sha[:12]}"

    def __call__(
        self, argv: list[str], cwd: Path, env: dict[str, str] | None = None
    ) -> tuple[int, str]:
        name = binary_path().name
        if argv == list(BUILD_ARGV):
            assert env is not None
            assert env["CARGO_TARGET_DIR"] == str(cwd / "target")
            if self.build_code:
                return self.build_code, "error: it does not compile"
            _write(cwd / "target" / "release" / name, "")
            self.builds.append(cwd)
            return 0, ""
        assert argv[0] == str(cwd / "target" / "release" / name)
        assert "--hash-only" not in argv, "an older binary has no such flag"
        if self.draw_code:
            return self.draw_code, "error: unexpected argument '--views'"
        out = Path(argv[argv.index("--out") + 1])
        ids = argv[argv.index("--shapes") + 1].split(",")
        table = (cwd / "data" / "open" / "packs" / "kenney.toml").read_text(encoding="utf-8")
        colour = (0, 0, 200) if "tower-v2" in table else (0, 0, 100)
        out.mkdir(parents=True, exist_ok=True)
        _write(out / "manifest.json", json.dumps({"shapes": [{"id": i} for i in ids]}))
        for i in ids:
            Image.new("RGB", (40, 10), colour).save(out / f"{i}.png")
        self.draws.append(cwd)
        return 0, ""


@pytest.fixture
def commits(atlas: Atlas, monkeypatch: pytest.MonkeyPatch) -> Commits:
    for var in git_location_vars():
        monkeypatch.delenv(var, raising=False)
    origin = atlas.tmp / "origin"
    origin.mkdir()
    _git(origin, "init", "-q", "--bare")
    repo = atlas.tmp / "repo"
    repo.mkdir()
    _git(repo, "init", "-q", "-b", "main")
    _write(repo / ".gitignore", "target/\n.agents/\n")
    _git(repo, "add", ".gitignore")
    old = _commit_tables(repo, "kenney/tower.glb")
    new = _commit_tables(repo, "kenney/tower-v2.glb")
    _git(repo, "remote", "add", "origin", str(origin))
    _git(repo, "push", "-q", "origin", "main", f"{old}:refs/pull/5/head")
    stand_in = Commits(repo, old, new)
    monkeypatch.setattr(shape_atlas, "REPO_ROOT", repo)
    monkeypatch.setattr(worktree_version, "run", stand_in)
    # The current tree has a binary to build; only the commits' builds are under test.
    monkeypatch.setattr(parity_pipeline, "build_release", lambda: None)
    return stand_in


def _versions(atlas: Atlas, *args: str, ids: str = "0x1100,0x1200") -> int:
    base = ["--ids", ids, "--archive", str(atlas.tmp / "X.ALL"), "--out", str(atlas.out)]
    catalogue = ["--catalog", str(atlas.tmp / "catalog"), "--films", "0"]
    return shape_atlas.main([*base, *catalogue, *args])


def _colour(atlas: Atlas, shape: str, sha: str) -> object:
    with Image.open(atlas.out / "lanes" / f"{shape}-ref-{sha[:12]}.png") as image:
        return image.convert("RGB").getpixel((0, 0))


def test_a_ref_lane_is_built_once_and_draws_that_commits_tables(
    atlas: Atlas, commits: Commits
) -> None:
    old, new = commits.old, commits.new
    assert _versions(atlas, "--ref", "HEAD~1", old, "--ref", "HEAD") == 0
    assert commits.builds == [commits.worktree(old), commits.worktree(new)]
    assert commits.draws == commits.builds, "one run per commit, for every id"
    assert _colour(atlas, "1100", old) == (0, 0, 100)
    assert _colour(atlas, "1100", new) == (0, 0, 200)
    page = atlas.page("1100")
    assert f"HEAD~1, {old} ({old[:7]}): kenney (kenney/tower.glb)" in page
    assert f"HEAD ({new[:7]}): kenney (kenney/tower-v2.glb)" in page
    assert f"HEAD ({new[:7]}): box (the shapes.csv catch-all)" in atlas.page("1200")

    commits.draws.clear()
    assert _versions(atlas, "--ref", "HEAD~1", "HEAD") == 0
    assert commits.draws == [], "a commit's picture is keyed by its SHA"
    assert atlas.stuntreel.draws()["game"] == {"1100", "1200"}

    atlas.stuntreel.hashes["game", "1100"] = "moved"
    assert _versions(atlas, "--ref", "HEAD~1") == 0
    assert commits.draws == [commits.worktree(old)]
    assert "kenney/tower-v2.glb" not in atlas.page("1100")

    commits.draws.clear()
    assert _versions(atlas, "--ref", "HEAD~1", "--no-build", "--redraw") == 0
    assert commits.draws == [commits.worktree(old)]


def test_a_pr_lane_fetches_the_pull_requests_head(atlas: Atlas, commits: Commits) -> None:
    assert _versions(atlas, "--pr", "5") == 0
    assert commits.builds == [commits.worktree(commits.old)]
    assert f"PR 5 ({commits.old[:7]}): kenney (kenney/tower.glb)" in atlas.page("1100")


@pytest.mark.parametrize("args", [("--ref", "no-such-ref"), ("--pr", "6")])
def test_a_commit_that_does_not_exist_is_bad_input(
    atlas: Atlas, commits: Commits, args: tuple[str, str]
) -> None:
    assert _versions(atlas, *args) == 2
    assert commits.builds == []


def test_a_commit_without_open_models_is_refused(
    atlas: Atlas, commits: Commits, capsys: pytest.CaptureFixture[str]
) -> None:
    _git(commits.repo, "rm", "-rq", "data")
    _git(commits.repo, "commit", "-qm", "gone")
    assert _versions(atlas, "--ref", "HEAD") == 2
    assert "has no data/open/features.toml" in capsys.readouterr().err
    assert commits.builds == []


def test_a_folder_that_is_not_a_clean_worktree_of_the_commit_is_left_alone(
    atlas: Atlas, commits: Commits, capsys: pytest.CaptureFixture[str]
) -> None:
    folder = commits.worktree(commits.old)
    _write(folder / "theirs.txt", "keep")
    assert _versions(atlas, "--ref", "HEAD~1") == 2
    assert "left as it is" in capsys.readouterr().err
    assert (folder / "theirs.txt").read_text(encoding="utf-8") == "keep"

    (folder / "theirs.txt").unlink()
    folder.rmdir()
    assert _versions(atlas, "--ref", "HEAD~1") == 0
    _write(folder / "data" / "open" / "shapes.csv", "edited")
    assert _versions(atlas, "--ref", "HEAD~1") == 2
    assert "has local changes" in capsys.readouterr().err
    assert (folder / "data" / "open" / "shapes.csv").read_text(encoding="utf-8") == "edited"


def test_a_commit_that_does_not_build_stops_the_run(
    atlas: Atlas, commits: Commits, capsys: pytest.CaptureFixture[str]
) -> None:
    commits.build_code = 101
    assert _versions(atlas, "--ref", "HEAD") == 1
    assert "it does not compile" in capsys.readouterr().err


def test_a_commit_whose_binary_cannot_draw_is_a_note_and_exit_1(
    atlas: Atlas, commits: Commits
) -> None:
    commits.draw_code = 2
    assert _versions(atlas, "--ref", "HEAD") == 1
    page = atlas.page("1100")
    assert "shape-views failed at this commit (see Notes)" in page
    assert "unexpected argument" in page
    assert "lanes/1100-current.png" in page, "the other lanes are still drawn"
