"""Our side of BOMB's hero projection: each face-13 corner's untruncated offset, gated against #1530.

Usage: ours.py <dump dir>

<dump dir> holds `ours.jsonl` and `ours.shape.json`, written by `switches/DBG_DUMP.diff`'s test at
each whole scene tick (render tick - 1): our camera (eye, view rotation, projection) and the hero's
(`0x7F0E`) model matrix, and the shape's vertices as our decode places them.
A traced register's vertex is the shape vertex nearest the register's object point in `PLAYONE`'s
own registers (`draw⁻¹ · r · 2⁻¹⁴` metres, axes x and y negated against `[I1]`, plus the shape's lift).
Prints, per render tick #1530's `raw/corners.txt` covers, the four corners' column and row offsets
from the centre as our walk computes them (`playone_pixel`) and whether their truncation is
`corners.txt`'s corner.
"""

import json
import math
import re
import sys
from pathlib import Path

import numpy as np

HERE = Path(__file__).resolve().parent
TRACES = [HERE / "raw" / f"trace-{w}.txt" for w in ("1585", "1904", "2850")]
CORNERS_TXT = HERE.parent / "1530_face-13-fill-replay" / "raw" / "corners.txt"
CORNERS = (39, 33, 30, 37)  # face 13's corners 0..3, in corners.txt's order
SHAPE_REGISTERS = range(42)  # the hull; 42..51 are the propeller, posed by the angle bank
UNIT = 2.0**-14  # metres per register and origin unit at shift 15 (fitted in split.py's header)
FLIP = np.diag([-1.0, -1.0, 1.0])  # PLAYONE's world and object axes against [I1]
GL_TO_SCREEN = np.diag([1.0, -1.0, -1.0])  # our view axes to PLAYONE's (x right, y down, z ahead)
CENTRE = (160, 92)


def triple(line: str, label: str) -> list[int]:
    """The three integers in the parentheses after `label`."""
    m = re.search(re.escape(label) + r" \((-?\d+), (-?\d+), (-?\d+)\)", line)
    return [int(g) for g in m.groups()]


def read_traces(paths=TRACES) -> list[dict]:
    """Every traced hero frame: tick, eye (16.16 metres, PLAYONE axes), origin, matrices, registers."""
    frames = []
    for path in paths:
        frame = None
        for line in path.read_text().splitlines():
            nums = [int(n) for n in re.findall(r"-?\d+", line)]
            if line.startswith("FRAME"):
                frame = {"tick": nums[0], "regs": {}, "window": path.stem}
                frames.append(frame)
            elif frame is None:
                continue
            elif line.strip().startswith("shift"):
                frame["origin"] = np.array(triple(line, "origin"), float)
            elif line.strip().startswith(("draw", "view")):
                key = line.split()[0]
                frame[key] = np.array(nums[-9:], float).reshape(3, 3) / 32768.0
            elif line.strip().startswith("eye"):
                frame["eye"] = np.array(triple(line, "0x2A68"), float) / 65536.0
            elif re.match(r"\s+r\d+\s+x", line):
                frame["regs"][nums[0]] = {"v": np.array(nums[1:4], float), "s": (nums[4], nums[5])}
    return frames


def read_dump(folder: Path) -> tuple[list[dict], dict]:
    """Our per-tick camera and hero matrix, and the shape."""
    ticks = [json.loads(line) for line in (folder / "ours.jsonl").read_text().splitlines()]
    shape = json.loads((folder / "ours.shape.json").read_text())
    return ticks, shape


def col_major(m) -> np.ndarray:
    return np.array(m, float).reshape(4, 4).T


def our_terms(tick: dict, shape: dict) -> dict:
    """Our camera and placement in [I1] metres: view rotation (PLAYONE's view axes), eye, the
    actor's unlifted position and attitude, and the shape's lift."""
    world = col_major(tick["world"])
    attitude = world[:3, :3]
    lift = np.array([0.0, shape["ground_y_offset"] * shape["scale_factor"], 0.0])
    return {
        "V": GL_TO_SCREEN @ col_major(tick["view_rot"])[:3, :3],
        "e": np.array(tick["eye"], float),
        "P": world[:3, 3] + attitude @ lift,
        "A": attitude,
        "lift": lift,
    }


def object_point(frame: dict, reg: int) -> np.ndarray:
    """A register's point in the hero's own unlifted [I1] axes, metres: draw⁻¹ · r."""
    return FLIP @ np.linalg.solve(frame["draw"], frame["regs"][reg]["v"]) * UNIT


def vertex_for(point: np.ndarray, shape: dict) -> tuple[np.ndarray, float]:
    """Our shape vertex nearest an unlifted object point, unlifted, and its distance in metres."""
    lift = np.array([0.0, shape["ground_y_offset"] * shape["scale_factor"], 0.0])
    verts = np.array(shape["vertices"], float) - lift
    dist = np.linalg.norm(verts - point, axis=1)
    return verts[dist.argmin()], float(dist.min())


def offset(terms: dict, u: np.ndarray) -> tuple[float, float]:
    """Column and row offsets from the centre, at PLAYONE's focal 256 (ours: 1.6 · 160 and
    2.7676 · 92.5): 256 x / z of the view-space point V (P + A u - e)."""
    p = terms["V"] @ (terms["P"] + terms["A"] @ u - terms["e"])
    return 256.0 * p[0] / p[2], 256.0 * p[1] / p[2]


def pixel(off: tuple[float, float]) -> tuple[int, int]:
    return CENTRE[0] + math.trunc(off[0]), CENTRE[1] + math.trunc(off[1])


def corners_txt() -> dict[int, list[tuple[int, int]]]:
    out = {}
    for line in CORNERS_TXT.read_text().splitlines():
        m = re.match(r"OURS tick (\d+) px \d+ (.*)", line)
        if m and m.group(2) != "-":
            out[int(m.group(1))] = [tuple(map(int, c)) for c in re.findall(r"\((\d+),(\d+)\)", m.group(2))]
    return out


def main() -> None:
    ticks, shape = read_dump(Path(sys.argv[1]))
    reference = read_traces()[1]  # any hull frame: the hull is rigid
    verts = {r: vertex_for(object_point(reference, r), shape)[0] for r in CORNERS}
    by_render = {round(t["tick"]) + 1: t for t in ticks}
    rows = cols = total = 0
    worst = 0.0
    for render, want in sorted(corners_txt().items()):
        terms = our_terms(by_render[render], shape)
        offs = [offset(terms, verts[r]) for r in CORNERS]
        got = [pixel(o) for o in offs]
        total += len(CORNERS)
        rows += sum(g[1] == w[1] for g, w in zip(got, want))
        misses = [(r, o[0]) for r, o, g, w in zip(CORNERS, offs, got, want) if g[0] != w[0]]
        cols += len(CORNERS) - len(misses)
        worst = max([worst] + [abs(x - round(x)) for _, x in misses])
        cells = " ".join(f"r{r}({o[0]:+.3f},{o[1]:+.3f})" for r, o in zip(CORNERS, offs))
        verdict = "ok" if got == want else f"corners.txt {want}"
        print(f"render {render} {cells} -> {got} {verdict}")
    print(f"gate: rows {rows} of {total} corners, columns {cols} of {total}; "
          f"each column miss lies within {worst:.3f} of a column boundary")


if __name__ == "__main__":
    main()
