"""Times probe builds of stuntreel, before and after #3759, on SZ3 ticks 5500-5599.

usage: python3 time.py BEFORE AFTER OUT.csv
Five rounds, alternating which build runs first. The first tick with dust is reported apart.
"""
import collections, os, pathlib, re, statistics, subprocess, sys

before, after, out = sys.argv[1:4]
film = pathlib.Path(os.environ["STUNT_DATA_ROOT"]) / "corpus/siarchive/Films/MultiFLM/SZilla/SZ3.FLM"


def run(exe, ticks):
    done = subprocess.run(
        [exe, film, "--headless", "--software-only", "--look", "modern", "--force-open-models",
         "--width", "320", "--height", "240", "--at-ticks", ",".join(map(str, ticks)),
         "--out-dir", "/tmp/probe-out"],
        env={**os.environ, "SCENE_ONLY": "1"}, capture_output=True, text=True, check=False)
    if "panicked" in done.stderr or done.returncode:
        sys.exit(done.stderr[-3000:])
    return done.stderr


raw = []
cells = collections.defaultdict(lambda: collections.defaultdict(list)); first = collections.defaultdict(list)
for n in range(5):
    for m in (["before","after"] if n % 2 == 0 else ["after","before"]):
        err = run({"before": before, "after": after}[m], range(5500, 5600))
        rows = collections.defaultdict(float)
        for tick, part, ns in re.findall(r"^ROW,([\d.]+),(\w+),(\d+)$", err, re.M):
            rows[float(tick), part] += int(ns)/1e6
        raw += [(n, m, t, part, round(v*1e6)) for (t, part), v in rows.items()]
        ticks = sorted({t for t,_ in rows}); print(n, m, "ticks", ticks[0], ticks[-1], len(ticks))
        for (t, part), v in rows.items():
            if t == ticks[0]: first[m, part].append(v)
            else: cells[m, part][n].append(v)
for k, d in sorted(cells.items()):
    means = [statistics.mean(v) for v in d.values()]
    print("mean", *k, f"{statistics.median(means):.3f} ({min(means):.3f}-{max(means):.3f})")
for k, v in sorted(first.items()):
    print("first", *k, f"{statistics.median(v):.3f} ({min(v):.3f}-{max(v):.3f})")
with open(out, "w") as f:
    f.write("round,build,tick,part,ns\n"); f.writelines(",".join(map(str,r))+"\n" for r in raw)
