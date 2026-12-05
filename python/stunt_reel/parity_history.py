"""Each reference film's parity scores over the changes to the generated expected file.

The site's parity-history page is built from git: every commit that changed
``research/parity/expected/lavapipe.toml`` holds one set of scores per film.  A point is
dropped when a commit leaves its film's scores and reference hash unchanged, and a change of
the reference hash starts a new segment whose scores are not comparable with the old run.
Nothing here raises for a missing git, a repository without history or an unreadable revision;
each reads as no history.
"""

from __future__ import annotations

import html
import math
import subprocess
import tomllib
from dataclasses import dataclass
from typing import TYPE_CHECKING

from stunt_reel.git_env import isolated_env

if TYPE_CHECKING:
    from pathlib import Path

__all__ = [
    "EXPECTED",
    "IOU_COLOR",
    "PAGE",
    "REPO_URL",
    "SSIM_COLOR",
    "Point",
    "film_svg",
    "history_page",
    "is_shallow",
    "read_history",
    "segments",
]


#: The generated expected file whose commits are the history's changes.
EXPECTED = "research/parity/expected/lavapipe.toml"
#: The page, under the site's content root, that `history_page` writes.
PAGE = "parity-history.md"
#: The GitHub repository the table's commit links point at. Kept here, not imported from
#: `site_pages`, because `site_pages` imports this module.
REPO_URL = "https://github.com/neilsh/stunt-reel"
#: The legend colors, and each metric's line and point color in the SVG.
SSIM_COLOR = "#2a6fdb"
IOU_COLOR = "#d9822b"

_INTRO = (
    "Each reference film's scores on the canonical lavapipe renderer, one point per change to "
    "`research/parity/expected/lavapipe.toml` on `main`. A dashed rule marks a re-promoted "
    "reference: scores either side of it were measured against different captures."
)
_UNAVAILABLE = (
    "History unavailable: this build's checkout has no git history of "
    "`research/parity/expected/lavapipe.toml`."
)
_TABLE_HEADER = "| Date | Commit | SSIM | IoU | Reference | Crates |"
_TABLE_RULE = "| --- | --- | --- | --- | --- | --- |"


@dataclass(frozen=True)
class Point:
    """One change's scores for a film: its date, commit and reference identity."""

    date: str
    commit: str
    ssim: float
    iou: float
    sha256: str
    crates: str


def _git(root: Path, *args: str) -> subprocess.CompletedProcess[str] | None:
    """``git -C root args`` with captured text output; ``None`` when git cannot say."""
    try:
        return subprocess.run(  # noqa: S603 - fixed git arguments
            ["git", "-C", str(root), *args],  # noqa: S607 - git from PATH, as every task
            capture_output=True,
            text=True,
            check=False,
            env=isolated_env(keep_index=False),
        )
    except FileNotFoundError, OSError, UnicodeDecodeError:
        return None


def read_history(root: Path, rel: str = EXPECTED) -> dict[str, list[Point]]:
    """The films *rel* records in *root*'s git history, in first-appearance order, oldest first.

    Each film lists one point per commit whose ``(ssim, iou, sha256)`` differs from that
    film's previous point. A commit whose file cannot be read, or whose TOML does not parse,
    contributes nothing. Any git trouble reads as ``{}``.
    """
    log = _git(root, "log", "--reverse", "--format=%H %cs", "--", rel)
    if log is None or log.returncode != 0:
        return {}
    history: dict[str, list[Point]] = {}
    for line in log.stdout.splitlines():
        commit, separator, date = line.partition(" ")
        if not separator:
            continue
        date = date.strip()
        shown = _git(root, "show", f"{commit}:{rel}")
        if shown is None or shown.returncode != 0:
            continue
        try:
            document = tomllib.loads(shown.stdout)
        except tomllib.TOMLDecodeError:
            continue
        for film, table in document.items():
            if not isinstance(table, dict) or "ssim" not in table or "iou" not in table:
                continue
            point = Point(
                date=date,
                commit=commit,
                ssim=float(table["ssim"]),
                iou=float(table["iou"]),
                sha256=str(table.get("sha256", "")),
                crates=str(table.get("crates", "")),
            )
            points = history.setdefault(film, [])
            if points and (points[-1].ssim, points[-1].iou, points[-1].sha256) == (
                point.ssim,
                point.iou,
                point.sha256,
            ):
                continue
            points.append(point)
    return history


def is_shallow(root: Path) -> bool:
    """Whether *root*'s checkout is shallow; ``False`` when git cannot say."""
    shown = _git(root, "rev-parse", "--is-shallow-repository")
    return shown is not None and shown.returncode == 0 and shown.stdout.strip() == "true"


def segments(points: list[Point]) -> list[list[Point]]:
    """*points* split into consecutive runs of one ``sha256``; ``[]`` for no points.

    A new run is a re-promoted reference, whose scores are not comparable with the old one.
    """
    runs: list[list[Point]] = []
    for point in points:
        if runs and runs[-1][-1].sha256 == point.sha256:
            runs[-1].append(point)
        else:
            runs.append([point])
    return runs


def _x(index: int, count: int) -> float:
    """The x of *index* among *count* points, centered for a single point."""
    return 48 + 584 * index / (count - 1) if count > 1 else 340.0


def _y_range(points: list[Point]) -> tuple[float, float]:
    """The top and bottom of the plot's score range."""
    high = 1.0
    values = [point.ssim for point in points] + [point.iou for point in points]
    low = max(0.0, math.floor((min(values, default=1.0) - 0.005) * 100) / 100)
    return high, low if low < high else high - 0.01


def _y(value: float, high: float, low: float) -> float:
    """The y of *value* between *low* and *high* in the plot box."""
    return 8 + 152 * (high - value) / (high - low)


def film_svg(film: str, points: list[Point]) -> str:
    """The one-line SVG chart of *points*, one polyline and point pair per metric per segment."""
    count = len(points)
    high, low = _y_range(points)
    parts = [
        (
            '<svg xmlns="http://www.w3.org/2000/svg" width="640" height="180" '
            'viewBox="0 0 640 180" role="img" '
            f'aria-label="{html.escape(film)}: SSIM and IoU over {count} changes">'
        ),
        (
            f'<text x="44" y="12" text-anchor="end" font-size="10">{high:.2f}</text>'
            f'<text x="44" y="160" text-anchor="end" font-size="10">{low:.2f}</text>'
        ),
    ]
    runs = segments(points)
    start = 0
    for number, run in enumerate(runs):
        if number:
            rule_x = _x(start, count)
            parts.append(
                f'<line x1="{rule_x:.1f}" y1="8" x2="{rule_x:.1f}" y2="160" '
                'stroke="#888" stroke-dasharray="3 3"/>'
            )
        start += len(run)
    start = 0
    for run in runs:
        for color, metric in ((SSIM_COLOR, "ssim"), (IOU_COLOR, "iou")):
            plotted = " ".join(
                f"{_x(start + offset, count):.1f},{_y(getattr(point, metric), high, low):.1f}"
                for offset, point in enumerate(run)
            )
            parts.append(
                f'<polyline fill="none" stroke="{color}" stroke-width="1.5" points="{plotted}"/>'
            )
        start += len(run)
    for index, point in enumerate(points):
        for color, score, label in (
            (SSIM_COLOR, point.ssim, "SSIM"),
            (IOU_COLOR, point.iou, "IoU"),
        ):
            parts.append(
                f'<circle cx="{_x(index, count):.1f}" cy="{_y(score, high, low):.1f}" '
                f'r="2.5" fill="{color}"><title>{point.date} {point.commit[:8]} '
                f"{label} {score:.4f}</title></circle>"
            )
    parts.append(
        '<text x="48" y="176" font-size="10" fill="#2a6fdb">SSIM</text>'
        '<text x="88" y="176" font-size="10" fill="#d9822b">IoU</text></svg>'
    )
    return "".join(parts)


def _latest(points: list[Point]) -> str:
    """The latest point's line, with its delta from the previous point when comparable."""
    latest = points[-1]
    previous = points[-2] if len(points) > 1 else None
    if previous is None:
        d_ssim = d_iou = ""
    elif previous.sha256 == latest.sha256:
        d_ssim = f" ({latest.ssim - previous.ssim:+.4f})"
        d_iou = f" ({latest.iou - previous.iou:+.4f})"
    else:
        d_ssim = d_iou = " (new reference)"
    return f"Latest ({latest.date}): SSIM {latest.ssim:.4f}{d_ssim}, IoU {latest.iou:.4f}{d_iou}."


def _table(points: list[Point]) -> str:
    """The points' Markdown table, newest first."""
    rows = [_TABLE_HEADER, _TABLE_RULE]
    rows.extend(
        f"| {point.date} | [`{point.commit[:8]}`]({REPO_URL}/commit/{point.commit}) | "
        f"{point.ssim:.4f} | {point.iou:.4f} | {point.sha256[:8] or '-'} | "
        f"{point.crates[:8] or '-'} |"
        for point in reversed(points)
    )
    return "\n".join(rows)


def history_page(history: dict[str, list[Point]], shallow: bool) -> str:
    """The Markdown of the parity-history page for *history*; an unavailable note when empty
    or *shallow*."""
    head = f"---\ntitle: Parity over time\n---\n\n{_INTRO}\n"
    if shallow or not history:
        return f"{head}\n{_UNAVAILABLE}\n"
    films = [
        "\n".join(
            (
                f"## {film}",
                "",
                film_svg(film, points),
                "",
                _latest(points),
                "",
                _table(points),
            )
        )
        for film, points in history.items()
    ]
    return head + "\n" + "\n\n".join(films) + "\n"
