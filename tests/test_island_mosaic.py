"""Offline tests for the island mosaic module and its CLI script (synthetic data only)."""

from __future__ import annotations

import sys
from pathlib import Path

import island_mosaic as script
import pytest
from PIL import Image

from stunt_reel import dataroot, flm_walk, island_mosaic, parity_pipeline


def test_film_walks_cleanly_with_two_trailing_slices() -> None:
    tiles = island_mosaic.tiles(0, 100, 0, 80, 60, 40)
    assert len(tiles) == 4
    film = island_mosaic.film_bytes(tiles, 70)
    slices = flm_walk.walk_film(film)
    assert len(slices) == len(tiles) + 2
    assert film[:4] == b"FILM"
    assert flm_walk.end_marker(film) is not None


def test_tile_grid_has_ordered_centres() -> None:
    cols, rows = island_mosaic.grid_shape(0, 150, 0, 90, 60, 40)
    assert (cols, rows) == (3, 3)
    tiles = island_mosaic.tiles(0, 150, 0, 90, 60, 40)
    assert tiles == [(i, j, 30 + 60 * i, 20 + 40 * j) for j in range(3) for i in range(3)]
    assert island_mosaic.grid_shape(0, 1, 0, 1, 60, 40) == (1, 1)


def test_tail_parsing_accepts_each_shape() -> None:
    defaults = island_mosaic.Tail(60.0, 40.0, 1536, 960, ("game", "ours"))
    assert island_mosaic.parse_tail([]) == defaults
    assert island_mosaic.parse_tail(["75.5", "50"]) == island_mosaic.Tail(
        75.5, 50.0, 1536, 960, ("game", "ours")
    )
    assert island_mosaic.parse_tail(["60", "40", "1024", "768"]) == island_mosaic.Tail(
        60.0, 40.0, 1024, 768, ("game", "ours")
    )
    assert island_mosaic.parse_tail(["60", "40", "game"]) == island_mosaic.Tail(
        60.0, 40.0, 1536, 960, ("game",)
    )
    assert island_mosaic.parse_tail(["ours"]) == island_mosaic.Tail(
        60.0, 40.0, 1536, 960, ("ours",)
    )
    assert island_mosaic.parse_tail(["60", "40", "1024", "768", "ours", "game"]) == (
        island_mosaic.Tail(60.0, 40.0, 1024, 768, ("ours", "game"))
    )


@pytest.mark.parametrize(
    "tokens",
    [
        ["60", "40", "1536"],
        ["60"],
        ["60", "40", "1536", "960", "1"],
        ["60", "40", "unknown"],
        ["game", "60"],
        ["0", "40"],
        ["60", "40", "1536.0", "960"],
    ],
)
def test_tail_parsing_rejects_bad_tokens(tokens: list[str]) -> None:
    with pytest.raises(ValueError, match=r"expected|must be|unknown variant"):
        island_mosaic.parse_tail(tokens)


def test_geometry_rejects_a_step_too_large_for_the_height() -> None:
    with pytest.raises(island_mosaic.StepTooLargeError, match="step is too large for that height"):
        island_mosaic.geometry(10, 100, 100, 320, 240)


def test_stitch_puts_plus_z_on_top_and_plus_x_right() -> None:
    x0, x1, z0, z1 = 0.0, 100.0, 0.0, 80.0
    step_x, step_z = 60.0, 40.0
    cols, rows = island_mosaic.grid_shape(x0, x1, z0, z1, step_x, step_z)
    assert (cols, rows) == (2, 2)
    geom = island_mosaic.geometry(100, step_x, step_z, 320, 240)
    assert geom.cell_w != geom.crop_w, "a 4:3 frame resizes the crop to square pixels"
    tiles = island_mosaic.tiles(x0, x1, z0, z1, step_x, step_z)
    colours = [
        (255, 0, 0),
        (0, 255, 0),
        (0, 0, 255),
        (255, 255, 0),
    ]
    frames = [
        island_mosaic.crop_frame(Image.new("RGB", (320, 240), colour), geom) for colour in colours
    ]
    mosaic = island_mosaic.stitch(frames, cols, rows, geom.cell_w, geom.crop_h)
    assert mosaic.size == (cols * geom.cell_w, rows * geom.crop_h)

    def pixel_at(i: int, j: int) -> tuple[int, int, int]:
        x = i * geom.cell_w + geom.cell_w // 2
        y = (rows - 1 - j) * geom.crop_h + geom.crop_h // 2
        pixel = mosaic.getpixel((x, y))
        assert isinstance(pixel, tuple), pixel
        return (int(pixel[0]), int(pixel[1]), int(pixel[2]))

    assert pixel_at(0, 0) == (255, 0, 0)
    assert pixel_at(1, 0) == (0, 255, 0)
    assert pixel_at(0, 1) == (0, 0, 255)
    assert pixel_at(1, 1) == (255, 255, 0)
    assert len(tiles) == len(frames)


def test_render_argv_for_each_variant() -> None:
    binary = Path("/opt/stuntreel")
    flm = Path("/out/NAME.flm")
    game_dir = Path("/data/builds/patch3")
    player = Path("/data/playone-dist/PLAYONE.EXE")
    sidata_dir = Path("/data/corpus/siarchive/Developer/FreeFlight/SIDATA")
    game = script.render_argv(
        binary,
        flm,
        "modern",
        1536,
        960,
        "1,2",
        Path("/out/NAME_game"),
        "game",
        game_dir=game_dir,
        player=player,
    )
    assert game == [
        str(binary),
        str(flm),
        "--look",
        "modern",
        "--no-vignette",
        "--width",
        "1536",
        "--height",
        "960",
        "--at-ticks",
        "1,2",
        "--out-dir",
        str(Path("/out/NAME_game")),
        "--headless",
        "--software-only",
        "--game",
        str(game_dir),
        "--player",
        str(player),
    ]
    game_sidata = script.render_argv(
        binary,
        flm,
        "modern",
        1536,
        960,
        "1,2",
        Path("/out/NAME_game"),
        "game",
        game_dir=game_dir,
        sidata_dir=sidata_dir,
    )
    assert game_sidata[-4:] == ["--game", str(game_dir), "--sidata", str(sidata_dir)]
    with pytest.raises(ValueError, match="not both"):
        script.render_argv(
            binary,
            flm,
            "modern",
            1536,
            960,
            "1,2",
            Path("/out/NAME_game"),
            "game",
            game_dir=game_dir,
            player=player,
            sidata_dir=sidata_dir,
        )
    ours = script.render_argv(
        binary,
        flm,
        "diagnostic",
        640,
        400,
        "1,2",
        Path("/out/NAME_ours"),
        "ours",
        packs="generated",
    )
    assert ours == [
        str(binary),
        str(flm),
        "--look",
        "diagnostic",
        "--width",
        "640",
        "--height",
        "400",
        "--at-ticks",
        "1,2",
        "--out-dir",
        str(Path("/out/NAME_ours")),
        "--headless",
        "--software-only",
        "--force-open-models",
        "--packs",
        "generated",
    ]
    ours_default = script.render_argv(
        binary,
        flm,
        "modern",
        640,
        400,
        "3",
        Path("/out/NAME_ours"),
        "ours",
    )
    assert "--packs" not in ours_default
    assert "--force-open-models" in ours_default


def test_main_renders_variants_clears_old_ticks_and_prints_mosaics(
    tmp_path: Path,
    monkeypatch: pytest.MonkeyPatch,
    capsys: pytest.CaptureFixture[str],
) -> None:
    root = tmp_path / "data"
    game = root / "builds" / "patch3"
    kit = root / "playone-dist"
    game.mkdir(parents=True)
    kit.mkdir(parents=True)
    (kit / "PLAYONE.EXE").write_bytes(b"MZ")
    monkeypatch.setenv(dataroot.DATA_ENV, str(root))
    dataroot.data_root.cache_clear()
    monkeypatch.setattr(script, "binary_path", lambda: Path("/opt/stuntreel"))

    calls: list[list[str]] = []

    def run_command(
        argv: list[str], env: dict[str, str] | None = None, timeout: float | None = None
    ) -> tuple[int, str]:
        del env, timeout
        calls.append(argv)
        frame_dir = Path(argv[argv.index("--out-dir") + 1])
        ticks = argv[argv.index("--at-ticks") + 1].split(",")
        for tick in ticks:
            colour = (int(tick) * 40 % 256, 100, 200)
            Image.new("RGB", (320, 240), colour).save(frame_dir / f"tick_{int(tick):05d}.png")
        return 0, ""

    monkeypatch.setattr(parity_pipeline, "run_command", run_command)
    out = tmp_path / "out"
    frames = out / "NAME_game"
    frames.mkdir(parents=True)
    (frames / "tick_99999.png").write_bytes(b"stale")
    (frames / "keep.txt").write_text("keep")

    code = script.main(
        [
            "--no-build",
            "--look",
            "modern",
            str(out),
            "NAME",
            "0",
            "100",
            "0",
            "80",
            "100",
            "60",
            "40",
            "320",
            "240",
            "game",
        ]
    )

    assert code == 0
    assert (out / "NAME.flm").is_file()
    assert not (frames / "tick_99999.png").exists()
    assert (frames / "keep.txt").read_text() == "keep"
    assert sorted(path.name for path in frames.glob("tick_*.png")) == [
        f"tick_{tick:05d}.png" for tick in range(1, 5)
    ]
    assert (out / "NAME_game.png").is_file()
    assert len(calls) == 1
    argv = calls[0]
    assert "--game" in argv
    assert "--player" in argv
    assert "--sidata" not in argv
    assert argv[argv.index("--player") + 1] == str(kit / "PLAYONE.EXE")
    assert argv[argv.index("--look") + 1] == "modern"
    lines = capsys.readouterr().out.splitlines()
    assert len(lines) == 1
    assert str(out / "NAME_game.png") in lines[0]
    assert "px/m" in lines[0]
    assert "x" in lines[0]
    assert sys.modules["island_mosaic"] is script
