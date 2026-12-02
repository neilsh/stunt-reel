"""Split a film's terrain SSIM loss by what lies at each terrain pixel (issue #1551).

Usage: terrain_split.py <report.json> <capture dir> <render store> <out.csv>

Recomputes the scorer's 11x11/stride-8 windows (score.rs, ssim.rs) on the 320x240 rescale and
attributes each window's loss to its pixels' classes as attribute_loss does, splitting the
terrain class (render layer 2 where the capture is not sky) by what lies within 2 px of the pixel
in the 320x200 planes, first match wins:
  skyline  render sky (layer 0) or capture sky index
  shore    render ocean layer
  actor    render actor layer
  prop     render props layer (scenery and ground decals)
  patch    a terrain index edge (ours or the capture's) between different ramps
  shade    a terrain index edge within one ramp (|d| <= 3, same 8-index block)
  flat     none of these
Prints per-frame rows to the CSV and a film summary to stdout.
"""

from __future__ import annotations

import csv
import sys
from pathlib import Path

import numpy as np

from stunt_reel.matched_frames import Reference
from stunt_reel.parity_artifacts import RenderStore, read_report

W, H, H2, WIN, STRIDE = 320, 200, 240, 11, 8
C1, C2 = 6.5025, 58.5225
WCTX = ["actor", "prop", "sky", "ocean", "patch-edge", "shade-edge", "flat"]
SUB = ["skyline", "shore", "actor", "prop", "patch", "shade", "flat"]
ROWMAP = np.minimum((np.arange(H2) * (H / H2)).astype(np.int64), H - 1)


def lum(indices: np.ndarray, palette: np.ndarray) -> np.ndarray:
    rgb = palette[indices].astype(np.float32)
    return 0.299 * rgb[..., 0] + 0.587 * rgb[..., 1] + 0.114 * rgb[..., 2]


def dilate(mask: np.ndarray, r: int = 2) -> np.ndarray:
    out = mask.copy()
    for dy in range(-r, r + 1):
        for dx in range(-r, r + 1):
            if dx == 0 and dy == 0:
                continue
            shifted = np.zeros_like(mask)
            ys = slice(max(dy, 0), H + min(dy, 0))
            yd = slice(max(-dy, 0), H + min(-dy, 0))
            xs = slice(max(dx, 0), W + min(dx, 0))
            xd = slice(max(-dx, 0), W + min(-dx, 0))
            shifted[yd, xd] = mask[ys, xs]
            out |= shifted
    return out


def index_edges(idx: np.ndarray, valid: np.ndarray) -> tuple[np.ndarray, np.ndarray]:
    """Pixels on an index change to a 4-neighbour (both valid): (big change, small change)."""
    big = np.zeros((H, W), bool)
    small = np.zeros((H, W), bool)
    i = idx.astype(np.int16)
    for a, b, va, vb, sl_a, sl_b in (
        (i[:, :-1], i[:, 1:], valid[:, :-1], valid[:, 1:], (slice(None), slice(0, -1)), (slice(None), slice(1, None))),
        (i[:-1, :], i[1:, :], valid[:-1, :], valid[1:, :], (slice(0, -1), slice(None)), (slice(1, None), slice(None))),
    ):
        diff = (a != b) & va & vb
        is_small = diff & (np.abs(a - b) <= 3) & ((a >> 3) == (b >> 3))
        is_big = diff & ~is_small
        for m, tgt in ((is_big, big), (is_small, small)):
            tgt[sl_a] |= m
            tgt[sl_b] |= m
    return big, small


def windows(ref: np.ndarray, ours: np.ndarray, overlay: np.ndarray):
    out = []
    for y in range(0, H2 - WIN + 1, STRIDE):
        for x in range(0, W - WIN + 1, STRIDE):
            if overlay[y : y + WIN, x : x + WIN].any():
                continue
            a = ref[y : y + WIN, x : x + WIN].astype(np.float64).ravel()
            b = ours[y : y + WIN, x : x + WIN].astype(np.float64).ravel()
            mx, my = a.mean(), b.mean()
            n = a.size - 1
            sx, sy = ((a - mx) ** 2).sum() / n, ((b - my) ** 2).sum() / n
            sxy = ((a - mx) * (b - my)).sum() / n
            num = (2 * mx * my + C1) * (2 * sxy + C2)
            den = (mx * mx + my * my + C1) * (sx + sy + C2)
            s = (1.0 if num <= 1e-12 else 0.0) if den <= 1e-12 else num / den
            out.append((x, y, s))
    return out


SHIFT = (0, 0)


def main() -> None:
    global SHIFT
    report_path, capture_dir, store_dir, out_csv = map(Path, sys.argv[1:5])
    if len(sys.argv) > 5:
        SHIFT = tuple(int(v) for v in sys.argv[5].split(","))
    report = read_report(report_path)
    store = RenderStore(store_dir)
    ref = Reference(capture_dir, store)
    rows_by_ordinal = {r.ordinal: r for r in report.per_frame}
    out_rows = []
    totals = np.zeros(len(SUB))
    wtotals = np.zeros(len(WCTX))
    pix = np.zeros(len(SUB))
    mis = np.zeros(len(SUB))
    rep_terrain = my_terrain = 0.0
    nscored = 0
    for m in ref.from_report(report):
        row = rows_by_ordinal[m.ordinal]
        cap = np.frombuffer(m.capture_indices(), np.uint8)[: W * H].reshape(H, W)
        cpal = np.array(m.capture_palette(), np.float32)
        frame = store.frame(m.film_tick)
        oidx = np.frombuffer(frame.indices, np.uint8)[: W * H].reshape(H, W)
        olay = np.frombuffer(frame.layers, "<u2")[: W * H].reshape(H, W)
        if SHIFT != (0, 0):
            sdx, sdy = SHIFT
            v = 185
            oidx = oidx.copy(); olay = olay.copy()
            for plane in (oidx, olay):
                view = plane[:v].copy()
                view = np.roll(view, (sdy, sdx), axis=(0, 1))
                if sdy < 0: view[sdy:, :] = view[sdy - 1, :]
                if sdy > 0: view[:sdy, :] = view[sdy, :]
                if sdx < 0: view[:, sdx:] = view[:, sdx - 1:sdx]
                if sdx > 0: view[:, :sdx] = view[:, sdx:sdx + 1]
                plane[:v] = view
        opal = np.frombuffer(frame.palette, np.uint8).reshape(256, 3).astype(np.float32)
        if cpal.max() <= 63:
            cpal = cpal * 255.0 / 63.0
        credits = store.credits(m.film_tick)
        overlay = np.zeros((H, W), bool)
        overlay[185:, :] = True
        if not credits:
            overlay |= cap == 255
        cap_sky = ((cap >= 227) & (cap <= 238)) | ((cap >= 224) & (cap <= 226)) | (cap == 239)
        terrain = (olay == 2) & ~cap_sky
        near_sky = dilate((olay == 0) | cap_sky)
        near_ocean = dilate(olay == 1)
        near_actor = dilate(olay >= 16)
        near_prop = dilate(olay == 3)
        tvalid = olay == 2
        big_o, small_o = index_edges(oidx, tvalid)
        big_c, small_c = index_edges(cap, ~cap_sky & (cap != 255))
        near_big = dilate(big_o | big_c, 1)
        near_small = dilate(small_o | small_c, 1)
        code = np.full((H, W), -1, np.int8)
        rest = terrain.copy()
        for k, m_ in enumerate((near_sky, near_ocean, near_actor, near_prop, near_big, near_small)):
            hit = rest & m_
            code[hit] = k
            rest &= ~hit
        code[rest] = 6
        ref_l = lum(cap, cpal)[ROWMAP]
        our_l = lum(oidx, opal)[ROWMAP]
        code2 = code[ROWMAP]
        ov2 = overlay[ROWMAP]
        wins = windows(ref_l, our_l, ov2)
        split = np.zeros(len(SUB))
        wsplit = np.zeros(len(WCTX))
        lay2 = olay[ROWMAP]
        csky2 = cap_sky[ROWMAP]
        edge2 = (big_o | big_c)[ROWMAP]
        shade2 = (small_o | small_c)[ROWMAP]
        ssim = 0.0
        for x, y, s in wins:
            ssim += s
            c = code2[y : y + WIN, x : x + WIN]
            counts = np.bincount(c[c >= 0], minlength=len(SUB))
            split += (1 - s) * counts / (WIN * WIN)
            # window context: what the whole window holds, first match wins
            if c.size and (c >= 0).any():
                tshare = (1 - s) * (c >= 0).sum() / (WIN * WIN)
                lay = lay2[y : y + WIN, x : x + WIN]
                cs = csky2[y : y + WIN, x : x + WIN]
                ed = edge2[y : y + WIN, x : x + WIN]
                sh = shade2[y : y + WIN, x : x + WIN]
                if (lay >= 16).any():
                    k = 0
                elif (lay == 3).any():
                    k = 1
                elif (lay == 0).any() or cs.any():
                    k = 2
                elif (lay == 1).any():
                    k = 3
                elif ed.any():
                    k = 4
                elif sh.any():
                    k = 5
                else:
                    k = 6
                wsplit[k] += tshare
        split /= max(len(wins), 1)
        wsplit /= max(len(wins), 1)
        wtotals += wsplit
        for k in range(len(SUB)):
            sel = code == k
            pix[k] += sel.sum()
            mis[k] += (sel & (cap != oidx)).sum()
        ssim /= max(len(wins), 1)
        mismatch = terrain & (cap != oidx)
        rt = (row.loss_by_class or {}).get("terrain", 0.0)
        rep_terrain += rt
        my_terrain += split.sum()
        totals += split
        nscored += 1
        out_rows.append(
            [m.ordinal, row.film_tick, m.film_tick, f"{row.ssim:.4f}", f"{ssim:.4f}", f"{rt:.5f}", f"{split.sum():.5f}"]
            + [f"{v:.5f}" for v in split]
            + [int(terrain.sum()), int(mismatch.sum())]
            + [f"{v:.5f}" for v in wsplit]
        )
    with out_csv.open("w", newline="", encoding="utf-8") as fh:
        w = csv.writer(fh)
        w.writerow(["ordinal", "film_tick", "render_tick", "ssim", "ssim_py", "terrain_report", "terrain_py", *SUB, "terrain_px", "terrain_mismatch_px", *["w_" + c for c in WCTX]])
        w.writerows(out_rows)
    n = max(nscored, 1)
    print(f"{report_path.parent.name}: scored {nscored}, terrain report {rep_terrain / n:.5f}, recomputed {my_terrain / n:.5f}")
    for name, v in zip(SUB, totals / n, strict=True):
        k = SUB.index(name)
        print(f"  {name:8s} {v:.5f} ({100 * v / max(my_terrain / n, 1e-9):.0f}%)  px {pix[k] / n:7.0f}/frame  idx-mismatch {100 * mis[k] / max(pix[k], 1):.0f}%")
    print("  by window context:")
    for name, v in zip(WCTX, wtotals / n, strict=True):
        print(f"  {name:10s} {v:.5f} ({100 * v / max(my_terrain / n, 1e-9):.0f}%)")


if __name__ == "__main__":
    main()
