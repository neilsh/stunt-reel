"""Label the rotor's or propeller's arm on a reference capture's pages from forced-arm renders (#1679).

Usage (from the checkout, through `mise exec -- uv run python`):

    label_arms.py --film location --solid DIR --line DIR [--ticks 628,650,...] --out labels.csv

`--solid` and `--line` are render stores of the film drawn with `BVGT 0x12` forced each way
(the temporary `DBG_ROTOR_ARM` switch at 2 and 1). For each page (every pinned page, or the
`--ticks` given) the two renders are read at the page's paired render tick and compared by their
*differing pixels* (in the rendered rows) and their *box*, grown by 3 pixels.
Two tests decide:

* *count*: of the differing pixels, how many the capture shows in the solid render's index and how
  many in the line render's; an arm wins by 5 pixels and a fifth of the differing pixels, else
  unclear (#1167 counted the rotor's two blade indices; a per-pixel count also serves the
  propellers, whose blades take other indices);
* *template*: the render that equals the capture on more box pixels, by 1% of the box or more,
  else unclear.

The label is the count's where the template agrees or is unclear, otherwise `unclear`; under 10
differing pixels the page is `unobservable`. The CSV carries the pinned capture's content hash (`references.toml` `sha256`), which a
recapture changes, and its archive's `all_sha256`, so a stale table is seen.
"""

from __future__ import annotations

import argparse
import csv
import sys
from pathlib import Path

import numpy as np

from stunt_reel import dataroot, references
from stunt_reel.matched_frames import Reference
from stunt_reel.parity_artifacts.store import RenderStore, read_page

#: Pixels the box grows by around the differing pixels.
GROW = 3
#: Below this many pixels where the forced renders differ, a page is unobservable.
MIN_DIFF = 10
#: The count test's least margin: this many pixels, and this share of the differing pixels.
MIN_COUNT = 5
COUNT_SHARE = 0.2


def grow(mask: np.ndarray, reach: int) -> np.ndarray:
    out = mask.copy()
    for dy in range(-reach, reach + 1):
        for dx in range(-reach, reach + 1):
            out |= np.roll(np.roll(mask, dy, axis=0), dx, axis=1)
    return out


def label(cap: np.ndarray, solid: np.ndarray, line: np.ndarray) -> dict[str, object]:
    diff = solid != line
    nd = int(diff.sum())
    box = grow(diff, GROW)
    n = int(box.sum())
    row: dict[str, object] = {"diff_px": nd, "box": n}
    if nd < MIN_DIFF:
        return row | {"count": "unobservable", "template": "unobservable", "label": "unobservable"}
    c_s = int(((cap == solid) & diff).sum())
    c_l = int(((cap == line) & diff).sum())
    need = max(MIN_COUNT, COUNT_SHARE * nd)
    count = "solid" if c_s - c_l >= need else "line" if c_l - c_s >= need else "unclear"
    agree_s = int((cap[box] == solid[box]).sum())
    agree_l = int((cap[box] == line[box]).sum())
    margin = max(1, int(0.01 * n))
    template = "solid" if agree_s - agree_l >= margin else "line" if agree_l - agree_s >= margin else "unclear"
    final = count if template in (count, "unclear") else "unclear"
    return row | {
        "solid_px": c_s,
        "line_px": c_l,
        "agree_solid": agree_s,
        "agree_line": agree_l,
        "count": count,
        "template": template,
        "label": final,
    }


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--film", required=True)
    parser.add_argument("--solid", type=Path, required=True)
    parser.add_argument("--line", type=Path, required=True)
    parser.add_argument("--ticks", default="")
    parser.add_argument("--out", type=Path, required=True)
    args = parser.parse_args()
    wanted = {int(t) for t in args.ticks.split(",") if t}
    solid_store, line_store = RenderStore(args.solid), RenderStore(args.line)
    geometry = solid_store.record.geometry
    width, rows = geometry.width, geometry.plane_rows()
    fields = ["film", "capture_sha256", "all_sha256", "film_tick", "render_tick", "bank_span", "slot_clock", "slot_ticks",
              "prev_slot_ticks", "bank_word_12", "prev_bank_word_12", "diff_px", "box", "solid_px", "line_px", "agree_solid", "agree_line", "count", "template", "label"]
    with references.open_reference(dataroot.data_root(), args.film) as directory:
        ref = Reference(directory, solid_store)
        sha = ref.capture.film.all_sha256 or ""
        pin = references.read_reference(dataroot.data_root(), args.film).sha256
        with args.out.open("w", newline="") as fh:
            out = csv.DictWriter(fh, fields, extrasaction="ignore")
            out.writeheader()
            for frame in ref.capture.frames:
                if wanted and frame.film_tick not in wanted:
                    continue
                rt = frame.render_tick
                if not (solid_store.holds(rt) and line_store.holds(rt)):
                    continue
                m = ref.matched_frame(frame, rt)
                cap = np.frombuffer(m.capture_indices(), np.uint8)[: width * rows].reshape(rows, width)

                def plane(store: RenderStore) -> np.ndarray:
                    return np.frombuffer(read_page(store, rt).indices, np.uint8)[: width * rows].reshape(rows, width)

                row = label(cap, plane(solid_store), plane(line_store))
                out.writerow(
                    row
                    | {
                        "film": args.film,
                        "capture_sha256": pin,
                        "all_sha256": sha,
                        "film_tick": frame.film_tick,
                        "render_tick": rt,
                        "bank_span": frame.bank_span,
                        "slot_clock": frame.slot_clock,
                        "slot_ticks": frame.slot_ticks,
                        "prev_slot_ticks": frame.prev_slot_ticks,
                        "bank_word_12": frame.bank_word_12,
                        "prev_bank_word_12": frame.prev_bank_word_12,
                    }
                )
    return 0


if __name__ == "__main__":
    sys.exit(main())
