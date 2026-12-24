"""Summarise a `bomb-actor-shades` run: the hero's light, shade words and one GVPOLY's corners.

Usage: trace.py <run.jsonl> [<our SHADES line file>]

Prints, per frame of the object that runs the GVPOLY at stream offset 0x05FA (shape 0x7F0E), the
light at work:0x8072 and the 33 shade words; the doubled `0x1D49` light of the frames whose
object segment is that one; and for the GVPOLY at stream offset 0x05FA (face ordinal 13) each
corner's register, screen (x, y) and 8.8 level. With a file of our `SHADES ... s=[...]` line,
the largest difference per word.
"""

import ast
import json
import struct
import sys

FACE_SI = 0x05FA


def main() -> None:
    rows = [json.loads(line) for line in open(sys.argv[1])]
    hits = [r for r in rows if r["type"] == "hit"]
    # The hero's object segment: the one whose GVPOLY at FACE_SI runs (stream offsets are per shape).
    hero_es = {r["regs"]["es"] for r in hits if r["probe"] == "gv-entry" and r["regs"]["si"] == FACE_SI}
    shades = []
    for r in hits:
        if r["probe"].startswith("shades-end") and r["regs"]["es"] in hero_es:
            mem = r["mem"]
            light = struct.unpack("<3h", bytes.fromhex(mem["lin:0x24EA2:6"]))
            words = struct.unpack("<33h", bytes.fromhex(mem["lin:0x24298:66"]))
            shades.append((r["film_tick"], light, words))
            print(f"SHADES tick {r['film_tick']} es {r['regs']['es']:#x} L {light}")
    if shades:
        print("words", shades[-1][2])
        same = all(s[2] == shades[0][2] for s in shades)
        print(f"{len(shades)} lists, words identical across them: {same}")
    # 0x1D49: DX BP DI is R . L before doubling; the next actor-object hit names its object.
    pending = None
    for r in hits:
        if r["probe"] == "actor-light":
            g = r["regs"]
            pending = (r["film_tick"], [2 * struct.unpack("<h", struct.pack("<H", g[k]))[0] for k in ("dx", "bp", "di")])
        elif r["probe"] == "actor-object" and pending and r["regs"]["es"] in hero_es:
            print(f"LIGHT tick {pending[0]} handed on {pending[1]}")
            pending = None
        elif r["probe"] == "actor-object":
            pending = None
    entry = None
    for r in hits:
        if r["probe"] == "gv-entry":
            entry = r
        elif r["probe"] == "gv-levels" and entry is not None:
            if entry["regs"]["si"] == FACE_SI:
                stream = struct.unpack("<8H", bytes.fromhex(entry["mem"]["mem:ES:SI:16"]))
                n = stream[0]
                table = bytes.fromhex(r["mem"]["lin:0x21080:48"])
                regs = bytes.fromhex(r["mem"]["lin:0x21280:496"])
                corners = []
                for i, off in enumerate(stream[1 : 1 + n]):
                    x, y = struct.unpack_from("<2h", regs, off + 6)
                    level = struct.unpack_from("<H", table, 4 * i + 2)[0]
                    corners.append(f"r{off // 12}({x},{y}) {level >> 8}+{level & 255}/256")
                print(f"FACE13 tick {r['film_tick']} G {r['mem']['lin:0x24F5E:1']} " + "; ".join(corners))
            entry = None
    if len(sys.argv) > 2 and shades:
        line = open(sys.argv[2]).read()
        ours = ast.literal_eval(line.split("s=", 1)[1].strip())
        diff = [a - b for a, b in zip(shades[-1][2], ours, strict=True)]
        print("PLAYONE - ours per word:", diff, "max |d|", max(map(abs, diff)))


if __name__ == "__main__":
    main()
