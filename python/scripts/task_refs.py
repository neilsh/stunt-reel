"""Find each ``mise run`` of an old or unknown task name, and rewrite the old ones.

An old name is a task's ``alias`` or a hidden wrapper in ``mise-tasks/old-names.toml``. Both
still run, so only this check tells a live file that names one. ``work/`` and ``docs/adr/``
are dated records and are skipped, as are the mentions ``ALLOWED`` lists.
It reads the command on one line, wrapped onto the next, or as a list of arguments; one built
any other way is not seen.

Usage: ``mise run tasks:refs -- (--check | --write)``. ``--check`` exits 1 naming each
mention. ``--write`` rewrites the old names, a wrapper's as its task and subcommand, and
exits 1 only for a name that is no task. Both also list each old name that stands alone in
backticks or quotes, for review: it may mean a CI job, a file or a saved value, so it is
never rewritten and never fails.
"""

from __future__ import annotations

import argparse
import re
import subprocess
from typing import TYPE_CHECKING
lazy from pathlib import Path

from stunt_reel import mise_tasks
from stunt_reel.dataroot import REPO_ROOT

if TYPE_CHECKING:
    from collections.abc import Iterator, Mapping

#: Trees of dated records, whose mentions stay as written.
SKIPPED: tuple[str, ...] = ("work/", "docs/adr/")

#: Mentions that are not a live use of a task: the path and the names it may hold.
ALLOWED: Mapping[str, frozenset[str]] = {
    # A task since deleted, in a sentence about when it ran (ADR 0044).
    "docs/quality-gate.md": frozenset({"regate"}),
    # Dated runs name the command they ran.
    "research/makeone-exe/driving.md": frozenset({"make-all"}),
    "research/makeone-exe/superset.md": frozenset({"pad-all"}),
    # The retired DOSBox-X harness's own tasks.
    "research/playone-exe/dosbox-x-legacy.md": frozenset({"mcp", "ensure-dosbox"}),
}

#: Between two words of a command: spaces, a shell ``\``, or a wrap with its comment marker.
_SEP = r"(?:[ \t]+(?:\\\n[ \t]*)?|[ \t]*\n[ \t]*(?:(?:#:?|///?!?|>)[ \t]*)?)"
_OPTION = r"(?:-q|--quiet|--raw|--silent)"
_NAME = r"(?P<name>[A-Za-z](?:[\w:-]*\w)?)"
_MENTION = re.compile(
    rf"(?P<lead>mise{_SEP}run(?:{_SEP}{_OPTION})*{_SEP}){_NAME}(?P<dashes> +--(?![\w-]))?"
)
#: The same command as a list of arguments.
_LISTED = re.compile(
    rf"""(?P<lead>["']mise["'],\s*["']run["'],(?:\s*["']{_OPTION}["'],)*\s*["']){_NAME}(?=["'])"""
)


def old_names(tasks: Mapping[str, Mapping[str, object]]) -> dict[str, tuple[str, str]]:
    """Each old name, with the task that replaces it and the arguments it stood for."""
    old = {alias: (name, "") for name, task in tasks.items() for alias in _aliases(task)}
    current = {
        str(task["run"]): name
        for name, task in tasks.items()
        if task.get("tags") != ["old-names"] and isinstance(task.get("run"), str)
    }
    for name, task in tasks.items():
        if task.get("tags") != ["old-names"]:
            continue
        run = str(task["run"])
        base = max((r for r in current if run.startswith(f"{r} ")), key=len, default=None)
        if base is None:
            msg = f"{name}: no task runs the command this wrapper adds to"
            raise ValueError(msg)
        old[name] = (current[base], run.removeprefix(f"{base} "))
    return old


def _aliases(task: Mapping[str, object]) -> list[str]:
    aliases = task.get("aliases")
    return [str(alias) for alias in aliases] if isinstance(aliases, list) else []


def rewrite(
    text: str, old: Mapping[str, tuple[str, str]], keep: frozenset[str] = frozenset()
) -> str:
    """*text* with each mention of an old name, except *keep*'s, naming its task instead."""

    def replace(match: re.Match[str]) -> str:
        if match["name"] not in old or match["name"] in keep:
            return match[0]
        task, arguments = old[match["name"]]
        if match.re is _LISTED:
            # A list holds one argument per item, so a wrapper's arguments are left to a person.
            return match[0] if arguments else f"{match['lead']}{task}"
        tail = f" -- {arguments}" if arguments else match["dashes"] or ""
        return f"{match['lead']}{task}{tail}"

    return _LISTED.sub(replace, _MENTION.sub(replace, text))


def mentions(text: str) -> Iterator[tuple[int, str]]:
    """Each line number and task name *text* passes to ``mise run``."""
    matches = [*_MENTION.finditer(text), *_LISTED.finditer(text)]
    for match in sorted(matches, key=re.Match.start):
        yield text.count("\n", 0, match.start()) + 1, match["name"]


def bare_mentions(text: str, old: Mapping[str, tuple[str, str]]) -> Iterator[tuple[int, str]]:
    """Each line number and old name *text* holds alone in backticks or quotes."""
    if not old:
        return
    pattern = re.compile(rf"""([`'"])({"|".join(map(re.escape, sorted(old)))})\1""")
    for number, line in enumerate(text.splitlines(), 1):
        for match in pattern.finditer(line):
            yield number, match[2]


def live_files(root: Path) -> Iterator[tuple[str, str]]:
    """Each tracked or unignored text file outside ``SKIPPED``: its path and text."""
    listed = subprocess.run(
        ["git", "ls-files", "-z", "--cached", "--others", "--exclude-standard"],  # noqa: S607
        cwd=root,
        check=True,
        capture_output=True,
        encoding="utf-8",
    )
    for path in sorted(filter(None, listed.stdout.split("\0"))):
        file = root / path
        if path.startswith(SKIPPED) or not file.is_file():
            continue
        try:
            yield path, file.read_bytes().decode("utf-8")
        except UnicodeDecodeError:
            continue


def main(
    argv: list[str] | None = None,
    root: Path = REPO_ROOT,
    tasks: Mapping[str, Mapping[str, object]] | None = None,
) -> int:
    """Check or rewrite the mentions under *root*; 1 when one is left."""
    parser = argparse.ArgumentParser(
        description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter
    )
    mode = parser.add_mutually_exclusive_group(required=True)
    mode.add_argument("--check", action="store_true", help="name each old or unknown mention")
    mode.add_argument("--write", action="store_true", help="rewrite the old names")
    args = parser.parse_args(argv)

    if tasks is None:
        tasks = mise_tasks.load(root)
    old = old_names(tasks)
    found = 0
    review: list[str] = []
    for path, original in live_files(root):
        text = original
        if args.write:
            text = rewrite(original, old, ALLOWED.get(path, frozenset()))
        if text != original:
            (root / path).write_bytes(text.encode("utf-8"))
            print(f"rewrote {path}")
        for number, name in mentions(text):
            if name in ALLOWED.get(path, ()) or (name in tasks and name not in old):
                continue
            now = f"now `{_invocation(*old[name])}`" if name in old else "no such task"
            print(f"{path}:{number}: mise run {name}: {now}")
            found += 1
        review.extend(f"  {path}:{number}: {name}" for number, name in bare_mentions(text, old))
    if review:
        print("Old names standing alone, to review by hand:", *review, sep="\n")
    return 1 if found else 0


def _invocation(task: str, arguments: str) -> str:
    return f"mise run {task} -- {arguments}" if arguments else f"mise run {task}"


if __name__ == "__main__":
    raise SystemExit(main())
