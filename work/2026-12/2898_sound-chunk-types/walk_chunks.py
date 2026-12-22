"""Walk every type-1 and type-4 sound chunk the data root holds, and check the decode (#2898)."""

import hashlib
import math
import struct
from collections import Counter, defaultdict

import numpy as np

from stunt_reel import unlzexe
from stunt_reel.all_archive import ArchiveError, archive_chunks
from stunt_reel.dataroot import data_root
from stunt_reel.res_archive import res_items

ROOT = data_root()
FRAME_BYTES = {0: 20, 3: 8, 4: 10, 5: 13}
CODES = {3: 20, 4: 19, 5: 20}
BLOCK_BYTES = {0: 1, 1: 2, 2: 4, 3: 5, 4: 5, 5: 5, 6: 2, 7: 1}


def levels(bits):
    """The 16 rows of 2**bits output levels for a coding."""
    top = (1 << bits - 1) - 1
    return [
        [128 if c == 0 else math.floor(128 + (c - top - 1) * (127 / top) ** (r / 15) + 0.5)
         for c in range(1 << bits)]
        for r in range(16)
    ]


LEVELS = {bits: levels(bits) for bits in CODES}


def run(d, at, bits, out):
    """Decode one run at `at` onto `out`; return the offset after its end code."""
    if bits == 0:
        end = d.index(0, at)
        out += d[at:end]
        return end + 1
    size = FRAME_BYTES[bits]
    while True:
        frame = int.from_bytes(d[at:at + size].ljust(size, b"\0"), "little")
        row = (frame & 7) << 1 | frame >> 8 & 1 if bits == 5 else frame & 15
        for k in range(CODES[bits]):
            pos = 3 if bits == 5 and k == 0 else 4 + bits * k
            code = frame >> pos & (1 << bits) - 1
            end = at + (pos + bits - 1) // 8 + 1
            assert end <= len(d), "run past the chunk"
            if code == 0:
                return end
            out.append(LEVELS[bits][row][code])
        at += size


def decode(chunk):
    """Decode sound 0 of a type-1 chunk: samples, read flags per payload byte, blocks, end.

    Asserts the layout outside the blocks: the unread `0F` at offset 8, code runs from offset 9
    up to the block list.
    """
    d = chunk[1:]
    count, reserved = struct.unpack_from("<HH", d)
    assert (count, reserved) == (1, 0)
    (at,) = struct.unpack_from("<I", d, 4)
    assert d[8] == 0x0F
    first = at
    out, read, blocks = bytearray(), np.zeros(len(d), bool), []
    read[:8] = True
    while True:
        op, bits, last = d[at] & 7, d[at] >> 4 & 7, d[at] >> 3 & 1
        block = d[at:at + BLOCK_BYTES[op]]
        read[at:at + len(block)] = True
        before = len(out)
        if op == 1:
            out += b"\x80" * (4096 - ((block[0] >> 4) << 8 | block[1]))
        elif op in (2, 3):
            base = block[1] | block[2] << 8 | (block[3] & 7) << 16
            if op == 2:
                end = run(d, base, bits, out)
                read[base:end] = True
            else:
                runs, newest = 32 - (block[3] >> 3), block[4] >> 5
                quarters, carry = 4 * (8 - (block[4] >> 2 & 7)) + (block[4] & 3), 0
                for _ in range(runs):
                    carry += quarters
                    plays, carry = carry // 4, carry % 4
                    end = base
                    for p in range(plays):
                        start = base + p % (newest + 1) * FRAME_BYTES[bits]
                        end = run(d, start, bits, out)
                        read[start:end] = True
                    base = end
        else:
            assert op in (0, 7), f"block op {op} is in no chunk read so far"
        blocks.append((op, 0 if op == 1 else bits, len(out) - before))
        at += len(block)
        if last:
            codes = np.flatnonzero(read[8:first]) + 8
            assert (codes.min(), codes.max()) == (9, first - 1)
            return bytes(out), read, blocks, at


def deltas(chunk, steps):
    """The type-2 decode of `sound-chunk.md` § 3.2."""
    d, out, value, row, i = chunk[1:], bytearray(), 0x80, 0, 0
    while i < len(d):
        high, low = d[i] >> 4, d[i] & 15
        i += 1
        if high == 0:
            if low == 0 and (i >= len(d) or d[i] >> 4 == 0):
                break
            row = low
            continue
        value = value + steps[row * 16 + high] & 255
        out.append(value)
        while low == 0:
            if i >= len(d) or d[i] == 0:
                return bytes(out)
            row, low = d[i] >> 4, d[i] & 15
            i += 1
        value = value + steps[row * 16 + low] & 255
        out.append(value)
    return bytes(out)


def items(build, name):
    """`{chunk id: item}` of one RES file."""
    index, found = res_items((ROOT / "builds" / build / "RES" / name).read_bytes())
    return {index << 8 | i + 1: item for i, item in enumerate(found)}


def patch3(steps):
    """Print what the Patch #3 build does with type 1."""
    exe = ROOT / "builds/patch3/PLAYONE.EXE"
    image = bytes(unlzexe.unpack(exe.read_bytes())[0])
    print("patch3 dispatch table at 0xD382",
          [f"0x{word:04X}" for word in struct.unpack_from("<5H", image, 0xD382)])
    print(f"patch3 byte at CS:0x50F3 0x{image[0x50F3]:02X}")
    print(f"patch3 type-2 step table at 0x{image.find(steps):05X}; level tables found",
          {bits: image.find(bytes(v for row in LEVELS[bits] for v in row)) >= 0 for bits in CODES})
    for name in ("TOD.ALL", "INTRO.ALL"):
        path = ROOT / "corpus/siarchive/Films/NewPLAY/Vault" / name
        print(name, "type-1 chunks",
              [f"0x{cid:04X}" for cid, chunk in archive_chunks(path.read_bytes())
               if 0xC000 <= cid <= 0xCFFF and chunk[:1] == b"\1"])


def main():
    image = bytes(unlzexe.unpack((ROOT / "corpus/stuntisl/PLAYONE.EXE").read_bytes())[0])
    for bits, at in ((3, 0x1FBA7), (4, 0x1FC27), (5, 0x1FD27)):
        flat = bytes(v for row in LEVELS[bits] for v in row)
        print(f"{bits}-bit level table equals the formula:", flat == image[at:at + len(flat)])
    steps = image[0x1E00A:0x1E10A]
    patch3(steps)
    patched = {}
    for name in ("COMMNSND.SMP", "SNDFX2.SMP", "MUSIC1.ESS", "MUSIC2.ESS"):
        patched |= items("patch3", name)
    where, speaker = defaultdict(Counter), Counter()
    zcr = items("unpatched", "COMMNSND.ZCR")
    seen_sha, holding, songs, pc_files = set(), set(), Counter(), set()
    archives = 0
    for path in sorted(p for p in (ROOT / "corpus").rglob("*") if p.suffix.lower() == ".all"):
        raw = path.read_bytes()
        sha = hashlib.sha256(raw).hexdigest()
        first = sha not in seen_sha
        seen_sha.add(sha)
        archives += 1
        try:
            chunks = archive_chunks(raw)
        except ArchiveError as error:
            print("not read:", path.name, error)
            continue
        for cid, chunk in chunks:
            if 0xC000 <= cid <= 0xCFFF and chunk[:1] == b"\1":
                where[cid, chunk]["corpus"] += 1
                holding.add((path, sha))
                if cid < 0xC200:
                    songs["all"] += 1
                    songs["distinct"] += first
            elif 0xC000 <= cid <= 0xCFFF and chunk[:1] == b"\4":
                speaker[cid, len(chunk), chunk == zcr.get(cid)] += 1
                pc_files.add(path.relative_to(ROOT / "corpus").as_posix())
    for name in ("COMMNSND.SMP", "SNDFX2.SMP"):
        for cid, chunk in items("unpatched", name).items():
            if chunk[:1] == b"\1":
                where[cid, chunk]["unpatched"] += 1
    ops, totals = Counter(), Counter()
    print("id,bytes,corpus,unpatched,samples,patched_samples,unread,ends_at_end,r,max_diff")
    for (cid, chunk), seen in sorted(where.items()):
        out, read, blocks, end = decode(chunk)
        other = deltas(patched[cid], steps)
        ops.update(block[:2] for block in blocks)
        a, b = (np.frombuffer(x, np.uint8).astype(int) for x in (out, other))
        same = len(a) == len(b)
        fit = f"{np.corrcoef(a, b)[0, 1]:.4f},{abs(a - b).max()}" if same else ","
        unread = np.flatnonzero(~read).tolist()
        print(f"0x{cid:04X},{len(chunk)},{seen['corpus']},{seen['unpatched']},{len(a)},{len(b)},"
              f"{unread},{end == len(chunk) - 1},{fit}")
        for key in ("corpus", "unpatched"):
            totals[key, unread == [8] and end == len(chunk) - 1 and same] += seen[key]
    print("archives", archives, "distinct", len(seen_sha), "holding type 1", len(holding),
          "distinct", len({sha for _, sha in holding}))
    print("song-id type-1 chunks", dict(songs), "ids", len({c for c, _ in where if c < 0xC200}))
    print("corpus groups", sum(1 for seen in where.values() if seen["corpus"]))
    print("groups", len(where), "totals", dict(totals), "blocks (op, coding bits)", dict(ops))
    print("type-4 corpus chunks (id, bytes, equals the ZCR item)", dict(speaker))
    print("type-4 archives", sorted(pc_files))
    speaker_items = [c for c in zcr.values() if c[:1] == b"\4"]
    print("ZCR type-4 items", len(speaker_items),
          "one-byte stubs", sum(len(c) == 1 for c in speaker_items))
    digital = items("patch3", "COMMNSND.SMP")
    for cid, chunk in zcr.items():
        if chunk[:1] == b"\4" and len(chunk) > 1:
            ticks = sum(16 * b or 4096 for b in chunk[1:])
            print(f"0x{cid:04X} intervals {len(chunk) - 1} zeros {chunk[1:].count(0)} ticks {ticks}"
                  f" ms {ticks / 1193.182:.1f}")
            sample = deltas(digital[cid], steps)
            print(f"0x{cid:04X} COMMNSND.SMP samples {len(sample)}"
                  f" s at 14085 Hz {len(sample) / 14085:.2f}")


if __name__ == "__main__":
    main()
