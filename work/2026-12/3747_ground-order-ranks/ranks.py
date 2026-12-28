"""Times the ground ranks before and after #3747 on spans of films and prints ms a frame.

usage: python3 ranks.py STUNTREEL OUT.csv [ROUNDS]
STUNTREEL is a release build of probe.patch, which runs both on each tick and stops if they
differ. Odd rounds run the old one first. The first tick of a run fills caches: it is in the CSV
and not in the table. A cell is the median of the rounds' means (lowest-highest).
"""
import collections, csv, os, pathlib, re, statistics, subprocess, sys

exe, out = sys.argv[1:3]
rounds = int(sys.argv[3]) if len(sys.argv) > 3 else 5
data = pathlib.Path(os.environ["STUNT_DATA_ROOT"])
films = data / "corpus/siarchive/Films"
SPANS = {
    "POLICE 0-499": (films / "FLMOnly/POLICE.FLM", range(0, 500, 10)),
    "LOCATION 1300-1399": (data / "builds/patch3/VAULT/LOCATION.FLM", range(1300, 1400, 4)),
    "SZ3 5500-5599": (films / "MultiFLM/SZilla/SZ3.FLM", range(5500, 5600)),
    "SZ3 6180-6279": (films / "MultiFLM/SZilla/SZ3.FLM", range(6180, 6280, 4)),
}
rows = []
for number in range(rounds):
    for span, (film, ticks) in SPANS.items():
        env = {**os.environ, "SCENE_ONLY": "1"}
        if number % 2:
            env["OLD_FIRST"] = "1"
        done = subprocess.run(
            [exe, film, "--headless", "--software-only", "--look", "modern", "--force-open-models",
             "--width", "320", "--height", "240", "--at-ticks", ",".join(map(str, ticks)),
             "--out-dir", "/tmp/ranks-out"],
            env=env, capture_output=True, text=True, check=False)
        found = re.findall(r"^ROW,(.+?),(\w+),(\d+)$", done.stderr, re.M)
        if "panicked" in done.stderr or len({key for key, _, _ in found}) != len(ticks):
            sys.exit(done.stderr[-2000:])
        rows += [(number, span, int(re.sub(r"\D", "", key)), part, int(ns))
                 for key, part, ns in found if part != "skip"]
with open(out, "w", newline="") as f:
    writer = csv.writer(f)
    writer.writerow(["round", "span", "tick", "part", "ns"])
    writer.writerows(rows)


def column(span: str, tick: int) -> str:
    if not span.startswith("SZ3 5500"):
        return span
    return "SZ3 5501-5547" if tick < 5548 else "SZ3 5548" if tick == 5548 else "SZ3 5549-5599"


cells = collections.defaultdict(lambda: collections.defaultdict(list))
for number, span, tick, part, ns in rows:
    if tick != SPANS[span][1][0]:
        cells[part, column(span, tick)][number].append(ns / 1e6)
columns = list(dict.fromkeys(c for _, c in cells))
print("part", *columns, sep=" | ")
for part in dict.fromkeys(p for p, _ in cells):
    means = [[statistics.mean(v) for v in cells[part, c].values()] or [0.0] for c in columns]
    print(part, *(f"{statistics.median(m):.3f} ({min(m):.3f}-{max(m):.3f})" for m in means), sep=" | ")
