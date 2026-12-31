"""Run the #3738 benchmark cases sequentially and retain each result."""

import argparse
import itertools
import json
import shutil
import subprocess
from dataclasses import dataclass
from pathlib import Path


SCENES = {
    "police": ("corpus/siarchive/Films/FLMOnly/POLICE.FLM", "0:500:5"),
    "loc1300": ("builds/patch3/VAULT/LOCATION.FLM", "1300:1400:1"),
    "loc2350": ("builds/patch3/VAULT/LOCATION.FLM", "2350:2450:1"),
    "balloon": ("builds/patch3/VAULT/BALLOON.FLM", "1080:1180:1"),
    "sz3": ("corpus/siarchive/Films/MultiFLM/SZilla/SZ3.FLM", "5500:5600:1"),
    "loc2700": ("builds/patch3/VAULT/LOCATION.FLM", "2700:2800:1"),
}
ADAPTERS = ("610m", "4070")
MAIN = "stunt_renderer_render_pass"
SKIPS = {
    "ground": "stunt_mode13h_ground_pipeline",
    "ground-outline": "stunt_ground_edge_pipeline,stunt_ground_edge_depth_pipeline",
    "streamed-world": "stunt_mode13h_terrain_pipeline",
    "streamed-outline": "stunt_edge_pipeline",
    "instanced-fill": "stunt_instanced_fill_pipeline",
    "instanced-outline": "stunt_instanced_edge_pipeline",
    "decal": "stunt_mode13h_decal_pipeline,stunt_decal_depth_pipeline",
    "decal-outline": "stunt_edge_decal_pipeline",
    "actors": "stunt_mode13h_base_pipeline",
    "sprites": ",".join(
        f"stunt_modern_sprite_{prefix}{suffix}_pipeline"
        for prefix, suffix in itertools.product(("", "clear_"), ("placed", "unplaced"))
    ),
    "sky": "stunt_sky_pipeline",
    "particles": ",".join(
        (
            "stunt_modern_particle_sphere_pipeline",
            "stunt_modern_particle_spark_pipeline",
            "stunt_modern_particle_spark_over_pipeline",
            "stunt_modern_particle_spark_halo_pipeline",
            "stunt_modern_particle_spark_hot_pipeline",
            "stunt_modern_smoke_card_pipeline",
            "stunt_modern_rotor_pipeline",
        )
    ),
}


@dataclass(frozen=True)
class Case:
    scene: str
    gpu: str
    name: str = "base"
    mode: str = "gpu"
    quality: str = "standard"
    sun: str = "film"
    passes: int = 1
    extra: tuple[str, ...] = ()


def cases(group: str, output: Path) -> list[Case]:
    """Return one round in the order used for the first run."""
    focus = ("police", "loc1300")
    scenes = tuple(SCENES)[:5]
    if group == "controls":
        return [
            case
            for gpu in ADAPTERS
            for case in (
                Case("police", gpu, "draw-control", extra=("--skip", SKIPS["instanced-outline"])),
                Case("police", gpu, "gpu-unskipped"),
                Case("police", gpu, "cpu-unthrottled", "cpu", passes=5),
                Case("police", gpu, "cpu-serial", "cpu", passes=5, extra=("--serial",)),
                *(Case(scene, gpu, "film-smoke") for scene in scenes[1:]),
            )
        ]
    if group in ("gpu", "ao", "cpu"):
        chosen = focus if group == "ao" else scenes
        suns = ("film",) if group == "cpu" else ("film", "dusk")
        qualities = ("high",) if group == "ao" else ("standard", "high")
        return [
            Case(scene, gpu, group, "cpu" if group == "cpu" else "gpu", quality, sun, 5 if group == "cpu" else 1)
            for scene, quality, sun, gpu in itertools.product(chosen, qualities, suns, ADAPTERS)
        ]
    if group == "trace":
        outlines = ",".join(SKIPS[name] for name in SKIPS if name.endswith("-outline"))
        return [
            Case(scene, gpu, name, "cpu", passes=5 if name in ("profile", "calls") else 1, extra=flags)
            for scene, gpu in itertools.product(focus, ADAPTERS)
            for name, flags in (
                ("profile", ("--profile", str(output / f"{scene}-{gpu}.cpuprofile"))),
                ("calls", ("--calls",)),
                ("trace", ("--trace", str(output / f"{scene}-{gpu}-trace.json"))),
                ("trace-serial", ("--serial", "--trace", str(output / f"{scene}-{gpu}-trace-serial.json"))),
                ("skip-outlines", ("--skip", outlines)),
            )
        ]
    if group == "skips":
        names = ("base-first", *tuple(SKIPS)[:6], "base-middle", *tuple(SKIPS)[6:], "base-last")
        return [
            Case(scene, gpu, name, extra=("--skip", SKIPS[name]) if name in SKIPS else ())
            for scene, gpu, name in itertools.product(focus, ADAPTERS, names)
        ]
    if group == "pacing":
        return [
            Case("loc2700", "610m", name, "cpu", sun=sun, passes=3, extra=flags)
            for sun, (name, flags) in itertools.product(
                ("film", "dusk"),
                (("unthrottled", ()), ("serial", ("--serial",)), ("throttled", ("--throttled",))),
            )
        ]
    if group == "shaders":
        return [
            case
            for scene, gpu in itertools.product(focus, ADAPTERS)
            for case in (
                Case(scene, gpu, "shader-baseline"),
                Case(scene, gpu, "opaque", extra=("--rewrite", str(output / "opaque.json"))),
                Case(scene, gpu, "standard-specialized", extra=("--rewrite", str(output / "specialized.json"))),
            )
        ]
    if group == "outlines":
        rewrites = Path(__file__).resolve().parent / "rewrites"
        variants = (
            ("skipped", ("--skip", SKIPS["instanced-outline"])),
            ("point", ("--rewrite", str(rewrites / "point.json"))),
            ("work-point", ("--rewrite", str(rewrites / "work-point.json"))),
            ("a", ("--rewrite", str(rewrites / "variant-a.json"))),
            ("b", ("--rewrite", str(rewrites / "variant-b.json"))),
        )
        return [
            case
            for scene, gpu in itertools.product(focus, ADAPTERS)
            for case in (
                Case(scene, gpu, "control-0"),
                *(
                    item
                    for index, (name, flags) in enumerate(variants, 1)
                    for item in (
                        Case(scene, gpu, name, extra=flags),
                        Case(scene, gpu, f"control-{index}"),
                    )
                ),
            )
        ]
    raise ValueError(group)


def run_case(case: Case, args: argparse.Namespace, round_number: int) -> None:
    film, ticks = SCENES[case.scene]
    stem = f"{args.group}-{round_number}-{case.scene}-{case.gpu}-{case.quality}-{case.sun}-{case.name}"
    result = args.output / f"{stem}.json"
    if result.exists():
        return
    if shutil.disk_usage(args.output).free < 5 * 1024**3:
        raise RuntimeError("Less than 5 GiB free on the benchmark drive")
    port = 4323 if args.group == "ao" else 4322
    cmd = [
        args.node, str(args.harness), "--url", f"http://localhost:{port}/stunt-reel/player/",
        "--film", str(args.data / film), "--ticks", ticks,
        "--mode", case.mode, "--passes", str(case.passes), "--quality", case.quality,
        "--sun", case.sun, "--out", str(result), *case.extra,
    ]
    if case.gpu == "4070":
        cmd += ["--gpu", "nvidia"]
    print(f"starting {stem}", flush=True)
    with result.with_suffix(".log").open("wb") as log:
        subprocess.run(cmd, stdout=log, stderr=subprocess.STDOUT, check=True)
    data = json.loads(result.read_text(encoding="utf-8"))
    frames = data["frames"]
    if args.group == "ao" and not any("stunt_occlusion_depth_pass" in frame["gpu"] for frame in frames):
        result.rename(result.with_name(f"{result.stem}-failed.json"))
        raise RuntimeError("The High + AO build did not run its occlusion depth pass")
    wall = sum(data["wall"]) / len(data["wall"])
    timing = f"{len(frames)} frames, {wall:.2f} ms wall"
    if case.mode == "gpu":
        main = sum(frame["gpu"].get(MAIN, 0) for frame in frames) / len(frames)
        timing += f", {main:.2f} ms GPU main"
    print(f"{stem}: {timing}", flush=True)


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "group", choices=("controls", "gpu", "ao", "cpu", "trace", "skips", "pacing", "shaders", "outlines")
    )
    parser.add_argument("--node", default="node")
    parser.add_argument("--harness", type=Path, required=True)
    parser.add_argument("--data", type=Path, required=True)
    parser.add_argument("--output", type=Path, required=True)
    parser.add_argument("--rounds", type=int, default=1)
    parser.add_argument("--only-gpu", choices=ADAPTERS)
    parser.add_argument("--only-scene", choices=tuple(SCENES))
    args = parser.parse_args()
    args.output.mkdir(parents=True, exist_ok=True)
    selected = cases(args.group, args.output)
    if args.only_gpu:
        selected = [case for case in selected if case.gpu == args.only_gpu]
    if args.only_scene:
        selected = [case for case in selected if case.scene == args.only_scene]
    for round_number in range(1, args.rounds + 1):
        for case in selected if round_number % 2 else reversed(selected):
            run_case(case, args, round_number)


if __name__ == "__main__":
    main()
