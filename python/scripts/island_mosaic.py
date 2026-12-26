"""Render top-down island tile mosaics, game beside ours.

Usage::

    mise run island-mosaic -- OUT NAME X0 X1 Z0 Z1 HEIGHT [STEP_X STEP_Z]
        [WIDTH HEIGHT_PX] [game|ours ...] [--look modern|diagnostic] [--packs P,..]
        [--game DIR] [--player PLAYONE.EXE | --sidata DIR] [--no-build]

OUT/NAME.flm holds one straight-down slice per tile;
OUT/NAME_<variant>/tick_NNNNN.png holds the frames and OUT/NAME_<variant>.png the mosaic.
The numeric tail is 0, 2 or 4 leading tokens (step, then frame size); the rest names variants
(``game``, ``ours``; default both). One line per mosaic gives its path, pixel size and px/m.

Facts:

- The camera's DOS y is ``-height``; straight down is pitch word rx = 270 degrees; vars 14 and
  15 must be 32768 or the frame is black.
- ``--at-ticks``: tick n+1 shows slice n (ticks 0 and 1 are identical) and the film's last
  ticks are dropped, hence two trailing slices.
- The renderer's horizontal ground span is 1.6 times the vertical span at any frame size.
- Near pieces draw only within a distance that varies by piece: the straight ramps' near rows
  still draw at 70 m, but the interchange kits ``0x0417`` and ``0x041E`` draw only with the
  camera below about 20 m, above which their far stand-ins ``0x0415`` and ``0x041D`` draw.
  So a 70 m mosaic shows a mix of near and far pieces.
- Output pictures show the game's shapes: they stay out of the repository and PRs.
  Rendering is local-only.
"""

from __future__ import annotations

import argparse
import os
import sys
from pathlib import Path

from stunt_reel import dataroot, island_mosaic, parity_pipeline, public_assets
from stunt_reel.images import load_rgb
from stunt_reel.link import binary_locked, binary_path

#: Default game tree names under the data root's builds directory.
PATCH3 = "patch3"
PATCHED = "patched"
#: What a missing playone-dist kit needs fetched.
KIT_FETCH = "mise run public-assets -- fetch"


def parse_args(argv: list[str] | None = None) -> argparse.Namespace:
    """Parse the script's arguments; tail tokens collect after HEIGHT."""
    parser = argparse.ArgumentParser(
        description=__doc__,
        formatter_class=argparse.RawDescriptionHelpFormatter,
    )
    parser.add_argument("out", type=Path, help="output directory")
    parser.add_argument("name", help="output file stem")
    parser.add_argument("x0", type=float)
    parser.add_argument("x1", type=float)
    parser.add_argument("z0", type=float)
    parser.add_argument("z1", type=float)
    parser.add_argument("height", type=float, help="camera height above the ground")
    parser.add_argument("tail", nargs="*", help="step, frame size and variants")
    parser.add_argument(
        "--look",
        default="modern",
        choices=("modern", "diagnostic"),  # mode13h writes no tick_NNNNN.png stills
        help="stuntreel look (default modern)",
    )
    parser.add_argument("--packs", default=None, help="PACK[,PACK]: ours variant's pack order")
    parser.add_argument("--game", type=Path, default=None, help="game tree for the game variant")
    island = parser.add_mutually_exclusive_group()
    island.add_argument(
        "--player",
        type=Path,
        default=None,
        help="PLAYONE.EXE for the game variant (default: the playone-dist kit's)",
    )
    island.add_argument(
        "--sidata",
        type=Path,
        default=None,
        help="SIDATA directory for the game variant, instead of the default --player",
    )
    parser.add_argument("--no-build", action="store_true", help="reuse the release binary")
    return parser.parse_args(argv)


def render_argv(
    binary: Path,
    flm: Path,
    look: str,
    width: int,
    height_px: int,
    ticks: str,
    frame_dir: Path,
    variant: str,
    *,
    game_dir: Path | None = None,
    player: Path | None = None,
    sidata_dir: Path | None = None,
    packs: str | None = None,
) -> list[str]:
    """The ``stuntreel`` command for one variant."""
    argv = [
        str(binary),
        str(flm),
        "--look",
        look,
        # stuntreel refuses --no-vignette under any other look.
        *(["--no-vignette"] if look == "modern" else []),
        "--width",
        str(width),
        "--height",
        str(height_px),
        "--at-ticks",
        ticks,
        "--out-dir",
        str(frame_dir),
        "--headless",
        "--software-only",
    ]
    if variant == "game":
        if game_dir is None or (player is None) == (sidata_dir is None):
            raise ValueError(
                "the game variant needs --game and either --player or --sidata, not both"
            )
        argv += ["--game", str(game_dir)]
        if player is not None:
            argv += ["--player", str(player)]
        elif sidata_dir is not None:
            argv += ["--sidata", str(sidata_dir)]
    elif variant == "ours":
        argv += ["--force-open-models"]
        if packs is not None:
            argv += ["--packs", packs]
    else:
        raise ValueError(f"unknown variant {variant!r}; expected game or ours")
    return argv


def default_game_dir() -> Path:
    """The data root's Patch #3 game tree when built, else its patched tree."""
    root = dataroot.data_root()
    patch3 = root / "builds" / PATCH3
    return patch3 if patch3.is_dir() else root / "builds" / PATCHED


def default_player() -> Path:
    """The data root's ``playone-dist/PLAYONE.EXE``."""
    return dataroot.data_root() / public_assets.INTO / "PLAYONE.EXE"


def main(argv: list[str] | None = None) -> int:
    """Build the film, render each asked variant and print each mosaic; the exit code."""
    args = parse_args(argv)
    try:
        tail = island_mosaic.parse_tail(args.tail)
        island_mosaic.validate(args.x0, args.x1, args.z0, args.z1, args.height, tail)
        tile_list = island_mosaic.tiles(
            args.x0, args.x1, args.z0, args.z1, tail.step_x, tail.step_z
        )
        geom = island_mosaic.geometry(
            args.height, tail.step_x, tail.step_z, tail.width, tail.height_px
        )
    except ValueError as err:
        print(f"island_mosaic: {err}", file=sys.stderr)
        return 2

    game_dir: Path | None = None
    player: Path | None = None
    sidata_dir: Path | None = None
    if "game" in tail.variants:
        game_dir = args.game if args.game is not None else default_game_dir()
        if not game_dir.is_dir():
            print(f"island_mosaic: missing game directory {game_dir}", file=sys.stderr)
            return 1
        if args.sidata is not None:
            sidata_dir = args.sidata
            if not sidata_dir.is_dir():
                print(f"island_mosaic: missing sidata directory {sidata_dir}", file=sys.stderr)
                return 1
        else:
            # Match ours's PLAYONE.EXE island and anchors: FreeFlight's ANCHORPT.DAT marks
            # anchors 51, 68 and 71 as sentinels, dropping leaf 0x060E (#3656).
            player = args.player if args.player is not None else default_player()
            if not player.is_file():
                print(
                    f"island_mosaic: missing player executable {player}; {KIT_FETCH}",
                    file=sys.stderr,
                )
                return 1

    if not args.no_build:
        if binary_locked(binary_path()):
            print(
                "island_mosaic: release binary is in use; rerun with --no-build",
                file=sys.stderr,
            )
            return 2
        parity_pipeline.build_release()
    binary = binary_path()

    args.out.mkdir(parents=True, exist_ok=True)
    flm = args.out / f"{args.name}.flm"
    flm.write_bytes(island_mosaic.film_bytes(tile_list, args.height))
    cols, rows = island_mosaic.grid_shape(
        args.x0, args.x1, args.z0, args.z1, tail.step_x, tail.step_z
    )
    ticks = ",".join(str(tick) for tick in range(1, len(tile_list) + 1))
    for variant in tail.variants:
        frame_dir = args.out / f"{args.name}_{variant}"
        frame_dir.mkdir(parents=True, exist_ok=True)
        for stale in frame_dir.glob("tick_*.png"):
            if stale.is_file():
                stale.unlink()
        argv = render_argv(
            binary,
            flm,
            args.look,
            tail.width,
            tail.height_px,
            ticks,
            frame_dir,
            variant,
            game_dir=game_dir,
            player=player,
            sidata_dir=sidata_dir,
            packs=args.packs,
        )
        code, output = parity_pipeline.run_command(argv, dict(os.environ))
        if code != 0:
            print(
                f"island_mosaic: {variant} render failed (exit {code}): {output.strip()}",
                file=sys.stderr,
            )
            return 1
        frame_paths = [frame_dir / f"tick_{tick:05d}.png" for tick in range(1, len(tile_list) + 1)]
        missing = [path for path in frame_paths if not path.is_file()]
        if missing:
            print(
                f"island_mosaic: {variant} render wrote no {missing[0]}",
                file=sys.stderr,
            )
            return 1
        frames = [island_mosaic.crop_frame(load_rgb(path), geom) for path in frame_paths]
        mosaic = island_mosaic.stitch(frames, cols, rows, geom.cell_w, geom.crop_h)
        mosaic_path = args.out / f"{args.name}_{variant}.png"
        mosaic.save(mosaic_path)
        print(f"{mosaic_path} {mosaic.width}x{mosaic.height} {geom.px_per_m_vertical:.2f} px/m")
    return 0


if __name__ == "__main__":
    sys.exit(main())
