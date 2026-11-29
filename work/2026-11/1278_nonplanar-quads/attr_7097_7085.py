# ruff: noqa: T201
"""Attribute upper-left index 77 at LOCATION 7097 and shape 1167 diffs at LOCATION 7085 (#1278)."""

from __future__ import annotations

import json
import math
import struct
import subprocess
import sys
from collections import Counter
from compression import zstd
from pathlib import Path

import numpy as np

ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT / "python" / "scripts"))
import parity_probe  # noqa: E402

from stunt_reel import all_archive, dataroot, parity_pipeline  # noqa: E402
from stunt_reel.matched_frames import Reference  # noqa: E402
from stunt_reel.parity_artifacts import RenderStore  # noqa: E402
from stunt_reel.parity_artifacts.capture import read_capture  # noqa: E402

W, H, VIEW_H = 320, 200, 185
EXE = str(ROOT / "target" / "release" / "stuntreel.exe")
OUT_TEXT = ROOT / "work" / "2026-11" / "1278_nonplanar-quads" / "attribution-7097-7085.txt"

SOD_SCALE_TABLE = [
    10.0,
    5.0,
    5.0 / 2.0,
    5.0 / 4.0,
    5.0 / 8.0,
    5.0 / 16.0,
    5.0 / 32.0,
    5.0 / 64.0,
    5.0 / 128.0,
    5.0 / 256.0,
    5.0 / 512.0,
    5.0 / 1024.0,
    5.0 / 2048.0,
    5.0 / 4096.0,
    5.0 / 8192.0,
    5.0 / 16384.0,
    5.0 / 32768.0,
    5.0 / 65536.0,
]


def quat_rotate(axis: np.ndarray, angle: float, v: np.ndarray) -> np.ndarray:
    half = 0.5 * angle
    s = math.sin(half)
    c = math.cos(half)
    u = axis * s
    return v + 2.0 * np.cross(u, np.cross(u, v) + c * v)


def build_view_axes(cam: dict) -> tuple[np.ndarray, np.ndarray, np.ndarray, np.ndarray]:
    eye = np.array(cam["eye"], dtype=float)
    target = np.array(cam["target"], dtype=float)
    fwd = target - eye
    fwd /= np.linalg.norm(fwd)
    up = np.array([0.0, 1.0, 0.0], dtype=float)
    if abs(float(np.dot(fwd, up))) > 0.9999:
        up = np.array([0.0, 0.0, 1.0], dtype=float)
    roll = float(cam["roll_radians"])
    if abs(roll) > 1e-4:
        up = quat_rotate(fwd, roll, up)
    right = np.cross(fwd, up)
    right /= np.linalg.norm(right)
    cam_up = np.cross(right, fwd)
    return eye, right, cam_up, fwd


def find_scenery_placements(scn_path: Path, target_ids: set[int]) -> dict[int, list[tuple[int, int, int]]]:
    words = struct.unpack(f"<{len(scn_path.read_bytes()) // 4}I", scn_path.read_bytes())

    def i16(v: int) -> int:
        v &= 0xFFFF
        return v - 0x10000 if v >= 0x8000 else v

    hits: dict[int, list[tuple[int, int, int]]] = {sid: [] for sid in target_ids}

    def walk(ni: int, cx: int, cy: int, cz: int) -> None:
        while ni and ni < len(words):
            op = words[ni]
            if op == 0:
                cx += i16(words[ni + 1])
                cy += i16(words[ni + 2])
                cz += i16(words[ni + 3])
                ni = words[ni + 4] // 2
            elif op == 2:
                ni = words[ni + 4] // 2
            elif op in (4, 6, 8, 16, 18):
                walk(words[ni + 1] // 2, cx, cy, cz)
                ni = words[ni + 2] // 2
            elif op == 10:
                obj = words[ni + 1]
                if obj in target_ids:
                    hits[obj].append((cx, cy, cz))
                return
            elif op == 12:
                walk(words[ni + 6] // 2, cx, cy, cz)
                ni = words[ni + 7] // 2
            elif op == 14:
                ni = words[ni + 1] // 2
            elif op == 20:
                k = ni + 1
                while k < len(words) and words[k]:
                    walk(words[k] // 2, cx, cy, cz)
                    k += 1
                return
            elif op == 22:
                cx += i16(words[ni + 1])
                cz += i16(words[ni + 2])
                ni = words[ni + 3] // 2
            else:
                return

    walk(1, 0, 0, 0)
    return hits


def read_all_chunk(all_path: Path, shape_id: int) -> bytes:
    for cid, payload in all_archive.archive_chunks(all_path.read_bytes()):
        if cid == shape_id and payload[:2] == b"\x0c\x00":
            return payload
    raise KeyError(f"MODEL_{shape_id:04X}.SOD")


def eval_sod_polygons(
    all_path: Path, shape_id: int
) -> tuple[dict[int, np.ndarray], list[dict], dict[int, tuple[int, int, int]], float, float]:
    sod_bytes = read_all_chunk(all_path, shape_id)
    magic, bbox, ground_y_raw, flags_scale, _col = struct.unpack_from("<HhHhH", sod_bytes, 0)
    assert magic == 0x000C
    scale_idx = flags_scale & 0xFF
    scale = SOD_SCALE_TABLE[scale_idx] / 10.0
    trace_txt = subprocess.check_output(
        [EXE, "sod-trace", "--archive", str(all_path), "--shape", str(shape_id)], text=True
    )
    regs: dict[int, np.ndarray] = {}
    cur = np.zeros(3)
    cur_color = 0
    cur_ifvis: int | None = None
    rejs: dict[int, tuple[int, int, int]] = {}
    polys: list[dict] = []
    for line in trace_txt.splitlines():
        parts = line.split()
        if len(parts) < 2:
            continue
        off_str, op, args_p = parts[0], parts[1], parts[2:]
        if op == "IPG" and args_p[0] == "0000":
            dx, dy, dz, reg = [int(a, 16) for a in args_p[1:5]]
            for i, (x, y, z) in enumerate(
                [
                    (+dx, +dy, -dz),
                    (+dx, +dy, +dz),
                    (-dx, +dy, +dz),
                    (-dx, +dy, -dz),
                    (+dx, -dy, -dz),
                    (+dx, -dy, +dz),
                    (-dx, -dy, +dz),
                    (-dx, -dy, -dz),
                ]
            ):
                regs[reg + i * 12] = np.array([-x, -y, z], dtype=float)
        elif op == "GETV":
            cur = regs[int(args_p[0], 16)].copy()
        elif op == "INTV":
            cur = 0.5 * (cur + regs[int(args_p[0], 16)])
        elif op == "PUTV":
            regs[int(args_p[0], 16)] = cur.copy()
        elif op == "NEGV":
            cur = -cur
        elif op == "ADDV":
            cur = cur + regs[int(args_p[0], 16)]
        elif op == "SUBV":
            cur = cur - regs[int(args_p[0], 16)]
        elif op == "SHLV":
            cur = cur * (2 ** int(args_p[0], 16))
        elif op == "SHRV":
            cur = cur / (2 ** int(args_p[0], 16))
        elif op == "REJ":
            first = int(args_p[0], 16)
            cnt = int(args_p[1], 16)
            triples = [int(a, 16) for a in args_p[2:]]
            for i in range(cnt):
                rejs[first + i] = (triples[3 * i], triples[3 * i + 1], triples[3 * i + 2])
        elif op == "IFVIS":
            cur_ifvis = int(args_p[0], 16)
        elif op == "RETURN":
            cur_ifvis = None
        elif op == "COLOR":
            cur_color = int(args_p[0], 16)
        elif op == "POLYZ":
            cnt = int(args_p[0], 16)
            vs = [int(a, 16) for a in args_p[1 : 1 + cnt]]
            polys.append(
                {
                    "offset": int(off_str, 16),
                    "ifvis": cur_ifvis,
                    "color": cur_color,
                    "regs": vs,
                }
            )
    return regs, polys, rejs, scale, float(ground_y_raw)


def main() -> None:
    lines: list[str] = []

    def log(s: str = "") -> None:
        print(s)
        lines.append(s)

    root = dataroot.data_root()
    store_dir = ROOT / "build" / "scratch" / "frame" / "location" / "store"
    store = RenderStore(store_dir)
    meta = json.loads((store_dir / "render.json").read_text(encoding="utf-8"))
    ticks_cam = {fr["tick"]: fr["camera"] for fr in meta["ticks"]}

    raw_shapes = zstd.decompress((store_dir / "shapes.zst").read_bytes())
    shapes_all = np.frombuffer(raw_shapes, dtype="<u2")
    stored_ticks = store.ticks()

    with parity_pipeline.reference_job(root, "location") as job:
        cap = read_capture(job.capture)
        all_p = all_archive.resolve_all(job.flm, root, job.slug, pinned=job.all_sha256)
        ref = Reference(job.capture, store)
        found, _ = parity_probe.locate(cap, [7085, 7097])

        def get_frame(tick: int) -> tuple[np.ndarray, np.ndarray, np.ndarray, np.ndarray]:
            f = next(fr for fr in cap.frames if fr.film_tick == tick)
            m = ref.match(found[tick], f.render_tick)
            c = np.frombuffer(m.capture_indices(), dtype=np.uint8)[: W * H].reshape(H, W)[:VIEW_H]
            o = np.frombuffer(m.page.indices, dtype=np.uint8)[: W * H].reshape(H, W)[:VIEW_H]
            lay = np.asarray(m.page.layers, dtype=np.uint16)[: W * H].reshape(H, W)[:VIEW_H]
            row = stored_ticks.index(f.render_tick)
            shp = shapes_all[row * W * H : (row + 1) * W * H].reshape(H, W)[:VIEW_H]
            return c, o, lay, shp

        # --- 1. Tick 7097 upper-left index 77 ---
        c97, o97, lay97, shp97 = get_frame(7097)
        c77 = c97 == 77
        cy, cx = np.where(c77)
        log(f"[location 7097 capture index 77]: count={int(c77.sum())}, box=({cx.min()},{cy.min()})..({cx.max()},{cy.max()})")

        cap_77_attr = Counter()
        for layer, shp_val, o_idx in zip(lay97[c77].tolist(), shp97[c77].tolist(), o97[c77].tolist()):
            cap_77_attr[(layer, int(shp_val) - 1 if shp_val > 0 else None, o_idx)] += 1
        log("  capture index-77 pixels broken down by (our_layer, our_shape_id, our_idx):")
        for (layer, sid, o_idx), cnt in cap_77_attr.most_common(20):
            log(f"    count={cnt:4d}  layer={layer}  shape_id={sid}  our_idx={o_idx}")

        # Check all shapes present in upper-left box x=0..160, y=0..60
        ul_mask = np.zeros_like(c77)
        ul_mask[0:60, 0:160] = True
        ul_1167 = int((ul_mask & (shp97 == 1168)).sum())
        log(f"  shape 1167 pixels anywhere in x=0..159, y=0..59 at 7097: {ul_1167}")
        if ul_1167:
            uy, ux = np.where(ul_mask & (shp97 == 1168))
            log(f"    bbox=({ux.min()},{uy.min()})..({ux.max()},{uy.max()}) our_indices={Counter(o97[ul_mask & (shp97 == 1168)].tolist()).most_common()}")
            ov_y, ov_x = np.where(c77 & (shp97 == 1168))
            if len(ov_x):
                log(f"    overlap cap==77 & shape==1167: count={len(ov_x)}, bbox=({ov_x.min()},{ov_y.min()})..({ov_x.max()},{ov_y.max()})")

        o77 = o97 == 77
        log(f"  our index-77 pixels total={int(o77.sum())}, broken down by (our_layer, our_shape_id, cap_idx):")
        o77_attr = Counter()
        for layer, shp_val, c_idx in zip(lay97[o77].tolist(), shp97[o77].tolist(), c97[o77].tolist()):
            o77_attr[(layer, int(shp_val) - 1 if shp_val > 0 else None, c_idx)] += 1
        for (layer, sid, c_idx), cnt in o77_attr.most_common(20):
            log(f"    count={cnt:4d}  layer={layer}  shape_id={sid}  cap_idx={c_idx}")

        # --- 2. Tick 7085 shape 1167 attribution ---
        c85, o85, lay85, shp85 = get_frame(7085)
        m1167_85 = shp85 == 1168
        d1167_85 = m1167_85 & (o85 != c85)
        dy85, dx85 = np.where(d1167_85)
        log(
            f"\n[location 7085 shape 1167]: total_px={int(m1167_85.sum())},"
            f" diff_px={int(d1167_85.sum())},"
            f" diff_bbox=({dx85.min()},{dy85.min()})..({dx85.max()},{dy85.max()})"
        )
        pairs85 = Counter()
        for ov, cv in zip(o85[d1167_85].tolist(), c85[d1167_85].tolist()):
            pairs85[(ov, cv)] += 1
        log("  shape 1167 differing pixels at 7085 by (our_idx, cap_idx):")
        for (ov, cv), cnt in pairs85.most_common(20):
            sub_y, sub_x = np.where(d1167_85 & (o85 == ov) & (c85 == cv))
            log(
                f"    count={cnt:4d}  our_idx={ov:3d}  cap_idx={cv:3d}"
                f"  bbox=({sub_x.min()},{sub_y.min()})..({sub_x.max()},{sub_y.max()})"
            )

        # Also check all index-77 pixels at 7085 by shape
        o85_77 = Counter(
            (int(s) - 1 if s > 0 else None, int(c))
            for s, c in zip(shp85[o85 == 77].tolist(), c85[o85 == 77].tolist())
        )
        log(f"  our index-77 at 7085 by (shape_id, cap_idx): {o85_77.most_common(10)}")
        c85_77 = Counter(
            (int(s) - 1 if s > 0 else None, int(o))
            for s, o in zip(shp85[c85 == 77].tolist(), o85[c85 == 77].tolist())
        )
        log(f"  capture index-77 at 7085 by (shape_id, our_idx): {c85_77.most_common(10)}")

        # --- 3. Scenery placement & VM geometry of shape 1167 (and upper-left shapes at 7097) ---
        scn_path = root / "corpus/siarchive/Developer/SIRes/SiData/SCENERY.scn"
        ul_shapes = {sid for (_, sid, _), _ in cap_77_attr.most_common(10) if sid is not None} | {1167}
        placements = find_scenery_placements(scn_path, ul_shapes)
        log(f"\n[SCENERY.scn placements for {sorted(ul_shapes)}]:")
        for sid in sorted(ul_shapes):
            log(f"  shape {sid} (0x{sid:04X}): DOS={placements[sid]}")

        # Check shape 1167 header & polygons at 7085 and 7097
        regs, polys, rejs, scale, ground_y = eval_sod_polygons(all_p, 1167)
        # Note: canyon_measure.py used yoff = 1600.0 (matching ground_y_raw=1600 in MODEL_048F)
        log(f"\n[MODEL_048F (1167) header & polygons]: scale={scale}, ground_y_raw={ground_y}, poly_count={len(polys)}")
        pos_dos = placements[1167][0]
        wpos = np.array([-float(pos_dos[0]), -float(pos_dos[1]), float(pos_dos[2])])

        def wpt(r: int) -> np.ndarray:
            v = regs[r]
            return wpos + np.array([v[0], v[1] + ground_y, v[2]]) * scale

        for tick in (7085, 7097):
            eye, right, up, fwd = build_view_axes(ticks_cam[tick])
            log(f"\n  [tick {tick} shape 1167 polygon projection]:")
            for p in polys:
                pts_w = [wpt(r) for r in p["regs"]]
                # planarity
                pn = np.cross(pts_w[1] - pts_w[0], pts_w[2] - pts_w[0])
                nlen = float(np.linalg.norm(pn))
                max_dev = 0.0
                if nlen > 1e-6 and len(pts_w) >= 4:
                    u = pn / nlen
                    max_dev = max(abs(float(np.dot(pt - pts_w[0], u))) for pt in pts_w[3:])
                longest_edge = max(
                    float(np.linalg.norm(pts_w[(i + 1) % len(pts_w)] - pts_w[i]))
                    for i in range(len(pts_w))
                )
                rej_dot = None
                if p["ifvis"] in rejs:
                    ra, rb, rc = (wpt(r) for r in rejs[p["ifvis"]])
                    rej_dot = float(np.dot(np.cross(ra - rb, rc - rb), rb - eye))
                pts_v = [
                    (
                        float(np.dot(pt - eye, right)),
                        float(np.dot(pt - eye, up)),
                        float(np.dot(pt - eye, fwd)),
                    )
                    for pt in pts_w
                ]
                pts_s = [
                    (160.0 + 256.0 * vx / vz, 92.5 - 256.0 * vy / vz) if vz > 0 else (float("nan"), float("nan"))
                    for vx, vy, vz in pts_v
                ]

                def area2(a: tuple[float, float], b: tuple[float, float], c: tuple[float, float]) -> float:
                    return (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])

                fan0_areas = [area2(pts_s[0], pts_s[i], pts_s[i + 1]) for i in range(1, len(pts_s) - 1)]
                fan1_areas = (
                    [area2(pts_s[1], pts_s[i], pts_s[(i + 1) % len(pts_s)]) for i in range(2, len(pts_s))]
                    if len(pts_s) >= 4
                    else []
                )
                # Print all visible or non-planar or color 77/79/81 polygons
                if (rej_dot is None or rej_dot < 0) or max_dev > 0.01 or p["color"] in (77, 79, 81):
                    log(
                        f"    off=0x{p['offset']:04X} ifvis=0x{p['ifvis']:04X} col={p['color']:3d}"
                        f" n={len(pts_w)} dev={max_dev:.3f}m ({100*max_dev/longest_edge:.2f}%)"
                        f" rej={rej_dot:+.1f} fan0={[round(a, 1) for a in fan0_areas]}"
                        f" fan1={[round(a, 1) for a in fan1_areas]}"
                    )
                    if p["ifvis"] in (0x0202, 0x0204, 0x0205, 0x0207) or max_dev > 0.1:
                        log(f"      view={[(round(vx,2), round(vy,2), round(vz,2)) for vx,vy,vz in pts_v]}")
                        log(f"      scr ={[(round(sx,1), round(sy,1)) for sx,sy in pts_s]}")

        # Check shape 1156 (0x0484) COLOR 004D (77) polygons at tick 7097
        regs56, polys56, rejs56, scale56, gy56 = eval_sod_polygons(all_p, 1156)
        pos56 = placements[1156][0]
        wpos56 = np.array([-float(pos56[0]), -float(pos56[1]), float(pos56[2])])
        eye97, right97, up97, fwd97 = build_view_axes(ticks_cam[7097])
        log(f"\n[MODEL_0484 (1156) COLOR 77 polygons at tick 7097]: scale={scale56}, gy={gy56}")
        for p in polys56:
            if p["color"] != 77:
                continue
            pts_w = [wpos56 + np.array([regs56[r][0], regs56[r][1] + gy56, regs56[r][2]]) * scale56 for r in p["regs"]]
            rej_dot = None
            if p["ifvis"] in rejs56:
                ra, rb, rc = (wpos56 + np.array([regs56[r][0], regs56[r][1] + gy56, regs56[r][2]]) * scale56 for r in rejs56[p["ifvis"]])
                rej_dot = float(np.dot(np.cross(ra - rb, rc - rb), rb - eye97))
            pts_v = [(float(np.dot(pt - eye97, right97)), float(np.dot(pt - eye97, up97)), float(np.dot(pt - eye97, fwd97))) for pt in pts_w]
            pts_s = [(160.0 + 256.0 * vx / vz, 92.5 - 256.0 * vy / vz) if vz > 0 else (float("nan"), float("nan")) for vx, vy, vz in pts_v]
            log(f"  off=0x{p['offset']:04X} ifvis=0x{p['ifvis']:04X} n={len(pts_w)} rej={rej_dot:+.1f} scr={[(round(sx,1), round(sy,1)) for sx,sy in pts_s]}")

        # Check what capture has at 7085 where our shape 1167 has cap_idx=0 (bbox (1,179)..(27,183))
        m_cap0 = d1167_85 & (o85 == 81) & (c85 == 0)
        ys0, xs0 = np.where(m_cap0)
        log(f"\n[7085 cap==0 & ours_1167==81]: count={len(xs0)}, bbox=({xs0.min()},{ys0.min()})..({xs0.max()},{ys0.max()})")
        log(f"  capture indices in y=175..184, x=0..35: {Counter(c85[175:185, 0:35].reshape(-1).tolist()).most_common(10)}")

    OUT_TEXT.write_text("\n".join(lines) + "\n", encoding="utf-8")
    print(f"\nWrote {OUT_TEXT.relative_to(ROOT).as_posix()}")


if __name__ == "__main__":
    main()
