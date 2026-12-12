"""The sound-chunk and XMIDI schemas read synthetic sound items and songs."""

from __future__ import annotations

import importlib
import io
import struct
from typing import Any

import pytest

from conftest import COMPILED_SCHEMAS_GROUP, CompiledSchemas

pytestmark = [pytest.mark.docs, pytest.mark.xdist_group(COMPILED_SCHEMAS_GROUP)]

_KAITAISTRUCT: Any = importlib.import_module("kaitaistruct")


def _parse(parser: Any, data: bytes) -> Any:
    root = parser(_KAITAISTRUCT.KaitaiStream(io.BytesIO(data)))
    assert root._io.pos() == len(data)
    return root


def _iff(chunk_id: bytes, body: bytes) -> bytes:
    """An IFF chunk: id, big-endian length, body, and a pad byte when the length is odd."""
    return chunk_id + struct.pack(">I", len(body)) + body + b"\0" * (len(body) % 2)


def _song(events: bytes, timbres: list[tuple[int, int]] | None) -> bytes:
    """A one-song XMIDI file: FORM XDIR (one song), then CAT XMID holding FORM XMID."""
    chunks = b""
    if timbres is not None:
        pairs = b"".join(bytes(pair) for pair in timbres)
        chunks += _iff(b"TIMB", struct.pack("<H", len(timbres)) + pairs)
    chunks += _iff(b"EVNT", events)
    xdir = _iff(b"FORM", b"XDIR" + _iff(b"INFO", struct.pack("<H", 1)))
    return xdir + _iff(b"CAT ", b"XMID" + _iff(b"FORM", b"XMID" + chunks))


# Tempo 120 BPM, a note-on lasting 120 ticks, a 60-tick interval, a note-on, the end.
_EVENTS = b"\xff\x51\x03\x07\xa1\x20\x90\x3c\x64\x78\x3c\x99\x24\x7f\x01\xff\x2f\x00"


@pytest.fixture(scope="module")
def sound_chunk(compiled_schemas: CompiledSchemas) -> Any:
    """Return the sound-chunk root type from the session's one catalog compilation."""
    return compiled_schemas.modules["sound_chunk"].SoundChunk


@pytest.fixture(scope="module")
def xmidi(compiled_schemas: CompiledSchemas) -> Any:
    """Return the XMIDI root type from the session's one catalog compilation."""
    return compiled_schemas.modules["xmidi"].Xmidi


@pytest.mark.parametrize(
    ("data", "kind"),
    [
        (b"\x00\x80\x90\x70", "raw_pcm"),
        (b"\x02\x05\xf1\x88", "delta_pcm"),
        (b"\x04", "pc_speaker"),
        (b"\x01\x00\x00", "banked"),
    ],
)
def test_the_type_byte_comes_first_and_the_data_follows(
    sound_chunk: Any, data: bytes, kind: str
) -> None:
    root = _parse(sound_chunk, data)

    assert root.kind == getattr(sound_chunk.Kind, kind)
    assert bytes(root.data) == data[1:]


def test_a_music_chunk_holds_an_xmidi_song(sound_chunk: Any, xmidi: Any) -> None:
    song = _song(_EVENTS, [(68, 0), (36, 127)])
    chunk = _parse(sound_chunk, b"\x03" + song)
    assert chunk.kind == sound_chunk.Kind.xmidi_music

    root = _parse(xmidi, bytes(chunk.data))

    assert root.dir.num_songs == 1
    (form,) = root.cat.songs
    timb, evnt = form.song.chunks
    assert timb.chunk_id == "TIMB"
    assert [(t.patch, t.bank) for t in timb.body.timbres] == [(68, 0), (36, 127)]
    assert evnt.chunk_id == "EVNT"
    assert bytes(evnt.body) == _EVENTS


def test_an_odd_length_chunk_is_padded_and_a_song_may_lack_timb(xmidi: Any) -> None:
    events = _EVENTS + b"\x00"  # 19 bytes: odd, so the chunk carries a pad byte
    root = _parse(xmidi, _song(events, None))

    (evnt,) = root.cat.songs[0].song.chunks
    assert bytes(evnt.body) == events
    assert bytes(evnt.pad) == b"\0"


def test_a_song_without_its_xdir_header_is_refused(xmidi: Any) -> None:
    song = _song(_EVENTS, [(0, 0)])
    with pytest.raises(_KAITAISTRUCT.ValidationNotEqualError):
        xmidi(_KAITAISTRUCT.KaitaiStream(io.BytesIO(b"FORM" + song[4:8] + b"XDIZ" + song[12:])))
