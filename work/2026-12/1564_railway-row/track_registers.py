"""Replay PLAYONE's VM run of the railway track 0x06D1 from a debug-x trace, exactly and in integers.

Usage (repo root): python work/2026-12/1564_railway-row/track_registers.py <trace.jsonl> <ops.txt>
`trace.jsonl` is `mise run debug-x -- --plan tools/dosbox-x/plans/location-track.toml --film
<dir>/LOCATION.FLM --build patch3`; `ops.txt` is `stuntreel sod-trace --archive LOCATION.ALL --shape 0x6D1`.
"""
import json, math, statistics as st, struct, sys
from collections import Counter

rows = [json.loads(l) for l in open(sys.argv[1], encoding="utf-8")]
ops = [l.split() for l in open(sys.argv[2], encoding="utf-8") if l.strip()]
pre = [r for r in rows if r.get("probe") == "leaf-pre"]
post = [r for r in rows if r.get("probe") == "leaf-post"]
s16 = lambda b, o: struct.unpack_from("<h", b, o)[0]
s32 = lambda b, o: struct.unpack_from("<i", b, o)[0]
LIFT = 2560 / 512  # ground_y_offset 0x0A00 at scale_index 9: the walk's y is lifted 5 m
draws = []
for a, b in zip(pre, post):
    hdr = bytes.fromhex(a["mem"]["mem:ES:0:10"])
    if struct.unpack_from("<HH", hdr, 4) != (0x0ADE, 0x0A00):  # 0x06D1's extent and lift
        continue
    pos = bytes.fromhex(a["mem"]["mem:DS:0x49F2:12"])
    regs = bytes.fromhex(b["mem"]["lin:0x21280:972"])
    cube = bytes.fromhex(b["mem"]["lin:0x22A20:60"])
    work = bytes.fromhex(b["mem"]["lin:0x24E9E:100"])
    draws.append(dict(
        tick=a["film_tick"],
        rel=[s32(pos, 4 * i) / 65536 for i in range(3)],
        origin=[s16(work, 0x16 + 2 * i) for i in range(3)],
        view=[[s16(work, 0x52 + 6 * i + 2 * k) / 32768 for k in range(3)] for i in range(3)],
        regs=[[s16(regs, 12 * i + 2 * k) for k in range(5)] for i in range(81)],
        cube=[[s16(cube, 12 * i + 2 * k) for k in range(3)] for i in range(4)],
    ))
rot = lambda m, v: [sum(m[i][k] * v[k] for k in range(3)) for i in range(3)]

def run(start, floor):
    """The register bank after the shape's vector ops, from cube corners `start` (regs 0x17A0..)."""
    bank = {0x17A0 + 12 * i: list(map(float, c)) for i, c in enumerate(start)}
    cur = [0.0] * 3
    for op in ops:
        n = op[1]
        if n == "GETV": cur = list(bank[int(op[2], 16)])
        elif n == "PUTV": bank[int(op[2], 16)] = list(cur)
        elif n == "INTV":
            o = bank[int(op[2], 16)]
            cur = [math.floor((p + q) / 2) if floor else (p + q) / 2 for p, q in zip(cur, o)]
        elif n == "ADDV": cur = [p + q for p, q in zip(cur, bank[int(op[2], 16)])]
        elif n == "SUBV": cur = [p - q for p, q in zip(cur, bank[int(op[2], 16)])]
        elif n == "NEGV": cur = [-p for p in cur]
    return {k: v for k, v in bank.items() if k < 0x3C0}

CORNERS = [[1024, 2560, -512], [1024, 2560, 512], [-1024, 2560, 512], [-1024, 2560, -512]]
match = total = 0
cols, rows_, from_regs, from_origin = [], [], [], []
screen_ok = 0
depth_cols = []
right_of_centre = 0
delta = Counter()
for d in draws:
    replay = run(d["cube"], floor=True)
    for off, v in replay.items():
        total += 1
        match += [int(x) for x in v] == d["regs"][off // 12][:3]
    # exact: corners rotated in floats (register unit: half the model unit, 1/256 m), midpoints unrounded
    exact = run([[x / 2 for x in rot(d["view"], c)] for c in CORNERS], floor=False)
    o = [256 * x for x in rot(d["view"], [d["rel"][0], d["rel"][1] - LIFT, d["rel"][2]])]
    for off, e in exact.items():
        reg = d["regs"][off // 12]
        p = [x + y for x, y in zip(reg[:3], d["origin"])]
        x = [a + b for a, b in zip(e, o)]
        if p[2] < 64 or x[2] < 64:
            continue
        ps = (160 + 256 * p[0] / p[2], 92 + 256 * p[1] / p[2])
        if not (0 <= ps[0] < 320 and 0 <= ps[1] < 185):
            continue
        xs = (160 + 256 * x[0] / x[2], 92 + 256 * x[1] / x[2])
        q = [a + b for a, b in zip(reg[:3], o)]
        zonly = 160 + 256 * x[0] / p[2] - xs[0]  # PLAYONE's depth with the exact x
        depth_cols.append(zonly)
        right_of_centre += xs[0] > 160
        cols.append(ps[0] - xs[0]); rows_.append(ps[1] - xs[1])
        from_regs.append(92 + 256 * q[1] / q[2] - xs[1]); from_origin.append(ps[1] - (92 + 256 * q[1] / q[2]))
        # PLAYONE's screen: 160 + trunc(256 x / z), 92 + trunc(256 y / z)
        screen_ok += (160 + int(256 * p[0] / p[2]), 92 + int(256 * p[1] / p[2])) == (reg[3], reg[4])
        delta[(reg[3] - (160 + int(256 * x[0] / x[2])), reg[4] - (92 + int(256 * x[1] / x[2])))] += 1
n = len(cols)
print(f"{len(draws)} draws of 0x06D1 at film ticks {min(d['tick'] for d in draws)}..{max(d['tick'] for d in draws)}")
print(f"integer replay (INTV = floor((cur + reg) / 2)) equals PLAYONE's registers: {match} of {total}")
print(f"on-screen points: {n}; PLAYONE's screen = 160 + trunc(256 x / z), 92 + trunc(256 y / z) on {screen_ok}")
print(f"PLAYONE minus exact, unrounded: column mean {st.mean(cols):+.3f} median {st.median(cols):+.3f}; row mean {st.mean(rows_):+.3f} median {st.median(rows_):+.3f}")
print(f"row, split: register floors {st.mean(from_regs):+.3f}, origin {st.mean(from_origin):+.3f}")
print(f"depth floor alone (PLAYONE's z, exact x): column mean {st.mean(depth_cols):+.3f}, right on {sum(c > 0 for c in depth_cols)}; exact points right of column 160: {right_of_centre}")
up = sum(v for k, v in delta.items() if k[1] < 0); down = sum(v for k, v in delta.items() if k[1] > 0)
left = sum(v for k, v in delta.items() if k[0] < 0); right = sum(v for k, v in delta.items() if k[0] > 0)
print(f"integer screen, PLAYONE minus exact truncated: rows up {up}, down {down}; columns left {left}, right {right}; of {n}")
print("most common (dcol, drow):", delta.most_common(6))
