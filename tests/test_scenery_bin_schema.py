"""The `SCENERY.BIN` schema reads 64-byte blocks as `SD.EXE`'s object and link records."""

from __future__ import annotations

import importlib
import struct
from pathlib import Path
from typing import Any

import pytest

from conftest import COMPILED_SCHEMAS_GROUP, CompiledSchemas

pytestmark = [pytest.mark.docs, pytest.mark.xdist_group(COMPILED_SCHEMAS_GROUP)]

FIXTURE = Path(__file__).resolve().parent / "fixtures/synthetic_scenery.bin"
_KAITAISTRUCT: Any = importlib.import_module("kaitaistruct")


def _object(
    block: int, first_link: int, split: int = 0, name: bytes = b"", flags: int = 0
) -> bytes:
    record = struct.pack(
        "<BBHBBH3HHHHB8s", 0xFF, flags, block, 0, 0, first_link, 0, 0, 0, split, 0, 0, 0, bytes(8)
    )
    record += name.ljust(9, b"\0") + struct.pack("<3hHH", 0, 0, 0, 0, 0xFFFF)
    assert len(record) == 0x30
    return record.ljust(64, b"\0")


def _link(block: int, child: int, nxt: int, offset: tuple[int, int, int], owner: int) -> bytes:
    record = struct.pack("<BBHBBHH3hHHH", 0xFF, 0, block, 0, 0, child, nxt, *offset, 0, 0, owner)
    assert len(record) == 0x16
    return record.ljust(64, b"\0")


def _fixture() -> bytes:
    """Return the bytes `tests/fixtures/README.md` section 29 describes."""
    return (
        b"\xff".ljust(64, b"\0")
        + _object(1, first_link=2)
        + _link(2, child=3, nxt=4, offset=(100, 0, -50), owner=1)
        + _object(3, first_link=0, split=400, name=b"box", flags=1)
        + _link(4, child=3, nxt=0, offset=(-20, 8, 30), owner=1)
        + bytes(64)
    )


@pytest.fixture(scope="module")
def store(compiled_schemas: CompiledSchemas) -> Any:
    """Parse the committed fixture with the session's compiled schema."""
    data = FIXTURE.read_bytes()
    parser = compiled_schemas.modules["scenery_store"].SceneryStore
    root = parser(_KAITAISTRUCT.KaitaiStream(_KAITAISTRUCT.BytesIO(data)))
    assert root._io.pos() == len(data)
    return root


def test_fixture_matches_its_description() -> None:
    assert FIXTURE.read_bytes() == _fixture()


def test_blocks_follow_the_header_and_end_with_a_free_block(store: Any) -> None:
    assert store.header[0] == 0xFF
    assert [int(block.in_use) for block in store.blocks] == [0xFF, 0xFF, 0xFF, 0xFF, 0]


def test_the_graph_walks_from_the_root(store: Any) -> None:
    def block(number: int) -> Any:
        return store.blocks[number - 1]

    root = block(1).as_object
    assert root.cache.block_number == 1
    assert root.name == ""
    assert root.shape_header_cache == 0xFFFF

    placements = []
    link_number = root.first_link
    while link_number:
        link = block(link_number).as_link
        assert link.owner == 1
        child = block(link.child).as_object
        placements.append((child.name, child.split_distance, (link.x, link.y, link.z)))
        link_number = link.next

    assert placements == [("box", 400, (100, 0, -50)), ("box", 400, (-20, 8, 30))]
    assert block(3).as_object.cache.flags == 1
