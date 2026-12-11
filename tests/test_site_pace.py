"""The site's weekly pace: week windows, API counts, CI hours and the Markdown section."""

from __future__ import annotations

import http.client
import itertools
import urllib.error
import urllib.parse
import urllib.request
from datetime import date, timedelta
from typing import Self
lazy from collections.abc import Callable

import pytest

from stunt_reel.site_pace import (
    WEEKS,
    Week,
    fetch_json,
    from_env,
    pace,
    pace_section,
    weeks,
)

REPO = "neilsh/stunt-reel"
TODAY = date(2026, 12, 10)
WEEK = (date(2026, 11, 30), date(2026, 12, 6))
CI_PATH = f"/repos/{REPO}/actions/workflows/ci.yml/runs"
RUN: dict[str, object] = {
    "run_started_at": "2026-11-30T00:00:00Z",
    "updated_at": "2026-11-30T00:00:36Z",
}


def _split(url: str) -> tuple[str, dict[str, list[str]]]:
    """A URL's path and parsed query string."""
    parts = urllib.parse.urlsplit(url)
    return parts.path, urllib.parse.parse_qs(parts.query)


def _fetcher(
    *,
    prs: object = 5,
    issues: object = 3,
    ci: dict[int, list[dict[str, object]] | None] | None = None,
    calls: list[str] | None = None,
) -> Callable[[str], dict[str, object] | None]:
    """A fake fetch: search totals from *prs*/*issues*, CI runs from *ci* by page number.

    ``None`` means a failed fetch. A dict is returned as the body unchanged, so ``{}`` is a
    body without ``total_count``; any other value becomes ``{"total_count": value}``.
    """
    pages = ci or {}

    def fetch(url: str) -> dict[str, object] | None:
        if calls is not None:
            calls.append(url)
        path, query = _split(url)
        if path == "/search/issues":
            body = prs if "is:pr" in query["q"][0] else issues
            if body is None:
                return None
            return body if isinstance(body, dict) else {"total_count": body}
        assert path == CI_PATH, f"unexpected path {path}"
        page = int(query["page"][0])
        assert page in pages, f"unexpected CI page {page}"
        runs = pages[page]
        return None if runs is None else {"workflow_runs": runs}

    return fetch


def _runs(count: int) -> list[dict[str, object]]:
    """*count* runs of 36 seconds each."""
    return [dict(RUN) for _ in range(count)]


def test_weeks_are_complete_monday_to_sunday_windows() -> None:
    assert weeks(date(2026, 12, 10), 2) == [
        (date(2026, 11, 23), date(2026, 11, 29)),
        (date(2026, 11, 30), date(2026, 12, 6)),
    ]
    assert weeks(date(2026, 12, 7), 1) == [(date(2026, 11, 30), date(2026, 12, 6))]


def test_weeks_defaults_to_twelve_contiguous_weeks() -> None:
    result = weeks(TODAY)
    assert len(result) == WEEKS
    for start, end in result:
        assert start.weekday() == 0
        assert end.weekday() == 6
        assert end - start == timedelta(days=6)
    assert all(
        later[0] - earlier[0] == timedelta(days=7) for earlier, later in itertools.pairwise(result)
    )


def test_pace_counts_merged_closed_and_ci_hours() -> None:
    fetch = _fetcher(
        prs=5,
        issues=3,
        ci={
            1: [
                {"run_started_at": "2026-11-30T00:00:00Z", "updated_at": "2026-11-30T00:10:00Z"},
                {"run_started_at": "2026-11-30T01:00:00Z", "updated_at": "2026-11-30T01:20:00Z"},
            ]
        },
    )
    assert pace(fetch, REPO, TODAY, n=1) == [
        Week(*WEEK, prs_merged=5, issues_closed=3, ci_hours=0.5)
    ]


def test_pace_paginates_ci_and_stops_after_a_short_page() -> None:
    calls: list[str] = []
    fetch = _fetcher(ci={1: _runs(100), 2: _runs(1)}, calls=calls)
    result = pace(fetch, REPO, TODAY, n=1)
    assert result is not None
    assert result[0].ci_hours == pytest.approx(1.01)
    pages = [int(_split(url)[1]["page"][0]) for url in calls if _split(url)[0] == CI_PATH]
    assert pages == [1, 2]


def test_pace_counts_bad_run_times_as_zero() -> None:
    fetch = _fetcher(
        ci={
            1: [
                {
                    "run_started_at": "2026-11-30T00:00:00Z",
                    "updated_at": "2026-11-29T23:59:00Z",
                },
                {"updated_at": "2026-11-30T00:00:36Z"},
                dict(RUN),
            ]
        }
    )
    result = pace(fetch, REPO, TODAY, n=1)
    assert result is not None
    assert result[0].ci_hours == pytest.approx(0.01)


def test_pace_returns_none_when_a_search_fetch_fails() -> None:
    calls: list[str] = []
    assert pace(_fetcher(prs=None, calls=calls), REPO, TODAY, n=1) is None
    assert len(calls) == 1


def test_pace_returns_none_when_a_ci_fetch_fails() -> None:
    assert pace(_fetcher(ci={1: None}), REPO, TODAY, n=1) is None


def test_pace_returns_none_when_a_search_body_has_no_total() -> None:
    assert pace(_fetcher(prs={}), REPO, TODAY, n=1) is None


class _Response:
    """A minimal urlopen reply: a context manager whose ``read`` returns its body."""

    def __init__(self, body: bytes) -> None:
        self.body = body

    def __enter__(self) -> Self:
        return self

    def __exit__(self, *_args: object) -> None:
        return None

    def read(self) -> bytes:
        return self.body


def _respond(body: bytes) -> Callable[..., _Response]:
    def urlopen(_request: object, **_kwargs: object) -> _Response:
        return _Response(body)

    return urlopen


def _raising(error: Exception) -> Callable[..., None]:
    def urlopen(_request: object, **_kwargs: object) -> None:
        raise error

    return urlopen


@pytest.mark.parametrize(
    "error", [urllib.error.URLError("x"), TimeoutError(), http.client.IncompleteRead(b"")]
)
def test_fetch_json_returns_none_on_network_errors(
    monkeypatch: pytest.MonkeyPatch, error: Exception
) -> None:
    monkeypatch.setattr(urllib.request, "urlopen", _raising(error))
    assert fetch_json("https://api.github.com/x", "token") is None


def test_fetch_json_decodes_a_json_object(monkeypatch: pytest.MonkeyPatch) -> None:
    monkeypatch.setattr(urllib.request, "urlopen", _respond(b'{"a": 1}'))
    assert fetch_json("https://api.github.com/x", "token") == {"a": 1}


def test_fetch_json_returns_none_for_a_non_object_body(monkeypatch: pytest.MonkeyPatch) -> None:
    monkeypatch.setattr(urllib.request, "urlopen", _respond(b"[1]"))
    assert fetch_json("https://api.github.com/x", "token") is None


def test_from_env_without_a_token_makes_no_network_call(monkeypatch: pytest.MonkeyPatch) -> None:
    monkeypatch.delenv("SITE_PACE_TOKEN", raising=False)
    monkeypatch.setenv("GITHUB_TOKEN", "ambient")
    monkeypatch.setattr(urllib.request, "urlopen", _raising(AssertionError("urlopen called")))
    assert from_env(TODAY) is None


def test_pace_section_without_data_says_unavailable() -> None:
    assert any("unavailable" in line for line in pace_section(None))


def test_pace_section_renders_a_row_per_week() -> None:
    lines = pace_section([Week(*WEEK, prs_merged=317, issues_closed=203, ci_hours=41.5)])
    assert "| Week of | PRs merged | Issues closed | CI wall-clock (h) |" in lines
    assert "| 2026-11-30 | 317 | 203 | 41.5 |" in lines


def test_a_week_past_the_page_cap_is_marked_as_a_lower_bound() -> None:
    full: dict[int, list[dict[str, object]] | None] = {page: _runs(100) for page in range(1, 11)}
    rows = pace(_fetcher(ci=full), REPO, TODAY, 1)
    assert rows is not None
    assert rows[0].ci_capped
    assert "| 2026-11-30 | 5 | 3 | ≥10.0 |" in pace_section(rows)
