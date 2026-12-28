"""Offline tests for `python/scripts/parity_frame.py` (synthetic data only)."""

from __future__ import annotations

import argparse
import json
import struct
import sys
import zlib
from dataclasses import replace
from pathlib import Path

import numpy as np
import pytest
from PIL import Image

SCRIPTS_DIR = Path(__file__).resolve().parent.parent / "python" / "scripts"
if str(SCRIPTS_DIR) not in sys.path:
    sys.path.insert(0, str(SCRIPTS_DIR))

import parity_frame  # noqa: E402
import parity_probe  # noqa: E402

from render_helpers import (  # noqa: E402
    TINY,
    record_bands,
    reference_tree,
    rewrite_store,
    write_store,
)
from stunt_reel import dataroot, frame_pictures, parity_layout, parity_pipeline, references  # noqa: E402
from stunt_reel import parity_probe as probes  # noqa: E402
from stunt_reel.bench import panels  # noqa: E402
from stunt_reel.cli_args import Film  # noqa: E402
from stunt_reel.images import BAND_HEIGHT  # noqa: E402
from stunt_reel.parity_artifacts import (  # noqa: E402
    CapturedFrame,
    CaptureSet,
    FilmId,
    RenderStore,
    read_capture,
)

#: A strip's rows at scale 1 over a 2-row box: pictures, composites and index maps with a 2-row
#: rule between each, then the key: two caption lines and one per key entry but unknown-layer.
STRIP_HEIGHT = (
    BAND_HEIGHT + 3 * 2 + 2 * 2 + (2 + len(panels.LAYER_KEY) - 1) * probes.STRIP_KEY_LINE + 4
)


def _one_frame_reference(tmp_path: Path) -> Path:
    """A capture of ordinal 1 at film tick 5: index 1 everywhere, palette entry i = (i, i, 0)."""
    reference = tmp_path / "ref"
    reference.mkdir()
    pixels = TINY.width * TINY.height
    (reference / "f.idx").write_bytes(bytes([1] * pixels))
    (reference / "p.json").write_text(json.dumps([[i, i, 0] for i in range(256)]), encoding="utf-8")
    (reference / "meta.json").write_text(
        json.dumps(
            {
                "frames": [
                    {"ordinal": 1, "film_tick": 5, "frame_file": "f.idx", "palette_file": "p.json"}
                ]
            }
        ),
        encoding="utf-8",
    )
    return reference


def _png_rows(path: Path) -> tuple[int, list[bytes]]:
    """Width and the unfiltered RGB rows of a PNG written with filter 0."""
    data = path.read_bytes()
    width = struct.unpack(">I", data[16:20])[0]
    height = struct.unpack(">I", data[20:24])[0]
    start = data.index(b"IDAT") + 4
    length = struct.unpack(">I", data[start - 8 : start - 4])[0]
    raw = zlib.decompress(data[start : start + length])
    stride = 1 + width * 3
    return width, [raw[y * stride + 1 : (y + 1) * stride] for y in range(height)]


def _capture_set(ticks: list[int]) -> CaptureSet:
    frames = tuple(
        CapturedFrame(ordinal=i + 1, film_tick=t, frame_file=f"f{i}.idx", palette_file=f"p{i}.json")
        for i, t in enumerate(ticks)
    )
    return CaptureSet(
        schema_version=1,
        film=FilmId(),
        geometry=TINY,
        frames=frames,
    )


def test_parse_ticks_sorts_dedups_and_accepts_one_tick() -> None:
    assert probes.parse_ticks("92, 48,92,1009") == [48, 92, 1009]
    assert probes.parse_ticks("1009") == [1009]


@pytest.mark.parametrize("text", ["", "4x", "-3", "1,,2"])
def test_parse_ticks_refuses_junk(text: str) -> None:
    with pytest.raises(ValueError, match="tick"):
        probes.parse_ticks(text)


def test_parse_box_reads_four_edges() -> None:
    assert parity_frame.parse_box("10,20,110,120") == (10, 20, 110, 120)
    with pytest.raises(ValueError, match="x0,y0,x1,y1"):
        parity_frame.parse_box("1,2,3")


def test_locate_maps_ticks_to_ordinals_and_names_neighbours_of_the_rest() -> None:
    capture = _capture_set([10, 12, 20])
    found, missing = probes.locate(capture, [12, 15, 3, 99])
    assert found == {12: 2}
    assert missing == {15: (12, 20), 3: (None, 10), 99: (20, None)}


def test_render_film_with_ticks_asks_the_binary_once_for_the_exact_list(tmp_path: Path) -> None:
    root = reference_tree(tmp_path, [48, 92], films=("ctry",))
    calls: list[list[str]] = []

    def run(cmd: list[str], _env: dict[str, str] | None, _timeout: float | None) -> tuple[int, str]:
        calls.append(cmd)
        return 0, ""

    with parity_pipeline.reference_job(root, "ctry") as job:
        parity_pipeline.render_film(job, tmp_path / "out", ticks=[48, 92], run=run)
    (cmd,) = calls
    assert cmd[cmd.index("--at-ticks") + 1] == "48,92"
    assert "--tick-range" not in cmd
    assert cmd[cmd.index("--sidata") + 1] == str(root / "corpus" / parity_pipeline.SIDATA)


def test_side_by_side_puts_the_capture_left_of_ours(tmp_path: Path) -> None:
    reference = _one_frame_reference(tmp_path)
    ours = tmp_path / "ours"
    write_store(ours, [5], geometry=TINY)
    out = tmp_path / "side.png"
    probes.make_side_by_side(
        reference, ours, read_capture(reference).frames[0].ordinal, 5, (0, 0, 4, 2), 1, out
    )
    width, rows = _png_rows(out)
    assert len(rows) == STRIP_HEIGHT
    assert width > 4 + 2 + 4  # the key's captions widen a narrow crop
    assert rows[BAND_HEIGHT][10 * 3 :] == bytes([255] * 3 * (width - 10))  # padded white
    assert rows[BAND_HEIGHT][:3] == bytes([1, 1, 0])  # the capture's index 1 is on the left
    assert rows[BAND_HEIGHT][4 * 3 : 6 * 3] == bytes([255, 0, 255] * 2)  # the magenta divider
    # Our tick 5 holds indices 5, 6, 7, 8 on row 0 (render_helpers.frame_for).
    assert rows[BAND_HEIGHT][6 * 3 : 10 * 3] == bytes([5, 5, 0, 6, 6, 0, 7, 7, 0, 8, 8, 0])


def test_crop_puts_the_capture_left_of_ours_under_their_names(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    named = record_bands(monkeypatch, probes)
    reference = _one_frame_reference(tmp_path)
    ours = tmp_path / "ours"
    write_store(ours, [5], geometry=TINY)
    out = tmp_path / "crop.png"
    probes.make_crop(reference, ours, 1, 5, (0, 0, 4, 2), 1, out)
    width, rows = _png_rows(out)
    assert (width, len(rows)) == (4 + 2 + 4, BAND_HEIGHT + 2)
    top = rows[BAND_HEIGHT]
    assert top[:3] == bytes([1, 1, 0])
    assert top[4 * 3 : 6 * 3] == bytes([255, 0, 255] * 2)
    assert top[6 * 3 :] == bytes([5, 5, 0, 6, 6, 0, 7, 7, 0, 8, 8, 0])
    assert named == [["original game", "ours"]]


@pytest.mark.parametrize(
    ("stores", "names", "labels"),
    [
        (1, None, ["original game", "ours"]),
        (2, None, ["original game", "ours 1", "ours 2"]),
        (2, ("baseline", "candidate"), ["original game", "ours, baseline", "ours, candidate"]),
    ],
)
def test_strip_names_the_capture_then_each_store(
    tmp_path: Path,
    monkeypatch: pytest.MonkeyPatch,
    stores: int,
    names: tuple[str, ...] | None,
    labels: list[str],
) -> None:
    named = record_bands(monkeypatch, probes)
    reference = _one_frame_reference(tmp_path)
    ours = tmp_path / "ours"
    write_store(ours, [5], geometry=TINY)
    out = tmp_path / "strip.png"
    probes.make_strip(reference, [ours] * stores, 1, 5, (0, 0, 4, 2), 1, out, names)
    assert named == [labels]


def test_looks_sheet_names_the_capture_then_each_of_our_looks(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    sheets: list[tuple[list[str], list[str]]] = []

    def fake_render(_job: object, out: Path, *_a: object, **kwargs: object) -> None:
        if kwargs.get("look") == "modern":
            out.mkdir(parents=True, exist_ok=True)
            frame_pictures.tick_png(out, 10).write_bytes(b"")

    def record_sheet(pictures: list[str], labels: list[str], *_a: object) -> None:
        sheets.append((pictures, labels))

    store = tmp_path / "store"
    write_store(store, [10], geometry=TINY)
    monkeypatch.setattr(parity_frame, "REPO_ROOT", tmp_path)
    monkeypatch.setattr(parity_frame, "read_capture", lambda _path: _capture_set([10]))
    monkeypatch.setattr(probes, "paired_ticks", lambda *_a: {10: 10})
    monkeypatch.setattr(probes, "make_strip", lambda *_a: None)
    monkeypatch.setattr(parity_pipeline, "render_film", fake_render)
    monkeypatch.setattr(parity_frame, "capture_picture", lambda *_a: "capture")
    monkeypatch.setattr(parity_frame, "store_picture", lambda *_a: "mode13h")
    monkeypatch.setattr(parity_frame, "png_picture", lambda _path: "modern")
    monkeypatch.setattr(parity_frame, "write_sheet", record_sheet)
    job = parity_pipeline.FilmJob("ctry", "vault-ctry", tmp_path / "C.FLM", store, tmp_path)
    args = argparse.Namespace(
        film=Film("ctry"), software_only=False, look="both", extra=[], scale=1, var=None
    )
    parity_frame._draw(job, args, [10], None, [("ours", None, store)])

    assert sheets == [
        (["capture", "mode13h", "modern"], ["original game", "ours, Mode 13h", "ours, modern"])
    ]


def test_strip_rows_show_the_composite_and_the_index_map_under_each_store(
    tmp_path: Path,
) -> None:
    reference = _one_frame_reference(tmp_path)
    ours = tmp_path / "ours"
    write_store(ours, [5], geometry=TINY)
    out = tmp_path / "side.png"
    probes.make_side_by_side(reference, ours, 1, 5, (0, 0, 4, 2), 1, out)
    _, rows = _png_rows(out)
    assert rows[BAND_HEIGHT + 2][: 10 * 3] == bytes(
        [255, 0, 255] * 10
    )  # the rule under the pictures
    assert rows[BAND_HEIGHT + 4][:12] == bytes([255] * 12)  # nothing under the capture
    # Capture luma 0.9 against render luma 4.4: brighter in the render, so green (gain 3).
    assert rows[BAND_HEIGHT + 4][6 * 3 : 6 * 3 + 3] == bytes([0, 8, 0])
    # Every index differs and every layer of tick 5 is an actor draw (35 and up).
    actor = bytes(panels.LAYER_KEY[5].colour)
    assert rows[BAND_HEIGHT + 8][6 * 3 : 10 * 3] == actor * 4


def test_missing_tick_says_whether_it_was_rendered() -> None:
    assert parity_frame.describe_missing(1010, (1009, 1020), rendered=True) == (
        "tick 1010: not in the capture (nearest captured: 1009, 1020)"
    )
    assert parity_frame.describe_missing(99999, (3822, None), rendered=False) == (
        "tick 99999: past the film's end, not rendered (last captured: 3822)"
    )
    assert parity_frame.describe_missing(7, (None, None), rendered=False) == (
        "tick 7: past the film's end, not rendered"
    )


@pytest.mark.parametrize(
    ("box", "scale", "message"),
    [
        ((-1, 0, 4, 2), 1, "outside"),
        ((0, 0, 4, 3), 1, "outside"),
        ((2, 0, 2, 2), 1, "outside"),
        ((0, 0, 4, 2), 0, "--scale"),
    ],
)
def test_crop_outside_the_raster_or_bad_scale_is_refused(
    box: tuple[int, int, int, int], scale: int, message: str
) -> None:
    with pytest.raises(ValueError, match=message):
        probes.check_crop(box, scale, width=4, height=2)


def test_crop_inside_the_raster_is_accepted() -> None:
    probes.check_crop((0, 1, 4, 2), 2, width=4, height=2)


def test_clear_previous_removes_only_this_films_pictures(tmp_path: Path) -> None:
    for name in ("intro_48.png", "intro_1009.png", "ctry_48.png", "notes.txt"):
        (tmp_path / name).write_bytes(b"x")
    parity_frame.clear_previous(tmp_path, "intro")
    assert sorted(p.name for p in tmp_path.iterdir()) == ["ctry_48.png", "notes.txt"]


def test_strip_puts_the_capture_first_then_each_store_in_order(tmp_path: Path) -> None:
    reference = _one_frame_reference(tmp_path)
    before, after = tmp_path / "before", tmp_path / "after"
    write_store(before, [5], geometry=TINY)
    rewrite_store(
        before, after, lambda _, frame: replace(frame, indices=bytes([9] * len(frame.indices)))
    )
    out = tmp_path / "strip.png"
    probes.make_strip(reference, [before, after], 1, 5, (0, 0, 4, 2), 1, out)
    width, rows = _png_rows(out)
    assert len(rows) == STRIP_HEIGHT
    assert width >= 4 + 2 + 4 + 2 + 4
    assert rows[BAND_HEIGHT][:3] == bytes([1, 1, 0])  # the capture first
    ours = bytes([5, 5, 0, 6, 6, 0, 7, 7, 0, 8, 8, 0])
    assert rows[BAND_HEIGHT][6 * 3 : 10 * 3] == ours  # before, then after
    assert rows[BAND_HEIGHT][10 * 3 : 12 * 3] == bytes([255, 0, 255] * 2)
    assert rows[BAND_HEIGHT][12 * 3 : 16 * 3] == bytes([9, 9, 0] * 4)


def test_variant_stores_render_once_per_value_in_order(tmp_path: Path) -> None:
    assert parity_frame.variant_stores(tmp_path, None) == [("ours", None, tmp_path / "store")]
    assert parity_frame.variant_stores(tmp_path, "DBG_LIFT=0,-0.5") == [
        ("DBG_LIFT=0", {"DBG_LIFT": "0"}, tmp_path / "store_0_0"),
        ("DBG_LIFT=-0.5", {"DBG_LIFT": "-0.5"}, tmp_path / "store_1_-0.5"),
    ]


def test_values_that_sanitise_alike_get_their_own_stores(tmp_path: Path) -> None:
    paths = [path for _, _, path in parity_frame.variant_stores(tmp_path, "DBG_X=a/b,a_b")]
    assert len(set(paths)) == 2


@pytest.mark.parametrize("spec", ["LIFT=0,1", "DBG_LIFT=", "DBG_LIFT=1,1"])
def test_variant_stores_refuse_a_malformed_var(tmp_path: Path, spec: str) -> None:
    with pytest.raises(ValueError, match="--var"):
        parity_frame.variant_stores(tmp_path, spec)


def test_render_env_keeps_the_inherited_environment(monkeypatch: pytest.MonkeyPatch) -> None:
    monkeypatch.setenv("PATH_FOR_TEST", "kept")
    env = parity_frame.render_env({"DBG_LIFT": "1"})
    assert env is not None
    assert (env["PATH_FOR_TEST"], env["DBG_LIFT"]) == ("kept", "1")
    assert parity_frame.render_env(None) is None


def test_draw_hands_software_only_to_the_render(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    seen: list[bool] = []

    def fake_render(_job: object, _out: Path, *_a: object, **kwargs: object) -> None:
        seen.append(bool(kwargs.get("software_only")))

    monkeypatch.setattr(parity_frame, "read_capture", lambda _path: _capture_set([10]))
    monkeypatch.setattr(parity_pipeline, "render_film", fake_render)
    monkeypatch.setattr(parity_frame, "clear_previous", lambda *_a: None)
    data = tmp_path / "data"
    job = parity_pipeline.FilmJob("ctry", "vault-ctry", data / "CTRY.FLM", data / "cap", data)
    variants = parity_frame.variant_stores(tmp_path / "stores", None)
    parity_frame._draw(
        job,
        argparse.Namespace(film=Film("ctry"), software_only=True, look="mode13h", extra=[]),
        [10],
        None,
        variants,
    )
    assert seen == [True]


def test_frame_pictures_stay_in_the_checkout_when_the_data_root_is_elsewhere(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    """Scratch pictures are per checkout; the data root is shared by every worktree (managing-worktrees skill)."""
    cleared: list[Path] = []
    monkeypatch.setattr(parity_frame, "read_capture", lambda _path: _capture_set([10]))
    monkeypatch.setattr(parity_pipeline, "render_film", lambda *_a, **_k: None)
    monkeypatch.setattr(parity_frame, "clear_previous", lambda out, _film: cleared.append(out))
    data = tmp_path / "data"
    job = parity_pipeline.FilmJob("ctry", "vault-ctry", data / "CTRY.FLM", data / "cap", data)
    args = argparse.Namespace(film=Film("ctry"), software_only=False, look="mode13h", extra=[])
    variants = parity_frame.variant_stores(tmp_path / "stores", None)
    parity_frame._draw(job, args, [10], None, variants)
    assert cleared == [dataroot.REPO_ROOT / parity_frame.FRAME_DIR / "ctry"]


def _reference_row(root: Path, name: str) -> None:
    """Write a minimal ``references.toml`` row at *root* that pins *name*'s capture."""
    path = root / parity_layout.REFERENCES_FILE
    path.parent.mkdir(parents=True, exist_ok=True)
    pin = "0" * 64
    path.write_text(f'[{name}]\nfilm = "vault-{name}"\nsha256 = "{pin}"\n', encoding="utf-8")


def _parsed_film(script: str, film: str) -> str:
    """The film *script* parses from ``--film`` *film*; argparse exits when it is not a choice."""
    if script == "parity_frame":
        return str(parity_frame.parse_args(["--film", film, "--ticks", "0"]).film)
    return str(
        parity_probe.build_parser()
        .parse_args(["index", "--film", film, "--ticks", "0", "--index", "236"])
        .film
    )


@pytest.mark.parametrize("script", ["parity_frame", "parity_probe"])
def test_the_film_choices_come_from_the_data_roots_references(
    script: str, tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    """A film the data root's copy lists is a choice though the checkout's copy lacks it (#1283)."""
    checkout, data = tmp_path / "checkout", tmp_path / "data"
    _reference_row(checkout, "checkout-only")
    _reference_row(data, "data-only")
    monkeypatch.setattr(references, "REPO_ROOT", checkout)
    monkeypatch.setenv(dataroot.DATA_ENV, str(data))
    dataroot.data_root.cache_clear()

    assert _parsed_film(script, "data-only") == "data-only"
    with pytest.raises(SystemExit):
        _parsed_film(script, "checkout-only")


@pytest.mark.parametrize("script", ["parity_frame", "parity_probe"])
def test_without_a_data_root_copy_the_film_choices_are_the_checkouts(
    script: str, tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    """No copy under the data root leaves the checkout's ``references.toml`` deciding (#1283)."""
    checkout, data = tmp_path / "checkout", tmp_path / "data"
    _reference_row(checkout, "checkout-only")
    data.mkdir()
    monkeypatch.setattr(references, "REPO_ROOT", checkout)
    monkeypatch.setenv(dataroot.DATA_ENV, str(data))
    dataroot.data_root.cache_clear()

    assert _parsed_film(script, "checkout-only") == "checkout-only"
    with pytest.raises(SystemExit):
        _parsed_film(script, "data-only")


def test_render_film_in_the_modern_look_writes_stills_with_its_own_flags(tmp_path: Path) -> None:
    root = reference_tree(tmp_path, [48, 92], films=("ctry",))
    calls: list[list[str]] = []

    def run(cmd: list[str], _env: dict[str, str] | None, _timeout: float | None) -> tuple[int, str]:
        calls.append(cmd)
        return 0, ""

    with parity_pipeline.reference_job(root, "ctry") as job:
        parity_pipeline.render_film(
            job, tmp_path / "out", ticks=[48], run=run, look="modern", extra=["--clouds"]
        )
        with pytest.raises(ValueError, match="--at-ticks"):
            parity_pipeline.render_film(job, tmp_path / "out", run=run, look="modern")
    (cmd,) = calls
    assert cmd[cmd.index("--look") + 1 :] == ["modern", "--clouds"]
    assert "--bank-span-ticks" not in cmd


def test_flm_argv_sends_extra_flags_to_the_modern_render_only() -> None:
    def command(look: str) -> list[str]:
        return parity_frame.flm_argv(
            Path("F.FLM"),
            Path(look),
            [3, 7],
            look=look,
            open_models=True,
            software_only=True,
            extra=["--clouds"],
        )

    store, modern = command("mode13h"), command("modern")
    for argv in (store, modern):
        assert argv[argv.index("--at-ticks") + 1] == "3,7"
        assert "--open-models" in argv
        assert "--software-only" in argv
    assert "--look" not in store
    assert "--clouds" not in store
    assert modern[modern.index("--look") + 1 : modern.index("--look") + 3] == ["modern", "--clouds"]


def test_parse_args_splits_modern_flags_and_refuses_mixes(
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    monkeypatch.setattr(references, "reference_films", lambda _root: ["ctry"])
    args = parity_frame.parse_args(
        ["--film", "ctry", "--ticks", "3", "--look", "both", "--", "--clouds"]
    )
    assert (args.look, args.extra) == ("both", ["--clouds"])
    args = parity_frame.parse_args(["--flm", "x.FLM", "--ticks", "3", "--open-models"])
    assert args.film == Film(path=Path("x.FLM"))
    for refused in (
        ["--film", "ctry", "--ticks", "3", "--", "--clouds"],  # extra flags need modern
        ["--film", "ctry", "--ticks", "3", "--look", "modern", "--var", "D=0,1"],
        ["--flm", "x.FLM", "--ticks", "3", "--var", "D=0,1"],
        ["--film", "ctry", "--ticks", "3", "--open-models"],
    ):
        with pytest.raises(SystemExit):
            parity_frame.parse_args(refused)


def test_write_sheet_crops_scales_and_divides_the_pictures(tmp_path: Path) -> None:
    red = np.zeros((3, 4, 3), dtype=np.uint8)
    red[..., 0] = 200
    green = np.zeros((3, 4, 3), dtype=np.uint8)
    green[..., 1] = 100
    out = tmp_path / "sheet.png"
    parity_frame.write_sheet([red, green], ["original game", "ours"], (1, 0, 3, 2), 2, out)
    with Image.open(out) as image:
        sheet = np.asarray(image)
    top = BAND_HEIGHT
    assert sheet.shape == (top + 4, 2 * 2 + 2 + 2 * 2, 3)
    assert tuple(sheet[top, 0]) == (200, 0, 0)
    assert tuple(sheet[top, 4]) == parity_frame.DIVIDER
    assert tuple(sheet[top + 3, 9]) == (0, 100, 0)


def test_store_picture_paints_the_stored_indices_in_the_stores_palette(tmp_path: Path) -> None:
    write_store(tmp_path / "s", [5], geometry=TINY)
    store = RenderStore(tmp_path / "s")
    picture = frame_pictures.store_picture(store, 5)
    frame = store.frame(5)
    assert picture.shape == (TINY.height, TINY.width, 3)
    index = frame.indices[0]
    assert tuple(picture[0, 0]) == tuple(frame.palette[3 * index : 3 * index + 3])


def test_capture_picture_paints_the_capture_in_its_palette(tmp_path: Path) -> None:
    reference = _one_frame_reference(tmp_path)
    picture = frame_pictures.capture_picture(reference, 1, TINY.width)
    assert picture.shape == (TINY.height, TINY.width, 3)
    assert tuple(picture[1, 1]) == (1, 1, 0)


def test_looks_of_names_each_render_the_look_asks_for() -> None:
    assert parity_frame.looks_of("mode13h") == (True, False)
    assert parity_frame.looks_of("modern") == (False, True)
    assert parity_frame.looks_of("both") == (True, True)
    assert frame_pictures.tick_png(Path("d"), 300) == Path("d") / "tick_00300.png"
