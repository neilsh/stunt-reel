"""Sun-elevation census: film variable 13 over each film's ticks.

Usage: cp it to python/scripts/ (it imports flm_events), then
`mise exec -- uv run python python/scripts/sun_census.py <data root>/corpus` (or .FLM paths).
Elevation = asin(cos(var13 * 2pi / 65536)) degrees (light.md 1.2: var 13 is the angle from
the zenith); keys are interpolated linearly per tick, as PLAYONE does (flm.md var_set).
Prints one row per film and a corpus summary of tick-weighted elevation bins.
"""
import math, sys, re
from pathlib import Path
sys.path.insert(0, str(Path(__file__).resolve().parents[0]))
from flm_events import film_events  # noqa: E402

BINS = [(-90, 0, "night"), (0, 30, "0-30"), (30, 45, "30-45"), (45, 60, "45-60"), (60, 75, "60-75"), (75, 85, "75-85"), (85, 91, "85-90")]

def elev(v):
    return math.degrees(math.asin(max(-1, min(1, math.cos(v * math.tau / 65536)))))

def series(path):
    total, events = film_events(path.read_bytes())
    keys = []
    for tick, text in events:
        m = re.match(r"var_set 13 = (\d+)", text)
        if m:
            keys.append((tick, int(m.group(1))))
    if not keys:
        return total, [0] * max(total, 1), False
    vals = []
    for t in range(max(total, 1)):
        prev = [k for k in keys if k[0] <= t]
        nxt = [k for k in keys if k[0] > t]
        if not prev:
            vals.append(keys[0][1]); continue
        t0, v0 = prev[-1]
        if not nxt:
            vals.append(v0); continue
        t1, v1 = nxt[0]
        vals.append(v0 + (v1 - v0) * (t - t0) / (t1 - t0))
    return total, vals, True

def binof(e):
    for lo, hi, name in BINS:
        if lo <= e < hi:
            return name
    return "85-90"

files = []
for a in sys.argv[1:]:
    p = Path(a)
    files += sorted(x for x in p.rglob("*") if x.suffix.upper() == ".FLM") if p.is_dir() else [p]
corpus = {b[2]: 0 for b in BINS}
films_min = {b[2]: 0 for b in BINS}
ok = 0
for f in files:
    try:
        total, vals, has = series(f)
    except Exception as e:  # undecodable film
        print(f"{f}\tERROR {type(e).__name__}", file=sys.stderr); continue
    ok += 1
    es = [elev(v) for v in vals]
    day = [e for e in es if e >= 0]
    counts = {b[2]: 0 for b in BINS}
    for e in es:
        counts[binof(e)] += 1
    for k in counts:
        corpus[k] += counts[k]
    # lowest daytime sun the film shows (night ticks excluded)
    lowday = min(day) if day else None
    films_min[binof(lowday) if lowday is not None else "night"] += 1
    print(f"{f.name}\tticks={total}\tset13={has}\tmin_day={'' if lowday is None else f'{lowday:.1f}'}\tmax={max(es):.1f}\t" +
          " ".join(f"{k}:{counts[k]/len(es):.0%}" for k in counts if counts[k]))
T = sum(corpus.values())
print(f"\nfilms decoded {ok}")
print("tick-weighted share by sun elevation (deg): " + " ".join(f"{k}:{corpus[k]/T:.1%}" for k in corpus))
print("films by lowest daytime sun: " + " ".join(f"{k}:{films_min[k]}" for k in films_min))
