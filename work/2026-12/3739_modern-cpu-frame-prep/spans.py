"""Runs the probe build's CPU timers over spans of films on wgpu's noop backend and prints ms a frame.

usage: python3 spans.py STUNTREEL OUT_DIR NAME=FILM:FIRST:LAST:STEP[:FLAG...] ...
Each span runs REPS times (default 3), after one warm-up frame that is not counted; a cell is the
median of the runs. Run from the checkout STUNTREEL was built in, which holds data/open.
"""
import csv, os, pathlib, re, statistics, subprocess, sys

if "STUNT_EACH" in os.environ:
    sys.exit("STUNT_EACH prints each tick; run stuntreel itself for it")
exe, out, *spans = sys.argv[1:]
reps = int(os.environ.get("REPS", "3"))
table: dict[str, dict[str, float]] = {}
for span in spans:
    name, spec = span.split("=", 1)
    film, first, last, step, *flags = spec.split(":")
    ticks = list(range(int(first), int(last), int(step)))
    runs: dict[str, list[float]] = {}
    for _ in range(reps):
        done = subprocess.run(
            [exe, film, "--headless", "--software-only", "--look", "modern", "--force-open-models",
             "--width", "1280", "--height", "960", "--at-ticks", ",".join(map(str, ticks)),
             "--out-dir", str(pathlib.Path(out) / name), *flags],
            env={**os.environ, "STUNT_NOOP": "1"}, capture_output=True, text=True, check=False)
        if done.returncode:
            sys.exit(done.stderr[-2000:])
        for key, ms, n in re.findall(r"^PROBE (\S+) (\S+) (\d+)$", done.stderr, re.M):
            value = float(n) if key.startswith("count/") else float(ms)
            runs.setdefault(key, []).append(value / (len(ticks) - 1))
    table[name] = {k: statistics.median(v) for k, v in runs.items()}
    table[name]["spread/prepare"] = (max(runs["prepare"]) - min(runs["prepare"]))
keys = sorted(set().union(*table.values()))
with open(pathlib.Path(out) / "spans.csv", "w", newline="") as f:
    writer = csv.writer(f)
    writer.writerow(["span", *table])
    writer.writerows([k, *(f"{table[n].get(k, 0):.3f}" for n in table)] for k in keys)
print(f"{'':36}", *(f"{n:>13}" for n in table))
for k in keys:
    print(f"{k:36}", *(f"{table[n].get(k, 0):13.2f}" for n in table))
