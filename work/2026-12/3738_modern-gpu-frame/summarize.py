"""Reduce benchmark reports to run-level numeric evidence CSV."""

import argparse
import csv
import json
from pathlib import Path
from statistics import mean


def run_row(path: Path) -> dict[str, str | int | float]:
    """Summarize one validated browser run."""
    data = json.loads(path.read_text(encoding="utf-8"))
    frames = data["frames"]
    options = data["options"]
    frame_count = len(frames) // len(data["wall"])
    gaps = sorted(
        frame["at"] - frames[index - 1]["at"]
        for index, frame in enumerate(frames)
        if index % frame_count
    )
    row = {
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
        "serial": int(options["mode"] == "gpu" or options.get("serial", False)),
        "throttled": int(options.get("throttled", False)),
        "quality": data["view"]["quality"],
        "sun": data["view"]["sun"],
        "render_pass_count_mean": mean(frame["passes"] for frame in frames),
        "wall_ms": mean(data["wall"]),
        "callback_ms": mean(frame["cpu"] for frame in frames),
        "p50_interval_ms": gaps[len(gaps) // 2],
        "p95_interval_ms": gaps[int(0.95 * len(gaps))],
        "max_interval_ms": gaps[-1],
        "warm_ms": data["warmMs"],
        "write_buffer_bytes": mean(frame["bytes"] for frame in frames),
        "skip_draws_mean": mean(frame.get("skipped", 0) for frame in frames),
        "shader_rewrites": sum(data["rewritten"]),
    }
    for name in ("writeBuffer", "finish", "submit"):
        row[f"page_{name}_ms"] = mean(frame["ms"].get(name, 0) for frame in frames)
    if waits := data.get("waits"):
        row["queue_paced_wait_ms"] = mean(wait["paced"] for wait in waits)
        row["queue_tail_wait_ms"] = mean(wait["drain"] for wait in waits)
    for name in sorted({name for frame in frames for name in frame["calls"]}):
        row[f"calls_{name}_mean"] = mean(frame["calls"].get(name, 0) for frame in frames)
    if "gpu" in frames[0]:
        row["gpu_span_ms"] = mean(frame["span"] for frame in frames)
        row["gpu_union_ms"] = mean(frame["union"] for frame in frames)
        row["gpu_between_passes_ms"] = mean(frame["span"] - frame["union"] for frame in frames)
        for label in sorted({label for frame in frames for label in frame["gpu"]}):
            row[f"{label}_ms"] = mean(frame["gpu"].get(label, 0) for frame in frames)
    if trace := data.get("traceTaskMs"):
        row["trace_wall_ms"] = trace["wall"]
        for thread, task_ms in trace["threads"].items():
            if thread.endswith(" / CrGpuMain"):
                row["trace_cr_gpu_main_ms"] = task_ms
    return row


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("directory", type=Path)
    parser.add_argument("output", type=Path)
    args = parser.parse_args()
    rows = []
    for path in sorted(args.directory.glob("*.json")):
        with path.open(encoding="utf-8") as source:
            # Traces can be much larger than a run report.
            prefix = source.read(512)
        if '"options":' in prefix and not path.name.endswith("-failed.json"):
            rows.append(run_row(path))
    fields = list(dict.fromkeys(key for row in rows for key in row))
    with args.output.open("w", encoding="utf-8", newline="") as output:
        writer = csv.DictWriter(output, fieldnames=fields, lineterminator="\n")
        writer.writeheader()
        writer.writerows(rows)


if __name__ == "__main__":
    main()
