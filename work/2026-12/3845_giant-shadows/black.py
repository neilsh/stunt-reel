"""Top 168 rows black in the capture and not in ours, per scored tick."""
import json, sys
from pathlib import Path
from stunt_reel.parity_artifacts.capture import read_capture, read_capture_palette
from stunt_reel.parity_artifacts.store import RenderStore

DATA = Path(__file__).resolve().parents[4] / "stunt-reel.data/captures"
def run(root, slug, ticks):
    cap_dir = DATA / slug / "frames"
    cap = read_capture(cap_dir)
    store = RenderStore(Path(root) / slug / "render")
    w, h = store.record.geometry.width, store.record.geometry.height
    out = {}
    for f in cap.frames:
        if f.film_tick not in ticks:
            continue
        p = Path(f.frame_file)
        if not (cap_dir / p).exists():
            p = Path("frames") / p
        raw = (cap_dir / p).read_bytes()
        pp = Path(f.palette_file)
        if not (cap_dir / pp).exists():
            pp = Path("frames") / pp
        pal = read_capture_palette(cap_dir / pp)
        cblack = [tuple(c) == (0, 0, 0) for c in pal]
        tick = f.render_tick
        if not store.holds(tick):
            out[f.film_tick] = None
            continue
        fr = store.frame(tick)
        black = [fr.palette[3 * i:3 * i + 3] == b"\0\0\0" for i in range(256)]
        n = w * 168
        assert len(raw) >= n
        bad = sum(1 for k in range(n) if cblack[raw[k]] and not black[fr.indices[k]])
        cb = sum(1 for k in range(n) if cblack[raw[k]])
        out[f.film_tick] = (100 * bad / n, 100 * cb / n)
    return out
for slug, lo, hi in [("collage4-elbarto", 4456, 5472), ("ufoact2-part01d", 7410, 7410), ("twars2-e3teaser", 8781, 8781)]:
    report = json.loads((Path(sys.argv[1]) / slug / "report" / "report.json").read_text())
    ticks = {p["film_tick"] for p in report["per_frame"] if p["scored"] and lo <= p["film_tick"] <= hi}
    r = run(sys.argv[1], slug, ticks)
    fails = {t: v for t, v in r.items() if v is None or v[0] > 10}
    print(slug, "scored ticks", len(ticks), "checked", len(r), "failing", len(fails))
    print("  named:", {t: r[t] for t in (5373, 7410, 8781) if t in r})
    print("  fails:", sorted((t, v if v is None else round(v[0], 1)) for t, v in fails.items())[:60])
    print("  worst:", max((v[0] for v in r.values() if v), default=None))
