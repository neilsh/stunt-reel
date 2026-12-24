"""Which stock shape ids the open-model data draws as a model, as a box, or not at all.

Mirrors ``prop_sheet.mapped_cells`` without its PIL dependency, so the gap ranking (#2252) and
any stdlib caller can use it. A prop id maps to ``model`` when its row draws a ``generator`` or
a ``plane``, or an id row of a pack table under ``packs/`` (or of ``prop_assets.toml`` in older
layouts) or a class row for its class names it (a generator row keeps its generator, and a
``dress`` row is not a mapping). Any other prop row draws a wireframe of its box, ``box``. Ids listed in ``skip.toml``
map to ``skip``; an id absent from the map draws nothing from the open data (a wireframe in the
game).
"""

from __future__ import annotations

import tomllib
from typing import Any
lazy from pathlib import Path

from stunt_reel import open_props
from stunt_reel.open_packs import pack_files, pack_names

MODEL = "model"
BOX = "box"
SKIP = "skip"


def _table(path: Path, key: str) -> list[Any]:
    """The list under ``key`` in the TOML file ``path``, or ``[]`` when the file is missing."""
    if not path.exists():
        return []
    value = tomllib.loads(path.read_text(encoding="utf-8")).get(key, [])
    if not isinstance(value, list):
        raise TypeError(f"{path}: {key} must be a list")
    return value


def coverage_from(
    prop_rows: list[dict[str, Any]],
    asset_rows: list[dict[str, Any]],
    skip_ids: list[int],
) -> dict[int, str]:
    """The status of every prop id in ``prop_rows``, plus each ``skip_ids`` id.

    ``prop_rows`` are ``[[prop]]`` tables, ``asset_rows`` ``[[asset]]`` tables (an ``id``, an
    ``ids`` list or a ``class``), as the open-model files hold them; a ``dress`` row maps
    nothing.
    """
    id_mapped: set[int] = set()
    class_mapped: set[str] = set()
    for row in asset_rows:
        if row.get("dress") is True:
            continue
        if "id" in row:
            id_mapped.add(int(row["id"]))
        id_mapped.update(int(value) for value in row.get("ids", []))
        if "class" in row:
            class_mapped.add(str(row["class"]))
    status: dict[int, str] = {}
    for row in prop_rows:
        prop_id = int(row["id"])
        cls = str(row.get("class", "other"))
        if "generator" in row or "plane" in row or prop_id in id_mapped or cls in class_mapped:
            status[prop_id] = MODEL
        else:
            status[prop_id] = BOX
    for prop_id in skip_ids:
        status[prop_id] = SKIP
    return status


def read_coverage(open_dir: Path) -> dict[int, str]:
    """The coverage of the open-model data under ``open_dir``.

    Reads its ``props/`` rows, ``prop_assets.toml``, the ``packs/`` tables (their ``[[asset]]``
    and ``[[recipe]]`` rows, ADR 0069) and ``skip.toml``.
    """
    props = [row for _, row in open_props.read_rows(open_dir)]
    packs = [
        path
        for name in pack_names(open_dir / "packs")
        for path in pack_files(open_dir / "packs", name)
    ]
    assets = [
        *_table(open_dir / "prop_assets.toml", "asset"),
        *(row for path in packs for row in _table(path, "asset")),
        *({"id": row["id"]} for path in packs for row in _table(path, "recipe")),
    ]
    skip = _table(open_dir / "skip.toml", "ids")
    return coverage_from(props, assets, [int(value) for value in skip])
