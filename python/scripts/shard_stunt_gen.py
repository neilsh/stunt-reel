"""Move the stunt-gen pack's rows into one file per recipe (#2782).

Usage::

    mise exec -- uv run python/scripts/shard_stunt_gen.py

Reads ``data/open/packs/stunt-gen.toml`` when it exists and merges its ``[[recipe]]`` rows into
``data/open/packs/stunt-gen/<recipe>.toml``, each file ascending by id, then deletes the old file.
The old file's header comment and ``[pack]`` table go to ``stunt-gen/pack.toml`` when that does
not exist yet.
A comment block directly above a row moves with the row; one set off by blank lines between rows
is a section note and goes to the head of the next row's shard.
A branch that still carries the old file runs this once after merging ``main`` (keep the branch's
``stunt-gen.toml`` when the merge stops on its deletion): a row already in a shard with the same
values is skipped, and one with other values is refused.
"""

from __future__ import annotations

import re
import sys
import tomllib
from dataclasses import dataclass
lazy from pathlib import Path

from stunt_reel.dataroot import REPO_ROOT

PACKS = REPO_ROOT / "data/open/packs"
OLD = PACKS / "stunt-gen.toml"
SHARDS = PACKS / "stunt-gen"
HEADER = "pack.toml"
ROW = "[[recipe]]"


@dataclass
class Row:
    """One ``[[recipe]]`` row's text, the comment lines directly above it included, its id and
    recipe, and the standalone comment block (a section note) that came before it, if any."""

    text: str
    id: int
    recipe: str
    note: str = ""


def _split(text: str) -> tuple[str, list[tuple[str, str]]]:
    """The text before the first row, and each row's ``(note, text)``.

    A comment block directly above a row (no blank line between) is part of the row; a comment
    block set off by blank lines between two rows is the later row's note.
    """
    lines = text.splitlines()
    starts = [i for i, line in enumerate(lines) if line.strip() == ROW]
    if not starts:
        return (text.rstrip() + "\n") if text.strip() else "", []
    cuts = []
    for start in starts:
        cut = start
        while cut > 0 and lines[cut - 1].startswith("#"):
            cut -= 1
        cuts.append(cut)
    head = "\n".join(lines[: cuts[0]]).rstrip()
    rows = []
    note = ""
    for n, cut in enumerate(cuts):
        end = cuts[n + 1] if n + 1 < len(cuts) else len(lines)
        block = lines[cut:end]
        # Trailing comment lines after a blank line are the next row's section note.
        tail = len(block)
        while tail > 0 and not block[tail - 1].strip():
            tail -= 1
        top = tail
        while top > 0 and block[top - 1].startswith("#"):
            top -= 1
        next_note = ""
        if top < tail and top > 0 and not block[top - 1].strip():
            next_note = "\n".join(block[top:tail])
            block = block[:top]
        rows.append((note, "\n".join(block).strip("\n")))
        note = next_note
    if note:
        raise SystemExit("a comment block after the last row has no row to go with")
    return (head + "\n") if head else "", rows


def _row(note: str, text: str, where: Path) -> Row:
    table = tomllib.loads(text)
    (row,) = table["recipe"]
    recipe = row["recipe"]
    if not re.fullmatch(r"[a-z0-9_-]+", recipe):
        raise SystemExit(f"{where}: recipe {recipe!r} is not a file name")
    return Row(text=text, id=row["id"], recipe=recipe, note=note)


def _read_shard(path: Path) -> tuple[str, list[Row]]:
    head, blocks = _split(path.read_text(encoding="utf-8"))
    return head, [_row(note, text, path) for note, text in blocks]


def _write_shard(path: Path, head: str, rows: list[Row]) -> None:
    body = "\n\n".join(row.text for row in sorted(rows, key=lambda r: r.id))
    path.write_text(f"{head}\n{body}\n" if head else f"{body}\n", encoding="utf-8")


def main() -> int:
    """Shard ``stunt-gen.toml``; 0 when there is nothing to do or the rows moved."""
    if not OLD.exists():
        print(f"{OLD.relative_to(REPO_ROOT)} is gone; nothing to shard")
        return 0
    head, blocks = _split(OLD.read_text(encoding="utf-8"))
    rows = [_row(note, text, OLD) for note, text in blocks]
    SHARDS.mkdir(exist_ok=True)
    header = SHARDS / HEADER
    if not header.exists():
        header.write_text(head, encoding="utf-8")
    shards: dict[str, tuple[str, list[Row]]] = {}
    for path in sorted(SHARDS.glob("*.toml")):
        if path.name != HEADER:
            shards[path.stem] = _read_shard(path)
    seen = {row.id: row for _, held in shards.values() for row in held}
    moved = 0
    for row in rows:
        if row.id in seen:
            if tomllib.loads(seen[row.id].text) == tomllib.loads(row.text):
                continue
            raise SystemExit(
                f"id {row.id:#06X} is already in stunt-gen/{seen[row.id].recipe}.toml with other values"
            )
        seen[row.id] = row
        moved += 1
        shard_head, held = shards.setdefault(row.recipe, ("", []))
        if row.note and row.note not in shard_head:
            shard_head = f"{shard_head}\n{row.note}\n" if shard_head else f"{row.note}\n"
            shards[row.recipe] = (shard_head, held)
        held.append(row)
    for name, (shard_head, held) in sorted(shards.items()):
        _write_shard(SHARDS / f"{name}.toml", shard_head, held)
    OLD.unlink()
    print(
        f"moved {moved} new rows of {len(rows)} into {len(shards)} shards under {SHARDS.relative_to(REPO_ROOT)}"
    )
    return 0


if __name__ == "__main__":
    sys.exit(main())
