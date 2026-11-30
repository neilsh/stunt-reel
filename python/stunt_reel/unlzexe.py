"""Minimal LZEXE 0.91 unpacker for `PLAYONE.EXE` analysis.

LZEXE 0.91 is by Fabrice Bellard; this is a minimal Python unpacker written for
analysis, not a copy or distribution of LZEXE.

The CLI is ``python/scripts/unlzexe.py`` (``mise run unlzexe``): it writes the unpacked load
image (no MZ header) to ``out`` and ``out.json`` holding the entry registers, image size and
relocation linear offsets, or a complete MZ executable with ``--mz``. Reads a proprietary
executable from the local, gitignored ``corpus/stuntisl/``; nothing it produces is committed
(see ``AGENTS.md``). The module is repo-internal tooling in ``stunt_reel`` (ADR 0058, ADR 0061).
"""

from __future__ import annotations

import struct
from typing import cast
lazy from pathlib import Path

from stunt_reel.dataroot import corpus_root, data_root

# The 0.91 loader's code at CS:000E (push es; push cs; pop ds; mov cx,[000C]; mov si,cx; ...).
# The Patch #3 `PLAYONE.EXE` and `MAKEONE.EXE` carry a build of it with a `push ax` (0x50) first, at CS:000E.
LOADER_CODE = bytes.fromhex("060e1f8b0e0c008bf14e89f78cdb031e0a008ec3fdf3a4")
LOADER_ENTRY = 0x0E


def _loader_at(d: bytes, start: int) -> bool:
    """True when the 0.91 loader code sits at ``start``, at its usual entry or one byte later."""
    for entry, prefix in ((LOADER_ENTRY, b""), (LOADER_ENTRY + 1, b"P")):
        at = start + entry
        if d[at - len(prefix) : at + len(LOADER_CODE)] == prefix + LOADER_CODE:
            return True
    return False


def _find_loader(d: bytes, hdr_par: int, cs: int) -> int:
    """Return the loader's file offset: at the entry CS, else the one paragraph that holds it."""
    at = (hdr_par + cs) * 16
    if _loader_at(d, at):
        return at
    found = d.find(LOADER_CODE, hdr_par * 16)
    while found != -1:
        for entry in (LOADER_ENTRY, LOADER_ENTRY + 1):
            start = found - entry
            if start >= hdr_par * 16 and (start - hdr_par * 16) % 16 == 0 and _loader_at(d, start):
                return start
        found = d.find(LOADER_CODE, found + 1)
    raise ValueError("no LZEXE 0.91 loader found")


def _relocations(d: bytes, loader: int) -> list[int]:
    """Decode the compressed relocation table (0.91 layout: loader + 0x158)."""
    p = loader + 0x158
    relocs: list[int] = []
    rel_off = rel_seg = 0
    while True:
        span = d[p]
        p += 1
        if span == 0:
            span = struct.unpack_from("<H", d, p)[0]
            p += 2
            if span == 0:
                rel_seg += 0x0FFF
                continue
            if span == 1:
                break
        rel_off += span
        rel_seg += (rel_off & ~0x0F) >> 4
        rel_off &= 0x0F
        relocs.append(rel_seg * 16 + rel_off)
    return relocs


def _decompress(d: bytes, start: int) -> bytearray:
    """Run the LZ91 bit stream that begins at ``start``."""
    p = start
    buf: int = struct.unpack_from("<H", d, p)[0]
    p += 2
    count = 16

    def bit() -> int:
        nonlocal buf, count, p
        b: int = buf & 1
        count -= 1
        if count == 0:
            buf = struct.unpack_from("<H", d, p)[0]
            p += 2
            count = 16
        else:
            buf >>= 1
        return b

    o = bytearray()
    while True:
        if bit():
            o.append(d[p])
            p += 1
            continue
        if not bit():
            length = ((bit() << 1) | bit()) + 2
            span = d[p] - 256
            p += 1
        else:
            lo, hi = d[p], d[p + 1]
            p += 2
            span = (lo | ((hi & ~0x07) << 5) | 0xE000) - 0x10000
            length = (hi & 0x07) + 2
            if length == 2:
                length = d[p]
                p += 1
                if length == 0:
                    break
                if length == 1:
                    continue
                length += 1
        if -span > len(o):
            raise ValueError("LZEXE back-reference before the start of the output")
        for _ in range(length):
            o.append(o[len(o) + span])
    return o


def unpack(d: bytes) -> tuple[bytearray, dict[str, object]]:
    """Return the unpacked image and its metadata."""
    try:
        h = struct.unpack_from("<14H", d, 0)
        hdr_par, header_ip, cs = h[4], h[10], h[11]
        if d[0x1C:0x20] != b"LZ91":
            raise ValueError("not an LZEXE 0.91 executable")
        loader = _find_loader(d, hdr_par, cs)
        ip, entry_cs, sp, ss = struct.unpack_from("<4H", d, loader)
        image = _decompress(d, hdr_par * 16)
        relocs = _relocations(d, loader)
    except (IndexError, struct.error) as error:
        raise ValueError("truncated LZEXE 0.91 executable") from error
    meta: dict[str, object] = {
        "entry": {"ip": ip, "cs": entry_cs, "sp": sp, "ss": ss},
        "size": len(image),
        "relocs": relocs,
    }
    if loader != (hdr_par + cs) * 16:
        meta["stub"] = {"ip": header_ip, "cs": cs}
    return image, meta


def to_mz(image: bytes | bytearray, meta: dict[str, object]) -> bytes:
    """Wrap the image in an MZ header with a plain relocation table, for Ghidra's ``MzLoader``.

    The header is padded to 512 bytes, which for `PLAYONE.EXE` gives the 1,024-byte header and
    201,548-byte file recorded in ``research/playone-exe/startup.md``.
    """
    entry = cast("dict[str, int]", meta["entry"])
    relocs = cast("list[int]", meta["relocs"])
    hdr_len = -(-(0x1C + 4 * len(relocs)) // 512) * 512
    total = hdr_len + len(image)
    stack_top = entry["ss"] * 16 + entry["sp"]
    min_alloc = max(0, -(-(stack_top - len(image)) // 16))
    hdr = bytearray(hdr_len)
    struct.pack_into(
        "<2s13H",
        hdr,
        0,
        b"MZ",
        total % 512,
        -(-total // 512),
        len(relocs),
        hdr_len // 16,
        min_alloc,
        0xFFFF,
        entry["ss"],
        entry["sp"],
        0,
        entry["ip"],
        entry["cs"],
        0x1C,
        0,
    )
    for i, lin in enumerate(relocs):
        struct.pack_into("<2H", hdr, 0x1C + 4 * i, lin & 0x0F, lin >> 4)
    return bytes(hdr) + bytes(image)


def default_exe() -> Path:
    """The data root's ``PLAYONE.EXE``, unpacked when no paths are given."""
    return corpus_root() / "stuntisl" / "PLAYONE.EXE"


def default_output(mz: bool) -> Path:
    """The data root's ``build/re/playone.img``, or ``playone_unpacked.exe`` with ``--mz``."""
    return data_root() / "build" / "re" / ("playone_unpacked.exe" if mz else "playone.img")
