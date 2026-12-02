"""Read an aircraft-flat-spans trace (#1628) into frames of actor primitives in draw order.

`frames(path)` returns a list of frames in trace order, as #1552's `tracefile.py` splits them
(a new frame when the eye changes or an actor object repeats); each frame is a dict with `tick`,
`eye`, `objs` and `prims`, the actor objects' primitives in hit order:

- `{"kind": "gouraud", "obj", "off", "base", "count", "corners", "levels"}` as #1552's reader;
- `{"kind": "flat", "obj", "probe", "colour", "x0", "x1", "y0", "y1", "rows"}`, `rows` a dict
  `{y: (left, right)}` from the span table, both ends inclusive, `None` when it has no row or more
  rows than the capture holds, and `link` the fifth word, the offset of a further table the filler
  `0x7571` draws in the same call (`0x7588`, `0x75C7`), which this capture does not follow;
- `{"kind": "line" | "dot", "obj", "probe", "regs"}` with the driver call's registers.

Only primitives whose `ES` is the current actor object are kept; scenery is dropped.
"""
import json
import struct

FLAT = ("flat-8010", "flat-8010-shadow", "flat-8040", "flat-8040-shadow", "flat-8069")
LINE = {"line": "line", "line-shadow": "line", "dot": "dot"}


def words(hexs, n):
    return struct.unpack_from(f"<{n}h", bytes.fromhex(hexs))


def table(hexs):
    """The span table's header and rows, or None when it is not one."""
    raw = bytes.fromhex(hexs)
    x0, x1, y0, y1, link = struct.unpack_from("<4hH", raw)
    n = y1 - y0 + 1
    head = {"x0": x0, "x1": x1, "y0": y0, "y1": y1, "link": link}
    if n < 1 or 10 + 4 * n > len(raw):
        return {**head, "rows": None}
    return {**head, "rows": {y0 + i: struct.unpack_from("<2h", raw, 10 + 4 * i) for i in range(n)}}


def frames(path):
    out, cur, obj, eye, pend = [], None, None, None, None
    for line in open(path):
        r = json.loads(line)
        if r.get("type") != "hit":
            continue
        m, p, es = r["mem"], r["probe"], r["regs"]["es"]
        if p == "actor-light":
            eye = struct.unpack("<3i", bytes.fromhex(m["mem:DS:0x2A68:12"]))
        elif p == "actor-object":
            obj = es
            if cur is None or cur["eye"] != eye or obj in cur["objs"]:
                cur = {"tick": r["film_tick"], "eye": eye, "objs": [], "prims": []}
                out.append(cur)
            cur["objs"].append(obj)
        elif cur is None or es != obj:
            continue
        elif p in ("gv-cols", "gv16-cols"):
            ramp = int.from_bytes(bytes.fromhex(m["mem:ES:SI:2"]), "little")
            n = ramp & 0xFF
            w = words(m["lin:0x21080:64"], 2 * n)
            pend = {"kind": "gouraud", "obj": es, "off": int.from_bytes(bytes.fromhex(m["lin:0x21022:2"]), "little"),
                    "base": ramp >> 8, "count": n, "corners": [(w[2 * i + 1], w[2 * i]) for i in range(n)]}
        elif p in ("gv-levels", "gv16-levels"):
            if pend is None:  # armed between a polygon's two hits
                continue
            w = words(m["lin:0x21080:64"], 2 * pend["count"])
            assert [w[2 * i] for i in range(pend["count"])] == [y for _, y in pend["corners"]], "rows moved"
            pend["levels"] = [w[2 * i + 1] & 0xFFFF for i in range(pend["count"])]
            cur["prims"].append(pend)
            pend = None
        elif p in FLAT:
            t = table(m["mem:DS:SI:810"])
            cur["prims"].append({"kind": "flat", "obj": es, "probe": p, "colour": r["regs"]["cx"] & 0xFF, **t})
        elif p in LINE:
            cur["prims"].append({"kind": LINE[p], "obj": es, "probe": p, "regs": r["regs"]})
    return out


def paint(prims, walk):
    """{(x, y): (index, prim position)} painted in draw order; Gouraud through `walk.fill`."""
    out = {}
    for i, p in enumerate(prims):
        if p["kind"] == "gouraud":
            for px, v in walk.fill(list(zip(p["corners"], p["levels"]))).items():
                out[px] = (v >> 8, i)
        elif p["kind"] == "flat" and p["rows"]:
            for y, (lft, rgt) in p["rows"].items():
                for x in range(lft, rgt + 1):
                    out[(x, y)] = (p["colour"], i)
    return out
