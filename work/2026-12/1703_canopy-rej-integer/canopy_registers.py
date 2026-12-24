"""Replay PLAYONE's vector program of the paraglider 0x7F08 in integers from a debug-x trace (#1703).

Usage (repo root): python work/2026-12/1703_canopy-rej-integer/canopy_registers.py <trace.jsonl> <ops.txt>
`trace.jsonl` is `mise run debug-x -- --plan tools/dosbox-x/plans/canopy-rej.toml --film
<dir>/BALLOON.FLM --build patch3`; `ops.txt` is `stuntreel sod-trace --archive BALLOON.ALL --shape 0x7F08`.
From the traced cube corners (registers 0 to 7, `OP_IPG`), it runs every vector op before the
shape's `REJ` with `INTV` floored and `SHRV` an arithmetic shift, and again unrounded, and compares
both with the registers `PLAYONE` holds at the `REJ`; then it recomputes `REJ` (0x9567) for face 150.
"""
import json, math, struct, sys

rows = [json.loads(l) for l in open(sys.argv[1], encoding="utf-8")]
ops = [l.split() for l in open(sys.argv[2], encoding="utf-8") if l.strip()]
ops = ops[: next(i for i, op in enumerate(ops) if op[1] == "REJ")]


def run(start, exact):
    bank = {12 * i: list(map(float, c)) for i, c in enumerate(start)}
    cur = [0.0] * 3
    for op in ops:
        n = op[1]
        arg = int(op[2], 16) if len(op) > 2 else 0
        if n == "GETV": cur = list(bank[arg])
        elif n == "PUTV": bank[arg] = list(cur)
        elif n == "INTV": cur = [(p + q) / 2 if exact else math.floor((p + q) / 2) for p, q in zip(cur, bank[arg])]
        elif n == "ADDV": cur = [p + q for p, q in zip(cur, bank[arg])]
        elif n == "SUBV": cur = [p - q for p, q in zip(cur, bank[arg])]
        elif n == "NEGV": cur = [-p for p in cur]
        elif n == "SHLV": cur = [p * 2 ** arg for p in cur]
        elif n == "SHRV": cur = [p / 2 ** arg if exact else math.floor(p / 2 ** arg) for p in cur]
    return bank


def rej(a, b, c, o):
    """0x9567 with 0xB621's normal: the 32-bit sign test, set (drawn) when negative."""
    u = [a[i] - b[i] for i in range(3)]
    v = [c[i] - b[i] for i in range(3)]
    n = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]]
    cl = (max(abs(x) for x in n) >> 16).bit_length() + 1
    n = [x >> cl for x in n]
    return sum(n[i] * (b[i] + o[i]) for i in range(3))


for r in rows:
    if r.get("probe") != "rej-entry":
        continue
    work = bytes.fromhex(r["mem"]["lin:0x24E9E:48"])
    origin = struct.unpack_from("<hhh", work, 0x8084 - 0x806E)
    ops_head = struct.unpack_from("<HH", bytes.fromhex(r["mem"]["mem:ES:SI:64"]), 0)
    if ops_head != (0, 159) or not 1300 < origin[2] < 1500:
        continue
    table = bytes.fromhex(r["mem"]["lin:0x21280:2400"])
    live = {12 * i: list(struct.unpack_from("<hhh", table, 12 * i)) for i in range(200)}
    cube = [live[12 * i] for i in range(8)]
    floored, exact = run(cube, False), run(cube, True)
    keys = [k for k in floored if 96 <= k < 2400]
    same = sum([int(x) for x in floored[k]] == live[k] for k in keys)
    worst = max(max(abs(e - l) for e, l in zip(exact[k], live[k])) for k in keys)
    a, b, c = (floored[k] for k in (624, 636, 648))
    ea, eb, ec = (exact[k] for k in (624, 636, 648))
    print(f"tick {r['film_tick']}: integer replay equals PLAYONE's registers on {same} of {len(keys)}; "
          f"unrounded replay off by up to {worst:.1f} units")
    print(f"  face 150: replay a {a} b {b} c {c}; PLAYONE {live[624]} {live[636]} {live[648]}")
    print(f"  REJ dot: integer replay {rej([int(x) for x in a], [int(x) for x in b], [int(x) for x in c], origin)}, "
          f"unrounded registers {rej([math.floor(x) for x in ea], [math.floor(x) for x in eb], [math.floor(x) for x in ec], origin)}")
