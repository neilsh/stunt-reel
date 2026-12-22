"""List the mise tasks by group, each with its description's first clause."""

from __future__ import annotations

import argparse
import re
import sys
from typing import TYPE_CHECKING

from stunt_reel import mise_tasks

if TYPE_CHECKING:
    from collections.abc import Mapping

GROUPS: tuple[str, ...] = (
    "gate",
    "coverage",
    "docs",
    "site",
    "worktree",
    "session",
    "work",
    "parity",
    "perf",
    "capture",
    "re",
)

GROUP_TITLES: dict[str, str] = {
    "gate": "Quality gate and its steps",
    "coverage": "Coverage reports",
    "docs": "Documentation checks and upkeep",
    "site": "Research site",
    "worktree": "Worktrees",
    "session": "Session and environment",
    "work": "Work items and pull requests",
    "parity": "Render parity",
    "perf": "Performance",
    "capture": "Capture and media",
    "re": "Reverse engineering",
}

_TAG = re.compile(r"^\[([a-z]+)\] (.*)$")


def group_of(description: str) -> tuple[str, str] | None:
    """The ``[group]`` tag and the description after it, or None when untagged."""
    match = _TAG.match(description)
    return (match.group(1), match.group(2)) if match else None


def first_clause(text: str, limit: int = 80) -> str:
    """*text* without a trailing ``(mise run ...)`` usage, cut at ``; `` and to *limit* characters."""
    text = text.split(" (mise run", 1)[0].split("; ", 1)[0].strip()
    if len(text) <= limit:
        return text
    return text[:limit].rsplit(" ", 1)[0].rstrip(",:") + " …"


def render(tasks: Mapping[str, Mapping[str, object]], group: str | None, hidden: bool) -> str:
    """The grouped task list, filtered to *group* and hiding ``hide = true`` unless *hidden*."""
    blocks: list[str] = []
    for name in GROUPS:
        if group is not None and name != group:
            continue
        rows: list[tuple[str, str]] = []
        for task_name in sorted(tasks):
            description = tasks[task_name].get("description")
            if not isinstance(description, str):
                continue
            tag = group_of(description)
            if tag is None or tag[0] != name:
                continue
            if tasks[task_name].get("hide") is True and not hidden:
                continue
            rows.append((task_name, first_clause(tag[1])))
        if not rows:
            continue
        width = max(len(task_name) for task_name, _ in rows) + 2
        lines = [f"{name}: {GROUP_TITLES[name]}"]
        lines.extend(f"  {task_name.ljust(width)}{clause}" for task_name, clause in rows)
        blocks.append("\n".join(lines))
    return "\n\n".join(blocks)


def main(
    argv: list[str] | None = None, tasks: Mapping[str, Mapping[str, object]] | None = None
) -> int:
    """Print the grouped tasks, or report each task whose description has no valid tag."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--group", choices=GROUPS)
    parser.add_argument("--hidden", action="store_true")
    args = parser.parse_args(argv)

    if tasks is None:
        tasks = mise_tasks.load()
    untagged = 0
    for name in sorted(tasks):
        description = tasks[name].get("description")
        tag = group_of(description) if isinstance(description, str) else None
        if tag is None or tag[0] not in GROUPS:
            print(f"untagged task: {name}", file=sys.stderr)
            untagged += 1
    if untagged:
        return 1
    print(render(tasks, args.group, args.hidden))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
