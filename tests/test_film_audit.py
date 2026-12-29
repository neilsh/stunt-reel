"""Offline tests for `python/scripts/film_audit.py` (synthetic data only)."""

from __future__ import annotations

import json
import sys
from pathlib import Path
lazy from collections.abc import Sequence

import numpy as np
from PIL import Image

SCRIPTS_DIR = Path(__file__).resolve().parent.parent / "python" / "scripts"
if str(SCRIPTS_DIR) not in sys.path:
    sys.path.insert(0, str(SCRIPTS_DIR))

import film_audit  # noqa: E402
from film_audit import Claim  # noqa: E402
from gh_api import GhError  # noqa: E402


def test_sample_ticks_keeps_both_ends() -> None:
    assert film_audit.sample_ticks(range(100), 3) == [0, 50, 99]
    assert film_audit.sample_ticks([3, 1], 5) == [1, 3]


def test_claims_need_a_tick_of_the_call_and_a_box() -> None:
    answer = (
        "Here is what I saw.\n"
        '```{"tick": 7, "box": [500, 0, 1000, 500], "what": "a seam"}\n'
        '{"tick": 8, "box": [0, 0, 10, 10], "what": "another call\'s tick"}\n'
        '{"tick": 7, "box": [1, 2], "what": "no box"}'
    )
    assert film_audit.parse_claims(answer, [7], 320, 180) == [Claim(7, (160, 0, 320, 90), "a seam")]


def test_a_box_at_the_far_edge_stays_inside_the_picture() -> None:
    assert film_audit.scene_box([1000, 1000, 1000, 1000], 320, 180) == (319, 179, 320, 180)


def test_merge_joins_one_place_seen_twice() -> None:
    merged = film_audit.merge(
        [
            Claim(7, (10, 10, 30, 30), "a"),
            Claim(7, (12, 12, 28, 28), "b"),
            Claim(9, (0, 0, 2, 2), "c"),
        ]
    )
    assert [(c.id, c.tick, c.passes) for c in merged] == [(1, 7, 2), (2, 9, 1)]


def test_merge_keeps_a_small_fault_inside_a_large_one() -> None:
    merged = film_audit.merge([Claim(7, (0, 0, 40, 40), "smoke"), Claim(7, (5, 5, 9, 9), "hole")])
    assert [c.what for c in merged] == ["smoke", "hole"]


def test_the_second_look_sets_the_verdict() -> None:
    claims = [Claim(1, (0, 0, 1, 1), "x", id=n) for n in (1, 2, 3, 4)]
    film_audit.apply_checks(
        claims,
        '{"id": 1, "in_original": false, "in_classic": false}\n'
        '{"id": 2, "in_original": false, "in_classic": true}\n'
        '{"id": 3, "in_original": true, "in_classic": true}\n',
    )
    assert [c.verdict() for c in claims] == [
        "modern only",
        "also in classic",
        "also in the original",
        "not re-checked",
    ]


def test_differs_forgives_a_one_pixel_shift_only() -> None:
    a = np.zeros((6, 6, 3), dtype=np.uint8)
    a[2, 2] = 200
    near = np.roll(a, 1, axis=1)
    far = np.roll(a, 3, axis=1)
    assert not film_audit.differs(a, near).any()
    assert film_audit.differs(a, far).sum() == 2


def test_find_asks_each_batch_once_per_pass(tmp_path: Path) -> None:
    stills = {tick: tmp_path / f"{tick}.png" for tick in range(5)}
    calls: list[list[str]] = []

    def ask(_prompt: str, images: Sequence[Path]) -> str:
        calls.append([image.stem for image in images])
        return json.dumps({"tick": int(images[0].stem), "box": [0, 0, 100, 100], "what": "w"})

    claims = film_audit.find(stills, 2, 320, 180, ask)
    assert sorted(calls) == [["0", "1", "2", "3"]] * 2 + [["4"]] * 2
    assert [(c.tick, c.passes) for c in claims] == [(0, 2), (4, 2)]


def test_recheck_lists_each_claim_with_its_crop(tmp_path: Path) -> None:
    claims = [Claim(3, (0, 0, 4, 4), "a seam", id=1)]

    def ask(prompt: str, images: Sequence[Path]) -> str:
        assert "1: a seam" in prompt
        assert images == [tmp_path / "001.png"]
        return '{"id": 1, "in_original": false, "in_classic": false}'

    film_audit.recheck(claims, {1: tmp_path / "001.png"}, ask)
    assert claims[0].verdict() == "modern only"


def test_crop_sheet_holds_three_enlarged_panels() -> None:
    pictures = [np.full((180, 320, 3), shade, dtype=np.uint8) for shade in (10, 20, 30)]
    sheet = film_audit.crop_sheet(Claim(1, (300, 170, 320, 180), "corner", id=1), pictures)
    assert isinstance(sheet, Image.Image)
    # An 80 by 60 region at 6x, three across with 4-pixel rules, under a 14-pixel label band.
    assert sheet.size == (3 * 480 + 8, 360 + 14)
    assert sheet.getpixel((sheet.width - 1, sheet.height - 1)) == (30, 30, 30)


def test_headless_text_keeps_only_assistant_text() -> None:
    events = "\n".join(
        [
            json.dumps({"type": "tool_use", "part": {"text": "no"}}),
            json.dumps({"type": "text", "part": {"text": "yes"}}),
            "not json",
        ]
    )
    assert film_audit.headless_text(events) == "yes"


def test_open_render_issues_pages_and_drops_pull_requests() -> None:
    calls: list[str] = []
    page1 = [{"number": 100 + n, "title": f"issue {n}"} for n in range(99)]
    page1.append({"number": 500, "title": "a pr", "pull_request": {"url": "x"}})
    page2 = [
        {"number": 42, "title": "fix(render): early issue"},
        {"number": 100, "title": "issue 0"},
        {"number": True, "title": "bool number"},
    ]

    def fetch(path: str) -> list[dict[str, object]]:
        calls.append(path)
        return page1 if len(calls) == 1 else page2

    issues, error = film_audit.open_render_issues(fetch)
    assert error is None
    assert calls == [
        "repos/{owner}/{repo}/issues?state=open&labels=area:render&per_page=100&page=1",
        "repos/{owner}/{repo}/issues?state=open&labels=area:render&per_page=100&page=2",
    ]
    assert len(issues) == 100
    assert issues[0] == (42, "fix(render): early issue")
    assert all(number != 500 for number, _ in issues)


def test_open_render_issues_reports_gh_error() -> None:
    calls = 0

    def fetch(_path: str) -> list[dict[str, object]]:
        nonlocal calls
        calls += 1
        if calls == 1:
            return [{"number": n, "title": f"i{n}"} for n in range(100)]
        raise GhError("network down")

    issues, error = film_audit.open_render_issues(fetch)
    assert issues == []
    assert error == "network down"


def test_open_render_issues_rejects_unexpected_shape() -> None:
    issues, error = film_audit.open_render_issues(lambda _path: {"message": "not a list"})
    assert issues == []
    assert error is not None


def test_report_lists_open_render_issues(tmp_path: Path) -> None:
    claims = [Claim(3, (0, 0, 4, 4), "a seam", id=1)]
    open_issues = [(42, "fix(render): seam"), (99, "fix(render): bloom")]
    film_audit.write_claims(tmp_path, "bomb", claims, open_issues=open_issues)
    text = (tmp_path / "claims.md").read_text(encoding="utf-8")
    assert "## Open `area:render` issues" in text
    assert "- #42: fix(render): seam" in text
    assert "- #99: fix(render): bloom" in text
    assert "None open." not in text


def test_report_marks_unreachable_github_instead_of_none() -> None:
    text = film_audit.report("bomb", [], issues_error="offline\nretry later")
    assert "## Open `area:render` issues" in text
    assert "Could not list open `area:render` issues from GitHub" in text
    assert "offline retry later" in text
    assert "None open." not in text


def test_report_shows_none_open_when_empty() -> None:
    text = film_audit.report("bomb", [], open_issues=[])
    assert "## Open `area:render` issues" in text
    assert "None open." in text
