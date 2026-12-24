"""List the mise tasks by group. A task's group is its tag, named for its file in mise-tasks/."""

from __future__ import annotations

import argparse
import sys
from typing import TYPE_CHECKING

from stunt_reel import mise_tasks

if TYPE_CHECKING:
    from collections.abc import Mapping

#: Every group, in the order listed, with its heading.
GROUPS: dict[str, str] = {
    "gate": "Quality gate and its steps",
    "test": "Tests and coverage",
    "docs": "Documentation checks and upkeep",
    "site": "Research site and web player",
    "worktree": "Worktrees",
    "session": "Session and environment",
    "work": "Work items and pull requests",
    "parity": "Render parity",
    "perf": "Performance",
    "capture": "Capture and media",
    "exe": "Reading the game's programs",
    "film": "Films and catalogues",
    "model": "Open models and shapes",
    "old-names": "Old names, kept working",
}


def group_of(task: Mapping[str, object]) -> str | None:
    """*task*'s group, its one tag, or None without exactly one known tag."""
    match task.get("tags"):
        case [str(tag)] if tag in GROUPS:
            return tag
    return None


def render(tasks: Mapping[str, Mapping[str, object]], group: str | None, hidden: bool) -> str:
    """The grouped task list, filtered to *group* and hiding ``hide = true`` unless *hidden*."""
    blocks: list[str] = []
    for name, title in GROUPS.items():
        if group is not None and name != group:
            continue
        rows = [
            (task_name, str(tasks[task_name].get("description", "")))
            for task_name in sorted(tasks)
            if group_of(tasks[task_name]) == name
            and (hidden or tasks[task_name].get("hide") is not True)
        ]
        if not rows:
            continue
        width = max(len(task_name) for task_name, _ in rows) + 2
        lines = [f"{name}: {title}"]
        lines.extend(f"  {task_name.ljust(width)}{text}" for task_name, text in rows)
        blocks.append("\n".join(lines))
    return "\n\n".join(blocks)


def main(
    argv: list[str] | None = None, tasks: Mapping[str, Mapping[str, object]] | None = None
) -> int:
    """Print the grouped tasks, or report each task without exactly one known tag."""
    parser = argparse.ArgumentParser(
        description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter
    )
    parser.add_argument("--group", choices=GROUPS)
    parser.add_argument("--hidden", action="store_true")
    args = parser.parse_args(argv)

    if tasks is None:
        tasks = mise_tasks.load()
    untagged = [name for name in sorted(tasks) if group_of(tasks[name]) is None]
    for name in untagged:
        print(f"untagged task: {name}", file=sys.stderr)
    if untagged:
        return 1
    print(render(tasks, args.group, args.hidden))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
