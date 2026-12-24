"""Summarise a `bomb-hero-projection` run: every register PLAYONE projects BOMB's hero from.

Usage: trace.py <run.jsonl>

Per hero frame (the object segment whose GVPOLY at stream offset 0x05FA, face ordinal 13, runs),
at that polygon's filler break: the shift 0x806E, the projector 0x8082, the origin
0x8084..0x8088, the draw matrix 0x808A, the view matrix 0x80C0, the centre 0x41C8/0x41CA, the
anchor translation 0x41D4, the view eye DS:0x2A68 and slot angles of the frame's last hero
`0x1D49`/`0x1D20` hits, face 13's corners, and every register's x, y, z, screen x, screen y and
outcode byte, each with the projector gate `s == c + trunc(256 (v + o) / (z + o.z))` in exact
integers, `o` the origin moved by register 20 for the propeller's registers 42..51. A register whose gate fails is listed with what the gate predicts.
"""

import json
import struct
import sys

FACE_SI = 0x05FA
REG_KEY_PREFIX = "lin:0x21280:"
# The propeller: registers 42..51 are loaded and projected under `MOVECENTRE 0x00F0` (stream
# 0x0648), so their origin is the object's plus register 20's (`stuntreel sod-trace`).
MOVED = range(42, 52)
CENTRE_REG = 20
WORK_KEY = "lin:0x24E9E:100"  # work:0x806E..0x80D1
CENTRE_KEY = "lin:0x20FF8:24"  # work:0x41C8..0x41DF


def trunc_div(n: int, d: int) -> int:
    """Integer quotient truncated toward zero, as x86 `idiv`."""
    q = abs(n) // abs(d)
    return q if (n >= 0) == (d > 0) else -q


def words(blob: bytes, off: int, n: int) -> tuple[int, ...]:
    return struct.unpack_from(f"<{n}h", blob, off)


def work_fields(work: bytes) -> dict:
    """The work words at work:0x806E + offset."""

    def at(addr: int, n: int) -> tuple[int, ...]:
        return words(work, addr - 0x806E, n)

    return {
        "shift": work[0],
        "projector": struct.unpack_from("<H", work, 0x8082 - 0x806E)[0],
        "origin": at(0x8084, 3),
        "draw": at(0x808A, 9),
        "view": at(0x80C0, 9),
    }


def gate(x: int, y: int, z: int, o: tuple[int, ...], cx: int, cy: int) -> tuple[int, int] | None:
    """The screen point the projector forms from a register, or None when its depth is not positive."""
    depth = z + o[2]
    if depth <= 0:
        return None
    return cx + trunc_div(256 * (x + o[0]), depth), cy + trunc_div(256 * (y + o[1]), depth)


def main() -> None:
    rows = [json.loads(line) for line in open(sys.argv[1])]
    hits = [r for r in rows if r["type"] == "hit"]
    hero_es = {r["regs"]["es"] for r in hits if r["probe"] == "gv-entry" and r["regs"]["si"] == FACE_SI}
    print(f"hero object segment(s): {', '.join(f'{es:#x}' for es in sorted(hero_es))}")
    # The eye and angles of the latest actor hit whose object (next actor-object hit) is the hero.
    pending: dict = {}
    hero_actor: dict = {}
    entry = None
    totals = [0, 0]
    for r in hits:
        p = r["probe"]
        if p == "actor-angles":
            pending = {"angles": (r["regs"]["bx"], r["regs"]["bp"], r["regs"]["si"])}
        elif p == "actor-light":
            eye = struct.unpack("<3i", bytes.fromhex(r["mem"]["mem:DS:0x2A68:12"]))
            pending["eye"] = eye
            pending["light_tick"] = r["film_tick"]
        elif p == "actor-object":
            if r["regs"]["es"] in hero_es and "eye" in pending:
                hero_actor = pending
            pending = {}
        elif p == "gv-entry":
            entry = r
        elif p == "gv-levels" and entry is not None:
            if entry["regs"]["si"] == FACE_SI and entry["regs"]["es"] in hero_es:
                totals = [a + b for a, b in zip(totals, frame(r, entry, hero_actor), strict=True)]
            entry = None
    print(f"\nALL frames: {totals[0]} of {totals[1]} projected registers pass the gate")


def frame(r: dict, entry: dict, actor: dict) -> tuple[int, int]:
    """Print one hero frame; return (registers passing the gate, registers projected)."""
    mem = r["mem"]
    reg_key = next(k for k in mem if k.startswith(REG_KEY_PREFIX))
    regs = bytes.fromhex(mem[reg_key])
    w = work_fields(bytes.fromhex(mem[WORK_KEY]))
    centre = bytes.fromhex(mem[CENTRE_KEY])
    cx, cy = words(centre, 0, 2)
    t41d4 = struct.unpack_from("<3i", centre, 0x41D4 - 0x41C8)
    o = w["origin"]
    print(f"\nFRAME tick {r['film_tick']} es {entry['regs']['es']:#x}")
    print(f"  shift {w['shift']} projector {w['projector']:#x} origin {o} centre ({cx}, {cy}) 0x41D4 {t41d4}")
    print(f"  draw 0x808A {w['draw']}")
    print(f"  view 0x80C0 {w['view']}")
    if actor:
        print(f"  eye 0x2A68 {actor['eye']} angles {actor['angles']} (0x1D49 at tick {actor['light_tick']})")
    stream = struct.unpack("<8H", bytes.fromhex(entry["mem"]["mem:ES:SI:16"]))
    corners = [off // 12 for off in stream[1 : 1 + stream[0]]]
    screen = [words(regs, 12 * c + 6, 2) for c in corners]
    print("  face 13 corners " + "; ".join(f"r{c}{s}" for c, s in zip(corners, screen, strict=True)))
    passed = projected = 0
    moved = tuple(a + b for a, b in zip(o, words(regs, 12 * CENTRE_REG, 3), strict=True))
    print(f"  r{MOVED[0]}..r{MOVED[-1]} gated from the moved origin {moved} (origin + r{CENTRE_REG})")
    for n in range(len(regs) // 12):
        x, y, z, sx, sy = words(regs, 12 * n, 5)
        flag = regs[12 * n + 10]
        want = gate(x, y, z, moved if n in MOVED else o, cx, cy)
        mark = ""
        if flag == 0 and want is not None:
            projected += 1
            if want == (sx, sy):
                passed += 1
            else:
                mark = f"  GATE FAILS: predicts {want}"
        print(f"  r{n:<3} x {x:6} y {y:6} z {z:6}  s ({sx:4}, {sy:4})  flag {flag}{mark}")
    print(f"  gate: {passed} of {projected} projected registers pass")
    return passed, projected


if __name__ == "__main__":
    main()
