"""Splits a .cpuprofile of prof.cjs --mode cpu: ms a frame by function, self and inclusive.

usage: python3 cpuprofile.py FILE.cpuprofile FRAMES [ROWS]
"""
import collections, json, re, sys

p = json.load(open(sys.argv[1], encoding="utf-8"))
frames, rows = int(sys.argv[2]), int(sys.argv[3]) if len(sys.argv) > 3 else 25
nodes = {n["id"]: n for n in p["nodes"]}
parent = {c: n["id"] for n in p["nodes"] for c in n.get("children", ())}
own = collections.Counter()
for node, us in zip(p["samples"], p["timeDeltas"]):
    own[node] += us


def name(i):
    n = re.sub(r"::h[0-9a-f]{16}$|^\d+\.", "", nodes[i]["callFrame"]["functionName"]) or "(anonymous)"
    return n if len(n) < 110 else n[:110]


self_ms, total = collections.Counter(), collections.Counter()
for i, us in own.items():
    self_ms[name(i)] += us
    seen = set()
    while i is not None:
        if name(i) not in seen:
            seen.add(name(i))
            total[name(i)] += us
        i = parent.get(i)
for title, table in (("inclusive", total), ("self", self_ms)):
    print(title, "ms a frame")
    for n, us in table.most_common(rows):
        print(f"  {us / 1000 / frames:7.2f}  {n}")
