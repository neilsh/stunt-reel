# ruff: noqa: T201
"""Static census of non-planar 4+ vertex polygons across stock .SOD shapes (#1278)."""

from __future__ import annotations

import argparse
import json
import os
import shutil
import struct
import subprocess
from pathlib import Path

import numpy as np

from stunt_reel import all_archive, dataroot, flm_walk, parity_pipeline

ROOT = Path(__file__).resolve().parents[3]
EXE = ROOT / "target" / "release" / "stuntreel.exe"
SUPERSET = ROOT / "target" / "linked" / "superset" / "SUPERSET.ALL"
OUT_PATH = ROOT / "work" / "2026-11" / "1278_nonplanar-quads" / "census.txt"

REF_FILMS = ("ctry", "intro", "land", "balloon", "traintnl", "bomb", "location")


def extract_flm_actor_ids(flm_bytes: bytes) -> set[int]:
    """Return every nonzero actor shape ID placed by `create` opcodes in *flm_bytes*."""
    ids: set[int] = set()
    for sv in flm_walk.walk_film(flm_bytes):
        pos = sv.start + flm_walk.SLICE_HEADER_SIZE
        moves, rotates, animates = sv.moves, sv.rotates, sv.animates
        while pos < sv.end:
            tag = flm_bytes[pos]
            pos += 1
            if tag == 0xFF:
                break
            group = tag >> 6
            slot = tag & 0x3F
            bit = 1 << slot
            if group == 0:
                flags = flm_bytes[pos]
                pos += 1
                moves = (moves | bit) if (flags & flm_walk.SIF_MOVES) else (moves & ~bit)
                rotates = (rotates | bit) if (flags & flm_walk.SIF_ROTATES) else (rotates & ~bit)
                animates = (animates | bit) if (flags & flm_walk.SIF_ANIMATES) else (animates & ~bit)
                if flags & flm_walk.SIF_EXISTS:
                    if flags & flm_walk.SIF_DRAW:
                        sid = struct.unpack_from("<H", flm_bytes, pos)[0]
                        if sid != 0:
                            ids.add(sid)
                        pos += 2
                    if (flags & flm_walk.SIF_MOVES) == 0:
                        pos += 12
                    if (flags & flm_walk.SIF_ROTATES) == 0:
                        pos += 6
            elif group == 1:
                if (moves >> slot) & 1:
                    pos += 12
                if (rotates >> slot) & 1:
                    pos += 6
                if (animates >> slot) & 1:
                    pos += 2
            elif group == 2:
                if tag < 0x90 or tag >= 0xA0:
                    pos += 2
                elif tag == 0x99:
                    pos = flm_bytes.find(b"\x00", pos) + 1
                    pos = flm_bytes.find(b"\x00", pos) + 1
                elif tag == 0x9B:
                    pos += 1
                elif tag == 0x9C:
                    pos += 3
    return ids


def scan_scenery_ids(scn_path: Path) -> tuple[set[int], set[int]]:
    """Return `(leaf_ids, sp1node_standin_ids)` matching `scenery_shape_ids`."""
    words = struct.unpack(f"<{len(scn_path.read_bytes()) // 4}I", scn_path.read_bytes())
    leaf_ids: set[int] = set()
    node1_ids: set[int] = set()
    visited: set[int] = set()

    def walk(ni: int) -> None:
        while ni and ni < len(words) and ni not in visited:
            visited.add(ni)
            op = words[ni]
            if op == 0:
                ni = words[ni + 4] // 2
            elif op == 2:
                if words[ni + 1] != 0:
                    node1_ids.add(words[ni + 1])
                ni = words[ni + 4] // 2
            elif op in (4, 6, 8, 16, 18):
                walk(words[ni + 1] // 2)
                ni = words[ni + 2] // 2
            elif op == 10:
                if words[ni + 1] != 0:
                    leaf_ids.add(words[ni + 1])
                return
            elif op == 12:
                walk(words[ni + 6] // 2)
                ni = words[ni + 7] // 2
            elif op == 14:
                ni = words[ni + 1] // 2
            elif op == 20:
                k = ni + 1
                while k < len(words) and words[k]:
                    walk(words[k] // 2)
                    k += 1
                return
            elif op == 22:
                ni = words[ni + 3] // 2
            else:
                return

    walk(1)
    return leaf_ids, node1_ids


def run_shape_views_census(archive: Path, raw_tsv: Path, views_dir: Path) -> dict:
    if raw_tsv.exists():
        raw_tsv.unlink()
    if views_dir.exists():
        shutil.rmtree(views_dir)
    env = dict(os.environ)
    env["DBG_NONPLANAR_CENSUS"] = str(raw_tsv)
    subprocess.run(
        [
            str(EXE),
            "shape-views",
            "--archive",
            str(archive),
            "--views",
            "top",
            "--tile",
            "16",
            "--out",
            str(views_dir),
        ],
        env=env,
        check=True,
    )
    manifest = json.loads((views_dir / "manifest.json").read_text(encoding="utf-8"))
    shutil.rmtree(views_dir)
    return manifest


def vis_key_from_tsv(vis_debug: str) -> str:
    """Normalise `VisibilityCondition` Rust Debug string into our trace scope key."""
    if vis_debug == "Always":
        return "Always"
    if vis_debug.startswith("FacesEye"):
        return "FacesEye"
    if vis_debug.startswith("BackFacesEye"):
        return "BackFacesEye"
    if vis_debug.startswith("BeyondDepth"):
        return "BeyondDepth"
    return vis_debug


def trace_polygon_table(
    archive: Path, shape_id: int, sidata: Path | None = None
) -> tuple[list[dict], bool]:
    """Extract filled 4+ vertex polygon ops with active `VisibilityCondition` scope."""
    cmd = [str(EXE), "sod-trace", "--archive", str(archive), "--shape", str(shape_id)]
    if sidata is not None:
        cmd.extend(["--sidata", str(sidata)])
    proc = subprocess.run(cmd, capture_output=True, text=True, check=False)
    txt = proc.stdout
    entries: list[dict] = []
    # Stack of (end_offset_exclusive, kind_str, ifvis_str) matching `vm.rs` `gated_section`.
    scope: list[tuple[int, str, str]] = []
    has_tap = False
    cur_color: int | None = 0
    for line in txt.splitlines():
        parts = line.split()
        if len(parts) < 2 or not parts[0].startswith("0x"):
            continue
        off = int(parts[0], 16)
        op, args = parts[1], parts[2:]
        while scope and off >= scope[-1][0]:
            scope.pop()
        if op == "TAP":
            has_tap = True
        elif op == "COLOR":
            cur_color = int(args[0], 16) & 0xFF
        elif op in ("SHADE1", "SHADE2", "SHADE216", "SHADE16"):
            cur_color = None
        elif op == "IFVIS":
            flag = int(args[0], 16)
            size = int(args[1], 16)
            scope.append((off + 2 + size, "FacesEye", f"0x{flag:04X}"))
        elif op == "BVIS":
            flag = int(args[0], 16)
            size = int(args[1], 16)
            scope.append((off + 2 + size, "BackFacesEye", f"!0x{flag:04X}"))
        elif op == "BZLT":
            size = int(args[2], 16)
            scope.append((off + 4 + size, "BeyondDepth", "BZLT"))
        elif op == "PERFDISK":
            vis, ifvis = (scope[-1][1], scope[-1][2]) if scope else ("Always", "-")
            for _ in range(2):
                entries.append(
                    {
                        "offset": f"0x{off:04X}",
                        "op": "PERFDISK",
                        "vis": vis,
                        "ifvis": ifvis,
                        "color": cur_color,
                        "nv": 64,
                        "disc": True,
                    }
                )
        elif op == "BLOCK":
            vis, ifvis = (scope[-1][1], scope[-1][2]) if scope else ("Always", "-")
            for _ in range(6):
                entries.append(
                    {
                        "offset": f"0x{off:04X}",
                        "op": "BLOCK",
                        "vis": vis,
                        "ifvis": ifvis,
                        "color": cur_color,
                        "nv": 4,
                        "disc": False,
                    }
                )
        elif op == "IPG" and args:
            t = int(args[0], 16)
            if t == 2:
                vis, ifvis = (scope[-1][1], scope[-1][2]) if scope else ("Always", "-")
                entries.append(
                    {
                        "offset": f"0x{off:04X}",
                        "op": "IPG2",
                        "vis": vis,
                        "ifvis": ifvis,
                        "color": cur_color,
                        "nv": 4,
                        "disc": False,
                    }
                )
        elif op in ("POLYZ", "GVPOLY", "GVPOLY16"):
            nv = int(args[0], 16)
            if nv >= 4:
                vis, ifvis = (scope[-1][1], scope[-1][2]) if scope else ("Always", "-")
                entries.append(
                    {
                        "offset": f"0x{off:04X}",
                        "op": op,
                        "vis": vis,
                        "ifvis": ifvis,
                        "color": cur_color if op == "POLYZ" else None,
                        "nv": nv,
                        "disc": False,
                    }
                )
    return entries, has_tap


def best_triple_nonplanar(verts_s: str, longest: float) -> tuple[float, float] | None:
    """Return `(max_dev, ratio)` from the non-collinear vertex triple with largest normal."""
    pts = [np.array([float(x) for x in v.split(",")]) for v in verts_s.split(";")]
    nv = len(pts)
    p0 = pts[0]
    best_n = None
    best_len = 0.0
    for i in range(1, nv):
        for j in range(i + 1, nv):
            cr = np.cross(pts[i] - p0, pts[j] - p0)
            ln = float(np.linalg.norm(cr))
            if ln > best_len:
                best_len = ln
                best_n = cr / ln
    if best_n is None or best_len <= 1e-6:
        return None
    max_dev = max(abs(float(np.dot(p - p0, best_n))) for p in pts)
    ratio = max_dev / longest if longest > 1e-6 else 0.0
    return max_dev, ratio


def parse_args() -> argparse.Namespace:
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument(
        "--reuse-raw",
        action="store_true",
        help="Reuse existing build/scratch/nonplanar_raw.tsv instead of rerunning shape-views",
    )
    return p.parse_args()


def main() -> None:
    args = parse_args()
    root = dataroot.data_root()
    head_sha = subprocess.check_output(["git", "rev-parse", "HEAD"], text=True, cwd=ROOT).strip()

    # 1. Check SUPERSET.ALL vs all 7 reference .ALL archives
    superset_chunks = {
        cid: payload
        for cid, payload in all_archive.archive_chunks(SUPERSET.read_bytes())
        if payload[:2] == b"\x0c\x00"
    }
    film_all_shapes: dict[str, set[int]] = {}
    film_actor_shapes: dict[str, set[int]] = {}
    extra_archives: list[tuple[str, Path, set[int]]] = []
    for film in REF_FILMS:
        with parity_pipeline.reference_job(root, film) as job:
            all_p = all_archive.resolve_all(job.flm, root, job.slug, pinned=job.all_sha256)
            chunks = {
                cid: payload
                for cid, payload in all_archive.archive_chunks(all_p.read_bytes())
                if payload[:2] == b"\x0c\x00"
            }
            film_all_shapes[film] = set(chunks)
            film_actor_shapes[film] = extract_flm_actor_ids(job.flm.read_bytes())
            diff_ids = {
                cid for cid, payload in chunks.items() if superset_chunks.get(cid) != payload
            }
            if diff_ids:
                extra_archives.append((film, all_p, diff_ids))

    scn_dir = root / "corpus" / "siarchive" / "Developer" / "SIRes" / "SiData"
    scn_path = scn_dir / "SCENERY.scn"
    scn_leaf, scn_node1 = scan_scenery_ids(scn_path)
    scn_shapes = scn_leaf | scn_node1

    # Check which stock shapes use OP_TAP (opcode 0x022E) and verify polygon counts with ANCHORPT.DAT
    tap_shapes: dict[int, list[int]] = {}
    for cid, payload in superset_chunks.items():
        if b"\x2e\x02" in payload:
            t_entries, is_tap = trace_polygon_table(SUPERSET, cid, scn_dir)
            if is_tap:
                tap_shapes[cid] = [e["nv"] for e in t_entries]

    # 2. Run shape-views census on SUPERSET.ALL (or reuse raw TSV)
    raw_tsv = ROOT / "build" / "scratch" / "nonplanar_raw.tsv"
    views_dir = ROOT / "build" / "scratch" / "census_views"
    if args.reuse_raw and raw_tsv.exists():
        manifest_summary = f"reused {raw_tsv.relative_to(ROOT).as_posix()} ({len(superset_chunks)} archive chunks)"
    else:
        manifest = run_shape_views_census(SUPERSET, raw_tsv, views_dir)
        manifest_summary = (
            f"total={len(manifest['shapes'])},"
            f" decoded={sum(1 for s in manifest['shapes'] if 'error' not in s)},"
            f" failed={sum(1 for s in manifest['shapes'] if 'error' in s)},"
            f" partial={sum(1 for s in manifest['shapes'] if 'stop' in s)}"
        )

    shapes_seen = 0
    total_polys = 0
    total_3 = 0
    total_4plus = 0
    total_lines = 0
    total_collinear = 0
    total_gt_1pct = 0
    nonplanar_rows: list[dict] = []
    near_rows: list[dict] = []
    collinear_rows: list[dict] = []
    all_poly_rows_by_shape: dict[int, list[dict]] = {}

    for ln in raw_tsv.read_text(encoding="utf-8").splitlines():
        cols = ln.split("\t")
        if cols[0] == "SHAPE":
            shapes_seen += 1
            total_polys += int(cols[2])
            total_3 += int(cols[3])
            total_4plus += int(cols[4])
            total_lines += int(cols[5])
            total_collinear += int(cols[6])
            total_gt_1pct += int(cols[7])
        elif cols[0] == "POLY":
            name = cols[1]
            sid = int(name.removeprefix("MODEL_").removesuffix(".SOD"), 16)
            rec = {
                "name": name,
                "sid": sid,
                "poly_idx": int(cols[2]),
                "nv": int(cols[3]),
                "longest": float(cols[4]),
                "max_dev": float(cols[5]),
                "ratio": float(cols[6]),
                "collinear": cols[7] == "true",
                "palette": int(cols[8]),
                "is_decal": cols[9] == "true",
                "flags": int(cols[10]),
                "vis": vis_key_from_tsv(cols[11]),
                "verts": cols[12],
            }
            all_poly_rows_by_shape.setdefault(sid, []).append(rec)
            if rec["collinear"]:
                collinear_rows.append(rec)
            if rec["ratio"] > 0.01:
                nonplanar_rows.append(rec)
            else:
                near_rows.append(rec)

    # Trace op_offset by matching (vis, nv, is_disc, color) within each shape
    target_sids = {r["sid"] for r in nonplanar_rows + collinear_rows}
    for sid in sorted(target_sids):
        t_list, _ = trace_polygon_table(SUPERSET, sid, scn_dir)
        used: set[int] = set()
        for r in all_poly_rows_by_shape[sid]:
            is_disc = bool(r["flags"] & 64)
            # First pass: exact (vis, nv, disc, color) for unshaded POLYZ
            cands = [
                (i, te)
                for i, te in enumerate(t_list)
                if i not in used
                and te["vis"] == r["vis"]
                and te["nv"] == r["nv"]
                and te["disc"] == is_disc
                and te["color"] == r["palette"]
            ]
            if not cands:
                # Second pass: exact (vis, nv, disc) for GVPOLY / shaded POLYZ
                cands = [
                    (i, te)
                    for i, te in enumerate(t_list)
                    if i not in used
                    and te["vis"] == r["vis"]
                    and te["nv"] == r["nv"]
                    and te["disc"] == is_disc
                ]
            if not cands:
                # Third pass: any (nv, disc)
                cands = [
                    (i, te)
                    for i, te in enumerate(t_list)
                    if i not in used and te["nv"] == r["nv"] and te["disc"] == is_disc
                ]
            if cands:
                idx, te = cands[0]
                used.add(idx)
                ambig = "*" if len(cands) > 1 and te["color"] != r["palette"] else ""
                r["op_offset"] = te["offset"] + ambig
                r["opcode"] = te["op"]
                r["ifvis"] = te["ifvis"]
            else:
                r["op_offset"] = "?"
                r["opcode"] = "?"
                r["ifvis"] = "?"

    # Exact collinear_first3 breakdown
    col_discs = 0
    col_planar = 0
    col_nonplanar: list[dict] = []
    for r in collinear_rows:
        if r["flags"] & 64:
            col_discs += 1
            continue
        res = best_triple_nonplanar(r["verts"], r["longest"])
        if res is None or res[1] <= 0.01:
            col_planar += 1
        else:
            r_copy = dict(r)
            r_copy["best_dev"] = res[0]
            r_copy["best_ratio"] = res[1]
            col_nonplanar.append(r_copy)

    nonplanar_rows.sort(key=lambda r: (-r["ratio"], r["sid"], r["poly_idx"]))
    collinear_rows.sort(key=lambda r: (r["sid"], r["poly_idx"]))
    near_rows.sort(key=lambda r: (-r["ratio"], r["sid"], r["poly_idx"]))

    shape_ids_gt1 = sorted({r["sid"] for r in nonplanar_rows})
    ref_all_gt1 = {
        sid: [f for f in REF_FILMS if sid in film_all_shapes[f]] for sid in shape_ids_gt1
    }
    ref_placed_gt1: dict[int, list[str]] = {}
    for sid in shape_ids_gt1:
        places: list[str] = []
        if sid in scn_leaf and sid in scn_node1:
            places.append("scenery(leaf+1node)")
        elif sid in scn_leaf:
            places.append("scenery(leaf)")
        elif sid in scn_node1:
            places.append("scenery(1node)")
        act_films = [f for f in REF_FILMS if sid in film_actor_shapes[f]]
        if act_films:
            places.append("actor:" + ",".join(act_films))
        ref_placed_gt1[sid] = places

    # 3. Format report
    out: list[str] = []
    out.append(f"head: {head_sha}")
    out.append(
        f"archive: {SUPERSET.relative_to(ROOT).as_posix()} ({len(superset_chunks)} MODEL_*.SOD chunks)"
    )
    out.append(f"shape-views manifest: {manifest_summary}")
    out.append(f"tessellate shapes with >=1 polygon: {shapes_seen}")
    out.append(
        f"polygons scanned: total={total_polys}, filled_3={total_3},"
        f" filled_4plus={total_4plus}, lines={total_lines}"
    )
    out.append(
        f"filled_4plus non-planar (>1% of longest edge from first-3 plane): {total_gt_1pct}"
        f" across {len(shape_ids_gt1)} distinct shapes"
    )
    out.append(
        f"filled_4plus collinear first-3 vertices: {total_collinear}"
        f" (discs={col_discs}, planar_or_degenerate={col_planar},"
        f" nonplanar_gt_1pct_from_best_triple={len(col_nonplanar)})"
    )
    out.append(
        f"distinct shapes >1% present in >=1 reference .ALL:"
        f" {sum(1 for fs in ref_all_gt1.values() if fs)} of {len(shape_ids_gt1)}"
    )
    out.append(
        f"distinct shapes >1% placed in SCENERY.scn or reference .FLM actors:"
        f" {sum(1 for p in ref_placed_gt1.values() if p)} of {len(shape_ids_gt1)}"
    )
    out.append(
        f"OP_TAP shapes found: {len(tap_shapes)} ({[f'0x{s:04X}' for s in sorted(tap_shapes)]});"
        f" OP_TAP 4+ vertex filled polygons: {sum(len(v) for v in tap_shapes.values())}"
    )
    out.append(
        f"reference .ALL chunks differing from SUPERSET.ALL:"
        f" {[(f, sorted(ids)) for f, _, ids in extra_archives]}"
    )

    out.append("\n[non-planar 4+ vertex filled polygons (> 1% of longest edge)]")
    out.append(
        "shape_hex  dec   op_off   opcode    ifvis   nv  dev_m    edge_m    ratio%  pal  decal  in_ref_ALL                     placed_as"
    )
    for r in nonplanar_rows:
        sid = r["sid"]
        all_s = ",".join(ref_all_gt1[sid]) if ref_all_gt1[sid] else "-"
        plc_s = ";".join(ref_placed_gt1[sid]) if ref_placed_gt1[sid] else "-"
        out.append(
            f"0x{sid:04X}    {sid:5d}  {r['op_offset']:<7}  {r['opcode']:<8}  {r.get('ifvis', '?'):<6}"
            f"  {r['nv']:2d}  {r['max_dev']:7.3f}  {r['longest']:8.3f}  {100*r['ratio']:6.2f}%"
            f"  {r['palette']:3d}  {str(r['is_decal']):<5}  {all_s:<29}  {plc_s}"
        )

    out.append("\n[per-film counts of >1% shapes in each reference .ALL / placed]")
    for f in REF_FILMS:
        in_all = [sid for sid in shape_ids_gt1 if sid in film_all_shapes[f]]
        in_act = [sid for sid in shape_ids_gt1 if sid in film_actor_shapes[f]]
        in_scn_and_all = [sid for sid in in_all if sid in scn_shapes]
        out.append(
            f"  {f:<9}: in_all={len(in_all)} ({[f'{s:04X}' for s in in_all]}),"
            f" actor={len(in_act)} ({[f'{s:04X}' for s in in_act]}),"
            f" in_all_and_scn={len(in_scn_and_all)} ({[f'{s:04X}' for s in in_scn_and_all]})"
        )

    out.append(
        f"\n[collinear first-3 vertices that are >1% non-planar from best triple (count={len(col_nonplanar)})]"
    )
    for r in col_nonplanar:
        sid = r["sid"]
        all_s = ",".join(f for f in REF_FILMS if sid in film_all_shapes[f]) or "-"
        plc_s = "scenery" if sid in scn_shapes else "-"
        out.append(
            f"  0x{sid:04X} ({sid}) off={r['op_offset']} op={r['opcode']} vis={r['vis']}"
            f" nv={r['nv']} best_dev={r['best_dev']:.4f}m edge={r['longest']:.3f}m"
            f" ratio={100*r['best_ratio']:.2f}% pal={r['palette']} in_ref_ALL={all_s} placed={plc_s}"
        )

    near_gt_01 = [r for r in near_rows if not r["collinear"] and r["ratio"] > 0.001]
    out.append(f"\n[borderline 0.1%..1.0% filled 4+ polygons (count={len(near_gt_01)})]")
    for r in near_gt_01[:30]:
        out.append(
            f"  0x{r['sid']:04X} ({r['sid']}) idx={r['poly_idx']} nv={r['nv']}"
            f" dev={r['max_dev']:.4f}m edge={r['longest']:.3f}m ratio={100*r['ratio']:.3f}% pal={r['palette']}"
        )

    OUT_PATH.write_text("\n".join(out) + "\n", encoding="utf-8")
    print(f"Wrote {OUT_PATH.relative_to(ROOT).as_posix()}")
    for ln in out[:20]:
        print(ln)


if __name__ == "__main__":
    main()
