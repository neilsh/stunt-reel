"""Compare item 0xC446 of SNDFX1.SMP across builds, decode it and track its pitch.

Usage: check_item.py REPO_ROOT BUILDS_DIR
"""

import hashlib
import re
import struct
import sys
from pathlib import Path

RATE = 13889
ITEM = 0xC446 & 0xFF


def read_item(path: Path) -> bytes:
    data = path.read_bytes()
    first = struct.unpack_from("<I", data, 4)[0]
    offsets = struct.unpack_from(f"<{first // 4 - 1}I", data, 4)
    return data[offsets[ITEM - 1] : offsets[ITEM]]


def delta_table(repo: Path) -> list[list[int]]:
    source = (repo / "crates/stunt-core/src/sound.rs").read_text(encoding="utf-8")
    body = source.split("const DELTAS")[1].split("= [", 1)[1].split("\n];")[0]
    values = [int(v) for v in re.findall(r"-?\d+", body)]
    return [values[i : i + 16] for i in range(0, 256, 16)]


def decode(data: bytes, table: list[list[int]]) -> tuple[list[int], int, bool, int]:
    """Return the samples, the bytes consumed, whether the end marker was met and the wraps."""
    out: list[int] = []
    sample, row, i, wraps = 0x80, 0, 0, 0

    def step(code: int) -> None:
        nonlocal sample, wraps
        value = sample + table[row][code]
        wraps += not 0 <= value <= 255
        sample = value & 255
        out.append(sample)

    while i < len(data):
        high, low = data[i] >> 4, data[i] & 15
        i += 1
        if high == 0:
            if low:
                row = low
            elif i >= len(data) or data[i] >> 4 == 0:
                return out, i + 1, True, wraps
            else:
                row = 0
            continue
        step(high)
        while low == 0:
            if i >= len(data) or data[i] == 0:
                return out, i + 1, True, wraps
            row, low = data[i] >> 4, data[i] & 15
            i += 1
        step(low)
    return out, i, False, wraps


def pitch(window: list[int]) -> float:
    """Frequency of the autocorrelation peak past its first dip below zero, or 0."""
    mean = sum(window) / len(window)
    centred = [v - mean for v in window]
    energy = sum(v * v for v in centred) or 1
    best, best_lag, dipped = 0.0, 0, False
    for lag in range(8, min(400, len(centred) // 2)):
        r = sum(a * b for a, b in zip(centred, centred[lag:], strict=False)) / energy
        dipped |= r < 0
        if dipped and r > best:
            best, best_lag = r, lag
    return RATE / best_lag if best_lag else 0.0


def main() -> None:
    repo, builds = Path(sys.argv[1]), Path(sys.argv[2])
    table = delta_table(repo)
    samples: list[int] = []
    for build in ("unpatched", "patched", "patch3"):
        item = read_item(builds / build / "RES" / "SNDFX1.SMP")
        digest = hashlib.sha256(item).hexdigest()[:8]
        print(build, "type", item[0], "bytes", len(item), "sha", digest)
        samples, used, ended, wraps = decode(item[1:], table)
        print("  samples", len(samples), "consumed", used, "of", len(item) - 1)
        print("  end marker", ended, "wraps", wraps)
    step = RATE // 10
    for start in range(0, len(samples) - step + 1, step):
        print(f"{start / RATE:.1f} s {pitch(samples[start : start + step]):.0f} Hz")


main()
