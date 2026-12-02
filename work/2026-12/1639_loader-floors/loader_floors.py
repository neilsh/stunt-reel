"""Replay each traced scenery draw's vertex loaders and vector ops in integers and exactly.

#1587's `prop_floors.py` seeded every loaded register from the trace; this one computes the
`OP_VECTORS` and `OP_IPG` cube and quad registers from the stream, the traced draw matrix
`0x808A` and shift `0x806F` by the handlers' rule (`0x9C51`, `0xB275`, `0xB41E`, `0xB4B5`),
seeds only `OP_TAP`'s, and prints how many draws it reproduces and each shape's screen offsets.

Usage: loader_floors.py <trace.jsonl> <ops dir> <X.ALL>
"""
import json, math, struct, sys, statistics as st
from collections import Counter, defaultdict

trace, opsdir, archive = sys.argv[1], sys.argv[2], sys.argv[3]
sys.path.insert(0, "python")
from stunt_reel.all_archive import archive_chunks

chunks = dict(archive_chunks(open(archive, "rb").read()))
byhdr = defaultdict(list)
for i, b in chunks.items():
    byhdr[b[:8].hex()].append(i)
OPS = {}


def ops(i):
    if i not in OPS:
        try:
            OPS[i] = [l.split() for l in open(f"{opsdir}/{i:#x}.txt") if l.strip() and not l.startswith("shape")]
        except FileNotFoundError:
            OPS[i] = []
    return OPS[i]


s16 = lambda b, o: struct.unpack_from("<h", b, o)[0]
s32 = lambda b, o: struct.unpack_from("<i", b, o)[0]
w16 = lambda v: ((int(v) + 0x8000) & 0xFFFF) - 0x8000
sw = lambda h: w16(int(h, 16))
VEC = {"GETV", "PUTV", "INTV", "ADDV", "SUBV", "NEGV", "SHRV", "SHLV", "CLRV"}
LOADERS = {"VECTORS", "IPG", "TAP"}


def hi(p):
    """The high word of a 32-bit product or sum: a floor."""
    return w16(p >> 16)


def replay(oplist, M, s, seed, exact):
    """Registers after the walk: {reg offset: ([x, y, z], kind)}, kind the writer.

    Integer: `PLAYONE`'s words. Exact: the same arithmetic in reals, no floor."""
    bank = {k: (list(v), "seed") for k, v in seed.items()}
    cur = [0.0] * 3
    sar = (lambda v: v / 2**s) if exact else (lambda v: v >> s)

    def word(p):  # a 32-bit sum's high word, then `sar s`
        return p / 2**16 / 2**s if exact else hi(p) >> s

    def put(off, v, kind):
        bank[off] = (v, kind)

    for op in oplist:
        n = op[1]
        a = []
        for x in op[2:]:
            try:
                a.append(sw(x))
            except ValueError:
                break
        if n == "VECTORS":
            count, reg = a[0] & 0xFFFF, a[1] & 0xFFFF
            for j in range(count):
                v = a[2 + 3 * j : 5 + 3 * j]
                put(reg + 12 * j, [word(sum(M[i][k] * v[k] for k in range(3))) for i in range(3)], "vectors")
        elif n == "IPG" and a[0] == 0:
            dx, dy, dz, reg = a[1], a[2], a[3], a[4] & 0xFFFF
            corner = lambda sx, sy, sz: [word(sx * dx * M[i][0] + sy * dy * M[i][1] + sz * dz * M[i][2]) for i in range(3)]
            c = [corner(1, 1, -1), corner(1, 1, 1), corner(-1, 1, 1), corner(-1, 1, -1)]
            for j in range(4):
                put(reg + 12 * j, c[j], "computed")
            for j, src in ((6, 0), (7, 1), (4, 2), (5, 3)):
                put(reg + 12 * j, [-x for x in c[src]], "negated")
        elif n == "IPG" and a[0] in (2, 8):
            p, q, reg = a[1], a[2], a[3] & 0xFFFF
            col = 2 if a[0] == 2 else 1
            h = (lambda v: v / 2**16) if exact else hi
            P = [h(p * M[i][0]) for i in range(3)]
            Q = [h(q * M[i][col]) for i in range(3)]
            diff = [sar(x - y) for x, y in zip(P, Q)]
            add = [sar(x + y) for x, y in zip(P, Q)]
            if a[0] == 2:
                writes = [(0, diff, "computed"), (1, add, "computed"), (2, [-x for x in diff], "negated"), (3, [-x for x in add], "negated")]
            else:
                writes = [(0, add, "computed"), (3, diff, "computed"), (2, [-x for x in add], "negated"), (1, [-x for x in diff], "negated")]
            for j, v, kind in writes:
                put(reg + 12 * j, v, kind)
        elif n in VEC:
            r = (a[0] & 0xFFFF) if a else 0
            got = lambda: bank.get(r, ([math.nan] * 3, None))[0]
            if n == "GETV":
                cur = list(got())
            elif n == "PUTV":
                put(r, list(cur), "putv")
            elif n == "CLRV":
                cur = [0.0] * 3
            elif n == "INTV":
                cur = [(x + y) / 2 if exact else (x + y) // 2 for x, y in zip(cur, got())]
            elif n == "ADDV":
                cur = [x + y for x, y in zip(cur, got())]
            elif n == "SUBV":
                cur = [x - y for x, y in zip(cur, got())]
            elif n == "NEGV":
                cur = [-x for x in cur]
            elif n == "SHRV":
                cur = [x / 2**r if exact or x != x else math.floor(x / 2**r) for x in cur]
            elif n == "SHLV":
                cur = [x * 2**r for x in cur]
    return bank


def tap_regs(oplist):
    """Register offsets `OP_TAP` writes (count, reg, then the anchors)."""
    out = set()
    for op in oplist:
        if op[1] == "TAP":
            a = [int(x, 16) for x in op[2:4]]
            out |= {a[1] + 12 * j for j in range(a[0])}
    return out


rows = [json.loads(l) for l in open(trace)]
pairs = []
for pre_name, post_name in (("leaf-pre", "leaf-post"), ("stand-pre", "stand-post")):
    pre = [r for r in rows if r.get("probe") == pre_name]
    post = [r for r in rows if r.get("probe") == post_name]
    pairs += list(zip(pre, post))

stats = defaultdict(lambda: defaultdict(lambda: {"pts": 0, "dc": [], "dr": [], "L": 0, "R": 0, "U": 0, "D": 0}))
draws = Counter()
words = Counter()  # (kind, matched)
why = Counter()
badorigin = Counter()
for a, b in pairs:
    es = bytes.fromhex(a["mem"]["mem:ES:0:10"])
    gyo, si = s16(es, 6), es[8]
    pos = bytes.fromhex(a["mem"]["mem:DS:0x49F2:12"])
    regs = bytes.fromhex(b["mem"]["lin:0x21280:1920"])
    scr = bytes.fromhex(b["mem"]["lin:0x229C0:192"])
    work = bytes.fromhex(b["mem"]["lin:0x24E9E:100"])

    def traced(off):
        if off < 1920:
            return [s16(regs, off + 2 * k) for k in range(5)]
        if 0x1740 <= off < 0x1800:
            return [s16(scr, off - 0x1740 + 2 * k) for k in range(5)]
        return None

    s = work[1]
    M = [[s16(work, 0x1C + 6 * i + 2 * k) for k in range(3)] for i in range(3)]
    origin = [s16(work, 0x16 + 2 * i) for i in range(3)]
    V = [[s16(work, 0x52 + 6 * i + 2 * k) / 32768 for k in range(3)] for i in range(3)]
    best = None
    cands = byhdr.get(es[2:10].hex(), [])
    for cand in cands:
        ol = ops(cand)
        seed = {}
        for r_ in tap_regs(ol):
            t = traced(r_)
            if t is not None:
                seed[r_] = list(t[:3])
        bank = replay(ol, M, s, seed, False)
        chk = [(w, v, k) for w, (v, k) in bank.items() if k != "seed" and traced(w) is not None]
        if not chk:
            continue
        ok = sum([int(x) if x == x else None for x in v] == traced(w)[:3] for w, v, k in chk)
        if best is None or ok / len(chk) > best[0]:
            best = (ok / len(chk), cand, seed, chk)
    if best is None:
        why["no candidate writes a traced register" if cands else "header matches no chunk"] += 1
        continue
    frac, cand, seed, chk = best
    for w, v, k in chk:
        words[(k, [int(x) if x == x else None for x in v] == traced(w)[:3])] += 1
    if frac < 1.0:
        why[f"{cand:#x} {round(frac, 2)}"] += 1
        continue
    draws[hex(cand)] += 1
    exact = replay(ops(cand), M, s, seed, True)
    rel = [s32(pos, 4 * i) / 65536 for i in range(3)]
    rel[1] -= gyo / 2**si
    om = [sum(V[i][k] * rel[k] for k in range(3)) for i in range(3)]
    kk = round(math.log2(abs(origin[2] / om[2]))) if abs(om[2]) > 1e-3 and origin[2] else None
    if kk is None:
        continue
    o = [v * 2**kk for v in om]
    if any(abs(t - x) > 2 for t, x in zip(origin, o)):
        badorigin[hex(cand)] += 1
        continue
    for w, v, kind in chk:
        t = traced(w)
        if w >= 0x1740:
            continue
        p = [x + y for x, y in zip(t[:3], origin)]
        x = [c + d for c, d in zip(exact[w][0], o)]
        if p[2] < 64 or x[2] < 64:
            continue
        if (160 + int(256 * p[0] / p[2]), 92 + int(256 * p[1] / p[2])) != (t[3], t[4]):
            continue
        if not (0 <= t[3] < 320 and 0 <= t[4] < 185):
            continue
        ex = (160 + int(256 * x[0] / x[2]), 92 + int(256 * x[1] / x[2]))
        for key in (hex(cand), "ALL"):
            for k2 in (kind, "any"):
                S = stats[key][k2]
                S["pts"] += 1
                S["dc"].append(256 * p[0] / p[2] - 256 * x[0] / x[2])
                S["dr"].append(256 * p[1] / p[2] - 256 * x[1] / x[2])
                S["L"] += t[3] < ex[0]
                S["R"] += t[3] > ex[0]
                S["U"] += t[4] < ex[1]
                S["D"] += t[4] > ex[1]

print(f"scenery draws traced: {len(pairs)}; reproduced in every checked register word: {sum(draws.values())}")
print("register words by writer (writer, reproduced): " + ", ".join(f"{k}: {n}" for k, n in sorted(words.items())))


def line(name, S):
    return (f"{name}: points {S['pts']} col {st.mean(S['dc']):+.3f} row {st.mean(S['dr']):+.3f}; "
            f"whole px left {S['L']} right {S['R']} up {S['U']} down {S['D']}")


order = sorted((k for k in stats if k != "ALL"), key=lambda k: -stats[k]["any"]["pts"])
for key in ["ALL"] + order:
    print(f"{key} (draws {draws.get(key, sum(draws.values()))})")
    for kind in ("any", "vectors", "computed", "negated", "putv"):
        if stats[key][kind]["pts"]:
            print("  " + line(kind, stats[key][kind]))
print("not reproduced:", sum(why.values()), why.most_common(12))
print("fitted exact origin over 2 units from the traced one (left out):", sum(badorigin.values()), dict(badorigin))
