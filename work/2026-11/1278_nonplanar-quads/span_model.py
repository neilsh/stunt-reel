# ruff: noqa: T201
"""Exact 16-bit integer PLAYONE clipper (0xC50E/0xC6AF/0xC65A) + span builder (0xCA5D) + 0x7571 model (#1278)."""

from __future__ import annotations

import json
import math
import sys
from pathlib import Path

import numpy as np

ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT / "work" / "2026-11" / "1278_nonplanar-quads"))
import attr_7097_7085 as attr  # noqa: E402

from stunt_reel import all_archive, dataroot, parity_pipeline  # noqa: E402

OUT_PATH = ROOT / "work" / "2026-11" / "1278_nonplanar-quads" / "span-model-7097-7085.txt"
CX, CY = 160, 92
X_MIN, X_MAX = 0, 319
Y_MIN, Y_MAX = 0, 184


def i16(v: int) -> int:
    v &= 0xFFFF
    return v - 0x10000 if v >= 0x8000 else v


def u16(v: int) -> int:
    return v & 0xFFFF


def idiv_trunc(num32: int, den16: int) -> int:
    assert den16 != 0, "division by zero in idiv"
    q = int(math.trunc(num32 / den16))
    return i16(q)


def project_9d3a(pts_view: list[tuple[int, int, int]]) -> list[dict]:
    """Exact 0x9D3A: inputs are PLAYONE view-space ints (x', y'=-vy, z')."""
    verts = []
    for x, y, z in pts_view:
        x = i16(x)
        y = i16(y)
        z = i16(z)
        out = 0
        if z <= 0:
            out |= 0x01
        if x >= z:
            out |= 0x02
        if i16(x + z) < 0:
            out |= 0x04
        if y >= z:
            out |= 0x08
        if i16(y + z) < 0:
            out |= 0x10
        if out == 0:
            col = i16(idiv_trunc(x * 256, z) + CX)
            row = i16(idiv_trunc(y * 256, z) + CY)
        else:
            col = None
            row = None
        verts.append({"x": x, "y": y, "z": z, "out": out, "row": row, "col": col})
    return verts


def clip_edge_c6af(vp: dict, vx: dict) -> tuple[bool, tuple[int, int, int] | None]:
    """Exact 0xC6AF: clip edge from bp (outside, vp) to bx (vx). Returns (ok, (row, col, side))."""
    cl = vp["out"]
    di = 0
    ch = 0

    def step_plane(denom_val: int, num_val: int, side_id: int, update_always: bool) -> None:
        nonlocal di, ch
        si = i16(denom_val)
        dx = i16(num_val)
        if dx < 0:
            si = i16(-si)
            dx = i16(-dx)
        if si == dx:
            dx = i16(dx - 1)
        ax = u16((u16(dx) << 16) // u16(si)) if u16(si) != 0 else 0xFFFF
        if update_always or ax >= di:
            di = ax
            ch = side_id

    # bit 0 skipped by shr cl, 2 (each shr moves next bit into CF)
    if cl & 0x02:
        # 0C6C4: x' = z' (side 2 right)
        denom = (vx["z"] - vx["x"]) + (vp["x"] - vp["z"])
        num = vp["x"] - vp["z"]
        step_plane(denom, num, 2, update_always=True)
    if cl & 0x04:
        # 0C6FE: x' = -z' (side 0 left)
        denom = (vx["z"] + vx["x"]) - (vp["x"] + vp["z"])
        num = -(vp["x"] + vp["z"])
        step_plane(denom, num, 0, update_always=False)
    if cl & 0x08:
        # 0C73B: y' = z' (side 3 bottom)
        denom = (vx["z"] - vx["y"]) + (vp["y"] - vp["z"])
        num = vp["y"] - vp["z"]
        step_plane(denom, num, 3, update_always=False)
    if cl & 0x10:
        # 0C776: y' = -z' (side 1 top)
        denom = (vx["z"] + vx["y"]) - (vp["y"] + vp["z"])
        num = -(vp["y"] + vp["z"])
        step_plane(denom, num, 1, update_always=False)

    # 0C7B2 / 0C81B: shr di, 1; inc di
    di_s = i16((di >> 1) + 1)

    def interp(a_in: int, a_out: int) -> int:
        prod = i16(a_in - a_out) * di_s
        shifted = (prod << 1) & 0xFFFFFFFF
        hi = i16(shifted >> 16)
        return i16(hi + a_out)

    zc = interp(vx["z"], vp["z"])
    if zc == 0:
        # 0C883 not reachable normally; avoid zero divide
        return True, (CY, CX, ch)

    if (ch & 1) == 0:
        # Left (0) or Right (2): interpolate y', test |y'| against z'
        yc = interp(vx["y"], vp["y"])
        if vx["out"] != 0:
            if yc > zc or i16(yc + zc) < 0:
                return False, None
        row = i16(idiv_trunc(yc * 256, zc) + CY)
        col = i16((256 if ch != 0 else -256) + CX)
        return True, (row, col, ch)
    else:
        # Top (1) or Bottom (3): interpolate x', test |x'| against z'
        xc = interp(vx["x"], vp["x"])
        if vx["out"] != 0:
            if xc > zc or i16(xc + zc) < 0:
                return False, None
        col = i16(idiv_trunc(xc * 256, zc) + CX)
        row = i16((-256 if ch == 1 else 256) + CY)
        return True, (row, col, ch)


def whole_view_c88e(verts: list[dict]) -> bool:
    """Exact 0xC88E whole-view coverage check."""
    n = len(verts)
    idx_p = n - 1
    dx_p = verts[idx_p]["x"]
    found_first = False
    first_row = first_y_raw = 0
    for k in range(n):
        idx_x = k
        ax = verts[idx_x]["x"]
        if (ax ^ dx_p) & 0x8000:
            found_first = True
            # call 0xC906 between vp=idx_p and bx=idx_x
            row1, z1 = c906_cross_yz(verts[idx_p], verts[idx_x])
            first_row, first_y_raw = z1, row1  # wait: 0C8BE pushes ax(y), di(z) -> pop bx(z), pop bp(y)
            # wait carefully: after first crossing, loop continues from current bx
            start_k = k
            break
        idx_p = idx_x
    if not found_first:
        return False
    # 0C8C3: dx = verts[bx].x, look for next sign change of x
    cur_p = start_k
    dx_p = verts[cur_p]["x"]
    for step in range(1, n + 1):
        cur_x = (start_k + step) % n
        ax = verts[cur_x]["x"]
        if (ax ^ dx_p) & 0x8000:
            row2, z2 = c906_cross_yz(verts[cur_p], verts[cur_x])
            # 0C8E0: pop bx (=z1), pop bp (=y1); ax = y2, di = z2
            if ((z2 ^ z1) & 0x8000) == 0:
                return False
            if row2 >= 0 and first_y_raw >= 0:
                return True
            if row2 < 0 and first_y_raw < 0:
                return False
            # 0C8F7: sub ax, bp; imul bx; sub bx, di; idiv bx; add ax, bp; jns true
            num = i16(row2 - first_y_raw) * i16(z1)
            den = i16(z1 - z2)
            val = i16(idiv_trunc(num, den) + first_y_raw)
            return val >= 0
        cur_p = cur_x
    return False


def c906_cross_yz(vp: dict, bx: dict) -> tuple[int, int]:
    """Exact 0xC906: returns (y_cross, z_cross) at x'=0."""
    cx = vp["x"]
    di = i16(vp["x"] - bx["x"])
    yc = i16(idiv_trunc(i16(bx["y"] - vp["y"]) * cx, di) + vp["y"])
    zc = i16(idiv_trunc(i16(bx["z"] - vp["z"]) * cx, di) + vp["z"])
    return yc, zc


def clip_polygon_c50e(verts: list[dict]) -> tuple[list[tuple[int, int]], list[str]]:
    """Exact 0xC50E clipper returning [(row, col), ...] and trace notes."""
    n = len(verts)
    notes: list[str] = []
    out_pts: list[tuple[int, int]] = []
    last_exit = -1  # work:0x812C
    first_entry = -1  # work:0x812A
    or_out = 0  # work:0x812B

    def emit_corners(cl: int, ch: int) -> None:
        while True:
            ax = 256
            dx = 256
            if (cl & 2) == 0:
                ax = -256
                if cl == 0:
                    dx = -256
            elif cl == 3:
                dx = -256
            out_pts.append((i16(ax + CY), i16(dx + CX)))
            notes.append(f"corner(side {cl}->{(cl+1)&3} -> row={i16(ax+CY)},col={i16(dx+CX)})")
            cl = (cl + 1) & 3
            if cl == ch:
                break

    rem = n
    bp_idx = n - 1
    v_stream_idx = 0
    ended_at_c602 = False

    def next_v() -> int:
        nonlocal v_stream_idx
        idx = v_stream_idx % n
        v_stream_idx += 1
        return idx

    # Initial vertex check 0C539
    if verts[bp_idx]["out"] == 0:
        state = "inside_loop_emit"
        bx_idx = bp_idx
    else:
        state = "outside_loop"
        bx_idx = bp_idx

    while True:
        if state == "inside_loop_emit":
            out_pts.append((verts[bx_idx]["row"], verts[bx_idx]["col"]))
            notes.append(f"emit V{bx_idx} (row={verts[bx_idx]['row']},col={verts[bx_idx]['col']})")
            bp_idx = bx_idx
            bx_idx = next_v()
            state = "inside_check"
        elif state == "inside_check":
            if verts[bx_idx]["out"] == 0:
                rem -= 1
                if rem != 0:
                    state = "inside_loop_emit"
                else:
                    ended_at_c602 = True
                    break
            else:
                # 0C56A: Inside -> Outside
                old_bx = bx_idx
                bp_out, bx_in = old_bx, bp_idx
                ok, res = clip_edge_c6af(verts[bp_out], verts[bx_in])
                assert ok and res is not None
                row, col, ch = res
                out_pts.append((row, col))
                last_exit = ch
                notes.append(f"exit V{bx_in}->V{bp_out} side={ch} (row={row},col={col})")
                rem -= 1
                if rem == 0:
                    break
                bx_idx = bp_out
                state = "outside_loop"
        elif state == "outside_loop":
            bp_idx = bx_idx
            bx_idx = next_v()
            al = verts[bp_idx]["out"]
            or_out |= al
            if (verts[bx_idx]["out"] & al) != 0:
                rem -= 1
                if rem != 0:
                    state = "outside_loop"
                else:
                    break
            else:
                ok, res = clip_edge_c6af(verts[bp_idx], verts[bx_idx])
                if not ok:
                    notes.append(f"cross-reject V{bp_idx}->V{bx_idx}")
                    rem -= 1
                    if rem != 0:
                        state = "outside_loop"
                    else:
                        break
                else:
                    row, col, ch = res
                    if last_exit < 0:
                        first_entry = ch
                        notes.append(f"first_entry V{bp_idx}->V{bx_idx} side={ch} (row={row},col={col})")
                    else:
                        if last_exit != ch:
                            emit_corners(last_exit, ch)
                        notes.append(f"entry V{bp_idx}->V{bx_idx} side={ch} (row={row},col={col})")
                    out_pts.append((row, col))
                    state = "inside_check"

    if not ended_at_c602:
        if last_exit < 0:
            if or_out >= 0x1E and whole_view_c88e(verts):
                notes.append("whole_view_c88e -> emit all 4 CW corners")
                emit_corners(0, 0)
            else:
                return [], notes
        elif last_exit != first_entry:
            emit_corners(last_exit, first_entry)
    elif len(out_pts) == 0:
        if or_out >= 0x1E and whole_view_c88e(verts):
            notes.append("whole_view_c88e -> emit all 4 CW corners")
            emit_corners(0, 0)
        else:
            return [], notes
    return out_pts, notes


def build_spans_ca5d(poly_pts: list[tuple[int, int]]) -> dict:
    """Exact 0xCA5D + 0x7571 pixel evaluation for clipped/unclipped (row, col) polygon."""
    if not poly_pts:
        return {"status": "empty_clip", "rows": {}, "pixel_count": 0}
    n = len(poly_pts)
    ys = [p[0] for p in poly_pts]
    xs = [p[1] for p in poly_pts]
    min_y = min(ys)
    max_y = max(ys)
    min_x = min(xs)
    max_x = max(xs)
    min_y_idx = ys.index(min_y)

    c_min_x = max(min_x, X_MIN)
    c_max_x = min(max_x, X_MAX)
    if c_min_x > c_max_x:
        return {"status": "offscreen_x", "rows": {}, "pixel_count": 0}

    if min_y == max_y:
        if min_y < Y_MIN or min_y > Y_MAX:
            return {"status": "offscreen_horiz", "rows": {}, "pixel_count": 0}
        l_c = max(min_x, X_MIN)
        r_c = min(max_x, X_MAX)
        px = max(0, r_c - l_c + 1) if r_c >= l_c else 0
        return {"status": "ok", "y_top": min_y, "y_bot": min_y, "rows": {min_y: (min_x, max_x)}, "pixel_count": px}

    y_top = Y_MIN if min_y < Y_MIN else min_y
    if y_top == max_y:
        return {"status": "zero_height_after_top_clip", "rows": {}, "pixel_count": 0}
    y_bot = min(max_y, Y_MAX)
    if y_top > y_bot:
        return {"status": "offscreen_y", "rows": {}, "pixel_count": 0}

    # Double buffer 2*n entries
    buf = poly_pts + poly_pts

    def walk_side(backward: bool) -> list[int]:
        out: list[int] = []
        # si starts at second copy if backward, first copy if forward
        si = (min_y_idx + n) if backward else min_y_idx
        step = -1 if backward else +1
        edge_loaded = False
        if min_y < Y_MIN:
            while True:
                si += step
                if buf[si][0] == Y_MIN:
                    break
                if buf[si][0] > Y_MIN:
                    prev = si - step
                    dy_tot = buf[si][0] - buf[prev][0]
                    ax_s = idiv_trunc((Y_MIN - buf[prev][0]) * (buf[si][1] - buf[prev][1]), dy_tot) + buf[prev][1]
                    x0 = i16(ax_s)
                    dy = buf[si][0] - Y_MIN
                    edge_loaded = True
                    break

        if not edge_loaded:
            # 0CC84 / 0CDE6
            y0, x0 = buf[si]
            si += step
            while True:
                dy_diff = i16(y0 - buf[si][0])
                if dy_diff < 0:
                    dy = -dy_diff
                    break
                if dy_diff == 0:
                    y0, x0 = buf[si]
                    si += step
                    continue
                si += step
            bp_x = x0
        else:
            bp_x = x0

        while True:
            # 0CC9C / 0CDFB: bp_x holds x_start, buf[si] = (y_end, x_end), dy > 0
            y_end, x_end = buf[si]
            dx_signed = i16(bp_x - x_end)
            if dx_signed < 0:
                # x_start < x_end (moving RIGHTWARD)
                dx_abs = i16(-dx_signed)
                if dx_abs > dy:
                    bx_int = dx_abs // dy
                    frac = ((dx_abs % dy) << 16) // dy
                    ax = bp_x
                    dx_acc = 0
                    cx = dy
                    half_dx = frac >> 1
                    half_bx = bx_int >> 1
                    if bx_int & 1:
                        half_dx |= 0x8000
                    if not backward:
                        # Forward rightward X-major: +step/2 BEFORE loop, no dec cx, end movsw
                        dx_acc = half_dx
                        ax = i16(ax + half_bx)
                        if y_end > Y_MAX:
                            cx = cx + Y_MAX - y_end + 1
                        for _ in range(cx):
                            out.append(ax)
                            dx_acc += frac
                            ax = i16(ax + bx_int + (1 if dx_acc >= 0x10000 else 0))
                            dx_acc &= 0xFFFF
                        if y_end == Y_MAX or (y_end < Y_MAX and y_end == max_y):
                            out.append(x_end)
                            break
                        if y_end > Y_MAX:
                            break
                    else:
                        # Backward rightward X-major: stosw first, then +step/2, dec cx, end x_end - step/2
                        out.append(ax)
                        dx_acc = half_dx
                        ax = i16(ax + half_bx)
                        if y_end > Y_MAX:
                            cx = cx + Y_MAX - y_end + 1
                        cx -= 1
                        for _ in range(cx):
                            out.append(ax)
                            dx_acc += frac
                            ax = i16(ax + bx_int + (1 if dx_acc >= 0x10000 else 0))
                            dx_acc &= 0xFFFF
                        if y_end == Y_MAX or (y_end < Y_MAX and y_end == max_y):
                            sar_bx = (bx_int >> 1) - (0x8000 if (bx_int & 0x8000) else 0)
                            out.append(i16(x_end - sar_bx))
                            break
                        if y_end > Y_MAX:
                            break
                else:
                    # Bresenham |dx| <= dy, rightward
                    bx_err = dy
                    if y_end > Y_MAX:
                        cx = dy + Y_MAX - y_end + 1
                    else:
                        cx = dy
                    dx2 = dy << 1
                    bp2 = dx_abs << 1
                    ax = bp_x
                    for _ in range(cx):
                        out.append(ax)
                        bx_err -= bp2
                        if bx_err < 0:
                            bx_err += dx2
                            ax = i16(ax + 1)
                    if y_end == Y_MAX or (y_end < Y_MAX and y_end == max_y):
                        out.append(x_end)
                        break
                    if y_end > Y_MAX:
                        break
            else:
                # x_start >= x_end (moving LEFTWARD or vertical)
                dx_abs = dx_signed
                if dx_abs > dy:
                    bx_int = dx_abs // dy
                    frac = ((dx_abs % dy) << 16) // dy
                    ax = bp_x
                    dx_acc = 0
                    cx = dy
                    half_dx = frac >> 1
                    half_bx = bx_int >> 1
                    if bx_int & 1:
                        half_dx |= 0x8000
                    if backward:
                        # Backward leftward X-major: -step/2 BEFORE loop, no dec cx, end movsw
                        # 0CD3E: neg dx; sbb ax, bx
                        ax = i16(ax - half_bx - (1 if half_dx != 0 else 0))
                        dx_acc = (-half_dx) & 0xFFFF
                        if y_end > Y_MAX:
                            cx = cx + Y_MAX - y_end + 1
                        for _ in range(cx):
                            out.append(ax)
                            borrow = 1 if dx_acc < frac else 0
                            dx_acc = (dx_acc - frac) & 0xFFFF
                            ax = i16(ax - bx_int - borrow)
                        if y_end == Y_MAX or (y_end < Y_MAX and y_end == max_y):
                            out.append(x_end)
                            break
                        if y_end > Y_MAX:
                            break
                    else:
                        # Forward leftward X-major: stosw first, -step/2, dec cx, end x_end + step/2
                        out.append(ax)
                        ax = i16(ax - half_bx - (1 if half_dx != 0 else 0))
                        dx_acc = (-half_dx) & 0xFFFF
                        if y_end > Y_MAX:
                            cx = cx + Y_MAX - y_end + 1
                        cx -= 1
                        for _ in range(cx):
                            out.append(ax)
                            borrow = 1 if dx_acc < frac else 0
                            dx_acc = (dx_acc - frac) & 0xFFFF
                            ax = i16(ax - bx_int - borrow)
                        if y_end == Y_MAX or (y_end < Y_MAX and y_end == max_y):
                            out.append(i16(x_end + (bx_int >> 1)))
                            break
                        if y_end > Y_MAX:
                            break
                else:
                    # Bresenham |dx| <= dy, leftward/vertical
                    bx_err = dy
                    if y_end > Y_MAX:
                        cx = dy + Y_MAX - y_end + 1
                    else:
                        cx = dy
                    dx2 = dy << 1
                    bp2 = dx_abs << 1
                    ax = bp_x
                    for _ in range(cx):
                        out.append(ax)
                        bx_err -= bp2
                        if bx_err < 0:
                            bx_err += dx2
                            ax = i16(ax - 1)
                    if y_end == Y_MAX or (y_end < Y_MAX and y_end == max_y):
                        out.append(x_end)
                        break
                    if y_end > Y_MAX:
                        break

            # Advance to next edge starting from current (y_end, x_end) at si
            y0, x0 = buf[si]
            si += step
            while True:
                dy_diff = i16(y0 - buf[si][0])
                if dy_diff < 0:
                    dy = -dy_diff
                    break
                if dy_diff == 0:
                    y0, x0 = buf[si]
                    si += step
                    continue
                si += step
            bp_x = x0

        return out

    lefts = walk_side(backward=True)
    rights = walk_side(backward=False)
    nrows = y_bot - y_top + 1
    assert len(lefts) == nrows and len(rights) == nrows, (
        f"row count mismatch: left={len(lefts)}, right={len(rights)}, expected={nrows}"
    )
    rows: dict[int, tuple[int, int]] = {}
    px = 0
    for i in range(nrows):
        y = y_top + i
        l_raw, r_raw = lefts[i], rights[i]
        rows[y] = (l_raw, r_raw)
        l_c = X_MIN if l_raw < X_MIN else l_raw
        r_c = X_MAX if r_raw > X_MAX else r_raw
        if r_c >= l_c:
            px += r_c - l_c + 1
    return {"status": "ok", "y_top": y_top, "y_bot": y_bot, "rows": rows, "pixel_count": px}


def main() -> None:
    lines: list[str] = []

    def log(s: str = "") -> None:
        print(s)
        lines.append(s)

    root = dataroot.data_root()
    meta = json.loads((ROOT / "build" / "scratch" / "frame" / "location" / "store" / "render.json").read_text())
    ticks_cam = {fr["tick"]: fr["camera"] for fr in meta["ticks"]}

    with parity_pipeline.reference_job(root, "location") as job:
        all_p = all_archive.resolve_all(job.flm, root, job.slug, pinned=job.all_sha256)
        scn_path = root / "corpus/siarchive/Developer/SIRes/SiData/SCENERY.scn"
        pos_dos = attr.find_scenery_placements(scn_path, {1167})[1167][0]
        wpos = np.array([-float(pos_dos[0]), -float(pos_dos[1]), float(pos_dos[2])])
        regs, polys, _rejs, scale, ground_y = attr.eval_sod_polygons(all_p, 1167)

        def wpt(r: int) -> np.ndarray:
            v = regs[r]
            return wpos + np.array([v[0], v[1] + ground_y, v[2]]) * scale

        targets = [
            (7097, 0x0204),
            (7085, 0x0204),
            (7085, 0x0205),
            (7085, 0x0202),
            (7097, 0x0205),
            (7097, 0x0202),
        ]

        for tick, ifvis_id in targets:
            poly = next(p for p in polys if p["ifvis"] == ifvis_id)
            eye, right, up, fwd = attr.build_view_axes(ticks_cam[tick])
            pts_w = [wpt(r) for r in poly["regs"]]
            # Convert to PLAYONE view coords: (vx, -vy, vz)
            pts_v_f = [
                (float(np.dot(pt - eye, right)), -float(np.dot(pt - eye, up)), float(np.dot(pt - eye, fwd)))
                for pt in pts_w
            ]
            log(f"=== location {tick} shape 1167 poly ifvis=0x{ifvis_id:04X} (col={poly['color']}) ===")
            log(f"  view(x', y'=-vy, z'): {[(round(x, 3), round(y, 3), round(z, 3)) for x, y, z in pts_v_f]}")

            for unit_scale in (1, 16, 32):
                pts_v_i = [(int(round(x * unit_scale)), int(round(y * unit_scale)), int(round(z * unit_scale))) for x, y, z in pts_v_f]
                verts = project_9d3a(pts_v_i)
                clipped, notes = clip_polygon_c50e(verts)
                span = build_spans_ca5d(clipped)
                log(f"  [unit_scale={unit_scale}/m] verts={[(v['out'], v['col'], v['row']) for v in verts]}")
                if unit_scale == 32:
                    log(f"    clip notes: {notes}")
                    log(f"    clipped (row, col): {clipped}")
                rows = span["rows"]
                inv_rows = [y for y, (lr, rr) in rows.items() if min(rr, X_MAX) < max(lr, X_MIN)]
                vis_rows = [
                    (y, max(lr, X_MIN), min(rr, X_MAX))
                    for y, (lr, rr) in sorted(rows.items())
                    if min(rr, X_MAX) >= max(lr, X_MIN)
                ]
                left_off_rows = [y for y, (lr, rr) in rows.items() if rr < X_MIN]
                rl_inv_rows = [y for y, (lr, rr) in rows.items() if rr < lr]
                log(
                    f"    spans: status={span['status']} y=({span.get('y_top')},{span.get('y_bot')})"
                    f" total_rows={len(rows)} drawn_px={span['pixel_count']} drawn_rows={len(vis_rows)}"
                    f" left_of_0(rr<0)={len(left_off_rows)} inv(rr<lr)={len(rl_inv_rows)}"
                )
                if unit_scale == 32 and rows:
                    sample_ys = sorted(rows.keys())
                    picks = sorted({sample_ys[0], sample_ys[len(sample_ys) // 4], sample_ys[len(sample_ys) // 2], sample_ys[(3 * len(sample_ys)) // 4], sample_ys[-1]})
                    if 72 in rows:
                        picks.append(72)
                    if 73 in rows:
                        picks.append(73)
                    picks = sorted(set(picks))
                    log(f"    sample rows (y: L..R): {[(y, rows[y][0], rows[y][1]) for y in picks]}")
                    if vis_rows:
                        xs_d = [l for _, l, _ in vis_rows] + [r for _, _, r in vis_rows]
                        ys_d = [y for y, _, _ in vis_rows]
                        log(f"    drawn bbox: x={min(xs_d)}..{max(xs_d)}, y={min(ys_d)}..{max(ys_d)}")
                        log(f"    first/last drawn rows: {vis_rows[:3]} ... {vis_rows[-3:]}")
            log("")

    OUT_PATH.write_text("\n".join(lines), encoding="utf-8")
    print(f"Wrote {OUT_PATH.relative_to(ROOT).as_posix()}")


if __name__ == "__main__":
    main()
