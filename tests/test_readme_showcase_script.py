"""The readme-showcase command: clip timing, commands and the encode passes."""

from __future__ import annotations

import importlib.util
from pathlib import Path
from typing import Any

SCRIPTS = Path(__file__).resolve().parent.parent / "python" / "scripts"


def _load() -> Any:
    spec = importlib.util.spec_from_file_location("readme_showcase", SCRIPTS / "readme_showcase.py")
    assert spec is not None
    assert spec.loader is not None
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


readme_showcase = _load()


def test_a_clip_starts_at_the_held_timeline_second_of_its_tick() -> None:
    clip = readme_showcase.Clip("intro", 2650, 3075)
    assert clip.offset == 52.92
    assert clip.length == 8.5


def test_the_five_clips_total_the_showcase_length() -> None:
    assert sum(clip.length for clip in readme_showcase.CLIPS) == 27.7


def test_the_composite_renders_the_sharp_modern_panel_with_sun_shadows() -> None:
    args = readme_showcase.parse_args([])
    command = readme_showcase.composite_command(readme_showcase.CLIPS[0], Path("x.mp4"), args)
    assert "--held" in command
    assert "--sharp" in command
    assert command[command.index("--modern-extras") + 1] == readme_showcase.MODERN_EXTRAS


def test_the_encode_is_two_pass_at_the_bitrate() -> None:
    first, second = readme_showcase.encode_commands(Path("j.mkv"), Path("o.mp4"), 1350, Path("log"))
    assert first[first.index("-pass") + 1] == "1"
    assert second[second.index("-pass") + 1] == "2"
    assert "1350k" in second


def test_no_software_only_omits_the_flag() -> None:
    default_args = readme_showcase.parse_args([])
    default_cmd = readme_showcase.composite_command(
        readme_showcase.CLIPS[0], Path("x.mp4"), default_args
    )
    assert "--software-only" in default_cmd
    args = readme_showcase.parse_args(["--no-software-only"])
    command = readme_showcase.composite_command(readme_showcase.CLIPS[0], Path("x.mp4"), args)
    assert "--software-only" not in command
