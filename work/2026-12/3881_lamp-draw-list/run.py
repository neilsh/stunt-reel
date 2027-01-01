"""Run interleaved stock and prototype lamp benchmarks with ``prof.cjs``.

The prototype was a dedicated lamp draw list in ``crates/stunt-render``; its patch is
[`prototype.patch`](prototype.patch).  Both builds were served as separate static copies of
``site/dist`` on ports 4322 (stock) and 4323 (prototype) by a local static server mapping
``/stunt-reel/`` to each root.  Each run validates its adapter, canvas, frame count and
timestamp support before its JSON is kept.
"""

from __future__ import annotations

import argparse
import json
import os
import subprocess
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent


def run_case(args: argparse.Namespace, adapter: str, round_number: int, variant: str) -> None:
    sun = args.sun
    mode = args.mode
    passes = args.passes if args.passes is not None else (1 if mode == "gpu" else 5)
    film = args.data / args.film
    stem = f"lamp-{mode}-{sun}-{round_number}-{adapter}-{variant}-{mode}-{sun}"
    result = args.output / f"{stem}.json"
    if result.exists():
        print(f"skip existing {result.name}", flush=True)
        return
    port = 4322 if variant == "stock" else 4323
    url = args.url_template.format(port=port)
    cmd = [
        args.node,
        str(args.harness),
        "--url",
        url,
        "--film",
        str(film),
        "--ticks",
        args.ticks,
        "--mode",
        mode,
        "--passes",
        str(passes),
        "--quality",
        args.quality,
        "--sun",
        sun,
        "--out",
        str(result),
    ]
    if adapter == "4070":
        cmd += ["--gpu", "nvidia"]
    env = dict(os.environ)
    if args.node_path:
        env["NODE_PATH"] = args.node_path
    print(f"starting {stem}", flush=True)
    with result.with_suffix(".log").open("wb") as log:
        done = subprocess.run(cmd, stdout=log, stderr=subprocess.STDOUT, check=False, env=env)
    if done.returncode != 0:
        tail = result.with_suffix(".log").read_text(encoding="utf-8", errors="replace")[-1200:]
        raise RuntimeError(f"{stem} failed ({done.returncode}):\n{tail}")
    data = json.loads(result.read_text(encoding="utf-8"))
    wall = sum(data["wall"]) / len(data["wall"])
    line = f"{stem}: {len(data['frames'])} frames, {wall:.2f} ms wall"
    if mode == "gpu":
        means: dict[str, float] = {}
        for frame in data["frames"]:
            for label, value in frame["gpu"].items():
                means[label] = means.get(label, 0.0) + value / len(data["frames"])
        line += (
            f", main {means.get('stunt_renderer_render_pass', 0):.2f}"
            f", light {means.get('stunt_lamp_light_pass', 0):.2f}"
            f", apply {means.get('stunt_lamp_light_apply_pass', 0):.2f}"
            f", glow {means.get('stunt_lamp_glow_pass', 0):.2f}"
        )
    print(line, flush=True)


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--adapter", choices=("610m", "4070"), required=True)
    parser.add_argument("--mode", choices=("gpu", "cpu"), required=True)
    parser.add_argument("--sun", choices=("dusk", "film"), required=True)
    parser.add_argument("--rounds", type=int, default=2)
    parser.add_argument("--passes", type=int)
    parser.add_argument("--ticks", default="2350:2450:1")
    parser.add_argument("--quality", default="standard")
    parser.add_argument("--film", default="builds/patch3/VAULT/LOCATION.FLM")
    parser.add_argument("--data", type=Path, required=True, help="the shared data root")
    parser.add_argument("--harness", type=Path, default=Path("build/scratch/prof.cjs"))
    parser.add_argument("--node", default="node")
    parser.add_argument(
        "--url-template",
        default="http://localhost:{port}/stunt-reel/player/",
    )
    parser.add_argument("--node-path", default=None, help="NODE_PATH holding playwright")
    parser.add_argument("--output", type=Path, required=True)
    args = parser.parse_args()
    args.output.mkdir(parents=True, exist_ok=True)
    for round_number in range(1, args.rounds + 1):
        order = ("stock", "proto") if round_number % 2 else ("proto", "stock")
        for variant in order:
            run_case(args, args.adapter, round_number, variant)
    return 0


if __name__ == "__main__":
    try:
        sys.exit(main())
    except RuntimeError as err:
        print(err, file=sys.stderr)
        sys.exit(1)
