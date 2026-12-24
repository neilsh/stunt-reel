"""Read an aircraft-face-corners trace (#1552) into frames of Gouraud polygons.

`frames(path)` returns a list of frames in trace order; each frame is a dict with `tick` (the film
tick at its first object), `eye` (16.16 dwords as integers) and `polys`, a list in draw order of
dicts: `obj` (the object segment), `off` (the polygon's stream offset), `base`, `count`,
`corners` [(x, y)] and `levels` [8.8] in stream order. A new frame starts when the eye changes or
an object segment repeats within the frame.
"""
import json
import struct


def words(hexs, n):
    return struct.unpack_from(f"<{n}h", bytes.fromhex(hexs))


def frames(path):
    out, cur, obj, eye, pend = [], None, None, None, None
    for line in open(path):
        r = json.loads(line)
        if r.get("type") != "hit":
            continue
        m, p = r["mem"], r["probe"]
        if p == "actor-light":
            eye = struct.unpack("<3i", bytes.fromhex(m["mem:DS:0x2A68:12"]))
        elif p == "actor-object":
            obj = r["regs"]["es"]
            if cur is None or cur["eye"] != eye or obj in cur["objs"]:
                cur = {"tick": r["film_tick"], "eye": eye, "objs": [], "polys": []}
                out.append(cur)
            cur["objs"].append(obj)
        elif p in ("gv-cols", "gv16-cols"):
            assert r["regs"]["ds"] * 16 + 0x4250 == 0x21080, "work segment moved"
            ramp = int.from_bytes(bytes.fromhex(m["mem:ES:SI:2"]), "little")
            n = ramp & 0xFF
            w = words(m["lin:0x21080:64"], 2 * n)
            pend = {"obj": r["regs"]["es"], "off": int.from_bytes(bytes.fromhex(m["lin:0x21022:2"]), "little"),
                    "base": ramp >> 8, "count": n, "corners": [(w[2 * i + 1], w[2 * i]) for i in range(n)],
                    "tick": r["film_tick"]}
        elif p in ("gv-levels", "gv16-levels"):
            assert pend is not None
            w = words(m["lin:0x21080:64"], 2 * pend["count"])
            assert [w[2 * i] for i in range(pend["count"])] == [y for _, y in pend["corners"]], "rows moved"
            pend["levels"] = [w[2 * i + 1] & 0xFFFF for i in range(pend["count"])]
            if cur is not None and pend["obj"] == obj:
                cur["polys"].append(pend)
            pend = None
    return out
