"""Line up our face-13 screen corners with the ones #1518 traced, and give our rows minus PLAYONE's.

Args: <corners.py output> <trace-*.txt ...>. For each traced FACE13 frame, lists the render ticks
whose four corner columns equal the traced ones (the alignment: corners move a column every 3 to 7
ticks, rows hold still), and at those ticks our rows minus the traced rows, corner by corner.
"""
import re
import sys

ours = {}
for line in open(sys.argv[1]):
    m = re.match(r"OURS tick (\d+) px \d+ (.*)", line)
    if m and m.group(2) != "-":
        ours[int(m.group(1))] = [tuple(map(int, c)) for c in re.findall(r"\((\d+),(\d+)\)", m.group(2))]
for path in sys.argv[2:]:
    for line in open(path):
        m = re.match(r"FACE13 tick (\d+) .*", line)
        if not m:
            continue
        tc = [tuple(map(int, c)) for c in re.findall(r"\((\d+),(\d+)\)", line)]
        hits = [t for t, oc in sorted(ours.items()) if [x for x, _ in oc] == [x for x, _ in tc]]
        dys = sorted({tuple(o[1] - c[1] for o, c in zip(ours[t], tc)) for t in hits})
        span = f"{hits[0]}..{hits[-1]}" if hits else "none"
        print(f"traced {m.group(1)} corners {' '.join(f'({x},{y})' for x, y in tc)} | our ticks with its columns: {span} | our rows - traced: {dys}")
