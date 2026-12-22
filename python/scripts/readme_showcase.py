"""Regenerate the README showcase video: render, cut, stitch and encode the five clips.

Each clip is a 2x2 ``composite-video`` of one film (capture, Classic, Modern, Diagnostic) with
the Modern panel sharp and sun shadows on, rendered from the checked-out renderer, so a rerun
picks up the current modern look. The clips are cut from the ``--held`` timeline, where film
tick ``T`` is at ``(T - 4) / 50`` seconds, joined with hard cuts and encoded two-pass H.264
under NOTICE.md's committed-clip cap. Needs ``cloud-assets fetch captures-video-<film>`` for
each film (not part of the default fetch).
"""

from __future__ import annotations

import argparse
import shutil
import subprocess
import sys
from dataclasses import dataclass
from pathlib import Path

SIZE_CAP_BYTES = 5 * 1024 * 1024
TICKS_PER_SECOND = 50
TICK_ORIGIN = 4
# Bloom, detail, grade and vignette are on by default now; only the opt-in sun-shadows is passed (clouds stays off).
MODERN_EXTRAS = "sun-shadows"
FPS = 25


@dataclass(frozen=True)
class Clip:
    """A span of one film, in film ticks."""

    film: str
    start: int
    end: int

    @property
    def offset(self) -> float:
        """Seconds into the film's composite at which the clip starts."""
        return (self.start - TICK_ORIGIN) / TICKS_PER_SECOND

    @property
    def length(self) -> float:
        """Clip length in seconds."""
        return (self.end - self.start) / TICKS_PER_SECOND


CLIPS = (
    Clip("intro", 2650, 3075),
    Clip("location", 3550, 3800),
    Clip("traintnl", 354, 604),
    Clip("location", 1410, 1620),
    Clip("bomb", 2654, 2904),
)


def parse_args(argv: list[str] | None = None) -> argparse.Namespace:
    """Parse the command line."""
    parser = argparse.ArgumentParser(
        description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter
    )
    parser.add_argument("--out", type=Path, default=Path("target/readme-showcase/showcase.mp4"))
    parser.add_argument(
        "--bitrate-kbps", type=int, default=1350, help="video bitrate (default 1350)"
    )
    parser.add_argument("--poster-tick", type=int, default=2735, help="INTRO tick for the poster")
    parser.add_argument(
        "--modern-extras",
        default=MODERN_EXTRAS,
        help="composite-video --modern-extras (default %(default)s; add clouds)",
    )
    parser.add_argument(
        "--software-only",
        action=argparse.BooleanOptionalAction,
        default=True,
        help="pass --software-only to composite-video (default on; disable with --no-software-only)",
    )
    parser.add_argument(
        "--reuse", action="store_true", help="reuse composites already in the work dir"
    )
    parser.add_argument("--video-dir", type=Path, default=None, help="passed to composite-video")
    parser.add_argument("--data-root", type=Path, default=None, help="passed to composite-video")
    return parser.parse_args(argv)


def composite_command(clip: Clip, out: Path, args: argparse.Namespace) -> list[str]:
    """The ``composite-video`` run of the clip's whole film."""
    command = [
        "mise", "run", "composite-video", "--", "--film", clip.film, "--held",
        "--views", "capture,mode13h,modern,diagnostic", "--columns", "2", "--scale", "2",
        "--sharp", "--modern-extras", args.modern_extras, "--out", str(out),
    ]  # fmt: skip
    if args.software_only:
        command.append("--software-only")
    if args.video_dir is not None:
        command += ["--video-dir", str(args.video_dir)]
    if args.data_root is not None:
        command += ["--data-root", str(args.data_root)]
    return command


def cut_command(clip: Clip, source: Path, out: Path) -> list[str]:
    """Cut the clip from its film's composite, lossless-ish, at 25 fps."""
    return [
        "ffmpeg", "-y", "-v", "error", "-ss", f"{clip.offset:.3f}", "-i", str(source),
        "-t", f"{clip.length:.3f}", "-r", str(FPS), "-an",
        "-c:v", "libx264", "-qp", "0", "-pix_fmt", "yuv444p", str(out),
    ]  # fmt: skip


def concat_listing(names: list[str]) -> str:
    """An ffmpeg concat list joining *names* with hard cuts."""
    return "".join(f"file '{name}'\n" for name in names)


def encode_commands(joined: Path, out: Path, kbps: int, log: Path) -> list[list[str]]:
    """The two passes of the final libx264 encode."""
    common = [
        "ffmpeg", "-y", "-v", "error", "-i", str(joined), "-c:v", "libx264", "-preset", "veryslow",
        "-b:v", f"{kbps}k", "-pix_fmt", "yuv420p", "-passlogfile", str(log), "-an",
    ]  # fmt: skip
    first = [*common, "-pass", "1", "-f", "null", "/dev/null"]
    second = [*common, "-pass", "2", "-movflags", "+faststart", str(out)]
    return [first, second]


def run(command: list[str]) -> None:
    """Run *command*, failing loudly."""
    print("+", " ".join(command), flush=True)
    subprocess.run(command, check=True)  # noqa: S603


def main(argv: list[str] | None = None) -> int:
    """Render, cut, stitch and encode the showcase, then write its poster."""
    args = parse_args(argv)
    if shutil.which("ffmpeg") is None:
        print("readme-showcase: ffmpeg is not on PATH", file=sys.stderr)
        return 1
    out: Path = args.out
    work = out.parent / "work"
    work.mkdir(parents=True, exist_ok=True)
    composites: dict[str, Path] = {}
    for clip in CLIPS:
        if clip.film not in composites:
            composites[clip.film] = work / f"{clip.film}-composite.mp4"
            if not (args.reuse and composites[clip.film].exists()):
                run(composite_command(clip, composites[clip.film], args))
    names = []
    for number, clip in enumerate(CLIPS, 1):
        cut = work / f"clip{number}-{clip.film}-{clip.start}.mkv"
        run(cut_command(clip, composites[clip.film], cut))
        names.append(cut.name)
    listing = work / "clips.txt"
    listing.write_text(concat_listing(names))
    joined = work / "joined.mkv"
    run(
        [
            "ffmpeg",
            "-y",
            "-v",
            "error",
            "-f",
            "concat",
            "-i",
            str(listing),
            "-c",
            "copy",
            str(joined),
        ]
    )
    for command in encode_commands(joined, out, args.bitrate_kbps, work / "pass"):
        run(command)
    intro = CLIPS[0]
    poster_at = (args.poster_tick - intro.start) / TICKS_PER_SECOND
    poster = out.with_suffix(".png")
    run(
        [
            "ffmpeg",
            "-y",
            "-v",
            "error",
            "-ss",
            f"{poster_at:.3f}",
            "-i",
            str(out),
            "-frames:v",
            "1",
            str(poster),
        ]
    )
    size = out.stat().st_size
    total = sum(clip.length for clip in CLIPS)
    print(f"{out}: {size} bytes, {total:.1f} s; poster {poster}")
    if size > SIZE_CAP_BYTES:
        print(
            f"readme-showcase: {size} bytes is over NOTICE.md's {SIZE_CAP_BYTES} cap; "
            f"rerun with a lower --bitrate-kbps (now {args.bitrate_kbps})",
            file=sys.stderr,
        )
        return 2
    return 0


if __name__ == "__main__":
    sys.exit(main())
