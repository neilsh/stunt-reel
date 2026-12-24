"""Sums `edges` output's vertical four-neighbour counts per film and layer class (#1638 journal).

Upper half (lo) toward/away, lower half (hi) toward/away; also counts the whole-class best dy where it gains 0.02 or more.
"""
import sys
from collections import Counter, defaultdict
film = None
y = defaultdict(lambda: [0, 0, 0, 0]); dy = defaultdict(Counter); ticks = {}
for line in open(sys.argv[1], encoding="utf-8"):
    q = line.split()
    if line.startswith("== "): film = q[1]; continue
    if not q or q[0] == "tick" or q[1] == "region" or len(q) < 3 or q[2] == "region": continue
    if "region" in q: continue
    tick, cls = int(q[0]), q[1]
    i = q.index("y:")
    vals = list(map(int, q[i + 1:i + 5]))
    key = (film, "backdrop" if cls in ("uncovered", "ocean", "terrain") else cls)
    for j in range(4): y[key][j] += vals[j]
    s = q.index("shift")
    if float(q[s + 4]) >= 0.02: dy[key][int(q[s + 2])] += 1
print("film class | y upper: toward away | lower: toward away | ours-low share | whole-class dy (gain>=0.02)")
tot = defaultdict(lambda: [0, 0, 0, 0])
for (f, c), v in sorted(y.items()):
    if c == "actor": continue
    low = v[1] + v[2]; n = sum(v)
    print(f"{f} {c} | {v[0]} {v[1]} | {v[2]} {v[3]} | {low / n if n else 0:.2f} | {sorted(dy[(f, c)].items())}")
    for j in range(4): tot[c][j] += v[j]
for c, v in tot.items():
    print(f"all {c} | {v[0]} {v[1]} | {v[2]} {v[3]} | {(v[1] + v[2]) / sum(v):.2f}")
