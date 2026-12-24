"""The site's weekly project pace: merged PRs, closed issues and CI hours from GitHub.

At site build time it reads the last twelve complete ISO weeks from the GitHub REST API and
renders them as a Markdown section. Every failure (no token, an HTTP or network error, a
timeout, or a bad JSON body) reads as an "unavailable" section; nothing here raises for those.
"""

from __future__ import annotations

import http.client
import json
import os
import urllib.error
import urllib.parse
import urllib.request
from dataclasses import dataclass
from datetime import UTC, date, datetime, timedelta
from typing import Any
lazy from collections.abc import Callable

__all__ = ["API", "WEEKS", "Week", "fetch_json", "from_env", "pace", "pace_section", "weeks"]

API = "https://api.github.com"
WEEKS = 12
#: Most pages of 100 runs read per week (the runs endpoint stops at 1,000 results).
MAX_PAGES = 10


@dataclass(frozen=True)
class Week:
    """One Monday..Sunday week's pace: merged PRs, closed issues and CI wall-clock hours."""

    start: date  # Monday
    end: date  # Sunday
    prs_merged: int
    issues_closed: int
    ci_hours: float
    #: The week had more runs than `MAX_PAGES` pages hold, so *ci_hours* is a lower bound.
    ci_capped: bool = False


def weeks(today: date, n: int = WEEKS) -> list[tuple[date, date]]:
    """The last *n* complete Monday..Sunday weeks before *today*'s week, oldest first."""
    monday = today - timedelta(days=today.weekday())
    return [
        (monday - timedelta(days=7 * k), monday - timedelta(days=7 * k) + timedelta(days=6))
        for k in range(n, 0, -1)
    ]


def fetch_json(url: str, token: str, timeout: float = 10) -> dict[str, Any] | None:
    """GET *url* with *token*; its decoded JSON object, or ``None`` on any failure."""
    request = urllib.request.Request(  # noqa: S310 - the API URL is built from a fixed base
        url,
        headers={
            "Authorization": f"Bearer {token}",
            "Accept": "application/vnd.github+json",
            "X-GitHub-Api-Version": "2022-11-28",
            "User-Agent": "stunt-reel-site",
        },
    )
    try:
        with urllib.request.urlopen(request, timeout=timeout) as response:  # noqa: S310
            body = json.loads(response.read())
    except urllib.error.URLError, http.client.HTTPException, TimeoutError, OSError, ValueError:
        return None
    return body if isinstance(body, dict) else None


def _run_seconds(run: dict[str, Any]) -> float:
    """The wall-clock seconds of one completed run; 0 when either timestamp is missing."""
    started = run.get("run_started_at")
    updated = run.get("updated_at")
    if started is None or updated is None:
        return 0.0
    if not isinstance(started, str) or not isinstance(updated, str):
        raise TypeError("a run's timestamps are not ISO 8601 strings")
    begin = datetime.fromisoformat(started)
    end = datetime.fromisoformat(updated)
    if begin.tzinfo is None:
        begin = begin.replace(tzinfo=UTC)
    if end.tzinfo is None:
        end = end.replace(tzinfo=UTC)
    return max(0.0, (end - begin).total_seconds())


def _search_url(query: str) -> str:
    """The search API URL for *query*, asking for one result per page."""
    return f"{API}/search/issues?" + urllib.parse.urlencode({"q": query, "per_page": 1})


def pace(
    fetch: Callable[[str], dict[str, Any] | None], repo: str, today: date, n: int = WEEKS
) -> list[Week] | None:
    """Each week's counts for *repo* ("owner/name"); ``None`` as soon as a fetch fails."""
    rows: list[Week] = []
    for start, end in weeks(today, n):
        span = f"{start.isoformat()}..{end.isoformat()}"
        try:
            merged_body = fetch(_search_url(f"repo:{repo} is:pr is:merged merged:{span}"))
            if merged_body is None:
                return None
            prs_merged = int(merged_body["total_count"])
            closed_body = fetch(_search_url(f"repo:{repo} is:issue is:closed closed:{span}"))
            if closed_body is None:
                return None
            issues_closed = int(closed_body["total_count"])
            seconds = 0.0
            capped = False
            for page in range(1, MAX_PAGES + 1):
                query = urllib.parse.urlencode(
                    {
                        "event": "pull_request",
                        "status": "completed",
                        "created": span,
                        "per_page": 100,
                        "page": page,
                    }
                )
                body = fetch(f"{API}/repos/{repo}/actions/workflows/ci.yml/runs?{query}")
                if body is None:
                    return None
                runs = body["workflow_runs"]
                if not isinstance(runs, list):
                    return None
                for run in runs:
                    if not isinstance(run, dict):
                        return None
                    seconds += _run_seconds(run)
                if len(runs) < 100:
                    break
            else:
                capped = True
            rows.append(
                Week(
                    start=start,
                    end=end,
                    prs_merged=prs_merged,
                    issues_closed=issues_closed,
                    ci_hours=seconds / 3600,
                    ci_capped=capped,
                )
            )
        except KeyError, TypeError, ValueError:
            return None
    return rows


def from_env(today: date) -> list[Week] | None:
    """`pace` with the ``SITE_PACE_TOKEN`` token (the Pages workflow sets it; an ambient
    ``GITHUB_TOKEN`` is ignored so local builds and tests stay offline) for ``GITHUB_REPOSITORY``;
    ``None``, with no network call, without a token."""
    token = os.environ.get("SITE_PACE_TOKEN")
    if not token:
        return None
    repo = os.environ.get("GITHUB_REPOSITORY") or "neilsh/stunt-reel"
    return pace(lambda url: fetch_json(url, token), repo, today)


def pace_section(rows: list[Week] | None) -> list[str]:
    """The section's Markdown lines; ``None`` reads as why the build has no pace."""
    lines = ["## Pace", ""]
    if rows is None:
        lines.append(
            "Pace unavailable in this build: it reads the GitHub API with the Pages "
            "workflow's token, and this build had no token or a GitHub API request failed."
        )
        return lines
    lines.extend(
        [
            (
                "Pull requests merged, issues closed, and CI wall-clock per ISO week "
                "(Monday to Sunday, UTC), from the GitHub API at build time. CI is the summed "
                "wall-clock time of completed `ci.yml` pull-request runs, not billable minutes; "
                "≥ marks a week with more runs than the API lists."
            ),
            "",
            "| Week of | PRs merged | Issues closed | CI wall-clock (h) |",
            "|---|---:|---:|---:|",
        ]
    )
    lines.extend(
        f"| {week.start.isoformat()} | {week.prs_merged} | {week.issues_closed} "
        f"| {'≥' if week.ci_capped else ''}{week.ci_hours:.1f} |"
        for week in rows
    )
    return lines
