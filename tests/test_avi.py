"""Stripping the audio stream from an AVI (no emulator, no corpus)."""

from __future__ import annotations

import struct
from pathlib import Path

import pytest

from pytest_helpers import build_avi
from stunt_reel import avi as avi_module
from stunt_reel.avi import AviError, video_only

VIDEO = [b"\x01\x02\x03", b"\x04\x05", b"\x06\x07\x08\x09"]
AUDIO = [b"a" * 10, b"b" * 7, b"c" * 4]


def _strip(tmp_path: Path, blob: bytes) -> tuple[int, bytes]:
    src, dst = tmp_path / "in.avi", tmp_path / "out.avi"
    src.write_bytes(blob)
    count = video_only(src, dst)
    return count, dst.read_bytes()


def _movi(avi: bytes) -> list[tuple[bytes, bytes]]:
    """``(id, payload)`` of every chunk in the ``movi`` list."""
    at = avi.index(b"movi") + 4
    (outer,) = struct.unpack_from("<I", avi, avi.index(b"movi") - 4)
    end = at + outer - 4
    found = []
    while at < end:
        ckid = avi[at : at + 4]
        (size,) = struct.unpack_from("<I", avi, at + 4)
        found.append((ckid, avi[at + 8 : at + 8 + size]))
        at += 8 + size + (size & 1)
    return found


def _idx(avi: bytes) -> list[tuple[bytes, int, int, int]]:
    at = avi.index(b"idx1")
    (size,) = struct.unpack_from("<I", avi, at + 4)
    return [struct.unpack_from("<4sIII", avi, p) for p in range(at + 8, at + 8 + size, 16)]


def _legacy_video_only(data: bytes) -> bytes:
    """The whole-file implementation the streaming version must reproduce byte for byte."""
    (riff,) = struct.unpack_from("<I", data, 4)
    riff_end = 8 + riff + (riff & 1)
    hdrl: tuple[int, int] | None = None
    movi: tuple[int, int] | None = None
    index: tuple[int, int] | None = None
    for ckid, start, size in avi_module._chunks(data, 12, riff_end, "RIFF"):
        form = data[start : start + 4]
        if ckid == b"LIST" and form == b"hdrl":
            hdrl = (start + 4, start + size)
        elif ckid == b"LIST" and form == b"movi":
            movi = (start, start + size)
        elif ckid == b"idx1":
            index = (start, start + size)
    assert hdrl is not None
    assert movi is not None
    assert index is not None
    avih = next((c for c in avi_module._chunks(data, *hdrl, "hdrl") if c[0] == b"avih"), None)
    assert avih is not None
    strl = avi_module._video_strl(data, *hdrl)
    flags = {offset: flag for _ckid, flag, offset, _size in avi_module._chunks_idx(data, *index)}
    movi_fourcc = movi[0]
    chunks = avi_module._chunks(data, movi[0] + 4, movi[1], "movi")
    first_relative = (chunks[0][1] - 8 - movi_fourcc) if chunks else 0
    base = movi_fourcc if first_relative in flags or not flags else 0
    kept: list[bytes] = []
    table: list[bytes] = []
    cursor = 4
    for ckid, start, size in chunks:
        if ckid not in avi_module._VIDEO_IDS:
            continue
        payload = data[start : start + size]
        kept.append(avi_module._chunk(ckid, payload))
        table.append(struct.pack("<4sIII", ckid, flags.get(start - 8 - base, 0), cursor, size))
        cursor += 8 + size + (size & 1)
    avih_payload = bytearray(data[avih[1] : avih[1] + avih[2]])
    struct.pack_into("<I", avih_payload, avi_module._AVIH_STREAMS, 1)
    struct.pack_into("<I", avih_payload, avi_module._AVIH_TOTAL_FRAMES, len(kept))
    hdrl_out = avi_module._list(b"hdrl", avi_module._chunk(b"avih", bytes(avih_payload)) + strl)
    movi_out = avi_module._list(b"movi", b"".join(kept))
    idx_out = avi_module._chunk(b"idx1", b"".join(table))
    body = b"AVI " + hdrl_out + movi_out + idx_out
    return b"RIFF" + struct.pack("<I", len(body)) + body


def test_video_only_writes_the_old_bytes_and_its_own_riff_size(tmp_path: Path) -> None:
    """The RIFF size is the file length minus 8, and the result is a valid input again."""
    blob = build_avi(VIDEO, AUDIO)
    src, dst, again = tmp_path / "in.avi", tmp_path / "out.avi", tmp_path / "again.avi"
    src.write_bytes(blob)

    count = video_only(src, dst)
    out = dst.read_bytes()

    assert out == _legacy_video_only(blob)
    assert struct.unpack_from("<I", out, 4)[0] == len(out) - 8
    assert video_only(dst, again) == count
    assert again.read_bytes() == out


def test_video_only_streams_through_a_part_file(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    """A long render is copied chunk by chunk into ``<dst>.part`` and swapped in at the end."""
    src, dst = tmp_path / "in.avi", tmp_path / "out.avi"
    src.write_bytes(build_avi(VIDEO, AUDIO))
    part = tmp_path / "out.avi.part"
    part.write_bytes(b"stale")
    read_bytes = Path.read_bytes

    def refuse(_self: Path) -> bytes:
        raise AssertionError("video_only read the whole file")

    monkeypatch.setattr(Path, "read_bytes", refuse)
    try:
        count = video_only(src, dst)
    finally:
        monkeypatch.setattr(Path, "read_bytes", read_bytes)

    assert count == 3
    assert not part.exists()
    assert _movi(dst.read_bytes()) == [(b"00dc", payload) for payload in VIDEO]


def test_video_only_keeps_video_chunks_in_order(tmp_path: Path) -> None:
    count, out = _strip(tmp_path, build_avi(VIDEO, AUDIO))

    assert count == 3
    assert _movi(out) == [(b"00dc", payload) for payload in VIDEO]
    assert b"01wb" not in out


def test_video_only_keeps_keyframe_flags(tmp_path: Path) -> None:
    _, out = _strip(tmp_path, build_avi(VIDEO, AUDIO))

    entries = _idx(out)
    assert [flags for _, flags, _, _ in entries] == [0x10, 0, 0]
    assert [size for _, _, _, size in entries] == [len(v) for v in VIDEO]
    # Offsets are relative to the movi fourcc: the first chunk sits right after it.
    assert entries[0][2] == 4
    assert entries[1][2] == 4 + 8 + 4  # header + 3 bytes padded to 4


def test_video_only_sets_one_stream(tmp_path: Path) -> None:
    _, out = _strip(tmp_path, build_avi(VIDEO, AUDIO))

    at = out.index(b"avih") + 8
    streams, total = (
        struct.unpack_from("<I", out, at + 24)[0],
        struct.unpack_from("<I", out, at + 16)[0],
    )
    assert streams == 1
    assert total == 3
    assert out.count(b"strl") == 1
    assert b"auds" not in out


def test_zero_length_video_chunks_are_kept(tmp_path: Path) -> None:
    count, out = _strip(tmp_path, build_avi([b"\x01", b"", b"\x02"], [b"x", b"y", b"z"]))

    assert count == 3
    assert [payload for _, payload in _movi(out)] == [b"\x01", b"", b"\x02"]


def test_a_truncated_movi_is_refused(tmp_path: Path) -> None:
    blob = build_avi(VIDEO, AUDIO)
    at = blob.index(b"movi") - 4
    (size,) = struct.unpack_from("<I", blob, at)
    broken = bytearray(blob)
    struct.pack_into("<I", broken, at, size - 6)  # the list now ends inside the last chunk

    with pytest.raises(AviError, match="past its list"):
        _strip(tmp_path, bytes(broken))


def test_a_missing_idx1_is_refused(tmp_path: Path) -> None:
    blob = build_avi(VIDEO, AUDIO)
    cut = blob[: blob.index(b"idx1")]
    cut = cut[:4] + struct.pack("<I", len(cut) - 8) + cut[8:]

    with pytest.raises(AviError, match="idx1"):
        _strip(tmp_path, cut)


def test_an_opendml_continuation_is_refused(tmp_path: Path) -> None:
    blob = build_avi(VIDEO, AUDIO) + b"RIFF" + struct.pack("<I", 4) + b"AVIX"

    with pytest.raises(AviError, match="OpenDML"):
        _strip(tmp_path, blob)


def test_a_file_that_is_not_an_avi_is_refused(tmp_path: Path) -> None:
    with pytest.raises(AviError, match="RIFF AVI"):
        _strip(tmp_path, b"not an avi at all")


def test_absolute_index_offsets_preserve_video_flags(tmp_path: Path) -> None:
    blob = bytearray(build_avi(VIDEO, AUDIO))
    movi = blob.index(b"movi")
    index = blob.index(b"idx1")
    for entry in range(index + 8, len(blob), 16):
        offset = struct.unpack_from("<I", blob, entry + 8)[0]
        struct.pack_into("<I", blob, entry + 8, offset + movi)

    _, out = _strip(tmp_path, bytes(blob))
    assert [flags for _, flags, _, _ in _idx(out)] == [0x10, 0, 0]
    assert _movi(out) == [(b"00dc", payload) for payload in VIDEO]


def test_empty_movi_produces_an_empty_video(tmp_path: Path) -> None:
    count, out = _strip(tmp_path, build_avi([], []))
    assert count == 0
    assert _movi(out) == []
    assert _idx(out) == []
    assert struct.unpack_from("<I", out, out.index(b"avih") + 8 + 16)[0] == 0


def test_non_video_stream_zero_is_refused(tmp_path: Path) -> None:
    blob = build_avi(VIDEO, AUDIO).replace(b"vids", b"auds", 1)
    with pytest.raises(AviError, match="stream 0 is not a video"):
        _strip(tmp_path, blob)


def test_truncated_index_entry_is_refused(tmp_path: Path) -> None:
    blob = bytearray(build_avi(VIDEO, AUDIO))
    index = blob.index(b"idx1")
    size = struct.unpack_from("<I", blob, index + 4)[0]
    struct.pack_into("<I", blob, index + 4, size - 2)
    del blob[-2:]
    struct.pack_into("<I", blob, 4, len(blob) - 8)
    with pytest.raises(AviError, match="16-byte entries"):
        _strip(tmp_path, bytes(blob))


def test_segments_join_into_one_stream_in_order(tmp_path: Path) -> None:
    first, second = tmp_path / "a.avi", tmp_path / "b.avi"
    first.write_bytes(build_avi(VIDEO, AUDIO))
    second.write_bytes(build_avi([b"\x0a", b"\x0b\x0c"], AUDIO[:2]))
    dst = tmp_path / "out.avi"

    assert video_only([first, second], dst) == 5
    out = dst.read_bytes()
    assert [payload for _ckid, payload in _movi(out)] == [*VIDEO, b"\x0a", b"\x0b\x0c"]
    # Each segment's first frame keeps its key-frame flag.
    assert [flags for _ckid, flags, _at, _size in _idx(out)] == [0x10, 0, 0, 0x10, 0]
    (total,) = struct.unpack_from("<I", out, out.index(b"avih") + 8 + 16)
    (length,) = struct.unpack_from("<I", out, out.index(b"strh") + 8 + 32)
    assert (total, length) == (5, 5)


def test_segments_of_another_format_are_refused(tmp_path: Path) -> None:
    first, second = tmp_path / "a.avi", tmp_path / "b.avi"
    first.write_bytes(build_avi(VIDEO, AUDIO))
    other = bytearray(build_avi(VIDEO, AUDIO))
    other[other.index(b"strf") + 8] = 1
    second.write_bytes(bytes(other))

    with pytest.raises(AviError, match="AVI 2 holds another video format"):
        video_only([first, second], tmp_path / "out.avi")
    assert not (tmp_path / "out.avi.part").exists()


def test_no_source_is_refused(tmp_path: Path) -> None:
    with pytest.raises(AviError, match="no AVI"):
        video_only([], tmp_path / "out.avi")
