"""The status page: coverage counts from git history, per group, and the page's sections."""

from __future__ import annotations

import os
import subprocess
lazy from pathlib import Path

from stunt_reel.site_status import (
    STILLS,
    STILLS_RECORD,
    CoveragePoint,
    Example,
    Still,
    counts_from,
    coverage_history,
    coverage_svg,
    group_counts,
    read_stills,
    status_page,
    stills_toml,
)

SHAPES = "id,res,category\n0x0101,GAME,\n0x0102,GAME,\n0x0103,GAME,\n"
BOX = '[[prop]]\nid = 0x0101\nclass = "other"\n'
MODEL = '[[prop]]\nid = 0x0101\nclass = "other"\ngenerator = "tree:round"\n'


def _git(root: Path, *args: str, env: dict[str, str] | None = None) -> None:
    """Run git in *root*, raising when it fails so a broken fixture is loud."""
    subprocess.run(  # noqa: S603 - fixed arguments
        ["git", "-C", str(root), *args],  # noqa: S607 - git from PATH, as every task
        check=True,
        capture_output=True,
        text=True,
        env=env,
    )


def _commit(root: Path, files: dict[str, str], date: str) -> None:
    """Write *files* under *root* and commit them at *date* (ISO 8601)."""
    for rel, text in files.items():
        path = root / rel
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text, encoding="utf-8")
        _git(root, "add", rel)
    stamp = {**os.environ, "GIT_COMMITTER_DATE": date, "GIT_AUTHOR_DATE": date}
    _git(root, "commit", "-q", "-m", date, env=stamp)


def _repo(tmp_path: Path) -> Path:
    _git(tmp_path, "init", "-q")
    _git(tmp_path, "config", "user.email", "t@t")
    _git(tmp_path, "config", "user.name", "t")
    return tmp_path


def test_counts_from_counts_rows_and_rowless_shapes() -> None:
    point = counts_from({"data/open/shapes.csv": SHAPES, "data/open/props.toml": BOX})
    assert (point.model, point.box, point.none) == (0, 1, 2)


def test_counts_from_prefers_group_files_and_drops_skipped_ids() -> None:
    files = {
        "data/open/shapes.csv": SHAPES,
        "data/open/props.toml": BOX,
        "data/open/props/nature.toml": MODEL,
        "data/open/skip.toml": "ids = [0x0102]\n",
    }
    point = counts_from(files)
    assert (point.model, point.box, point.none) == (1, 0, 1)


def test_counts_from_reads_pack_tables() -> None:
    files = {
        "data/open/shapes.csv": SHAPES,
        "data/open/props.toml": BOX,
        "data/open/packs/kenney.toml": '[[asset]]\nid = 0x0101\nmodels = ["a.glb"]\n',
    }
    point = counts_from(files)
    assert (point.model, point.box, point.none) == (1, 0, 2)


def test_coverage_history_keeps_each_dates_last_commit(tmp_path: Path) -> None:
    root = _repo(tmp_path)
    _commit(root, {"data/open/shapes.csv": SHAPES}, "2026-01-01T01:00:00Z")
    _commit(root, {"data/open/props.toml": BOX}, "2026-01-01T02:00:00Z")
    _commit(root, {"data/open/props.toml": MODEL}, "2026-01-02T01:00:00Z")
    _commit(root, {"README.md": "x"}, "2026-01-03T01:00:00Z")
    points = coverage_history(root)
    assert [(p.date, p.model, p.box, p.none) for p in points] == [
        ("2026-01-01", 0, 1, 2),
        ("2026-01-02", 1, 0, 2),
    ]


def test_coverage_history_reads_group_files_and_drops_undecodable_commits(tmp_path: Path) -> None:
    root = _repo(tmp_path)
    _commit(root, {"data/open/shapes.csv": SHAPES}, "2026-01-01T01:00:00Z")
    bad = root / "data/open/props/actors.toml"
    bad.parent.mkdir(parents=True)
    bad.write_bytes(b"\xff\xfe")
    _git(root, "add", "data/open/props/actors.toml")
    stamp = {**os.environ, "GIT_COMMITTER_DATE": "2026-01-02T01:00:00Z"}
    _git(
        root,
        "commit",
        "-q",
        "-m",
        "bad",
        env={**stamp, "GIT_AUTHOR_DATE": stamp["GIT_COMMITTER_DATE"]},
    )
    _commit(
        root,
        {
            "data/open/props/actors.toml": BOX,
            "data/open/props/nature.toml": MODEL.replace("0x0101", "0x0102"),
        },
        "2026-01-03T01:00:00Z",
    )
    points = coverage_history(root)
    assert [(p.date, p.model, p.box, p.none) for p in points] == [
        ("2026-01-01", 0, 0, 3),
        ("2026-01-03", 1, 1, 1),
    ]


def test_coverage_history_without_git_is_empty(tmp_path: Path) -> None:
    assert coverage_history(tmp_path) == []


def test_group_counts_files_rowless_ids_by_shape(tmp_path: Path) -> None:
    open_dir = tmp_path / "data/open"
    (open_dir / "props").mkdir(parents=True)
    (open_dir / "shapes.csv").write_text(
        "id,res,category\n0x0101,GAME,\n0x0102,GAME,tree\n0x0103,GAME,tree\n", encoding="utf-8"
    )
    (open_dir / "props/actors.toml").write_text(f'group = "actors"\n{BOX}', encoding="utf-8")
    (open_dir / "skip.toml").write_text("ids = [0x0103]\n", encoding="utf-8")
    assert group_counts(open_dir) == {"actors": (0, 1, 0), "nature": (0, 0, 1)}


def test_status_page_without_data_says_so() -> None:
    page = status_page([], {}, {}, [], shallow=True, history_url=None)
    assert page.startswith("---\ntitle: Project status\n---\n")
    assert "History unavailable" in page
    assert "No open-model data" in page
    assert "No expected parity scores" in page
    assert "No example sheets" in page


def test_status_page_shows_every_section() -> None:
    points = [
        CoveragePoint("2026-01-01", "a" * 40, 1, 2, 3),
        CoveragePoint("2026-01-02", "b" * 40, 4, 1, 1),
    ]
    page = status_page(
        points,
        {"nature": (1, 0, 0), "actors": (1, 2, 1)},
        {"ctry": (0.95, 0.9)},
        [Example("shadow-missing", "No shadow", (("ctry-0001", "/m/ctry-0001.png"),))],
        shallow=False,
        history_url="/stunt-reel/parity-history/",
    )
    assert "Latest (2026-01-02): 4 of 6 ids draw a model (66.7%), 1 a box, 1 nothing." in page
    assert page.index("| actors |") < page.index("| nature |")
    assert "| ctry | 0.9500 | 0.9000 |" in page
    assert "[Parity over time](/stunt-reel/parity-history/)" in page
    assert "- **shadow-missing**: No shadow. [ctry-0001](/m/ctry-0001.png)" in page
    assert "shallow" not in page
    shallow = status_page(points, {}, {}, [], shallow=True, history_url=None)
    assert "checkout is shallow" in shallow
    assert "<svg" in shallow


def test_coverage_svg_has_one_line_per_status() -> None:
    svg = coverage_svg([CoveragePoint("2026-01-01", "a" * 40, 1, 2, 3)])
    assert svg.count("<polyline") == 3
    assert "\n" not in svg


def test_status_page_puts_pace_after_parity() -> None:
    page = status_page(
        [], {}, {}, [], shallow=False, history_url=None, pace=["## Pace", "", "pace here"]
    )
    assert page.index("No expected parity scores") < page.index("## Pace")
    assert page.index("pace here") < page.index("No example sheets")
    assert "## Pace" not in status_page([], {}, {}, [], shallow=False, history_url=None)


def test_stills_record_round_trips_and_skips_missing_sheets(tmp_path: Path) -> None:
    rows = {
        "ctry": {"tick": 700, "date": "2026-12-11", "commit": "c" * 40, "adapter": "llvmpipe"},
        "gone": {"tick": 1, "date": "2026-12-11", "commit": "c" * 40, "adapter": "llvmpipe"},
    }
    record = tmp_path / STILLS_RECORD
    record.parent.mkdir(parents=True)
    record.write_text(stills_toml(rows), encoding="utf-8")
    (tmp_path / STILLS / "ctry.png").write_bytes(b"\x89PNG")
    stills, images = read_stills(tmp_path, "/m/")
    url = f"/m/{STILLS}/ctry.png"
    assert stills == [Still("ctry", 700, "2026-12-11", "c" * 40, "llvmpipe", url)]
    assert images == {f"{STILLS}/ctry.png"}


def test_stills_unreadable_record_reads_as_none(tmp_path: Path) -> None:
    assert read_stills(tmp_path, "/m/") == ([], set())
    record = tmp_path / STILLS_RECORD
    record.parent.mkdir(parents=True)
    record.write_text("[ctry\n", encoding="utf-8")
    assert read_stills(tmp_path, "/m/") == ([], set())


def test_status_page_shows_stills_after_parity_with_their_dates() -> None:
    still = Still("ctry", 700, "2026-12-11", "abcdef0123" + "0" * 30, "llvmpipe", "/m/ctry.png")
    page = status_page(
        [], {}, {"ctry": (0.95, 0.9)}, [], shallow=False, history_url=None, stills=[still]
    )
    assert "Tick 700, drawn 2026-12-11 from commit `abcdef01` on llvmpipe." in page
    assert "![ctry tick 700: capture beside our render](/m/ctry.png)" in page
    assert page.index("| ctry | 0.9500") < page.index("## Parity stills")
    assert page.index("## Parity stills") < page.index("## Known differences")
    assert "No parity stills" in status_page([], {}, {}, [], shallow=False, history_url=None)
