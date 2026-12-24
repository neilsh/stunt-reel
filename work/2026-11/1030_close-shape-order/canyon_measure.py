# ruff: noqa: T201
"""Measure LOCATION canyon run (#1030) on main and generate comparison outputs."""

from __future__ import annotations

import argparse
import csv
import json
import math
import struct
import subprocess
import sys
import tomllib
from compression import zstd
from pathlib import Path

import numpy as np

ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT / "python" / "scripts"))
import parity_probe  # noqa: E402

from stunt_reel import all_archive, dataroot, flm_walk, parity_pipeline  # noqa: E402
from stunt_reel.matched_frames import Reference  # noqa: E402
from stunt_reel.parity_artifacts import RenderStore  # noqa: E402
from stunt_reel.parity_artifacts.capture import read_capture  # noqa: E402

W, H, VIEW_H = 320, 200, 185
EXE_WIN = ROOT / "target" / "release" / "stuntreel.exe"
EXE = str(EXE_WIN if EXE_WIN.exists() else ROOT / "target" / "release" / "stuntreel")
OUT_TEXT = ROOT / "work" / "2026-11" / "1030_close-shape-order" / "canyon-7019.txt"
OUT_PROG_PNG = (
    ROOT
    / "work"
    / "2026-11"
    / "1030_close-shape-order"
    / "images"
    / "location-7019-camera-progression.png"
)


def git_rev(ref: str) -> str:
    return subprocess.check_output(["git", "rev-parse", ref], text=True, cwd=ROOT).strip()


def run_film_slots(flm: Path, tick: int) -> dict:
    out = subprocess.check_output(
        [EXE, "film-slots", "--flm", str(flm), "--tick", str(tick)], text=True
    )
    return json.loads(out)


def lod_lens_words(lens: int) -> tuple[int, int, int]:
    """Mirror PLAYONE `0x120A..0x124D` and `CameraTransform::lod_lens_words` at detail `0xFFFF`."""
    product = lens * 0x7FFF
    shifts_left = 3
    while (product & 0x4000_0000) == 0 and shifts_left > 0:
        product <<= 1
        shifts_left -= 1
    scale = product >> 16
    mantissa = (scale * 0xFFFF * 2) >> 16
    return scale, mantissa, shifts_left


def edge_mask_8(img: np.ndarray) -> np.ndarray:
    """True where any 8-neighbour differs in palette index (shape H x W)."""
    h, w = img.shape
    m = np.zeros((h, w), dtype=bool)
    for dy in (-1, 0, 1):
        for dx in (-1, 0, 1):
            if dy == 0 and dx == 0:
                continue
            ys = slice(max(0, -dy), min(h, h - dy))
            xs = slice(max(0, -dx), min(w, w - dx))
            yn = slice(max(0, dy), min(h, h + dy))
            xn = slice(max(0, dx), min(w, w + dx))
            m[ys, xs] |= img[ys, xs] != img[yn, xn]
    return m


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
    # Right-handed look_at basis: right = normalize(fwd x up), cam_up = right x fwd
    right = np.cross(fwd, up)
    right /= np.linalg.norm(right)
    cam_up = np.cross(right, fwd)
    return eye, right, cam_up, fwd


def clip_poly_to_pyramid(
    pts_view: list[tuple[float, float, float]],
) -> list[tuple[float, float, float]]:
    """Sutherland-Hodgman clip against PLAYONE's view pyramid (-z <= x <= z, -z <= y <= z)."""
    planes = [
        lambda x, y, z: x + z,  # x >= -z
        lambda x, y, z: z - x,  # x <= z
        lambda x, y, z: y + z,  # y >= -z
        lambda x, y, z: z - y,  # y <= z
    ]
    poly = list(pts_view)
    for fn in planes:
        if not poly:
            break
        out = []
        n = len(poly)
        for i in range(n):
            a = poly[i]
            b = poly[(i + 1) % n]
            da = fn(*a)
            db = fn(*b)
            if da >= 0.0:
                out.append(a)
                if db < 0.0:
                    t = da / (da - db)
                    out.append(
                        (
                            a[0] + t * (b[0] - a[0]),
                            a[1] + t * (b[1] - a[1]),
                            a[2] + t * (b[2] - a[2]),
                        )
                    )
            elif db >= 0.0:
                t = da / (da - db)
                out.append(
                    (
                        a[0] + t * (b[0] - a[0]),
                        a[1] + t * (b[1] - a[1]),
                        a[2] + t * (b[2] - a[2]),
                    )
                )
        poly = out
    return poly


def playone_span_rows(scr_pts: list[tuple[float, float]]) -> dict[int, tuple[float, float]]:
    """Trace left (backward) and right (forward) walks from topmost vertex like 0xCA5D."""
    n = len(scr_pts)
    if n < 3:
        return {}
    top_idx = min(range(n), key=lambda i: scr_pts[i][1])
    min_y = min(p[1] for p in scr_pts)
    max_y = max(p[1] for p in scr_pts)

    def walk_edges(step: int) -> list[tuple[tuple[float, float], tuple[float, float]]]:
        edges = []
        i = top_idx
        for _ in range(n):
            j = (i + step) % n
            if scr_pts[j][1] < scr_pts[i][1] - 1e-6:
                break
            edges.append((scr_pts[i], scr_pts[j]))
            i = j
            if abs(scr_pts[i][1] - max_y) < 1e-6:
                break
        return edges

    left_edges = walk_edges(-1)
    right_edges = walk_edges(+1)

    def x_at_y(
        edges: list[tuple[tuple[float, float], tuple[float, float]]], y: float
    ) -> float | None:
        for (x0, y0), (x1, y1) in edges:
            if y0 <= y <= y1 or y1 <= y <= y0:
                if abs(y1 - y0) < 1e-6:
                    continue
                t = (y - y0) / (y1 - y0)
                return x0 + t * (x1 - x0)
        return None

    spans = {}
    y_lo = max(0, math.ceil(min_y))
    y_hi = min(VIEW_H - 1, math.floor(max_y))
    for y in range(y_lo, y_hi + 1):
        lx = x_at_y(left_edges, float(y))
        rx = x_at_y(right_edges, float(y))
        if lx is not None and rx is not None:
            spans[y] = (lx, rx)
    return spans


def summarize_sod_trace(trace_text: str) -> tuple[int, list[tuple[str, int]], list[str], list[str]]:
    """Count opcodes and extract `IPG 0004` and `BZLT` lines from `stuntreel sod-trace`."""
    counts: dict[str, int] = {}
    ipg4: list[str] = []
    bzlt: list[str] = []
    lines = trace_text.splitlines()
    for ln in lines:
        parts = ln.split()
        if len(parts) < 2:
            continue
        op = parts[1]
        counts[op] = counts.get(op, 0) + 1
        if op == "IPG" and len(parts) >= 3 and parts[2] == "0004":
            ipg4.append(ln.strip())
        if "BZLT" in op:
            bzlt.append(ln.strip())
    return len(lines), sorted(counts.items()), ipg4, bzlt


def parse_args() -> argparse.Namespace:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--reuse-store",
        action="store_true",
        help="Reuse build/scratch/1030_canyon_main/store and report/report.json if present",
    )
    parser.add_argument(
        "--head-rev",
        default="HEAD",
        help="Git revision recorded in head:/crates: (useful with --reuse-store)",
    )
    return parser.parse_args()


def main() -> None:
    args = parse_args()
    lines: list[str] = []

    def log(s: str = "") -> None:
        print(s)
        lines.append(s)

    head_sha = git_rev(args.head_rev)
    crates_sha = git_rev(f"{args.head_rev}:crates")
    log(f"head: {head_sha}")
    log(f"crates: {crates_sha}")

    root = dataroot.data_root()
    with parity_pipeline.reference_job(root, "location") as job:
        cap = read_capture(job.capture)
        all_p = all_archive.resolve_all(job.flm, root, job.slug, pinned=job.all_sha256)

        log(f"flm: <data-root>/{job.flm.relative_to(root).as_posix()}")
        log(f"capture: <data-root>/{job.capture.relative_to(root).as_posix()}")
        log(f"all: <data-root>/{all_p.relative_to(root).as_posix()}")

        # 1. Capture metadata for key canyon frames + 69 canyon frames (6700..7450)
        canyon_frames = [f for f in cap.frames if 6700 <= f.film_tick <= 7450]
        log(f"\n[capture canyon frames 6700..7450]: count={len(canyon_frames)}")
        for t in (6722, 6755, 7008, 7019, 7030, 7085, 7097, 7317, 7382, 7393):
            f = next(fr for fr in cap.frames if fr.film_tick == t)
            log(
                f"  tag={f.film_tick} render_tick={f.render_tick}"
                f" slot_clock={f.slot_clock} slot_ticks={f.slot_ticks}"
            )

        # 2. LOCATION.FLM slice boundaries & eye displacements across 6710..7155
        log("\n[LOCATION.FLM slices 6710..7155 (non-10-tick splits & 6980..7050)]")
        flm_bytes = job.flm.read_bytes()
        slices = flm_walk.walk_film(flm_bytes)
        tick_acc = 0
        for s in slices:
            dur = flm_bytes[s.start + 2]
            t0 = tick_acc
            tick_acc += dur
            if (6710 <= t0 <= 7155 and dur != 10) or (815 <= s.index <= 822):
                e0 = run_film_slots(job.flm, t0)["eye"]
                e1 = run_film_slots(job.flm, tick_acc)["eye"]
                dist = math.dist(e0, e1)
                log(
                    f"  slice {s.index:4d}: film_tick={t0}..{tick_acc}"
                    f" dur={dur:2d} dist={dist:.2f} m gt_50m={dist > 50.0}"
                )

        # 3. Camera poses across 7005..7033 (DOS film-slots)
        log("\n[LOCATION.FLM film-slots 7005..7033]")
        prev_z = None
        for t in range(7005, 7034):
            o = run_film_slots(job.flm, t)
            e = o["eye"]
            dz = e[2] - prev_z if prev_z is not None else 0.0
            log(f"  film_tick={t}: eye=({e[0]:.4f}, {e[1]:.4f}, {e[2]:.4f}) dz={dz:+.4f}")
            prev_z = e[2]

        # 4. Render all 69 canyon render_ticks + 7012, 7013, 7019 (or reuse scratch store)
        wanted = sorted({f.render_tick for f in canyon_frames} | {7012, 7013, 7019})
        store_dir = ROOT / "build" / "scratch" / "1030_canyon_main" / "store"
        report_dir = ROOT / "build" / "scratch" / "1030_canyon_main" / "report"
        report_json = report_dir / "report.json"
        if not (args.reuse_store and store_dir.exists() and report_json.exists()):
            parity_pipeline.render_film(job, store_dir, None, ticks=wanted)
            subprocess.run(
                [
                    EXE,
                    "parity",
                    "--reference",
                    str(job.capture),
                    "--test",
                    str(store_dir),
                    "--output",
                    str(report_dir),
                ],
                check=True,
            )

        rep = json.loads(report_json.read_text(encoding="utf-8"))
        rep_by_tick = {r["film_tick"]: r for r in rep["per_frame"]}

        meta = json.loads((store_dir / "render.json").read_text(encoding="utf-8"))
        log(f"\n[render] adapter={meta.get('adapter')} ticks_rendered={len(wanted)}")
        ticks_cam = {fr["tick"]: fr["camera"] for fr in meta["ticks"]}
        for rt in (7012, 7013, 7019, 7020, 7030, 7097):
            c = ticks_cam[rt]
            log(
                f"  render_tick={rt}: eye={c['eye']} target={c['target']}"
                f" fov={c['fov_degrees']:.4f} roll={c['roll_radians']:.6f}"
            )

        store = RenderStore(store_dir)
        ref = Reference(job.capture, store)
        raw_shapes = zstd.decompress((store_dir / "shapes.zst").read_bytes())
        shapes_all = np.frombuffer(raw_shapes, dtype="<u2")
        stored_ticks = store.ticks()
        found_all, _ = parity_probe.locate(cap, [f.film_tick for f in canyon_frames])

        def get_render(rt: int) -> tuple[np.ndarray, np.ndarray]:
            idx = np.frombuffer(store.frame(rt).indices, dtype=np.uint8)[: W * H].reshape(H, W)[
                :VIEW_H
            ]
            row = stored_ticks.index(rt)
            shp = shapes_all[row * W * H : (row + 1) * W * H].reshape(H, W)[:VIEW_H]
            return idx, shp

        # 5. Tag 7019 across render ticks 7012, 7013, 7019, 7020
        m7019 = ref.match(found_all[7019], 7020)
        cap7019 = np.frombuffer(m7019.capture_indices(), dtype=np.uint8)[: W * H].reshape(H, W)[
            :VIEW_H
        ]
        log("\n[tag 7019 vs render_ticks 7012, 7013, 7019, 7020 (320x185 = 59200 px)]")
        for rt in (7012, 7013, 7019, 7020):
            ours, shp = get_render(rt)
            diff = ours != cap7019
            m1145 = shp == (1145 + 1)
            d1145 = m1145 & diff
            n1145 = int(m1145.sum())
            nd1145 = int(d1145.sum())
            log(
                f"  rt={rt}: view_agree={(~diff).mean():.4f} (diff={int(diff.sum())}),"
                f" 1145_px={n1145} 1145_agree={(1.0 - nd1145 / n1145):.4f} (1145_diff={nd1145})"
            )

        ours7020, shp7020 = get_render(7020)
        m1145_7020 = shp7020 == (1145 + 1)
        d1145_7020 = m1145_7020 & (ours7020 != cap7019)
        edges = edge_mask_8(ours7020) | edge_mask_8(cap7019)
        edge_diff = int((d1145_7020 & edges).sum())
        interior_diff = int((d1145_7020 & ~edges).sum())
        log(
            f"  7019@7020 shape 1145 diff breakdown ({int(d1145_7020.sum())} px):"
            f" within_1px_of_index_edge={edge_diff}, interior_gt1px_from_edge={interior_diff}"
        )
        if interior_diff > 0:
            ys, xs = np.where(d1145_7020 & ~edges)
            log(
                f"    interior_px sample coords (up to 10): {list(zip(xs.tolist(), ys.tolist()))[:10]}"
            )

        pal7019 = m7019.capture_palette()
        panels = [
            parity_probe.render_region(
                bytes(arr.reshape(-1)), pal7019, (0, 0, W, VIEW_H), 2, W
            )
            for arr in (cap7019, get_render(7013)[0], get_render(7019)[0], ours7020)
        ]
        div = [255, 0, 255] * 2
        out_rows = []
        for parts in zip(*panels, strict=True):
            row_px: list[int] = []
            for i, part in enumerate(parts):
                row_px += (div if i else []) + part
            out_rows.append(row_px)
        OUT_PROG_PNG.parent.mkdir(parents=True, exist_ok=True)
        parity_probe.write_png(OUT_PROG_PNG, (W * 2 + 2) * 4 - 2, out_rows)
        log(f"wrote {OUT_PROG_PNG.relative_to(ROOT).as_posix()}")

        # 6. All 69 canyon frames scan (6700..7450)
        log("\n[canyon scan 6700..7450 (69 captured frames) on main]")
        log(
            f"  scored_frames={rep['scored_frames']}"
            f" mean_ssim={rep['mean_ssim_scored']:.4f}"
            f" mean_iou={rep['mean_iou_scored']:.4f}"
            f" mean_index_agreement={rep['mean_index_agreement_scored']:.4f}"
        )
        worst_1145 = (0, 0, 0, 0.0)
        shape_ge_800 = []
        for f in canyon_frames:
            m = ref.match(found_all[f.film_tick], f.render_tick)
            c = np.frombuffer(m.capture_indices(), dtype=np.uint8)[: W * H].reshape(H, W)[:VIEW_H]
            o = np.frombuffer(m.page.indices, dtype=np.uint8)[: W * H].reshape(H, W)[:VIEW_H]
            row = stored_ticks.index(f.render_tick)
            shp = shapes_all[row * W * H : (row + 1) * W * H].reshape(H, W)[:VIEW_H]
            diff = c != o
            m1145 = shp == (1145 + 1)
            if m1145.any():
                d = int((diff & m1145).sum())
                tot = int(m1145.sum())
                ag = 1.0 - d / tot
                if d > worst_1145[0]:
                    worst_1145 = (d, f.film_tick, tot, ag)
            vals, cnts = np.unique(shp[diff], return_counts=True)
            top = sorted(
                ((int(cnt), int(val) - 1) for cnt, val in zip(cnts, vals) if int(val) > 0),
                reverse=True,
            )
            if top and top[0][0] >= 800:
                r = rep_by_tick[f.film_tick]
                shape_ge_800.append(
                    (
                        f.film_tick,
                        f.render_tick,
                        r["ssim"],
                        r["index_agreement"],
                        int(diff.sum()),
                        top[:4],
                    )
                )
        log(
            f"  worst shape 1145 mismatch: {worst_1145[0]} of {worst_1145[2]} px"
            f" (agree={worst_1145[3]:.4f}) at tag {worst_1145[1]}"
        )
        log("  canyon frames with >=800 diff px on any single shape:")
        for t, rt, ssim, idx_a, dtot, top in shape_ge_800:
            log(f"    tag={t} rt={rt}: ssim={ssim:.4f} idx={idx_a:.4f} diff={dtot} top={top}")

        # 7. Sweep comparisons (pre-1031 vs post-1031 vs 1207 canonical lavapipe vs main GPU)
        with open(
            ROOT / "work/2026-11/1031_bomb-world-offset/sweeps/displacement-cut.toml", "rb"
        ) as fh:
            d1031 = tomllib.load(fh)
        with open(
            ROOT
            / "work/2026-11/1207_ground-coarse-patch-split-depth/sweeps/split-depth-ground.toml",
            "rb",
        ) as fh:
            d1207 = tomllib.load(fh)
        pre_1031 = {f["tick"]: f for f in d1031["variant"][0]["film"]["location"]["frames"]}
        post_1031 = {f["tick"]: f for f in d1031["variant"][1]["film"]["location"]["frames"]}
        lav_1207 = {f["tick"]: f for f in d1207["variant"][1]["film"]["location"]["frames"]}

        log(
            "\n[key canyon ticks: pre-1031 GPU vs post-1031 GPU vs 1207 canonical lavapipe vs main GPU]"
        )
        for t in (6722, 6755, 7019, 7097, 7317):
            a, b, c = pre_1031[t], post_1031[t], lav_1207[t]
            r = rep_by_tick[t]
            log(
                f"  tick {t}: pre1031={a['ssim']:.4f} (idx={a['index']:.4f})"
                f" -> post1031={b['ssim']:.4f} (idx={b['index']:.4f})"
                f" -> 1207_lavapipe={c['ssim']:.4f} (idx={c['index']:.4f})"
                f" | main_gpu={r['ssim']:.4f} (idx={r['index_agreement']:.4f})"
            )

        with open(
            ROOT / "work/2026-11/989_props-loss-shapes/shape-frames.csv", encoding="utf-8"
        ) as fh:
            rdr = csv.reader(fh)
            next(rdr)
            t1145 = [int(row[2]) for row in rdr if row[0] == "location" and row[1] == "1145"]
        lav_vals = [(t, lav_1207[t]["ssim"], lav_1207[t]["index"]) for t in t1145]
        gpu_vals = [(t, rep_by_tick[t]["ssim"], rep_by_tick[t]["index_agreement"]) for t in t1145]
        log(
            f"  all {len(t1145)} #989 shape-1145 ticks:"
            f" 1207_lavapipe SSIM [{min(x[1] for x in lav_vals):.4f}..{max(x[1] for x in lav_vals):.4f}]"
            f" idx [{min(x[2] for x in lav_vals):.4f}..{max(x[2] for x in lav_vals):.4f}];"
            f" main_gpu SSIM [{min(x[1] for x in gpu_vals):.4f}..{max(x[1] for x in gpu_vals):.4f}]"
            f" idx [{min(x[2] for x in gpu_vals):.4f}..{max(x[2] for x in gpu_vals):.4f}]"
        )

        # 8. SCENERY.scn paths & PLAYONE LOD gate at rt 7020 (lod.md § 1.1 & § 2.2)
        scn_path = root / "corpus/siarchive/Developer/SIRes/SiData/SCENERY.scn"
        words = struct.unpack(f"<{len(scn_path.read_bytes()) // 4}I", scn_path.read_bytes())

        def i16(v: int) -> int:
            v &= 0xFFFF
            return v - 0x10000 if v >= 0x8000 else v

        paths_found: dict[int, tuple[tuple[int, int, int], list]] = {}

        def walk_scn(ni: int, cx: int, cy: int, cz: int, path: list) -> None:
            while ni and ni < len(words):
                op = words[ni]
                if op == 0:
                    cx += i16(words[ni + 1])
                    cy += i16(words[ni + 2])
                    cz += i16(words[ni + 3])
                    ni = words[ni + 4] // 2
                elif op == 2:
                    path = [
                        *path,
                        ("SP_1NODE", ni, words[ni + 1], words[ni + 2], words[ni + 3], (cx, cy, cz)),
                    ]
                    ni = words[ni + 4] // 2
                elif op in (4, 6, 8, 16, 18):
                    walk_scn(words[ni + 1] // 2, cx, cy, cz, path)
                    ni = words[ni + 2] // 2
                elif op == 10:
                    obj = words[ni + 1]
                    if obj in (1145, 1167):
                        paths_found[obj] = ((cx, cy, cz), path)
                    return
                elif op == 12:
                    walk_scn(words[ni + 6] // 2, cx, cy, cz, path)
                    ni = words[ni + 7] // 2
                elif op == 14:
                    ni = words[ni + 1] // 2
                elif op == 20:
                    k = ni + 1
                    while k < len(words) and words[k]:
                        walk_scn(words[k] // 2, cx, cy, cz, path)
                        k += 1
                    return
                elif op == 22:
                    cx += i16(words[ni + 1])
                    cz += i16(words[ni + 2])
                    ni = words[ni + 3] // 2
                else:
                    return

        walk_scn(1, 0, 0, 0, [])
        eye7020, _, _, fwd7020 = build_view_axes(ticks_cam[7020])
        assert abs(ticks_cam[7020]["fov_degrees"] - 42.673717) < 0.001
        lens = 8192
        scale_w, mantissa, shift = lod_lens_words(lens)
        log(
            f"\n[SCENERY.scn paths & PLAYONE LOD gate at rt 7020]"
            f" lens={lens} 0x229C={scale_w:#06x} 0x22A4={mantissa:#06x} 0x229E={shift}"
        )
        for sid in (1145, 1167):
            pos_dos, anc = paths_found[sid]
            pos_i1 = (-float(pos_dos[0]), -float(pos_dos[1]), float(pos_dos[2]))
            leaf_dist = float(np.linalg.norm(np.array(pos_i1) - eye7020))
            log(f"  shape {sid}: SP_LEAF DOS={pos_dos} I1={pos_i1} leaf_eucl={leaf_dist:.2f} m")
            for _, ni, obj, ext, splitdist, node_dos in anc:
                node_i1 = np.array(
                    [-float(node_dos[0]), -float(node_dos[1]), float(node_dos[2])], dtype=float
                )
                eucl = float(np.linalg.norm(node_i1 - eye7020))
                view_depth = float(np.dot(node_i1 - eye7020, fwd7020))
                cx_val = math.floor(view_depth / (2 << shift))
                half = ext >> 1
                threshold = (
                    splitdist if splitdist < half else half + (((splitdist - half) * mantissa) >> 16)
                )
                keeps = cx_val <= threshold
                log(
                    f"    SP_1NODE ni={ni} obj={obj} ext={ext} half={half} splitdist={splitdist}"
                    f" DOS={node_dos}: eucl={eucl:.2f} m view_depth={view_depth:.2f} m"
                    f" CX={cx_val} threshold={threshold} keeps_subtree={keeps}"
                )

        # 9. sod-trace summaries for shapes 1145 and 1167
        out1145 = subprocess.check_output(
            [EXE, "sod-trace", "--archive", str(all_p), "--shape", "1145"], text=True
        )
        out1167 = subprocess.check_output(
            [EXE, "sod-trace", "--archive", str(all_p), "--shape", "1167"], text=True
        )
        log("\n[sod-trace summaries: shapes 1145 and 1167]")
        for sid, text in ((1145, out1145), (1167, out1167)):
            nlines, counts, ipg4, bzlt = summarize_sod_trace(text)
            log(f"  shape {sid}: lines={nlines} opcodes={counts}")
            log(f"    IPG 0004 (count={len(ipg4)}): {ipg4}")
            log(f"    BZLT (count={len(bzlt)}): {bzlt}")
            if sid == 1167:
                q_excerpt = [
                    ln.strip()
                    for ln in text.splitlines()
                    if ln.strip().startswith(("0x0370 ", "0x0376 ", "0x037A "))
                ]
                log(f"    quad 0x0204 excerpt: {q_excerpt}")

        # 10. Shape 1167 at tick 7097 exact pixel + geometry + PLAYONE clip/span check
        log("\n[shape 1167 at location 7097 (rt 7097)]")
        ours97, shp97 = get_render(7097)
        m97 = ref.match(found_all[7097], 7097)
        cap97 = np.frombuffer(m97.capture_indices(), dtype=np.uint8)[: W * H].reshape(H, W)[:VIEW_H]
        diff1167 = (shp97 == (1167 + 1)) & (ours97 != cap97)
        pairs: dict[tuple[int, int], int] = {}
        for cv, ov in zip(cap97[diff1167].tolist(), ours97[diff1167].tolist()):
            pairs[(cv, ov)] = pairs.get((cv, ov), 0) + 1
        log(f"  shape 1167 differing px: {int(diff1167.sum())}")
        log(f"  top (cap, ours) pairs: {sorted(pairs.items(), key=lambda kv: -kv[1])[:8]}")
        c77 = cap97 == 77
        o77 = ours97 == 77
        both77 = c77 & o77
        only_o77 = o77 & ~c77
        only_c77 = c77 & ~o77
        cy77, cx77 = np.where(c77)
        oy77, ox77 = np.where(only_o77)
        vals77, cnts77 = np.unique(shp97[only_o77], return_counts=True)
        oy1167, ox1167 = np.where(only_o77 & (shp97 == (1167 + 1)))
        log(
            f"  index 77 (0x4D): cap={int(c77.sum())} (x=[{cx77.min()}..{cx77.max()}], y=[{cy77.min()}..{cy77.max()}]),"
            f" ours={int(o77.sum())}, both={int(both77.sum())},"
            f" only_ours={int(only_o77.sum())} (x=[{ox77.min()}..{ox77.max()}], y=[{oy77.min()}..{oy77.max()}]),"
            f" only_cap={int(only_c77.sum())}"
        )
        log(
            f"  only_ours index 77 by shape: {[(int(v) - 1, int(c)) for v, c in zip(vals77, cnts77)]};"
            f" shape 1167 bbox x=[{ox1167.min()}..{ox1167.max()}], y=[{oy1167.min()}..{oy1167.max()}]"
        )

        # Trace shape 1167 VM and evaluate quad 0x0204 at tick 7097
        scale = 5.0 / 16.0 / 10.0  # scale_index 5 => 5/160 = 1/32
        yoff = 1600.0
        regs: dict[int, np.ndarray] = {}
        cur = np.zeros(3)
        q_vs: list[int] = []
        rej_0204: tuple[int, int, int] | None = None
        cur_ifvis = None
        for line in out1167.splitlines():
            parts = line.split()
            if len(parts) < 2:
                continue
            op, args_p = parts[1], parts[2:]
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
            elif op == "SHRV":
                cur = cur / (2 ** int(args_p[0], 16))
            elif op == "REJ":
                first = int(args_p[0], 16)
                cnt = int(args_p[1], 16)
                triples = [int(a, 16) for a in args_p[2:]]
                for i in range(cnt):
                    if first + i == 0x0204:
                        rej_0204 = (triples[3 * i], triples[3 * i + 1], triples[3 * i + 2])
            elif op == "IFVIS":
                cur_ifvis = int(args_p[0], 16)
            elif op == "POLYZ" and cur_ifvis == 0x0204:
                cnt = int(args_p[0], 16)
                q_vs = [int(a, 16) for a in args_p[1 : 1 + cnt]]

        wpos = np.array([-4864.0, 0.0, -4864.0])

        def wpt(r: int) -> np.ndarray:
            v = regs[r]
            return wpos + np.array([v[0], v[1] + yoff, v[2]]) * scale

        pts_w = [wpt(r) for r in q_vs]
        pn = np.cross(pts_w[1] - pts_w[0], pts_w[2] - pts_w[0])
        pn /= np.linalg.norm(pn)
        nonplan = [float(np.dot(p - pts_w[0], pn)) for p in pts_w]
        eye97, right97, up97, fwd97 = build_view_axes(ticks_cam[7097])
        assert rej_0204 is not None
        ra, rb, rc = (wpt(r) for r in rej_0204)
        rej_dot = float(np.dot(np.cross(ra - rb, rc - rb), rb - eye97))
        pts_v = [
            (
                float(np.dot(p - eye97, right97)),
                float(np.dot(p - eye97, up97)),
                float(np.dot(p - eye97, fwd97)),
            )
            for p in pts_w
        ]
        pts_s = [(160.0 + 256.0 * vx / vz, 92.5 - 256.0 * vy / vz) for vx, vy, vz in pts_v]

        def area2(
            a: tuple[float, float], b: tuple[float, float], c: tuple[float, float]
        ) -> float:
            return (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])

        log(f"  quad 0x0204 regs={[hex(r) for r in q_vs]}")
        log(f"  quad 0x0204 planarity offsets (m): {[round(d, 3) for d in nonplan]}")
        log(f"  quad 0x0204 REJ dot={rej_dot:+.1f} (visible={rej_dot < 0})")
        for r, pw, pv, ps in zip(q_vs, pts_w, pts_v, pts_s, strict=True):
            log(
                f"    0x{r:04X}: world={[round(float(x), 2) for x in pw]}"
                f" view=({pv[0]:+.2f},{pv[1]:+.2f},{pv[2]:+.2f}) scr=({ps[0]:.1f},{ps[1]:.1f})"
            )
        log(
            f"  fan (0,1,2) signed area={area2(pts_s[0], pts_s[1], pts_s[2]):+.1f}"
            f" (CW in screen-Y-down: {area2(pts_s[0], pts_s[1], pts_s[2]) > 0});"
            f" fan (0,2,3) signed area={area2(pts_s[0], pts_s[2], pts_s[3]):+.1f} (CCW culled)"
        )
        clipped_v = clip_poly_to_pyramid(pts_v)
        clipped_s = [(160.0 + 256.0 * vx / vz, 92.0 - 256.0 * vy / vz) for vx, vy, vz in clipped_v]
        spans = playone_span_rows(clipped_s)
        on_screen_drawn = sum(
            1 for _y, (lx, rx) in spans.items() if min(rx, 319.0) >= max(lx, 0.0)
        )
        all_row_drawn = sum(1 for _y, (lx, rx) in spans.items() if rx >= lx)
        off_left_drawn = sum(1 for _y, (lx, rx) in spans.items() if rx >= lx and rx < 0.0)
        sample_rows = {
            y: (round(spans[y][0], 2), round(spans[y][1], 2))
            for y in (0, 72, 73, 183)
            if y in spans
        }
        log(
            f"  PLAYONE view-pyramid clipped verts={len(clipped_s)}:"
            f" {[(round(x, 1), round(y, 1)) for x, y in clipped_s]}"
        )
        log(
            f"  PLAYONE span rows y=0..184: count={len(spans)}, rows with rx>=lx={all_row_drawn}"
            f" (with rx<0={off_left_drawn}), rows with clipped rx>=lx (on x=0..319)={on_screen_drawn},"
            f" sample (lx,rx)={sample_rows}"
        )

    OUT_TEXT.write_text("\n".join(lines) + "\n", encoding="utf-8")
    print(f"\nWrote {OUT_TEXT.relative_to(ROOT).as_posix()}")


if __name__ == "__main__":
    main()
