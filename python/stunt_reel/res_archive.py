"""The items of a game ``.RES`` file, and the stock shape ids a game's ``RES`` tree holds.

A shape id is ``(res_index << 8) | item``, item ``n`` the ``n``-th payload of a ``.RES`` file whose
``res_index`` is below ``0x80`` (``research/makeone-exe/linking.md`` sections 1 to 3).
"""

from __future__ import annotations

import itertools
import struct
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from pathlib import Path

__all__ = ["SHAPE_INDEX_LIMIT", "res_items", "stock_shape_ids"]

#: `res_index` values below this hold shapes; `SPRITES.RES` (0x80) and the sound files above.
SHAPE_INDEX_LIMIT = 0x80


def res_items(data: bytes) -> tuple[int, tuple[bytes, ...]] | None:
    """`(res_index, items)` of a `.RES` file, item `n` at position `n - 1`; `None` if not one.

    Follows ``research/formats/res.ksy``: `RS`, `res_index`, then `u4` offsets from byte 4
    until the first data block, each item the bytes between two neighbouring offsets.
    """
    if len(data) < 8 or data[:2] != b"RS":
        return None
    (ofs_data,) = struct.unpack_from("<I", data, 4)
    if ofs_data < 8 or ofs_data % 4 or ofs_data > len(data):
        return None
    offsets = struct.unpack_from(f"<{(ofs_data - 4) // 4}I", data, 4)
    if any(b < a for a, b in itertools.pairwise(offsets)) or offsets[-1] > len(data):
        return None
    return data[2], tuple(data[a:b] for a, b in itertools.pairwise(offsets))


def stock_shape_ids(res_dir: Path) -> frozenset[int]:
    """Every shape id the `.RES` files directly in *res_dir* hold; files that do not parse add none."""
    ids: set[int] = set()
    for path in res_dir.iterdir():
        if path.suffix.upper() != ".RES" or not path.is_file():
            continue
        parsed = res_items(path.read_bytes())
        if parsed is not None and parsed[0] < SHAPE_INDEX_LIMIT:
            index, items = parsed
            ids.update((index << 8) | number for number in range(1, len(items) + 1))
    return frozenset(ids)
