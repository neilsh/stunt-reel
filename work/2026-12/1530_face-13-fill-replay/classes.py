"""Class #1498's outlier vertices (fan fit more than 1.5 levels off) by the walk refit.

Args: <vfit.py output> <wfit.py output>. Matches each face's corners by index (vfit.py's corner k
is the polygon's stream corner k, as wfit.py's is) and prints each outlier vertex with its walk
class, then the tally.
"""
import re
import sys
from collections import Counter

vf, film = {}, None
for line in open(sys.argv[1]):
    m = re.match(r"== (\w+) (\d+):", line)
    if m:
        film, tick = m.group(1), int(m.group(2))
        continue
    m = re.match(r"\s+(\d+) n=\d+ .*\|.*\|.*\| \[([^\]]*)\] \|", line)
    if m and film:
        vf[(film, tick, int(m.group(1)))] = [float(x) for x in m.group(2).split()]
cls, key = {}, None
for line in open(sys.argv[2]):
    m = re.match(r"(\w+) (\d+) ordinal (\d+):", line)
    if m:
        key = (m.group(1), int(m.group(2)), int(m.group(3)))
        continue
    m = re.match(r"\s+corner (\d+): delta (\S+) -> (agrees|level|poor fit|unsupported)", line)
    if m:
        cls.setdefault(key, {})[int(m.group(1))] = (m.group(3), m.group(2))
tally = Counter()
for (film, tick, ordinal), deltas in vf.items():
    for k, d in enumerate(deltas):
        if abs(d) > 1.5:
            c, w = cls.get((film, tick, ordinal), {}).get(k, ("not refitted", "-"))
            tally[c] += 1
            print(f"{film} {tick} ordinal {ordinal} corner {k}: fan {d:+.1f}, walk {w} -> {c}")
print(f"{sum(tally.values())} vertices: " + ", ".join(f"{n} {c}" for c, n in tally.most_common()))
