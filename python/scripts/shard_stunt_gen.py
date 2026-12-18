"""Move the stunt-gen pack's rows into one file per recipe (#2782).

Usage::

    mise exec -- uv run python/scripts/shard_stunt_gen.py [--base REF]

Reads ``data/open/packs/stunt-gen.toml`` and writes its ``[[recipe]]`` rows into
``data/open/packs/stunt-gen/<recipe>.toml``, each file ascending by id, then deletes the old file.
The old file's header comment and ``[pack]`` table go to ``stunt-gen/pack.toml`` when that does
not exist yet.
A comment block directly above a row moves with the row; one set off by blank lines between rows
is a section note and goes to the head of the next row's shard.

A branch that still carries the old file runs this once while merging ``main``, before committing
the merge: git may fold the old file's rows into a shard by rename detection, so first take
``main``'s shards and the branch's old file (``git checkout MERGE_HEAD -- data/open/packs/stunt-gen/``
and ``git checkout HEAD -- data/open/packs/stunt-gen.toml``).
The script then applies only the branch's own changes, compared with the old file at the fork
point (``--base``, by default the merge-base of ``HEAD`` and ``origin/main``): a row the branch
added or edited goes to its shard, a row it deleted leaves its shard, and a row it left untouched
stays as ``main`` has it.
A row both sides changed, or one the branch edited and ``main`` deleted, is refused.
"""

from __future__ import annotations

import argparse
import re
import subprocess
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


def _values(row: Row) -> dict[str, object]:
    return tomllib.loads(row.text)


def _git(*args: str) -> subprocess.CompletedProcess[str]:
    return subprocess.run(  # noqa: S603 - fixed git arguments
        ["git", *args],  # noqa: S607 - git from PATH
        cwd=REPO_ROOT,
        capture_output=True,
        text=True,
        check=False,
    )


def _base_rows(base: str) -> dict[int, Row] | None:
    """The old file's rows at git ref *base*, by id; ``None`` when it has no such file."""
    shown = _git("show", f"{base}:{OLD.relative_to(REPO_ROOT).as_posix()}")
    if shown.returncode != 0:
        return None
    return {row.id: row for row in (_row(n, t, OLD) for n, t in _split(shown.stdout)[1])}


def _merge_base() -> str | None:
    found = _git("merge-base", "HEAD", "origin/main")
    return found.stdout.strip() or None


def main() -> int:
    """Shard ``stunt-gen.toml``; 0 when there is nothing to do or the rows moved."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--base",
        help="the git ref the branch forked from (default: merge-base of HEAD and origin/main)",
    )
    args = parser.parse_args()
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
    base_ref = args.base or _merge_base()
    base = _base_rows(base_ref) if base_ref and seen else None
    if seen and base is None:
        raise SystemExit(
            "the shards exist but the fork point's stunt-gen.toml is unknown; pass --base"
        )
    base = base or {}
    added = changed = removed = 0

    def drop(row_id: int) -> None:
        for _, held in shards.values():
            held[:] = [r for r in held if r.id != row_id]
        del seen[row_id]

    for row in rows:
        old = base.get(row.id)
        if old is not None and _values(old) == _values(row):
            continue  # untouched on the branch: main's shard row stands, edited or deleted
        mine = seen.get(row.id)
        if mine is not None and _values(mine) != _values(row):
            if old is None or _values(mine) != _values(old):
                raise SystemExit(
                    f"id {row.id:#06X}: the branch and stunt-gen/{mine.recipe}.toml both changed it"
                )
            drop(row.id)
            changed += 1
        elif mine is not None:
            continue
        elif old is not None:
            raise SystemExit(f"id {row.id:#06X}: the branch edited it and main deleted it")
        else:
            added += 1
        seen[row.id] = row
        shard_head, held = shards.setdefault(row.recipe, ("", []))
        if row.note and row.note not in shard_head:
            shard_head = f"{shard_head}\n{row.note}\n" if shard_head else f"{row.note}\n"
            shards[row.recipe] = (shard_head, held)
        held.append(row)
    kept = {row.id for row in rows}
    for row_id, old in base.items():
        mine = seen.get(row_id)
        if row_id not in kept and mine is not None:
            if _values(mine) != _values(old):
                raise SystemExit(
                    f"id {row_id:#06X}: the branch deleted it and stunt-gen/{mine.recipe}.toml changed it"
                )
            drop(row_id)
            removed += 1
    for name, (shard_head, held) in sorted(shards.items()):
        if held or shard_head:
            _write_shard(SHARDS / f"{name}.toml", shard_head, held)
        else:
            (SHARDS / f"{name}.toml").unlink(missing_ok=True)
    OLD.unlink()
    where = SHARDS.relative_to(REPO_ROOT)
    print(f"{added} added, {changed} changed, {removed} removed under {where}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
