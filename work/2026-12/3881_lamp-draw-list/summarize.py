"""Reduce the lamp A/B run reports to one CSV row a run."""

from __future__ import annotations

import argparse
import csv
import json
from pathlib import Path
from statistics import mean

def run_row(path: Path) -> dict[str, str | int | float] | None:
    data = json.loads(path.read_text(encoding="utf-8"))
    if "options" not in data:
        return None
    options = data["options"]
    frames = data["frames"]
    row: dict[str, str | int | float] = {
        "run": path.stem,
        "adapter": data["adapter"],
        "chrome": data["chrome"],
        "canvas_width": data["canvas"][0],
        "canvas_height": data["canvas"][1],
        "frames": len(frames),
        "timestamp_query": int(data["timestamps"]),
        "errors": len(data["errors"]),
        "ticks": options["ticks"],
        "mode": options["mode"],
        "sun": data["view"]["sun"],
        "quality": data["view"]["quality"],
        "render_pass_count_mean": mean(frame["passes"] for frame in frames),
        "wall_ms": mean(data["wall"]),
        "callback_ms": mean(frame["cpu"] for frame in frames),
        "write_buffer_bytes": mean(frame["bytes"] for frame in frames),
    }
    for name in ("writeBuffer", "finish", "submit"):
        row[f"page_{name}_ms"] = mean(frame["ms"].get(name, 0) for frame in frames)
    if waits := data.get("waits"):
        row["queue_paced_wait_ms"] = mean(wait["paced"] for wait in waits)
        row["queue_tail_wait_ms"] = mean(wait["drain"] for wait in waits)
    if frames and "gpu" in frames[0]:
        row["gpu_span_ms"] = mean(frame["span"] for frame in frames)
        row["gpu_union_ms"] = mean(frame["union"] for frame in frames)
        row["gpu_between_passes_ms"] = mean(frame["span"] - frame["union"] for frame in frames)
        for label in sorted({label for frame in frames for label in frame["gpu"]}):
            row[f"{label}_ms"] = mean(frame["gpu"].get(label, 0) for frame in frames)
    if frames and frames[-1].get("calls"):
        for name in sorted(frames[-1]["calls"]):
            row[f"calls_{name}_mean"] = mean(frame["calls"].get(name, 0) for frame in frames)
    return row


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("directory", type=Path)
    parser.add_argument("output", type=Path)
    args = parser.parse_args()
    rows = []
    for path in sorted(args.directory.glob("*.json")):
        row = run_row(path)
        if row is not None:
            rows.append(row)
    fields = list(dict.fromkeys(key for row in rows for key in row))
    with args.output.open("w", encoding="utf-8", newline="") as output:
        writer = csv.DictWriter(output, fieldnames=fields, lineterminator="\n")
        writer.writeheader()
        writer.writerows(rows)


if __name__ == "__main__":
    main()
