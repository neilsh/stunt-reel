"""Replay each traced scenery draw's vector ops in integers and exactly; screen offsets of PLAYONE's points."""
import json, math, struct, sys, glob, statistics as st
from collections import Counter, defaultdict
trace, opsdir, archive = sys.argv[1], sys.argv[2], sys.argv[3]
sys.path.insert(0, "python")
from stunt_reel.all_archive import archive_chunks
chunks = dict(archive_chunks(open(archive, "rb").read()))
byhdr = defaultdict(list)
for i, b in chunks.items(): byhdr[b[:8].hex()].append(i)
OPS = {}
def ops(i):
    if i not in OPS:
        p = f"{opsdir}/{i:#x}.txt"
        try: OPS[i] = [l.split() for l in open(p) if l.strip() and not l.startswith("shape")]
        except FileNotFoundError: OPS[i] = []
    return OPS[i]
s16 = lambda b, o: struct.unpack_from("<h", b, o)[0]
s32 = lambda b, o: struct.unpack_from("<i", b, o)[0]
VEC = {"GETV","PUTV","INTV","ADDV","SUBV","NEGV","SHRV","SHLV","CLRV"}
def replay(oplist, seed, exact):
    bank = dict(seed); cur = [0.0]*3; written = set()
    for op in oplist:
        n = op[1]
        if n not in VEC: continue
        a = int(op[2], 16) if len(op) > 2 else 0
        if n == "GETV": cur = list(bank.get(a, [math.nan]*3))
        elif n == "PUTV": bank[a] = list(cur); written.add(a)
        elif n == "CLRV": cur = [0.0]*3
        elif n == "INTV": o = bank.get(a, [math.nan]*3); cur = [(p+q)/2 if exact else math.floor((p+q)/2) for p, q in zip(cur, o)]
        elif n == "ADDV": cur = [p+q for p, q in zip(cur, bank.get(a, [math.nan]*3))]
        elif n == "SUBV": cur = [p-q for p, q in zip(cur, bank.get(a, [math.nan]*3))]
        elif n == "NEGV": cur = [-p for p in cur]
        elif n == "SHRV": cur = [p/2**a if exact else math.floor(p/2**a) for p in cur]
        elif n == "SHLV": cur = [p*2**a for p in cur]
    return bank, written
def readset(oplist):
    seen=set(); reads=set()
    for op in oplist:
        n=op[1]
        if n not in VEC or len(op)<3: continue
        a=int(op[2],16)
        if n=="PUTV": seen.add(a)
        elif n in ("GETV","INTV","ADDV","SUBV") and a not in seen: reads.add(a)
    return reads
rows = [json.loads(l) for l in open(trace)]
pairs = []
for pre_name, post_name in (("leaf-pre","leaf-post"),("stand-pre","stand-post")):
    pre=[r for r in rows if r.get("probe")==pre_name]; post=[r for r in rows if r.get("probe")==post_name]
    pairs += list(zip(pre, post))
stats = defaultdict(lambda: {"draws":0,"pts":0,"dc":[],"dr":[],"L":0,"R":0,"U":0,"D":0,"ok":0,"tot":0})
nomatch = Counter(); badorigin = Counter()
for a, b in pairs:
    es = bytes.fromhex(a["mem"]["mem:ES:0:10"]); gyo = s16(es, 6); si = es[8]
    pos = bytes.fromhex(a["mem"]["mem:DS:0x49F2:12"])
    regs = bytes.fromhex(b["mem"]["lin:0x21280:1920"]); scr_ = bytes.fromhex(b["mem"]["lin:0x229C0:192"])
    work = bytes.fromhex(b["mem"]["lin:0x24E9E:100"])
    def reg(off):
        if off < 1920: return [s16(regs, off+2*k) for k in range(5)]
        if 0x1740 <= off < 0x1800: return [s16(scr_, off-0x1740+2*k) for k in range(5)]
        return None
    origin=[s16(work,0x16+2*i) for i in range(3)]
    V=[[s16(work,0x52+6*i+2*k)/32768 for k in range(3)] for i in range(3)]
    best=None
    for cand in byhdr.get(es[2:10].hex(), []):
        ol = ops(cand)
        if not any(o[1]=="PUTV" for o in ol): continue
        seed = {}
        for r_ in readset(ol):
            v = reg(r_)
            if v is None: break
            seed[r_] = list(map(float, v[:3]))
        else:
            bank, written = replay(ol, seed, False)
            chk=[w for w in written if reg(w) is not None]
            ok = sum([int(x) for x in bank[w]] == reg(w)[:3] for w in chk)
            if chk and (best is None or ok/len(chk) > best[0]): best = (ok/len(chk), cand, seed, written, ok, len(chk))
    if best is None or best[0] < 1.0:
        nomatch[(tuple(hex(c) for c in byhdr.get(es[2:10].hex(), [])), round(best[0],2) if best else None)] += 1
        continue
    _, cand, seed, written, ok, tot = best
    exact, _ = replay(ops(cand), seed, True)
    rel=[s32(pos,4*i)/65536 for i in range(3)]; rel[1] -= gyo / 2**si
    om=[sum(V[i][k]*rel[k] for k in range(3)) for i in range(3)]
    k = round(math.log2(abs(origin[2]/om[2]))) if abs(om[2])>1e-3 and origin[2] else None
    if k is None: continue
    o=[v*2**k for v in om]
    if any(abs(t-x) > 2 for t, x in zip(origin, o)):
        badorigin[hex(cand)] += 1
        continue
    S=stats[hex(cand)]; S["draws"]+=1; S["ok"]+=ok; S["tot"]+=tot
    for w in written:
        r_=reg(w)
        if r_ is None or w >= 0x1740: continue
        p=[x+y for x,y in zip(r_[:3],origin)]; x=[c+d for c,d in zip(exact[w],o)]
        if p[2] < 64 or x[2] < 64: continue
        if (160+int(256*p[0]/p[2]), 92+int(256*p[1]/p[2])) != (r_[3], r_[4]): continue
        if not (0 <= r_[3] < 320 and 0 <= r_[4] < 185): continue
        ex=(160+int(256*x[0]/x[2]), 92+int(256*x[1]/x[2]))
        S["pts"]+=1; S["dc"].append(256*p[0]/p[2]-256*x[0]/x[2]); S["dr"].append(256*p[1]/p[2]-256*x[1]/x[2])
        S["L"]+=r_[3]<ex[0]; S["R"]+=r_[3]>ex[0]; S["U"]+=r_[4]<ex[1]; S["D"]+=r_[4]>ex[1]
T={"draws":0,"pts":0,"L":0,"R":0,"U":0,"D":0,"dc":[],"dr":[]}
for s,S in sorted(stats.items(), key=lambda kv:-kv[1]["pts"]):
    if not S["pts"]: continue
    print(f"{s}: draws {S['draws']} regs {S['ok']}/{S['tot']} points {S['pts']} col {st.mean(S['dc']):+.3f} row {st.mean(S['dr']):+.3f}; whole px left {S['L']} right {S['R']} up {S['U']} down {S['D']}")
    for kk in ("draws","pts","L","R","U","D"): T[kk]+=S[kk]
    T["dc"]+=S["dc"]; T["dr"]+=S["dr"]
print(f"ALL: draws {T['draws']} points {T['pts']} col {st.mean(T['dc']):+.3f} row {st.mean(T['dr']):+.3f}; left {T['L']} right {T['R']} up {T['U']} down {T['D']}")
print("unmatched draws:", sum(nomatch.values()), nomatch.most_common(8))
print("draws whose fitted exact origin is over 2 units from the traced one (left out):", sum(badorigin.values()), dict(badorigin))
