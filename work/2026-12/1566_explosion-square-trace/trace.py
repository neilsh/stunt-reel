# ruff: noqa: T201
"""PLAYONE's OP_ANIMATE draws at INTRO 1508 and 2740 against ours at the same slot state (#1566).

Run from the checkout as
`mise exec -- uv run python work/2026-12/1566_explosion-square-trace/trace.py OURS TRACE...`:
OURS is the DBG_DUMP test's JSON lines (`switches/DBG_DUMP.diff`), each TRACE a `debug-x` run of
`intro-explosion-blit.toml`. Each `0xAA2D` hit pairs with the `0x1D66` hit before it, which gives the
slot clock `DS:0x489A` the slot was interpolated at (`frac` = 0x22E0) and the view eye `DS:0x2A68`.
Per draw it prints the slot's shape, PLAYONE's cel, size and point, ours at that slot clock, the
point PLAYONE's own view matrix `work:0x80C0` gives the slot's position, `gate` (whether the drawn
point is `centre + trunc(256 o / o.z)` of the origin `work:0x8084`) and register 0's `x, y, z`;
then the yaw and pitch of PLAYONE's view against ours, in BAM, beside how far our angles (negated,
as the view words run) lie below a multiple of 16 BAM.
"""

from __future__ import annotations

import json
import math
import struct
import sys

BAM = 65536 / 360
WORK = "lin:0x24E9E:100"  # work:0x806E..0x80D1


def _ours(path: str) -> dict[tuple[float, int], dict]:
    out = {}
    for line in open(path):  # noqa: PTH123, SIM115
        row = json.loads(line)
        out[row["tick"], row["image"]] = row
    return out


def _project(row: dict) -> tuple[float, float, float]:
    """Our square's centre column, row (view rows 0..184) and side in pixels."""
    m, eye, c = row["rotation_proj"], row["eye"], row["centre"]
    v = [c[0] - eye[0], c[1] - eye[1], c[2] - eye[2], 1.0]
    clip = [sum(m[col * 4 + r] * v[col] for col in range(4)) for r in range(4)]
    fx = math.sqrt(m[0] ** 2 + m[4] ** 2 + m[8] ** 2)
    return (clip[0] / clip[3] + 1) * 160, (1 - clip[1] / clip[3]) * 92.5, row["size"] * fx / clip[3] * 160


def _angles(forward: list[float]) -> tuple[float, float]:
    n = math.sqrt(sum(x * x for x in forward))
    f = [x / n for x in forward]
    return math.degrees(math.atan2(f[0], f[2])) * BAM, math.degrees(math.asin(f[1])) * BAM


def main() -> None:
    ours = _ours(sys.argv[1])
    seen = set()
    for path in sys.argv[2:]:
        state = None
        for line in open(path):  # noqa: PTH123, SIM115
            hit = json.loads(line)
            if hit.get("type") != "hit":
                continue
            mem = hit["mem"]
            word = lambda key: struct.unpack("<H", bytes.fromhex(mem[key]))[0]  # noqa: E731, B023
            if hit["probe"] == "actor-word":
                rec = bytes.fromhex(mem["mem:DS:SI:24"])
                state = (
                    word("mem:DS:0x489A:2"),
                    word("mem:DS:0x22E0:2") / 65536,
                    [x / 65536 for x in struct.unpack_from("<3i", rec, 4)],
                    [x / 65536 for x in struct.unpack("<3i", bytes.fromhex(mem["mem:DS:0x2A68:12"]))],
                    struct.unpack_from("<H", rec, 0x16)[0],
                    struct.unpack_from("<H", rec, 2)[0],
                )
                continue
            if WORK not in mem or state is None:
                continue
            regs = hit["regs"]
            clock, frac, pos, eye, slot_word, shape = state
            if (clock, regs["ax"]) in seen:
                continue
            seen.add((clock, regs["ax"]))
            work = bytes.fromhex(mem[WORK])
            bank_word = struct.unpack_from("<H", bytes.fromhex(mem["lin:0x24F3E:30"]), 0x16)[0]
            view = struct.unpack_from("<9h", work, 0x80C0 - 0x806E)
            d = [pos[i] - eye[i] for i in range(3)]
            e = [sum(view[r * 3 + c] * d[c] for c in range(3)) for r in range(3)]
            gate_x, gate_y = 160 + 256 * e[0] / e[2], 92 + 256 * e[1] / e[2]
            ox, oy, oz = struct.unpack_from("<3h", work, 0x8084 - 0x806E)
            gate = (160 + int(256 * ox / oz), 92 + int(256 * oy / oz)) == (regs["cx"], regs["bx"])
            row = ours.get((float(clock), regs["ax"]))
            if row is None:
                print(f"slot clock {clock}: cel {regs['ax']:#06x} is not ours at that clock")
                continue
            x, y, side = _project(row)
            m = row["rotation_proj"]
            o_yaw, o_pitch = _angles([-m[3], -m[7], m[11]])
            p_yaw, p_pitch = _angles(list(view[6:9]))
            eye_mm = 1000 * max(abs(-eye[0] - row["eye"][0]), abs(-eye[1] - row["eye"][1]), abs(eye[2] - row["eye"][2]))
            focal = 256 * math.sqrt(sum(v * v for v in view[0:3])) / math.sqrt(sum(v * v for v in view[6:9]))
            half = regs["dx"] >> 1
            reg0 = struct.unpack_from("<3h", bytes.fromhex(mem["lin:0x21280:384"]), 0)
            print(
                f"clock {clock} frac {frac:.3f} shape {shape:#06x} cel {regs['ax']:#06x} word {bank_word} (slot +0x16 {slot_word}) "
                f"eye diff {eye_mm:.1f} mm | PLAYONE size {regs['dx']} point ({regs['cx']},{regs['bx']}) "
                f"corner ({regs['cx'] - half},{regs['bx'] - half}) | ours size {side:.2f} centre ({x:.2f},{y:.2f}) "
                f"| gate {'ok' if gate else 'FAIL'} register 0 {reg0} untruncated ({gate_x:.2f},{gate_y:.2f}) "
                f"less ours ({gate_x - x:+.2f},{gate_y - (y - 0.5):+.2f}) | view less ours yaw {p_yaw - o_yaw:+.1f} "
                f"pitch {p_pitch - o_pitch:+.1f} BAM (ours to the next multiple of 16 up: {-o_yaw % 16:.1f}, {-o_pitch % 16:.1f}), focal {focal:.0f} px/rad"
            )


if __name__ == "__main__":
    main()
