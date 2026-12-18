"""The ``data/open/packs/`` tables: a pack is a file or a folder, never both."""

from __future__ import annotations

import tomllib
from typing import Any
lazy from pathlib import Path

#: The array-of-tables keys concatenated over a directory pack's files, in file order.
_ARRAY_TABLES = ("asset", "recipe", "composite")


def pack_files(packs_dir: Path, name: str) -> list[Path]:
    """*name*'s files under *packs_dir*: ``pack.toml`` first, then the rest sorted by name,
    for a directory pack; the one ``<name>.toml`` for a file pack; ``[]`` when neither exists.

    Raises ``ValueError`` naming both paths when both forms exist.
    """
    file_pack = packs_dir / f"{name}.toml"
    pack_toml = packs_dir / name / "pack.toml"
    folder = packs_dir / name
    if file_pack.is_file() and any(folder.glob("*.toml")):
        raise ValueError(f"pack {name!r} exists as both {file_pack} and {folder}/")
    if pack_toml.is_file():
        others = sorted(
            (p for p in (packs_dir / name).glob("*.toml") if p.name != "pack.toml"),
            key=lambda p: p.name,
        )
        return [pack_toml, *others]
    if file_pack.is_file():
        return [file_pack]
    return []


def pack_names(packs_dir: Path) -> list[str]:
    """The sorted pack names under *packs_dir*: file-pack stems and directory packs holding
    a ``pack.toml``."""
    names = {p.stem for p in packs_dir.glob("*.toml")}
    names.update(p.parent.name for p in packs_dir.glob("*/pack.toml"))
    return sorted(names)


def read_pack(packs_dir: Path, name: str) -> dict[str, Any]:
    """*name*'s merged table: top-level tables from its first file, and the ``asset``,
    ``recipe`` and ``composite`` arrays concatenated in file order."""
    merged: dict[str, Any] = {}
    for number, path in enumerate(pack_files(packs_dir, name)):
        table = tomllib.loads(path.read_text(encoding="utf-8"))
        for key, value in table.items():
            if key in _ARRAY_TABLES:
                rows = merged.setdefault(key, [])
                if isinstance(value, list):
                    rows.extend(value)
            elif number == 0:
                merged[key] = value
    return merged
