"""Split the difference between our offsets of BOMB's hero registers and PLAYONE's into camera, eye, placement and shape.

Usage: split.py <dump dir>   (the dump ours.py reads)

1. The unit: our shape's vertices against PLAYONE's object points `draw⁻¹ · r` at 2⁻¹⁴ m per unit
   and its neighbours.
2. Pairing: each traced frame with an eye against our ticks by the eye, the nearest and next
   nearest distances, and the render tick's lag behind the frame's film tick label.
3. Per frame and face-13 corner, row offsets from the centre: PLAYONE's exact rational
   `256 (y + o.y) / (z + o.z)`, ours, the delta, and each term's share, our inputs replaced by
   PLAYONE's one at a time in this order: the camera's yaw and pitch with their low 4 bits
   cleared (`angle12`, the 12-bit lookup of coordinates-and-units.md section 3.4), the rest of
   PLAYONE's view matrix `0x80C0` (`view`: Q15 rounding, roll, any other angle difference), the
   eye `0x2A68` (`eye`), the actor's position from the origin (`pos`, our lift taken out), its
   attitude `0x80C0⁻¹ · 0x808A` (`att`), and the vertex (`vtx`: our decoded vertex against the
   register's object point, register rounding included). The last step lands on PLAYONE's
   value exactly.
4. Every hull register (0..41) of every paired frame: our screen point against the traced one,
   as we draw it and with PLAYONE's terms swapped in cumulatively.
5. Pairing sensitivity: how far the corners' row offsets move over five ticks either side.
"""

import math
import sys
from pathlib import Path

import numpy as np

from ours import (
    CORNERS,
    FLIP,
    SHAPE_REGISTERS,
    UNIT,
    object_point,
    offset,
    our_terms,
    pixel,
    read_dump,
    read_traces,
    vertex_for,
)

BAM = 65536 / 360


def playone_terms(frame: dict) -> dict:
    """PLAYONE's camera and placement in [I1] metres, as our_terms gives ours."""
    view, draw = frame["view"], frame["draw"]
    eye = FLIP @ frame["eye"]
    return {
        "V": view @ FLIP,
        "e": eye,
        "P": eye + FLIP @ np.linalg.solve(view, frame["origin"] * UNIT),
        "A": FLIP @ np.linalg.solve(view, draw) @ FLIP,
    }


def yaw_pitch(view: np.ndarray) -> tuple[float, float]:
    """Degrees: the view's heading and its pitch below the horizon, from its forward row."""
    f = view[2] / np.linalg.norm(view[2])
    return math.degrees(math.atan2(-f[0], f[2])), math.degrees(math.asin(-f[1]))


def view_from(yaw: float, pitch: float) -> np.ndarray:
    """A roll-free view rotation (rows right, down, forward) with that heading and pitch."""
    y, p = math.radians(yaw), math.radians(pitch)
    forward = np.array([-math.sin(y) * math.cos(p), -math.sin(p), math.cos(y) * math.cos(p)])
    right = -np.array([math.cos(y), 0.0, math.sin(y)])
    return np.array([right, np.cross(forward, right), forward])


def angle12(degrees: float) -> float:
    """The angle PLAYONE's lookup turns by: the slot word (minus this angle, as the film stores
    both view words here) with its low 4 bits cleared."""
    word = round(-degrees * BAM) % 65536 & 0xFFF0
    return -(word - 65536 if word >= 32768 else word) / BAM


def with_angle12(terms: dict) -> dict:
    yaw, pitch = yaw_pitch(terms["V"])
    return {**terms, "V": view_from(angle12(yaw), angle12(pitch))}


def pair(frames: list[dict], ticks: list[dict]) -> list[tuple[dict, int, float, float]]:
    eyes = np.array([FLIP @ np.array(t["eye"], float) for t in ticks])
    out = []
    for frame in frames:
        if "eye" not in frame:
            continue
        dist = np.sort(np.linalg.norm(eyes - frame["eye"], axis=1))
        best = int(np.linalg.norm(eyes - frame["eye"], axis=1).argmin())
        out.append((frame, best, float(dist[0]), float(dist[1])))
    return out


STEPS = ("angle12", "view", "eye", "pos", "att", "vtx")


def chain(ours: dict, theirs: dict, u_ours: np.ndarray, u_theirs: np.ndarray) -> list:
    """Offsets after each step of STEPS, starting from ours."""
    terms, u = dict(ours), u_ours
    out = [offset(terms, u)]
    for step in STEPS:
        if step == "angle12":
            terms = with_angle12(terms)
        elif step == "vtx":
            u = u_theirs
        else:
            key = {"view": "V", "eye": "e", "pos": "P", "att": "A"}[step]
            terms[key] = theirs[key]
        out.append(offset(terms, u))
    return out


def main() -> None:
    ticks, shape = read_dump(Path(sys.argv[1]))
    frames = read_traces()
    ref = frames[1]

    print("## 1. Unit: median distance from PLAYONE's object point to our nearest vertex")
    for power in (-16, -15, -14, -13, -12):
        d = [vertex_for(object_point(ref, r) * 2.0**power / UNIT, shape)[1] for r in SHAPE_REGISTERS]
        print(f"  2^{power} m/unit: {np.median(d) * 1000:.3f} mm (max {max(d) * 1000:.3f})")

    pairs = pair(frames, ticks)
    print("\n## 2. Pairing by eye (render tick = our scene tick + 1)")
    for frame, i, d0, d1 in pairs:
        render = round(ticks[i]["tick"]) + 1
        print(f"  traced {frame['tick']} -> render {render} (lag {render - frame['tick']:+d}), "
              f"eye {d0 * 1000:.2f} mm, next {d1 * 1000:.1f} mm")

    hull = [r for r in SHAPE_REGISTERS if vertex_for(object_point(ref, r), shape)[1] < 1e-3]
    print(f"  registers with a vertex of ours within 1 mm: {len(hull)} of {len(SHAPE_REGISTERS)}; "
          f"none for {[r for r in SHAPE_REGISTERS if r not in hull]}")

    print("\n## 3. Face-13 corner rows: offsets from row 92, and each term's share (rows)")
    print("  frame  corner  PLAYONE  row | ours  row | delta | " + " ".join(f"{s:>7}" for s in STEPS))
    shares = {(s, axis): [] for s in STEPS for axis in (0, 1)}
    for frame, i, _, _ in pairs:
        ours, theirs = our_terms(ticks[i], shape), playone_terms(frame)
        for r in hull:
            reg, o = frame["regs"][r]["v"], frame["origin"]
            exact = [256 * (reg[a] + o[a]) / (reg[2] + o[2]) for a in (0, 1)]
            u_theirs = object_point(frame, r)
            steps = chain(ours, theirs, vertex_for(u_theirs, shape)[0], u_theirs)
            for axis in (0, 1):
                vals = [s[axis] for s in steps]
                assert abs(vals[-1] - exact[axis]) < 1e-6, (frame["tick"], r, vals[-1], exact)
                for s, a, b in zip(STEPS, vals, vals[1:]):
                    shares[(s, axis)].append(b - a)
            if r in CORNERS:
                rows = [s[1] for s in steps]
                parts = [b - a for a, b in zip(rows, rows[1:])]
                print(f"  {frame['tick']}  r{r:<2}  {exact[1]:+8.3f} {92 + math.trunc(exact[1]):3d} | "
                      f"{rows[0]:+8.3f} {92 + math.trunc(rows[0]):3d} | {exact[1] - rows[0]:+.3f} | "
                      + " ".join(f"{v:+7.3f}" for v in parts))
    print("  each term's share over every frame and hull register, rows and columns:")
    for s in STEPS:
        r, c = shares[(s, 1)], shares[(s, 0)]
        print(f"    {s:8} rows {min(r):+.3f} to {max(r):+.3f} (mean {np.mean(r):+.3f}), "
              f"columns {min(c):+.3f} to {max(c):+.3f} (mean {np.mean(c):+.3f})")

    print("\n## 3b. Camera angles in BAM (yaw, pitch): ours, ours with angle12, PLAYONE's 0x80C0")
    for frame, i, _, _ in pairs:
        ours, theirs = our_terms(ticks[i], shape), playone_terms(frame)
        oy, op = yaw_pitch(ours["V"])
        py, pp = yaw_pitch(theirs["V"])
        print(f"  {frame['tick']}: ours ({oy * BAM:8.2f}, {op * BAM:8.2f}) angle12 "
              f"({angle12(oy) * BAM:6.0f}, {angle12(op) * BAM:6.0f}) PLAYONE ({py * BAM:8.2f}, {pp * BAM:8.2f})")

    print("\n## 4. Hull registers with a vertex: our offset minus PLAYONE's exact one, and screen points,")
    print("   with PLAYONE's terms swapped in cumulatively (our vertex kept)")
    keys = {"view": "V", "eye": "e", "pos": "P", "att": "A"}
    for upto in range(len(STEPS)):
        label = "as drawn" if upto == 0 else "+ " + ", ".join(STEPS[:upto])
        for axis, name in ((1, "rows"), (0, "columns")):
            delta, misses, edge, corner_hits = [], 0, 0.0, 0
            for frame, i, _, _ in pairs:
                terms, theirs = our_terms(ticks[i], shape), playone_terms(frame)
                for step in STEPS[:upto]:
                    terms = with_angle12(terms) if step == "angle12" else {**terms, keys[step]: theirs[keys[step]]}
                o = frame["origin"]
                for r in hull:
                    reg = frame["regs"][r]["v"]
                    exact = 256 * (reg[axis] + o[axis]) / (reg[2] + o[2])
                    ours = offset(terms, vertex_for(object_point(frame, r), shape)[0])[axis]
                    delta.append(ours - exact)
                    if math.trunc(ours) != math.trunc(exact):
                        misses += 1
                        edge = max(edge, abs(exact - round(exact)))
                    elif r in CORNERS:
                        corner_hits += 1
            print(f"  {label}, {name}: delta {min(delta):+.3f} to {max(delta):+.3f} (mean {np.mean(delta):+.3f}); "
                  f"{len(delta) - misses} of {len(delta)} on PLAYONE's {name[:-1]}"
                  + (f"; each miss's exact offset within {edge:.3f} of a boundary" if misses else "")
                  + f"; face 13's corners {corner_hits} of {len(CORNERS) * len(pairs)}")

    print("\n## 5. Corner row offsets over five ticks either side of the pairing, within the shot (rows)")
    for frame, i, _, _ in pairs:
        here = np.array(ticks[i]["eye"])
        span = [t for t in ticks
                if abs(t["tick"] - ticks[i]["tick"]) <= 5 and np.linalg.norm(np.array(t["eye"]) - here) < 1.0]
        rng = []
        for r in CORNERS:
            u = vertex_for(object_point(frame, r), shape)[0]
            vals = [offset(our_terms(t, shape), u)[1] for t in span]
            rng.append(max(vals) - min(vals))
        print(f"  {frame['tick']}: {max(rng):.3f} over {len(span)} ticks")


if __name__ == "__main__":
    main()
