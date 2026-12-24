"""The parity history page: git scores as points, SVG segments and the Markdown page."""

from __future__ import annotations

import os
import subprocess
lazy from pathlib import Path

from stunt_reel.parity_history import (
    EXPECTED,
    REPO_URL,
    Point,
    film_svg,
    history_page,
    read_history,
    segments,
)


def _git(root: Path, *args: str, env: dict[str, str] | None = None) -> None:
    """Run git in *root*, raising when it fails so a broken fixture is loud."""
    subprocess.run(  # noqa: S603 - fixed arguments
        ["git", "-C", str(root), *args],  # noqa: S607 - git from PATH, as every task
        check=True,
        capture_output=True,
        text=True,
        env=env,
    )


def _repo(tmp_path: Path, versions: list[str]) -> Path:
    """A git repo at *tmp_path* with one committed *versions* entry per day in January 2026."""
    target = tmp_path / EXPECTED
    target.parent.mkdir(parents=True, exist_ok=True)
    _git(tmp_path, "init", "-q")
    _git(tmp_path, "config", "user.email", "t@t")
    _git(tmp_path, "config", "user.name", "t")
    for number, text in enumerate(versions, start=1):
        target.write_text(text, encoding="utf-8")
        _git(tmp_path, "add", EXPECTED)
        date = f"2026-01-0{number}T00:00:00Z"
        _git(
            tmp_path,
            "commit",
            "-q",
            "-m",
            f"v{number}",
            env={**os.environ, "GIT_COMMITTER_DATE": date, "GIT_AUTHOR_DATE": date},
        )
    return tmp_path


def _point(
    date: str,
    commit: str,
    ssim: float,
    iou: float,
    sha256: str = "ref",
    crates: str = "crates",
) -> Point:
    """A point with explicit scores and identities."""
    return Point(date, commit, ssim, iou, sha256, crates)


_V1 = """\
[ctry]
ssim = 0.95
iou = 0.94
sha256 = "ref-a"
crates = "crates-a"

[ctry.loss]
sky = 0.1
"""

_V2 = """\
[ctry]
ssim = 0.95
iou = 0.94
sha256 = "ref-a"
crates = "crates-a"

[ctry.loss]
sky = 0.2

[land]
ssim = 0.90
iou = 0.89
sha256 = "ref-land"
crates = "crates-land"
"""

_V3 = """\
[ctry]
ssim = 0.96
iou = 0.95
sha256 = "ref-a"
crates = "crates-a"

[land]
ssim = 0.90
iou = 0.89
sha256 = "ref-land"
crates = "crates-land"
"""


def test_read_history_one_point_per_change(tmp_path: Path) -> None:
    history = read_history(_repo(tmp_path, [_V1, _V2, _V3]))
    assert list(history) == ["ctry", "land"]
    assert [point.date for point in history["ctry"]] == ["2026-01-01", "2026-01-03"]
    assert [point.date for point in history["land"]] == ["2026-01-02"]
    assert history["ctry"][1].ssim == 0.96
    assert history["ctry"][1].sha256 == "ref-a"


def test_read_history_skips_unparsable_commit(tmp_path: Path) -> None:
    history = read_history(_repo(tmp_path, [_V1, "not toml [", _V3]))
    assert [point.date for point in history["ctry"]] == ["2026-01-01", "2026-01-03"]


def test_read_history_outside_git_is_empty(tmp_path: Path) -> None:
    target = tmp_path / EXPECTED
    target.parent.mkdir(parents=True)
    target.write_text(_V1, encoding="utf-8")
    assert read_history(tmp_path) == {}


def test_segments_split_on_sha256() -> None:
    points = [
        _point("2026-01-01", "a" * 40, 0.90, 0.80, "a"),
        _point("2026-01-02", "b" * 40, 0.91, 0.81, "a"),
        _point("2026-01-03", "c" * 40, 0.92, 0.82, "b"),
    ]
    assert segments(points) == [[points[0], points[1]], [points[2]]]
    assert segments([]) == []


def test_film_svg_is_one_line_with_rule_and_titles() -> None:
    points = [
        _point("2026-01-01", "a" * 40, 0.90, 0.80, "a"),
        _point("2026-01-02", "b" * 40, 0.91, 0.81, "a"),
        _point("2026-01-03", "c" * 40, 0.92, 0.82, "b"),
    ]
    svg = film_svg("ctry", points)
    assert "\n" not in svg
    assert svg.startswith("<svg ")
    assert svg.endswith("</svg>")
    assert svg.count("stroke-dasharray") == 1
    assert svg.count("<circle") == 6
    assert svg.count("<polyline") == 4
    assert 'aria-label="ctry: SSIM and IoU over 3 changes"' in svg


def test_film_svg_single_point() -> None:
    svg = film_svg("ctry", [_point("2026-01-01", "a" * 40, 0.95, 0.94)])
    assert 'cx="340.0"' in svg
    assert "<line" not in svg


def test_film_svg_y_range() -> None:
    svg = film_svg(
        "ctry",
        [
            _point("2026-01-01", "a" * 40, 0.95, 0.96),
            _point("2026-01-02", "b" * 40, 0.99, 0.98),
        ],
    )
    assert ">0.94<" in svg
    assert ">1.00<" in svg


def test_history_page_shallow() -> None:
    page = history_page({"ctry": [_point("2026-01-01", "a" * 40, 0.95, 0.94)]}, shallow=True)
    assert page.startswith("---\ntitle: Parity over time\n---\n")
    assert "History unavailable" in page
    assert "## ctry" not in page


def test_history_page_table_and_deltas() -> None:
    older = _point("2026-01-01", "a" * 40, 0.95, 0.90, "ref")
    newer = _point("2026-01-02", "b" * 40, 0.96, 0.91, "ref")
    page = history_page({"ctry": [older, newer]}, shallow=False)
    assert "## ctry" in page
    assert "(+0.0100)" in page
    assert f"{REPO_URL}/commit/{newer.commit}" in page
    assert page.index(f"/commit/{newer.commit}") < page.index(f"/commit/{older.commit}")

    repromoted = _point("2026-01-02", "b" * 40, 0.96, 0.91, "other-ref")
    assert "(new reference)" in history_page({"ctry": [older, repromoted]}, shallow=False)
