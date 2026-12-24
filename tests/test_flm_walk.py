"""`walk_film` stops at the end-of-film epilogue and ignores any trailing filler."""

from __future__ import annotations

from pathlib import Path

import pytest

from stunt_reel.flm_walk import FlmWalkError, SliceView, created_shape_ids, end_marker, walk_film


def _header(prev_slice_len: int, tick_duration: int) -> bytes:
    """A 3-byte slice header: the back-pointer and the 50 Hz duration."""
    return prev_slice_len.to_bytes(2, "little") + bytes([tick_duration])


# One real slice: header at 0x0004, a no-payload opcode, its 0xFF terminator at 0x0008.
SLICE = _header(0, 10) + b"\x98\xff"


def test_filler_after_the_epilogue_is_not_walked() -> None:
    epilogue = _header(len(SLICE), 0xFF)
    # The filler's first 0xFF would close a spurious slice at the epilogue header;
    # the two bytes after it are not even a full header.
    data = b"FILM" + SLICE + epilogue + b"\xff\x9a\xff"

    assert walk_film(data) == [SliceView(0, 4, 9, 0, 0, 0)]


def test_a_plausible_slice_in_the_filler_is_ignored() -> None:
    epilogue = _header(len(SLICE), 0xFF)
    # A well-formed slice header, duration and terminator: only the epilogue stops the walk.
    filler = _header(len(SLICE), 10) + b"\x98\xff"

    assert walk_film(b"FILM" + SLICE + epilogue + filler) == [SliceView(0, 4, 9, 0, 0, 0)]


def test_a_mismatched_epilogue_back_pointer_raises() -> None:
    # The epilogue's back-pointer is checked like any slice's, even though its
    # duration marks the end of the stream.
    data = b"FILM" + SLICE + _header(99, 0xFF)

    with pytest.raises(FlmWalkError, match="prev_slice_len 99 != 5"):
        walk_film(data)


def test_a_header_only_trailer_still_ends_the_stream() -> None:
    # MAMMOTH.FLM and MAMMOTH2.FLM end their trailer with 0x00 rather than 0xFF.
    data = b"FILM" + SLICE + _header(len(SLICE), 0)

    assert walk_film(data) == [SliceView(0, 4, 9, 0, 0, 0)]


def test_the_encoder_fixture_walks() -> None:
    """`synthetic_epilogue_filler.flm` is stunt-core's `FlmDocument` output (`flm_codec_test.rs`)."""
    data = (Path(__file__).parent / "fixtures" / "synthetic_epilogue_filler.flm").read_bytes()
    views = walk_film(data)
    assert [v.end - v.start for v in views] == [36, 46, 46]
    # Slot 1 stops moving at slice 2's create, after slice 2's masks were taken.
    assert [v.moves for v in views] == [0, 0b11, 0b11]
    assert data[views[-1].end + 2] == 0xFF
    assert data[views[-1].end + 3 :] == b"\x1a" * 5


def test_created_shape_ids_reads_each_drawn_create() -> None:
    # Slot 0 created drawn (EXISTS | DRAW | MOVES | ROTATES): flags, then the shape id only.
    create = b"\x00\x1b" + (0x7E2D).to_bytes(2, "little")
    # Slot 1 created undrawn: no shape id.
    undrawn = b"\x01\x19"
    first = _header(0, 10) + create + undrawn + b"\xff"
    data = b"FILM" + first + _header(len(first), 0xFF)

    assert created_shape_ids(data) == {0x7E2D}


def test_end_marker_is_the_duration_byte_after_the_last_slice() -> None:
    assert end_marker(b"FILM" + SLICE + _header(len(SLICE), 0xFF) + b"\x1a") == 0xFF
    # MAMMOTH.FLM and MAMMOTH2.FLM.
    assert end_marker(b"FILM" + SLICE + _header(len(SLICE), 0)) == 0


def test_a_film_that_stops_after_a_slice_has_no_end_marker() -> None:
    assert end_marker(b"FILM" + SLICE) is None
