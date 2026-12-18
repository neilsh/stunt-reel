"""Split ``data/open/packs/stunt-gen.toml`` into one ``<recipe>.toml`` per recipe.

A branch still carrying the old one-file pack merges its rows into the
folder pack with this script (plan #2782): unchanged rows are skipped, a
row that differs from the folder's is refused and nothing is written.
"""

from __future__ import annotations

import argparse
import sys
import tomllib
from collections import Counter
from dataclasses import dataclass, field
from pathlib import Path
from typing import Any

from stunt_reel.dataroot import REPO_ROOT

#: A folder pack's header file, beside its ``<recipe>.toml`` row files.
PACK_HEADER = "pack.toml"


class RefusalError(Exception):
    """A reason to write nothing and exit 1."""


@dataclass
class Row:
    """One ``[[recipe]]`` row: its verbatim text and parsed value."""

    text: str
    value: dict[str, Any]

    @property
    def id(self) -> int:
        """The row's prop id."""
        return int(self.value["id"])

    @property
    def recipe(self) -> str:
        """The row's recipe name."""
        return str(self.value["recipe"])


@dataclass
class Shard:
    """One ``<recipe>.toml``: header comment blocks and rows by id."""

    header_blocks: list[str] = field(default_factory=list)
    rows: dict[int, Row] = field(default_factory=dict)
    file_text: str = ""
    added: int = 0
    dirty: bool = False


def _parse_row(text: str, path: Path, first_line: int) -> Row:
    try:
        value = tomllib.loads(text)["recipe"][0]
        row = Row(text=text, value=value)
        _ = row.id, row.recipe
    except (KeyError, IndexError, TypeError, ValueError, tomllib.TOMLDecodeError) as e:
        raise RefusalError(f"{path}:{first_line}: not a [[recipe]] row: {e}") from e
    return row


def parse_items(lines: list[str], path: Path, start: int = 0) -> list[str | Row]:
    """Parse *lines* from *start* into comment blocks (str) and rows, in order."""
    items: list[str | Row] = []
    i = start
    while i < len(lines):
        line = lines[i]
        if not line.strip():
            i += 1
        elif line.startswith("#"):
            block = []
            while i < len(lines) and lines[i].startswith("#"):
                block.append(lines[i])
                i += 1
            items.append("\n".join(block))
        elif line.startswith("[[recipe]]"):
            first = i
            row_lines = [line]
            i += 1
            while (
                i < len(lines)
                and lines[i].strip()
                and not lines[i].startswith("#")
                and not lines[i].startswith("[")
            ):
                row_lines.append(lines[i])
                i += 1
            items.append(_parse_row("\n".join(row_lines), path, first + 1))
        else:
            raise RefusalError(f"{path}:{i + 1}: unexpected line {line!r}")
    return items


def parse_old(path: Path) -> tuple[list[str], list[str | Row]]:
    """Split the old pack into its header lines and its items."""
    lines = path.read_text(encoding="utf-8").split("\n")
    # The file's last newline leaves a final "" element; walking handles it.
    header_end = next((i for i, line in enumerate(lines) if line.strip() == "[pack]"), None)
    if header_end is None:
        raise RefusalError(f"{path}: no [pack] line")
    end = header_end + 1
    while end < len(lines) and lines[end].strip():
        end += 1
    return lines[:end], parse_items(lines, path, end)


def assign_blocks(items: list[str | Row], path: Path) -> list[tuple[str, str]]:
    """Pair each comment block with the recipe it belongs to (see module doc)."""
    assigned: list[tuple[str, str]] = []
    for pos, payload in enumerate(items):
        if not isinstance(payload, str):
            continue
        below: Counter[str] = Counter()
        for below_item in items[pos + 1 :]:
            if isinstance(below_item, str):
                break
            below[below_item.recipe] += 1
        if below:
            best = max(below.values())
            recipe = min(name for name, count in below.items() if count == best)
        else:
            above = [p.recipe for p in items[:pos] if isinstance(p, Row)]
            if not above:
                raise RefusalError(f"{path}: a comment block with no row before or after it")
            recipe = above[-1]
        assigned.append((payload, recipe))
    return assigned


def check_unique(rows: list[Row]) -> None:
    """Refuse an id two of *rows* name."""
    seen: set[int] = set()
    for row in rows:
        if row.id in seen:
            raise RefusalError(f"0x{row.id:04X} twice in stunt-gen.toml")
        seen.add(row.id)


def main(argv: list[str] | None = None) -> int:
    """Run the sharding or merging; 0 on success, 1 on a refusal."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--root", type=Path, default=REPO_ROOT)
    args = parser.parse_args(argv)
    root: Path = args.root
    old = root / "data" / "open" / "packs" / "stunt-gen.toml"
    pack_dir = root / "data" / "open" / "packs" / "stunt-gen"
    header_path = pack_dir / PACK_HEADER
    if not old.is_file():
        print("shard_stunt_gen: no data/open/packs/stunt-gen.toml; nothing to do")
        return 0
    try:
        header_lines, items = parse_old(old)
        old_rows = [p for p in items if isinstance(p, Row)]
        check_unique(old_rows)
        blocks = assign_blocks(items, old)

        shards: dict[str, Shard] = {}
        home: dict[int, str] = {}
        merging = header_path.is_file()
        if merging:
            print("kept pack.toml; the branch's header is not merged")
            for path in sorted(pack_dir.glob("*.toml")):
                if path.name == PACK_HEADER:
                    continue
                shard = Shard(file_text=path.read_text(encoding="utf-8"))
                for payload in parse_items(shard.file_text.split("\n"), path):
                    if isinstance(payload, str):
                        shard.header_blocks.append(payload)
                    else:
                        shard.rows[payload.id] = payload
                        home[payload.id] = path.stem
                shards[path.stem] = shard
        missing = len(set(home) - {row.id for row in old_rows}) if merging else 0

        conflicts: list[tuple[int, str]] = []
        for row in old_rows:
            where = home.get(row.id)
            if where is None:
                shard = shards.setdefault(row.recipe, Shard())
                shard.rows[row.id] = row
                shard.added += 1
                shard.dirty = True
                home[row.id] = row.recipe
            elif shards[where].rows[row.id].value != row.value:
                conflicts.append((row.id, where))
        if conflicts:
            for prop_id, where in conflicts:
                print(
                    f"0x{prop_id:04X}: the branch's row differs from "
                    f"{where}.toml's; merge it by hand",
                    file=sys.stderr,
                )
            return 1

        for text, recipe in blocks:
            shard = shards.setdefault(recipe, Shard())
            if text not in shard.file_text and text not in shard.header_blocks:
                shard.header_blocks.append(text)
                shard.dirty = True

        pack_dir.mkdir(parents=True, exist_ok=True)
        if not merging:
            header_path.write_text("\n".join(header_lines) + "\n", encoding="utf-8", newline="\n")
        for recipe in sorted(shards):
            shard = shards[recipe]
            if not shard.dirty:
                continue
            texts = [shard.rows[prop_id].text for prop_id in sorted(shard.rows)]
            body = "\n\n".join([*shard.header_blocks, *texts]) + "\n"
            (pack_dir / f"{recipe}.toml").write_text(body, encoding="utf-8", newline="\n")
            print(f"{recipe}.toml: {len(texts)} rows (+{shard.added})")
        if missing:
            print(
                f"{missing} rows in the folder are not in the branch's file; "
                "delete any your branch retired by hand"
            )
        old.unlink()
    except RefusalError as e:
        print(f"shard_stunt_gen: {e}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
