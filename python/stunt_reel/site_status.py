"""The site's project-status page: open-model coverage over time, per group, and latest parity.

The parity stills, one comparison sheet per reference film that ``mise run status-stills``
redraws in place, are read here and recorded by `stills_toml`.

Coverage history is re-derived from git at build time: each UTC date's last first-parent commit
that touched the open-model inputs is counted as `open_coverage` counts the working tree.
The page shows group names, counts and scores only, never a game shape name.
Nothing here raises for a missing git, a shallow clone or an unreadable revision; each reads as
less history.
"""

from __future__ import annotations

import csv
import io
import subprocess
import tomllib
from dataclasses import dataclass
from typing import TYPE_CHECKING, Any

from stunt_reel import open_coverage, open_props
from stunt_reel.git_env import isolated_env

if TYPE_CHECKING:
    from pathlib import Path

__all__ = [
    "CATEGORIES",
    "INPUTS",
    "PAGE",
    "STILLS",
    "STILLS_RECORD",
    "CoveragePoint",
    "Example",
    "Still",
    "counts_from",
    "coverage_history",
    "coverage_svg",
    "group_counts",
    "known_differences",
    "read_parity",
    "read_stills",
    "status_page",
    "stills_toml",
]

#: The page, under the site's content root, that `status_page` writes.
PAGE = "status.md"
#: The open-model files whose commits are the coverage history's changes.
INPUTS = (
    "data/open/props",
    "data/open/props.toml",
    "data/open/prop_assets.toml",
    "data/open/packs",
    "data/open/skip.toml",
    "data/open/shapes.csv",
)
#: The error categories, whose ``examples`` name the known-difference sheets.
CATEGORIES = "research/parity/error-categories.toml"
#: The folder holding the sheets ``CATEGORIES`` names, as ``<name>.png``.
EXAMPLES = "research/parity/error-examples"

#: The folder of the parity stills, one ``<film>.png`` per reference film.
STILLS = "research/parity/status"
#: The record of each still's tick and when and how it was drawn, one table per film.
STILLS_RECORD = f"{STILLS}/stills.toml"
#: The keys of one `STILLS_RECORD` table, in the order `stills_toml` writes them.
STILL_KEYS = ("tick", "date", "commit", "adapter")
_STILLS_HEADER = """\
# The parity stills the site's status page shows (NOTICE.md): one comparison sheet per reference
# film, research/parity/status/<film>.png, the captured frame at `tick` beside our lavapipe render
# of the same moment. `mise run status-stills` redraws them in place and rewrites this file: `date`
# (UTC) and `commit` say when and from which tree each was drawn, `adapter` on what. Edit a
# film's `tick` to show another moment, then rerun the task.
"""

#: Each status's line color in the coverage chart.
COLORS = {"model": "#2a9d4b", "box": "#d9822b", "none": "#888888"}


@dataclass(frozen=True)
class CoveragePoint:
    """One date's coverage: how many stock ids draw a model, a box, or nothing."""

    date: str
    commit: str
    model: int
    box: int
    none: int


@dataclass(frozen=True)
class Example:
    """One error category and the site URLs of its example sheets."""

    category: str
    definition: str
    sheets: tuple[tuple[str, str], ...]


@dataclass(frozen=True)
class Still:
    """One reference film's parity still: the sheet's site URL and its `STILLS_RECORD` row."""

    film: str
    tick: int
    date: str
    commit: str
    adapter: str
    url: str


def _git_bytes(root: Path, *args: str, stdin: bytes | None = None) -> bytes | None:
    """The output of ``git -C root args``, or ``None`` when git fails or cannot run."""
    try:
        done = subprocess.run(  # noqa: S603 - fixed git arguments
            ["git", "-C", str(root), *args],  # noqa: S607 - git from PATH, as every task
            input=stdin,
            capture_output=True,
            check=False,
            env=isolated_env(keep_index=False),
        )
    except FileNotFoundError, OSError:
        return None
    return done.stdout if done.returncode == 0 else None


def _git(root: Path, *args: str) -> str | None:
    """`_git_bytes` decoded as UTF-8; ``None`` when it does not decode."""
    out = _git_bytes(root, *args)
    try:
        return None if out is None else out.decode("utf-8")
    except UnicodeDecodeError:
        return None


def _toml_list(text: str | None, key: str) -> list[Any]:
    """The list under ``key`` in the TOML ``text``; ``[]`` when absent or unparsable."""
    if text is None:
        return []
    try:
        value = tomllib.loads(text).get(key, [])
    except tomllib.TOMLDecodeError:
        return []
    return value if isinstance(value, list) else []


def _shape_ids(text: str | None) -> set[int]:
    """The ids of a ``shapes.csv`` text; empty when absent or unreadable."""
    if text is None:
        return set()
    try:
        return {int(row["id"], 16) for row in csv.DictReader(io.StringIO(text))}
    except KeyError, ValueError:
        return set()


def counts_from(files: dict[str, str], date: str = "", commit: str = "") -> CoveragePoint:
    """The coverage of the open-model files ``files`` (repo path to text).

    The ids counted are ``shapes.csv``'s plus every prop row's, less ``skip.toml``'s; an id with
    no prop row counts as ``none``. Prop rows come from ``data/open/props/*.toml``, or from
    ``data/open/props.toml`` before the split into groups. Asset rows come from
    ``data/open/prop_assets.toml`` and the pack tables under ``data/open/packs/``, or from the
    first alone before the move.
    """
    grouped = sorted(p for p in files if p.startswith("data/open/props/") and p.endswith(".toml"))
    sources = grouped or ["data/open/props.toml"]
    rows = [row for path in sources for row in _toml_list(files.get(path), "prop")]
    packs = sorted(p for p in files if p.startswith("data/open/packs/") and p.endswith(".toml"))
    assets = _toml_list(files.get("data/open/prop_assets.toml"), "asset")
    assets += [row for path in packs for row in _toml_list(files.get(path), "asset")]
    skip = [int(value) for value in _toml_list(files.get("data/open/skip.toml"), "ids")]
    status = open_coverage.coverage_from(rows, assets, skip)
    ids = _shape_ids(files.get("data/open/shapes.csv")) | set(status)
    statuses = [status.get(shape_id, "none") for shape_id in ids]
    return CoveragePoint(
        date=date,
        commit=commit,
        model=statuses.count(open_coverage.MODEL),
        box=statuses.count(open_coverage.BOX),
        none=statuses.count("none"),
    )


def _files_at(root: Path, commit: str) -> dict[str, str] | None:
    """The ``INPUTS`` files at ``commit``, read in one ``git cat-file --batch``."""
    listing = _git(root, "ls-tree", "-r", commit, "--", *INPUTS)
    if listing is None:
        return None
    blobs: list[tuple[str, str]] = []
    for line in listing.splitlines():
        meta, _, path = line.partition("\t")
        parts = meta.split()
        if len(parts) == 3 and parts[1] == "blob":
            blobs.append((parts[2], path))
    if not blobs:
        return {}
    data = _git_bytes(
        root, "cat-file", "--batch", stdin="".join(f"{sha}\n" for sha, _ in blobs).encode()
    )
    if data is None:
        return None
    files: dict[str, str] = {}
    offset = 0
    try:
        for _, path in blobs:
            end = data.index(b"\n", offset)
            size = int(data[offset:end].split()[2])
            files[path] = data[end + 1 : end + 1 + size].decode("utf-8")
            offset = end + 1 + size + 1
    except ValueError, IndexError:
        return None
    return files


def coverage_history(root: Path) -> list[CoveragePoint]:
    """One point per UTC date that changed an ``INPUTS`` file on ``HEAD``'s first-parent line.

    Each date takes its last commit; points are oldest first. A commit whose files git cannot
    read is left out; any other git trouble reads as ``[]``.
    """
    log = _git(root, "log", "--first-parent", "--reverse", "--format=%H %cs", "--", *INPUTS)
    if log is None:
        return []
    last: dict[str, str] = {}
    for line in log.splitlines():
        commit, _, date = line.partition(" ")
        if date:
            last[date.strip()] = commit
    points = []
    for date, commit in last.items():
        files = _files_at(root, commit)
        if files is not None:
            points.append(counts_from(files, date, commit))
    return points


def group_counts(open_dir: Path) -> dict[str, tuple[int, int, int]]:
    """Today's ``(model, box, none)`` per group of ``open_dir``.

    A row counts in the group file it lives in; an id with no row counts in the group
    `open_props.group_of` gives its ``shapes.csv`` row. Skipped ids count nowhere.
    """
    shapes = open_props.read_shapes(open_dir)
    rows = open_props.read_rows(open_dir)
    status = open_coverage.read_coverage(open_dir)
    group_by_id = {int(row["id"]): path.stem for path, row in rows}
    counts: dict[str, list[int]] = {}
    for shape_id in sorted(set(shapes) | set(status)):
        state = status.get(shape_id, "none")
        if state == open_coverage.SKIP:
            continue
        group = group_by_id.get(shape_id) or open_props.group_of({}, shapes.get(shape_id))
        tally = counts.setdefault(group, [0, 0, 0])
        tally[("model", "box", "none").index(state)] += 1
    return {group: (m, b, n) for group, (m, b, n) in counts.items()}


def known_differences(root: Path, media_url: str) -> tuple[list[Example], set[str]]:
    """Every error category with example sheets, and the repo paths of those sheets.

    A sheet's URL is ``media_url`` plus its repo path. A missing or unparsable categories file,
    or a named sheet with no file, contributes nothing.
    """
    path = root / CATEGORIES
    try:
        categories = _toml_list(path.read_text(encoding="utf-8"), "category")
    except OSError, UnicodeDecodeError:
        return [], set()
    examples: list[Example] = []
    images: set[str] = set()
    for category in categories:
        sheets = []
        for name in category.get("examples", []):
            rel = f"{EXAMPLES}/{name}.png"
            if (root / rel).is_file():
                images.add(rel)
                sheets.append((str(name), f"{media_url}{rel}"))
        if sheets:
            examples.append(
                Example(str(category["id"]), str(category.get("definition", "")), tuple(sheets))
            )
    return examples, images


def read_stills(root: Path, media_url: str) -> tuple[list[Still], set[str]]:
    """Each film's still in `STILLS_RECORD` order, and the repo paths of their sheets.

    A sheet's URL is ``media_url`` plus its repo path. A missing or unparsable record, a row
    lacking a key, or a row whose sheet has no file contributes nothing.
    """
    try:
        record = tomllib.loads((root / STILLS_RECORD).read_text(encoding="utf-8"))
    except OSError, UnicodeDecodeError, tomllib.TOMLDecodeError:
        return [], set()
    stills: list[Still] = []
    images: set[str] = set()
    for film, row in record.items():
        rel = f"{STILLS}/{film}.png"
        if not isinstance(row, dict) or not all(key in row for key in STILL_KEYS):
            continue
        if not (root / rel).is_file():
            continue
        images.add(rel)
        stills.append(
            Still(
                film,
                int(row["tick"]),
                str(row["date"]),
                str(row["commit"]),
                str(row["adapter"]),
                f"{media_url}{rel}",
            )
        )
    return stills, images


def stills_toml(rows: dict[str, dict[str, Any]]) -> str:
    """The text of `STILLS_RECORD` holding ``rows`` (film to its `STILL_KEYS` values), in order."""
    parts = [_STILLS_HEADER]
    for film, row in rows.items():
        lines = [f"[{film}]"]
        for key in STILL_KEYS:
            value = row[key]
            lines.append(f"{key} = {value}" if isinstance(value, int) else f'{key} = "{value}"')
        parts.append("\n".join(lines) + "\n")
    return "\n".join(parts)


def coverage_svg(points: list[CoveragePoint]) -> str:
    """The one-line SVG chart of ``points``: one line per status, 0 at the bottom."""
    count = len(points)
    top = max((max(p.model, p.box, p.none) for p in points), default=1) or 1

    def x(index: int) -> float:
        return 48 + 584 * index / (count - 1) if count > 1 else 340.0

    def y(value: int) -> float:
        return 8 + 152 * (top - value) / top

    parts = [
        (
            '<svg xmlns="http://www.w3.org/2000/svg" width="640" height="200" '
            'viewBox="0 0 640 200" role="img" '
            f'aria-label="Open-model coverage over {count} dates">'
        ),
        (
            f'<text x="44" y="12" text-anchor="end" font-size="10">{top}</text>'
            '<text x="44" y="160" text-anchor="end" font-size="10">0</text>'
        ),
    ]
    if points:
        parts.append(
            f'<text x="48" y="174" font-size="10">{points[0].date}</text>'
            f'<text x="632" y="174" text-anchor="end" font-size="10">{points[-1].date}</text>'
        )
    for status, color in COLORS.items():
        plotted = " ".join(f"{x(i):.1f},{y(getattr(p, status)):.1f}" for i, p in enumerate(points))
        parts.append(
            f'<polyline fill="none" stroke="{color}" stroke-width="1.5" points="{plotted}"/>'
        )
        parts.extend(
            f'<circle cx="{x(i):.1f}" cy="{y(getattr(p, status)):.1f}" r="2.5" fill="{color}">'
            f"<title>{p.date} {p.commit[:8]} {status} {getattr(p, status)}</title></circle>"
            for i, p in enumerate(points)
        )
    legend_x = 48
    for status, color in COLORS.items():
        parts.append(f'<text x="{legend_x}" y="192" font-size="10" fill="{color}">{status}</text>')
        legend_x += 48
    parts.append("</svg>")
    return "".join(parts)


def _percent(part: int, whole: int) -> str:
    return f"{100 * part / whole:.1f}%" if whole else "-"


def _coverage_section(points: list[CoveragePoint], shallow: bool) -> list[str]:
    lines = ["## Open-model coverage", ""]
    lines.append(
        "Stock shape ids the open data draws as a model, as a stand-in box, or not at all "
        "(`none`: a wireframe in the game), one point per day that changed `data/open/` on "
        "`main`. Ids marked invisible in `data/open/skip.toml` count in none of them."
    )
    lines.append("")
    if not points:
        lines.append(
            "History unavailable: this build's checkout has no git history of `data/open/`."
        )
        return lines
    if shallow:
        lines.extend(["This build's checkout is shallow, so the history may start late.", ""])
    latest = points[-1]
    total = latest.model + latest.box + latest.none
    lines.extend(
        [
            coverage_svg(points),
            "",
            (
                f"Latest ({latest.date}): {latest.model} of {total} ids draw a model "
                f"({_percent(latest.model, total)}), {latest.box} a box, {latest.none} nothing."
            ),
        ]
    )
    return lines


def _group_section(groups: dict[str, tuple[int, int, int]]) -> list[str]:
    lines = ["## Coverage by group", ""]
    if not groups:
        return [*lines, "No open-model data in this build."]
    lines.extend(
        [
            "Each group is a file of `data/open/props/`, most uncovered first.",
            "",
            "| Group | Model | Box | None | Covered |",
            "| --- | ---: | ---: | ---: | ---: |",
        ]
    )
    ordered = sorted(groups.items(), key=lambda item: (-(item[1][1] + item[1][2]), item[0]))
    lines.extend(
        f"| {group} | {m} | {b} | {n} | {_percent(m, m + b + n)} |" for group, (m, b, n) in ordered
    )
    return lines


def _parity_section(parity: dict[str, tuple[float, float]], history_url: str | None) -> list[str]:
    lines = ["## Parity", ""]
    if not parity:
        return [*lines, "No expected parity scores in this build."]
    intro = (
        "Each reference film's expected scores on the canonical lavapipe renderer, from "
        "`research/parity/expected/lavapipe.toml`."
    )
    if history_url:
        intro += f" Their history: [Parity over time]({history_url})."
    lines.extend([intro, "", "| Film | SSIM | IoU |", "| --- | ---: | ---: |"])
    lines.extend(f"| {film} | {ssim:.4f} | {iou:.4f} |" for film, (ssim, iou) in parity.items())
    return lines


def _stills_section(stills: list[Still]) -> list[str]:
    lines = ["## Parity stills", ""]
    if not stills:
        return [*lines, "No parity stills in this build."]
    lines.extend(
        [
            (
                "One moment of each reference film: the game's captured frame (left) beside our "
                "lavapipe render of it, with their composite and index map beneath. "
                "`mise run status-stills` redraws them from a data root, so each says when it "
                "was drawn; the scores above may be newer."
            ),
            "",
        ]
    )
    for still in stills:
        lines.extend(
            [
                f"### {still.film}",
                "",
                (
                    f"Tick {still.tick}, drawn {still.date} from commit `{still.commit[:8]}` "
                    f"on {still.adapter}."
                ),
                "",
                f"![{still.film} tick {still.tick}: capture beside our render]({still.url})",
                "",
            ]
        )
    return lines[:-1]


def _examples_section(examples: list[Example]) -> list[str]:
    lines = ["## Known differences", ""]
    if not examples:
        return [*lines, "No example sheets in this build."]
    lines.append(
        "Example sheets of the render errors a grading model looks for: the game's captured "
        "frame beside our render of the same moment. The sheets were drawn when each category "
        "was added, so they show older renders than the expected scores above."
    )
    lines.append("")
    for example in examples:
        links = ", ".join(f"[{name}]({url})" for name, url in example.sheets)
        lines.append(f"- **{example.category}**: {example.definition}. {links}")
    return lines


def status_page(
    points: list[CoveragePoint],
    groups: dict[str, tuple[int, int, int]],
    parity: dict[str, tuple[float, float]],
    examples: list[Example],
    *,
    shallow: bool,
    stills: list[Still] | None = None,
    history_url: str | None,
    pace: list[str] | None = None,
) -> str:
    """The Markdown of the status page; each section says so when its data is missing.
    *stills* follow the parity table, and *pace*, a section's lines, follows them."""
    sections = [
        _coverage_section(points, shallow),
        _group_section(groups),
        _parity_section(parity, history_url),
        _stills_section(stills or []),
        *([pace] if pace is not None else []),
        _examples_section(examples),
    ]
    head = (
        "---\ntitle: Project status\n---\n\n"
        "Where the reconstruction stands, rebuilt with the site from the repository's own files "
        "and history: counts and scores only.\n"
    )
    return head + "\n" + "\n\n".join("\n".join(lines) for lines in sections) + "\n"


def read_parity(root: Path, rel: str) -> dict[str, tuple[float, float]]:
    """Each film's ``(ssim, iou)`` in the TOML file ``rel``; ``{}`` when unreadable."""
    try:
        document = tomllib.loads((root / rel).read_text(encoding="utf-8"))
    except OSError, UnicodeDecodeError, tomllib.TOMLDecodeError:
        return {}
    return {
        film: (float(table["ssim"]), float(table["iou"]))
        for film, table in document.items()
        if isinstance(table, dict) and "ssim" in table and "iou" in table
    }
