# ruff: noqa: T201
"""Which OP_ANIMATE cel an INTRO page's capture and our render ticks near it draw (#1548).

Run from the checkout after `mise run parity -- --films intro`:
`mise exec -- uv run python work/2026-12/1548_intro-2740-explosion-cel/cel_fit.py ORDINAL SLOT`
(249 16 for page 2740, 137 12 for page 1508).
Each cel of the slot's shape's OP_ANIMATE table is stretched as `0x7DE6` does (16.16 source steps, index 0
transparent) and slid over the page; a cel's score is the share of its opaque pixels inside the view whose
index equals the page's at the best size and top-left corner.
"""

from __future__ import annotations

import json
import os
import struct
import sys
from pathlib import Path

import numpy as np

from stunt_reel.all_archive import archive_chunks
from stunt_reel.flm_walk import SLICE_HEADER_SIZE, walk_film
from stunt_reel.parity_artifacts.store import RenderStore

ROOT = Path(__file__).resolve().parents[3]
DATA = Path(os.environ["STUNT_DATA_ROOT"])
FLM = DATA / "corpus/stisldem/VAULT/INTRO.FLM"
CAPTURE = DATA / "captures/vault-intro"
STORE = ROOT / "build/parity/ours/intro_current"
PAGE_ORDINAL, SLOT = int(sys.argv[1]), int(sys.argv[2])
VIEW_ROWS = 185
OP_ANIMATE = 0x01F8


def animate_keys() -> list[tuple[int, int, str]]:  # noqa: C901, PLR0912
    """(tick at the slice's end, word, kind) for SLOT's creates and animate keys."""
    data = FLM.read_bytes()
    out: list[tuple[int, int, str]] = []
    tick = 0
    for view in walk_film(data):
        dur = data[view.start + 2]
        pos = view.start + SLICE_HEADER_SIZE
        moves, rotates, animates = view.moves, view.rotates, view.animates
        while (tag := data[pos]) != 0xFF:
            pos += 1
            group, slot, bit = tag >> 6, tag & 0x3F, 1 << (tag & 0x3F)
            if group == 0:
                flags = data[pos]
                pos += 1
                moves = moves | bit if flags & 0x08 else moves & ~bit
                rotates = rotates | bit if flags & 0x10 else rotates & ~bit
                animates = animates | bit if flags & 0x20 else animates & ~bit
                if flags & 0x01:
                    if flags & 0x02 and slot == SLOT:
                        out.append((tick + dur, int.from_bytes(data[pos : pos + 2], "little"), "shape"))
                    pos += (2 if flags & 0x02 else 0) + (0 if flags & 0x08 else 12)
                    pos += 0 if flags & 0x10 else 6
                if slot == SLOT:
                    out.append((tick + dur, flags, "create"))
            elif group == 1:
                pos += (12 if moves >> slot & 1 else 0) + (6 if rotates >> slot & 1 else 0)
                if animates >> slot & 1:
                    if slot == SLOT:
                        out.append((tick + dur, int.from_bytes(data[pos : pos + 2], "little"), "key"))
                    pos += 2
            elif tag < 0x90 or tag >= 0xA0:
                pos += 2
            elif tag == 0x99:
                pos = data.index(b"\0", data.index(b"\0", pos) + 1) + 1
            elif tag == 0x9B:
                pos += 1
            elif tag == 0x9C:
                pos += 3
        tick += dur
    return out


def cels(shape: int) -> tuple[list[int], list[np.ndarray]]:
    """The ids and index arrays of `shape`'s first OP_ANIMATE table, from the film's archive."""
    chunks = dict(archive_chunks((CAPTURE / "archives/INTRO.ALL").read_bytes()))
    sod = chunks[shape]
    at = next(i for i in range(0, len(sod) - 10, 2) if struct.unpack_from("<H", sod, i)[0] == OP_ANIMATE)
    count = struct.unpack_from("<H", sod, at + 8)[0]
    ids = list(struct.unpack_from(f"<{count}H", sod, at + 10))
    out = []
    for cel_id in ids:
        chunk = chunks[cel_id]
        width, height, _ = struct.unpack_from("<3H", chunk, 0)
        out.append(np.frombuffer(chunk, np.uint8, width * height, 6).reshape(height, width))
    return ids, out


def fit(page: np.ndarray, cel: np.ndarray, sizes, xs, ys) -> tuple[float, int, int, int]:
    """(match share, size, x0, y0) of the best placement of `cel` on `page`."""
    height, width = cel.shape
    best = (-1.0, 0, 0, 0)
    for size in sizes:
        steps = np.arange(size)
        src = cel[(steps * ((height << 16) // size)) >> 16][:, (steps * ((width << 16) // size)) >> 16]
        for x0 in xs:
            for y0 in ys:
                rows, cols = y0 + steps, x0 + steps
                vr, vc = (rows >= 0) & (rows < VIEW_ROWS), (cols >= 0) & (cols < page.shape[1])
                s, t = src[vr][:, vc], page[rows[vr]][:, cols[vc]]
                opaque = s != 0
                share = float(((s == t) & opaque).sum() / max(opaque.sum(), 1))
                if share > best[0]:
                    best = (share, size, x0, y0)
    return best


def best_cel(page: np.ndarray, table: list[np.ndarray]) -> list[tuple[int, float, int, int, int]]:
    """Every cel's best placement on `page`, best first."""
    rows = []
    for k, cel in enumerate(table):
        share, size, x0, y0 = fit(page, cel, range(140, 280, 4), range(0, 110, 4), range(-80, 40, 4))
        rows.append((k, *fit(page, cel, range(size - 3, size + 4), range(x0 - 3, x0 + 4), range(y0 - 3, y0 + 4))))
    return sorted(rows, key=lambda r: -r[1])


def main() -> None:
    meta = json.loads((CAPTURE / "frames/meta.json").read_text())
    frame = next(f for f in meta["frames"] if f["ordinal"] == PAGE_ORDINAL)
    tag = frame["film_tick"]
    render_tick = frame["slot_clock"] - frame["slot_ticks"] + 1
    keys = animate_keys()
    shape = [v for t, v, kind in keys if kind == "shape" and t <= tag][-1]
    print(f"slot {SLOT} (shape {shape:#06x}) creates and animate keys near the page (tick at slice end):")
    for tick, value, kind in keys:
        if tag - 40 <= tick <= tag + 10 and kind != "shape":
            print(f"  {kind:6} tick {tick}  {'flags' if kind == 'create' else 'word'} {value:#06x} ({value})")
    print(f"page film_tick {tag} slot_clock {frame['slot_clock']} slot_ticks {frame['slot_ticks']}"
          f" -> render_tick {render_tick}")
    capture = np.frombuffer((CAPTURE / "frames" / frame["frame_file"]).read_bytes(), np.uint8).reshape(200, 320)
    ids, table = cels(shape)
    k, share, size, x0, y0 = best_cel(capture, table)[0]
    print(f"capture: cel {ids[k]:#06x} (index {k}) match {share:.3f} size {size} at ({x0},{y0})")
    outside = np.ones((VIEW_ROWS, 320), bool)
    outside[max(y0, 0) : y0 + size, max(x0, 0) : x0 + size] = False
    store = RenderStore(STORE)
    geometry = store.record.geometry
    for tick in range(render_tick - 3, render_tick + 4):
        page = np.frombuffer(store.frame(tick).indices, np.uint8).reshape(geometry.height, geometry.width)
        agree = float((page[:VIEW_ROWS] == capture[:VIEW_ROWS]).mean())
        rest = float((page[:VIEW_ROWS][outside] == capture[:VIEW_ROWS][outside]).mean())
        k, share, size, x0, y0 = best_cel(page, table)[0]
        print(f"ours store tick {tick}: cel {ids[k]:#06x} (index {k}) match {share:.3f} size {size}"
              f" at ({x0},{y0}); index agreement {agree:.4f}, outside the capture's square {rest:.4f}")


if __name__ == "__main__":
    main()
