"""Strip the audio stream from an AVI so a capture keeps only its picture.

dosbox-automation records video and audio together; parity reads only the picture, and the
sound doubles the file. :func:`video_only` copies stream 0's video chunks into a fresh AVI
(header, one ``strl``, ``movi``, rebuilt ``idx1``) and refuses what it cannot copy faithfully:
an OpenDML continuation (a second ``RIFF AVIX``, files over 1 GB), a missing index, or a chunk
that runs past its list.
"""

from __future__ import annotations

import struct
from pathlib import Path
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from typing import BinaryIO

__all__ = ["AviError", "video_only"]

_VIDEO_IDS = (b"00dc", b"00db")
_AVIH_STREAMS = 24
_AVIH_TOTAL_FRAMES = 16
_AVIH_BYTES = 56


class AviError(ValueError):
    """The file is not an AVI this module can strip."""


def _chunks(data: bytes, start: int, end: int, what: str) -> list[tuple[bytes, int, int]]:
    """``(id, payload start, payload size)`` for each chunk in ``data[start:end]``."""
    found: list[tuple[bytes, int, int]] = []
    pos = start
    while pos < end:
        if pos + 8 > end:
            raise AviError(f"{what}: a chunk header runs past the end at byte {pos}")
        ckid = data[pos : pos + 4]
        (size,) = struct.unpack_from("<I", data, pos + 4)
        if pos + 8 + size > end:
            raise AviError(f"{what}: chunk {ckid!r} at byte {pos} runs past its list")
        found.append((ckid, pos + 8, size))
        pos += 8 + size + (size & 1)
    return found


def _chunks_from(handle: BinaryIO, start: int, end: int, what: str) -> list[tuple[bytes, int, int]]:
    """``(id, payload start, payload size)`` for each chunk in ``handle[start:end]``."""
    found: list[tuple[bytes, int, int]] = []
    pos = start
    while pos < end:
        if pos + 8 > end:
            raise AviError(f"{what}: a chunk header runs past the end at byte {pos}")
        handle.seek(pos)
        header = handle.read(8)
        if len(header) < 8:
            raise AviError(f"{what}: a chunk header runs past the end at byte {pos}")
        ckid = header[:4]
        (size,) = struct.unpack_from("<I", header, 4)
        if pos + 8 + size > end:
            raise AviError(f"{what}: chunk {ckid!r} at byte {pos} runs past its list")
        found.append((ckid, pos + 8, size))
        pos += 8 + size + (size & 1)
    return found


def _copy(handle: BinaryIO, out: BinaryIO, size: int) -> None:
    """Copy *size* bytes from *handle* to *out* without holding the chunk in memory."""
    remaining = size
    while remaining:
        block = handle.read(min(remaining, 1 << 20))
        if not block:
            raise AviError("a chunk runs past the end of the file")
        out.write(block)
        remaining -= len(block)


def _chunk(ckid: bytes, payload: bytes) -> bytes:
    return ckid + struct.pack("<I", len(payload)) + payload + (b"\0" if len(payload) & 1 else b"")


def _list(kind: bytes, payload: bytes) -> bytes:
    return _chunk(b"LIST", kind + payload)


def _check_container(handle: BinaryIO, size: int) -> int:
    """The end of the first RIFF, after refusing a non-AVI or an OpenDML continuation."""
    header = handle.read(12)
    if len(header) < 12 or header[:4] != b"RIFF" or header[8:12] != b"AVI ":
        raise AviError("not a RIFF AVI file")
    (riff,) = struct.unpack_from("<I", header, 4)
    end: int = 8 + riff + (riff & 1)
    if end > size:
        raise AviError("the RIFF chunk runs past the end of the file")
    handle.seek(end)
    continuation = handle.read(12)
    if continuation[:4] == b"RIFF" and continuation[8:12] == b"AVIX":
        raise AviError("an OpenDML continuation (RIFF AVIX) is not supported")
    return end


def _video_strl(data: bytes, hdrl_start: int, hdrl_end: int) -> bytes:
    """The first ``strl`` of ``hdrl``, as a list chunk, after checking it is the video."""
    for ckid, start, size in _chunks(data, hdrl_start, hdrl_end, "hdrl"):
        if ckid == b"LIST" and data[start : start + 4] == b"strl":
            inner = _chunks(data, start + 4, start + size, "strl")
            strh = next((c for c in inner if c[0] == b"strh"), None)
            if strh is None or data[strh[1] : strh[1] + 4] != b"vids":
                raise AviError("stream 0 is not a video stream")
            return _list(b"strl", data[start + 4 : start + size])
    raise AviError("the AVI has no stream list")


def video_only(src: Path, dst: Path) -> int:
    """Write *dst* holding only *src*'s stream 0 video chunks; return how many there are.

    The picture is copied chunk by chunk into ``<dst>.part``, which replaces *dst* only once the
    whole file is written. Raises ``AviError`` for unsupported or malformed AVI structure; file
    I/O errors propagate.
    """
    with src.open("rb") as handle:
        riff_end = _check_container(handle, src.stat().st_size)

        hdrl: tuple[int, int] | None = None
        movi: tuple[int, int] | None = None
        index: tuple[int, int] | None = None
        for ckid, start, size in _chunks_from(handle, 12, riff_end, "RIFF"):
            if ckid == b"LIST":
                handle.seek(start)
                form = handle.read(4)
                if form == b"hdrl":
                    hdrl = (start + 4, start + size)
                elif form == b"movi":
                    movi = (start, start + size)
            elif ckid == b"idx1":
                index = (start, start + size)
        if hdrl is None:
            raise AviError("the AVI has no hdrl list")
        if movi is None:
            raise AviError("the AVI has no movi list")
        if index is None:
            raise AviError("the AVI has no idx1 index")

        handle.seek(hdrl[0])
        hdrl_bytes = handle.read(hdrl[1] - hdrl[0])
        avih = next(
            (c for c in _chunks(hdrl_bytes, 0, len(hdrl_bytes), "hdrl") if c[0] == b"avih"), None
        )
        if avih is None or avih[2] < _AVIH_BYTES:
            raise AviError("the AVI has no usable avih header")
        strl = _video_strl(hdrl_bytes, 0, len(hdrl_bytes))

        handle.seek(index[0])
        index_bytes = handle.read(index[1] - index[0])
        flags = {
            offset: flag
            for _ckid, flag, offset, _size in _chunks_idx(index_bytes, 0, len(index_bytes))
        }

        movi_fourcc = movi[0]
        chunks = _chunks_from(handle, movi[0] + 4, movi[1], "movi")
        # idx1 offsets are relative to the movi fourcc by the spec; some writers use the file.
        first_relative = (chunks[0][1] - 8 - movi_fourcc) if chunks else 0
        base = movi_fourcc if first_relative in flags or not flags else 0

        avih_payload = bytearray(hdrl_bytes[avih[1] : avih[1] + avih[2]])
        struct.pack_into("<I", avih_payload, _AVIH_STREAMS, 1)
        video_count = sum(1 for ckid, _start, _size in chunks if ckid in _VIDEO_IDS)
        struct.pack_into("<I", avih_payload, _AVIH_TOTAL_FRAMES, video_count)
        hdrl_out = _list(b"hdrl", _chunk(b"avih", bytes(avih_payload)) + strl)

        part = Path(f"{dst}.part")
        try:
            with part.open("wb") as out:
                out.write(b"RIFF\0\0\0\0AVI ")
                body_start = out.tell()
                out.write(hdrl_out)
                movi_at = out.tell()
                out.write(b"LIST\0\0\0\0movi")
                payload_at = out.tell()
                table: list[bytes] = []
                cursor = 4
                for ckid, start, size in chunks:
                    if ckid not in _VIDEO_IDS:
                        continue
                    table.append(
                        struct.pack("<4sIII", ckid, flags.get(start - 8 - base, 0), cursor, size)
                    )
                    out.write(ckid + struct.pack("<I", size))
                    handle.seek(start)
                    _copy(handle, out, size)
                    if size & 1:
                        out.write(b"\0")
                    cursor += 8 + size + (size & 1)
                movi_size = 4 + out.tell() - payload_at
                if movi_size & 1:
                    out.write(b"\0")
                movi_end = out.tell()
                out.seek(movi_at + 4)
                out.write(struct.pack("<I", movi_size))
                out.seek(movi_end)
                out.write(_chunk(b"idx1", b"".join(table)))
                body_size = out.tell() - body_start
                out.seek(4)
                out.write(struct.pack("<I", body_size))
            part.replace(dst)
        except BaseException:
            part.unlink(missing_ok=True)
            raise
    return len(table)


def _chunks_idx(data: bytes, start: int, end: int) -> list[tuple[bytes, int, int, int]]:
    """The ``(id, flags, offset, size)`` entries of an ``idx1`` payload."""
    if (end - start) % 16:
        raise AviError("idx1 is not a whole number of 16-byte entries")
    return [struct.unpack_from("<4sIII", data, pos) for pos in range(start, end, 16)]
