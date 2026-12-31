"""The error readout: categories, sheets, grades, readouts, comparisons and calibration."""

from __future__ import annotations

import json
import re
import shutil
import sys
import tomllib
from dataclasses import replace
from pathlib import Path

import numpy as np
import pytest

from pytest_helpers import MemorySource
from render_helpers import flip_byte, rewrite_store
from stunt_reel import references
from stunt_reel.bench.calibrations import Procedure, check_grader, entry_text, has_pass
from stunt_reel.bench.errors import (
    ROUTE_MISMATCH,
    TABLE_HEADER,
    Calibration,
    CategoryReadout,
    Change,
    FilmWindow,
    Readout,
    Sheet,
    SheetGrades,
    Taxonomy,
    add_example,
    batch_row,
    build_sheet,
    calibrate,
    compare,
    disputed,
    load_categories,
    make_run,
    merge_grades,
    parse_grades,
    pick_ticks,
    plan_sheets,
    planes_digest,
    readout,
    render_brief,
    routed,
    score_run,
    sheet_id,
    suppressed,
    suppressed_line,
    table_row,
    write_disputes,
    write_example,
)
from stunt_reel.bench.planes import (
    BenchError,
    RenderPlanes,
    RenderTree,
    load_capture,
    paired_render_ticks,
)
from stunt_reel.bench.readout import grader_note
from stunt_reel.bench.sheets import MIN_ACTOR_PIXELS, PAD, SHEET_LAYOUT, _close_up_box
from stunt_reel.parity_artifacts import (
    LAYER_FIRST_ACTOR,
    LAYER_PROP,
    FrameReport,
    I6Gate,
    Report,
    write_report,
)

REPO = Path(__file__).resolve().parents[1]
if str(REPO / "python" / "scripts") not in sys.path:
    sys.path.insert(0, str(REPO / "python" / "scripts"))

import parity_bench  # noqa: E402

CATEGORIES = REPO / "research" / "parity" / "error-categories.toml"

TWO_CATEGORIES = """\
# a comment
[[category]]
id = "a"
look = "close-up"
definition = "first"
examples = []

[[category]]
id = "b"
look = "overlay"
definition = "second"
examples = ["x"]

[faults]
"actors_removed" = ["a"]

[films.ctry]
start = 0
end = 990

[readout]
min_change = 2
"""


def _write(tmp_path: Path, text: str) -> Path:
    examples = tmp_path / "error-examples"
    examples.mkdir(exist_ok=True)
    (examples / "x.png").write_bytes(b"")
    (examples / "y.png").write_bytes(b"")
    path = tmp_path / "categories.toml"
    path.write_text(text, encoding="utf-8", newline="\n")
    return path


def test_committed_categories_load() -> None:
    taxonomy = load_categories(CATEGORIES)
    assert len(taxonomy.categories) == 21
    assert taxonomy.ids[0] == "aircraft-parts-missing"
    assert taxonomy.ids[-2:] == ("object-misaligned", "aircraft-shading")
    shading = taxonomy.categories[-1]
    assert (shading.look, shading.examples) == ("close-up", ("bomb-0958", "bomb-1904"))
    assert taxonomy.films["intro"] == FilmWindow(1000, None)
    assert taxonomy.films["ctry"] == FilmWindow(0, 990)
    assert taxonomy.min_change == 4
    assert len(taxonomy.digest) == 64


def test_film_window_end_is_exclusive() -> None:
    window = FilmWindow(10, 20)
    assert window.holds(10)
    assert not window.holds(20)
    assert FilmWindow(10, None).holds(10**9)


def test_digest_ignores_examples(tmp_path: Path) -> None:
    path = _write(tmp_path, TWO_CATEGORIES)
    before = load_categories(path).digest
    add_example(path, "a", "y")
    assert load_categories(path).digest == before
    path.write_text(
        path.read_text(encoding="utf-8").replace('"first"', '"first, changed"'),
        encoding="utf-8",
        newline="\n",
    )
    assert load_categories(path).digest != before


@pytest.mark.parametrize(
    ("old", "new", "named"),
    [
        ('id = "b"', 'id = "a"', '"a"'),
        ('"actors_removed" = ["a"]', '"wobble:3" = ["a"]', "wobble:3"),
        ('"actors_removed" = ["a"]', '"actors_removed" = ["no-such-category"]', "no-such-category"),
        ('examples = ["x"]', 'examples = ["ctry-0001"]', "ctry-0001"),
    ],
)
def test_rejects_bad_files(tmp_path: Path, old: str, new: str, named: str) -> None:
    path = _write(tmp_path, TWO_CATEGORIES.replace(old, new))
    with pytest.raises(BenchError, match=named.strip('"')):
        load_categories(path)


def test_digest_covers_look(tmp_path: Path) -> None:
    path = _write(tmp_path, TWO_CATEGORIES)
    before = load_categories(path).digest
    path.write_text(
        TWO_CATEGORIES.replace('look = "close-up"', 'look = "overlay"'),
        encoding="utf-8",
        newline="\n",
    )
    assert load_categories(path).digest != before


@pytest.mark.parametrize(
    "text",
    [
        TWO_CATEGORIES.replace('look = "close-up"\n', ""),
        TWO_CATEGORIES.replace('look = "close-up"', 'look = "nowhere"'),
    ],
    ids=["missing", "unknown"],
)
def test_look_is_required_and_a_known_panel(tmp_path: Path, text: str) -> None:
    with pytest.raises(BenchError, match="needs a look"):
        load_categories(_write(tmp_path, text))


GROUPED = """\
[[category]]
id = "cap"
look = "capture-render"
definition = "shown in the capture panel"
examples = []

[[category]]
id = "close"
look = "close-up"
definition = "in the close-up"
examples = []

[[category]]
id = "over"
look = "overlay"
definition = "on the overlay"
examples = []

[[category]]
id = "close-2"
look = "close-up"
definition = "a second close-up one"
examples = []

[[category]]
id = "idx"
look = "index-map"
definition = "on the index map"
examples = []
"""


def test_brief_groups_categories_by_panel(tmp_path: Path) -> None:
    taxonomy = load_categories(_write(tmp_path, GROUPED))
    brief = render_brief(taxonomy, tmp_path, 2)
    assert re.findall(r"^### (.*)$", brief, re.MULTILINE) == [
        "Look at the CLOSE-UP first (bottom row)",
        "Look at the OVERLAY (middle left)",
        "Look at the INDEX MISMATCH (middle right)",
        "Look at the CAPTURE and RENDER (top row)",
    ]
    rows = re.findall(r"^\| `([^`]+)` \|", brief, re.MULTILINE)
    assert rows == ["close", "close-2", "over", "idx", "cap"]
    example = " ".join(f"{i}=0" for i in taxonomy.ids)
    assert f"`<id> {example} | other: none`" in brief


def test_add_example_edits_one_block(tmp_path: Path) -> None:
    path = _write(tmp_path, TWO_CATEGORIES)
    add_example(path, "b", "y")
    text = path.read_text(encoding="utf-8")
    assert text == TWO_CATEGORIES.replace('examples = ["x"]', 'examples = ["x", "y"]')
    add_example(path, "b", "y")
    assert path.read_text(encoding="utf-8") == text
    with pytest.raises(BenchError, match="zzz"):
        add_example(path, "zzz", "y")


def test_committed_file_copy_takes_an_example(tmp_path: Path) -> None:
    path = tmp_path / "error-categories.toml"
    shutil.copy(CATEGORIES, path)
    shutil.copytree(CATEGORIES.parent / "error-examples", tmp_path / "error-examples")
    add_example(path, "aircraft-too-small", "ctry-0004")
    assert load_categories(path).categories[2].examples == ("ctry-0004",)


def _report(frames: list[FrameReport]) -> Report:
    return Report(
        per_frame=tuple(frames),
        reference_frames=len(frames),
        frames=len(frames),
        mean_ssim_scored=0.9,
        mean_iou_scored=0.0,
        i6_gate=I6Gate(),
        scored_frames=len(frames),
    )


def test_pick_ticks_spreads_and_filters() -> None:
    frames = [
        FrameReport(
            film_tick=t,
            ssim=0.9,
            iou=0.0,
            fade_level=0.5 if 40 <= t < 50 else None,
            scored=t != 50,
        )
        for t in range(100)
    ]
    report = _report(frames)
    held = set(range(100))
    ticks = pick_ticks(report, held, FilmWindow(10, 90))
    assert len(ticks) == 12
    assert ticks == sorted(ticks)
    assert ticks[0] == 10
    assert all(10 <= t < 90 and not 40 <= t <= 50 for t in ticks)
    assert ticks == pick_ticks(report, held, FilmWindow(10, 90))
    assert pick_ticks(report, {20, 30}, FilmWindow(10, 90)) == [20, 30]
    assert pick_ticks(report, held, FilmWindow(200, None)) == []


def test_sheet_id_is_stable_and_distinct() -> None:
    base = sheet_id(1, "planted", "shift_y:4", 10)
    assert base == sheet_id(1, "planted", "shift_y:4", 10)
    assert len(base) == 12
    assert int(base, 16) >= 0
    others = {
        sheet_id(2, "planted", "shift_y:4", 10),
        sheet_id(1, "real", None, 10),
        sheet_id(1, "planted", "advance:5", 10),
        sheet_id(1, "planted", "shift_y:4", 20),
    }
    assert base not in others
    assert len(others) == 4


def test_plan_sheets_counts(bench_fixture: Path) -> None:
    tree = RenderTree(bench_fixture / "render")
    taxonomy = load_categories(CATEGORIES)
    ticks = [10, 20]
    real = plan_sheets(ticks, tree, taxonomy, seed=1, calibrate=False)
    assert [(s.kind, s.tick) for s in real] == [("real", 10), ("real", 20)]
    sheets = plan_sheets(ticks, tree, taxonomy, seed=1, calibrate=True)
    kinds = [s.kind for s in sheets]
    assert kinds.count("real") == 2
    assert kinds.count("control") == 2
    with_actors = sum(
        1 for t in ticks if np.count_nonzero(tree.load(t).layer >= 16) >= MIN_ACTOR_PIXELS
    )
    with_props = sum(
        1 for t in ticks if np.count_nonzero(tree.load(t).layer == 3) >= MIN_ACTOR_PIXELS
    )
    for key in taxonomy.faults:
        planted = [s for s in sheets if s.kind == "planted" and s.fault == key]
        expected = {"actors_removed": with_actors, "props_shift:8": with_props}.get(key, len(ticks))
        assert len(planted) == min(6, expected)
    assert len({s.id for s in sheets}) == len(sheets)


def test_build_sheet_layout(bench_fixture: Path) -> None:
    capture = load_capture(bench_fixture / "capture")[10]
    render = RenderTree(bench_fixture / "render").load(10)
    sheet = build_sheet(capture, render.rgb, render.idx, render.layer)
    assert sheet.size == (1288, 3 * 506 + 2 * 8)
    pixels = np.asarray(sheet)
    for row in (0, 1):  # the pictures, then the composite and index map
        top = row * (506 + 8) + 26
        bar = pixels[top + 2 * 222 : top + 480]
        assert (bar[:, :640] == 128).all()
        assert (bar[:, 648:1288] == 128).all()
        timer = pixels[top + 2 * 215 : top + 2 * 220, 2 * 1 : 2 * 28]  # rows 179-183 stretched
        assert (timer == 128).all()


def test_the_close_up_frames_the_largest_actor_tightly() -> None:
    layer = np.zeros((240, 320), dtype=np.uint16)
    layer[100:110, 50:70] = LAYER_FIRST_ACTOR  # 200 pixels
    layer[10:12, 300:302] = LAYER_FIRST_ACTOR + 1  # a distant actor of 4
    framed = _close_up_box(layer)
    assert framed == ((100 - PAD, 110 + PAD, 50 - PAD, 70 + PAD), "the largest actor")


def test_the_close_up_falls_back_to_the_props_then_to_nothing() -> None:
    layer = np.zeros((240, 320), dtype=np.uint16)
    assert _close_up_box(layer) is None
    layer[20:30, 40:60] = LAYER_PROP
    assert _close_up_box(layer) == ((20 - PAD, 30 + PAD, 40 - PAD, 60 + PAD), "props")


def test_render_brief_names_only_real_categories(tmp_path: Path) -> None:
    taxonomy = load_categories(CATEGORIES)
    brief = render_brief(taxonomy, tmp_path, 1)
    prose = brief.split("## Categories")[0]
    named = set(re.findall(r"`([a-z]+(?:-[a-z]+)+)`", prose))
    assert named
    assert named <= set(taxonomy.ids)


def test_build_sheet_compares_colours_when_the_render_has_no_index_plane(
    bench_fixture: Path,
) -> None:
    capture = load_capture(bench_fixture / "capture")[10]
    render = RenderTree(bench_fixture / "render").load(10)
    by_index = np.asarray(build_sheet(capture, render.rgb, render.idx, render.layer))
    by_colour = np.asarray(build_sheet(capture, render.rgb, None, render.layer))
    assert by_index.shape == by_colour.shape


def test_render_brief_names_uv_run_python(tmp_path: Path) -> None:
    brief = render_brief(load_categories(CATEGORIES), tmp_path, 1)
    assert "`uv run python`" in brief


def test_render_brief_lists_categories(tmp_path: Path) -> None:
    taxonomy = load_categories(CATEGORIES)
    brief = render_brief(taxonomy, tmp_path, 42)
    looks = {c.id: c.look for c in taxonomy.categories}
    panel_order = ("close-up", "overlay", "index-map", "capture-render")
    rows = re.findall(r"^\| `([^`]+)` \|", brief, re.MULTILINE)
    assert rows == sorted(
        taxonomy.ids, key=lambda i: (panel_order.index(looks[i]), taxonomy.ids.index(i))
    )
    example = " ".join(f"{i}=0" for i in taxonomy.ids)
    assert f"`<id> {example} | other: none`" in brief
    assert f"{(tmp_path / 'grades.txt').as_posix()}" in brief
    assert "lists 42 image ids" in brief


def test_render_brief_grades_identical_panels_zero(tmp_path: Path) -> None:
    brief = render_brief(load_categories(CATEGORIES), tmp_path, 42)
    assert "OVERLAY is evenly grey and INDEX MISMATCH\nhas no coloured pixel" in brief
    assert "**magenta**" in brief
    assert "**green**" in brief
    assert "grade every category 0" in brief


def test_render_brief_names_the_graded_faint_pixel_exceptions(tmp_path: Path) -> None:
    """Faint pixels are no error except the two shade categories, which the brief must name."""
    brief = " ".join(render_brief(load_categories(CATEGORIES), tmp_path, 42).split())
    exceptions = brief[brief.index("The exceptions are") :].split(". ")[0]
    assert "`ground-shade-wrong`" in exceptions
    assert "`aircraft-shading`" in exceptions


def test_aircraft_absent_needs_one_in_the_capture() -> None:
    taxonomy = load_categories(CATEGORIES)
    absent = next(c for c in taxonomy.categories if c.id == "aircraft-absent")
    assert "CAPTURE shows" in absent.definition


@pytest.mark.parametrize("part", ["indices", "layers", "palette"])
def test_planes_digest_covers_everything_a_sheet_shows(
    tmp_path: Path, bench_fixture: Path, part: str
) -> None:
    render = bench_fixture / "render"
    copy = tmp_path / "render"
    rewrite_store(
        render,
        copy,
        lambda tick, frame: (
            replace(frame, **{part: flip_byte(getattr(frame, part), -1)}) if tick == 10 else frame
        ),
    )
    assert planes_digest(copy, [10, 20]) != planes_digest(render, [10, 20])


def test_planes_digest_survives_a_re_encode(tmp_path: Path, bench_fixture: Path) -> None:
    render = bench_fixture / "render"
    copy = tmp_path / "render"
    rewrite_store(render, copy, lambda _tick, frame: frame)
    assert planes_digest(copy, [10, 20]) == planes_digest(render, [10, 20])


def _all_zero(taxonomy: Taxonomy, sheet: str, other: str = "none", **grades: int) -> str:
    values = dict.fromkeys(taxonomy.ids, 0) | {k.replace("_", "-"): v for k, v in grades.items()}
    return f"{sheet} " + " ".join(f"{k}={v}" for k, v in values.items()) + f" | other: {other}"


def test_parse_grades_tolerates_fences_and_backticks() -> None:
    taxonomy = load_categories(CATEGORIES)
    text = "```\r\n`aaa` aircraft-absent=2 | other: none\r\n\r\nbbb aircraft-absent=1\r\n```\r\n"
    grades = parse_grades(text, taxonomy)
    assert set(grades) == {"aaa", "bbb"}
    assert grades["aaa"].grades["aircraft-absent"] == 2
    assert grades["aaa"].other == "none"
    assert grades["bbb"].other == ""


def test_parse_grades_missing_category_is_ungraded() -> None:
    taxonomy = load_categories(CATEGORIES)
    grades = parse_grades("aaa aircraft-parts-missing=1 wobble=2 | other: none", taxonomy)
    assert grades["aaa"].grades["aircraft-absent"] is None
    assert grades["aaa"].grades["aircraft-parts-missing"] == 1
    assert grades["aaa"].unknown == {"wobble": 2}
    assert "wobble" not in grades["aaa"].grades


@pytest.mark.parametrize(
    ("text", "named"),
    [
        ("aaa aircraft-absent=4", "aircraft-absent=4"),
        ("aaa aircraft-absent=x", "aircraft-absent=x"),
        ("=2 aircraft-absent=1", "=2"),
        ("aaa aircraft-absent=1\naaa aircraft-absent=2", "aaa"),
    ],
)
def test_parse_grades_rejects(text: str, named: str) -> None:
    with pytest.raises(BenchError, match=re.escape(named)):
        parse_grades(text, load_categories(CATEGORIES))


def _sheets(*specs: tuple[str, str, int, str | None]) -> list[Sheet]:
    return [Sheet(i, kind, tick, fault) for i, kind, tick, fault in specs]  # type: ignore[arg-type]


def test_calibrate_counts_a_moved_grade() -> None:
    taxonomy = load_categories(CATEGORIES)
    sheets = _sheets(
        ("r5", "real", 5, None),
        ("p5", "planted", 5, "actors_removed"),
        ("r6", "real", 6, None),
        ("p6", "planted", 6, "actors_removed"),
        ("r7", "real", 7, None),
        ("p7", "planted", 7, "actors_removed"),
    )
    text = "\n".join(
        [
            _all_zero(taxonomy, "r5", aircraft_parts_missing=3),
            _all_zero(taxonomy, "p5", aircraft_absent=3),
            _all_zero(taxonomy, "r6", aircraft_parts_missing=2),
            _all_zero(taxonomy, "p6", aircraft_parts_missing=2),
            _all_zero(taxonomy, "r7"),
            _all_zero(taxonomy, "p7", other="plane gone"),
        ]
    )
    result = calibrate(parse_grades(text, taxonomy), sheets, taxonomy)
    assert result.faults["actors_removed"] == (2, 3)


def _calibration_run(
    taxonomy: Taxonomy, controls: int, clean: int, actors: int, detected: int
) -> Calibration:
    specs: list[tuple[str, str, int, str | None]] = []
    lines: list[str] = []
    for t in range(max(controls, actors)):
        specs.append((f"r{t}", "real", t, None))
        lines.append(_all_zero(taxonomy, f"r{t}"))
    for t in range(controls):
        specs.append((f"c{t}", "control", t, None))
        lines.append(_all_zero(taxonomy, f"c{t}", ground_shade_wrong=1 if t < clean else 2))
    for t in range(actors):
        specs.append((f"p{t}", "planted", t, "actors_removed"))
        lines.append(_all_zero(taxonomy, f"p{t}", aircraft_absent=3 if t < detected else 0))
    return calibrate(parse_grades("\n".join(lines), taxonomy), _sheets(*specs), taxonomy)


def test_calibrate_pass_bars() -> None:
    taxonomy = load_categories(CATEGORIES)
    passing = _calibration_run(taxonomy, 12, 10, 6, 5)
    assert (passing.controls_clean, passing.controls) == (10, 12)
    assert passing.passes
    # Controls are reported, not gated: their panels are pixel-identical, unlike any real sheet.
    assert _calibration_run(taxonomy, 12, 0, 6, 5).passes
    assert not _calibration_run(taxonomy, 12, 10, 6, 4).passes
    assert not _calibration_run(taxonomy, 2, 2, 6, 5).inconclusive


@pytest.mark.parametrize("actors", [1, 2, 5])
def test_calibration_with_fewer_than_six_actor_sheets_is_inconclusive(actors: int) -> None:
    # The 5-of-6 bar was measured on six sheets; all of fewer catching proves less than it did.
    result = _calibration_run(load_categories(CATEGORIES), 12, 12, actors, actors)
    assert result.inconclusive
    assert not result.passes


def _actor_frames(actor_pixels: dict[int, int]) -> MemorySource:
    """Planes whose actor layer covers the given number of pixels at each tick."""
    frames = {}
    for tick, count in actor_pixels.items():
        layer = np.zeros((200, 320), dtype=np.uint16)
        layer.flat[:count] = 16
        frames[tick] = RenderPlanes(
            rgb=np.zeros((200, 320, 3), dtype=np.uint8), idx=None, layer=layer
        )
    return MemorySource(frames)


def _actor_ticks(sheets: list[Sheet]) -> list[int]:
    return [s.tick for s in sheets if s.fault == "actors_removed"]


def test_actor_sheets_skip_actors_too_small_to_see() -> None:
    # INTRO calibration seed 1 (2026-11-25): ticks 2058 and 2223 removed 1 and 33 actor
    # pixels, and no grader saw either removal.
    source = _actor_frames(
        {10: 0, 20: 1, 30: 33, 40: MIN_ACTOR_PIXELS - 1, 50: MIN_ACTOR_PIXELS, 60: 2000}
    )
    sheets = plan_sheets(source.ticks(), source, load_categories(CATEGORIES), 1, calibrate=True)
    assert _actor_ticks(sheets) == [50, 60]


def _prop_frames(pixels: dict[int, int]) -> MemorySource:
    frames = {}
    for tick, count in pixels.items():
        layer = np.full((200, 320), 2, dtype=np.uint16)
        layer.flat[:count] = 3
        frames[tick] = RenderPlanes(
            rgb=np.zeros((200, 320, 3), dtype=np.uint8), idx=None, layer=layer
        )
    return MemorySource(frames)


def test_props_shift_sheets_skip_frames_with_too_few_prop_pixels() -> None:
    source = _prop_frames({10: 0, 20: MIN_ACTOR_PIXELS - 1, 30: MIN_ACTOR_PIXELS, 40: 2000})
    taxonomy = replace(
        load_categories(CATEGORIES), faults={"props_shift:8": ("background-misregistration",)}
    )
    sheets = plan_sheets(source.ticks(), source, taxonomy, 1, calibrate=True)
    assert [s.tick for s in sheets if s.fault == "props_shift:8"] == [30, 40]


def test_actor_sheets_take_the_first_eligible_ticks() -> None:
    pixels = dict.fromkeys(range(10, 100, 10), 900) | {30: 5, 70: 5}
    source = _actor_frames(pixels)
    taxonomy = load_categories(CATEGORIES)
    sheets = plan_sheets(source.ticks(), source, taxonomy, 1, calibrate=True)
    assert _actor_ticks(sheets) == [10, 20, 40, 50, 60, 80]
    assert _actor_ticks(plan_sheets(source.ticks(), source, taxonomy, 2, calibrate=True)) == [
        10,
        20,
        40,
        50,
        60,
        80,
    ]


def test_calibration_with_only_invisible_actors_is_inconclusive() -> None:
    source = _actor_frames({10: 1, 20: 33})
    taxonomy = load_categories(CATEGORIES)
    sheets = plan_sheets(source.ticks(), source, taxonomy, 1, calibrate=True)
    assert _actor_ticks(sheets) == []
    lines = [_all_zero(taxonomy, s.id) for s in sheets]
    result = calibrate(parse_grades("\n".join(lines), taxonomy), sheets, taxonomy)
    assert result.inconclusive
    assert not result.passes


def test_calibration_without_actor_sheets_is_inconclusive() -> None:
    result = _calibration_run(load_categories(CATEGORIES), 12, 12, 0, 0)
    assert result.inconclusive
    assert not result.passes


def test_ungraded_control_is_not_clean() -> None:
    taxonomy = load_categories(CATEGORIES)
    sheets = _sheets(("r1", "real", 1, None), ("c1", "control", 1, None))
    text = _all_zero(taxonomy, "r1") + "\nc1 | other: none"
    assert calibrate(parse_grades(text, taxonomy), sheets, taxonomy).controls_clean == 0


def test_detection_needs_the_real_grade() -> None:
    taxonomy = load_categories(CATEGORIES)
    sheets = _sheets(("r1", "real", 1, None), ("p1", "planted", 1, "actors_removed"))
    text = _all_zero(taxonomy, "p1", other="plane gone", aircraft_absent=3)
    result = calibrate(parse_grades(text, taxonomy), sheets, taxonomy)
    assert result.faults["actors_removed"] == (0, 1)


def _readout(ticks: dict[int, int], digest: str = "c" * 64) -> Readout:
    taxonomy = load_categories(CATEGORIES)
    sheets = _sheets(*((f"s{t}", "real", t, None) for t in ticks))
    lines = [_all_zero(taxonomy, f"s{t}", aircraft_absent=g) for t, g in ticks.items()]
    grades = parse_grades("\n".join(lines), taxonomy)
    return readout(grades, sheets, taxonomy.ids, "ctry", digest, "r" * 64)


def test_readout_counts_and_roundtrips() -> None:
    taxonomy = load_categories(CATEGORIES)
    sheets = _sheets(("a", "real", 1, None), ("b", "real", 2, None), ("c", "real", 3, None))
    text = "\n".join(
        [
            _all_zero(taxonomy, "a", aircraft_absent=2),
            _all_zero(taxonomy, "b", aircraft_absent=1, other="odd sky"),
        ]
    )
    result = readout(parse_grades(text, taxonomy), sheets, taxonomy.ids, "ctry", "c" * 64, "r" * 64)
    absent = next(c for c in result.categories if c.category == "aircraft-absent")
    assert absent.ticks_2plus == (1,)
    assert absent.mean == 1.5
    assert result.missing == 1
    assert result.ticks == (1, 2, 3)
    assert result.other == {2: "odd sky"}
    assert Readout.from_json(json.loads(json.dumps(result.to_json()))) == result


def test_compare_reports_past_min_change() -> None:
    before = _readout({t: 2 if t < 3 else 0 for t in range(8)})
    after = _readout({t: 2 if t < 6 else 0 for t in range(8)})
    changes = compare(before, after, min_change=2)
    assert [(c.category, c.before, c.after, c.added) for c in changes] == [
        ("aircraft-absent", 3, 6, (3, 4, 5))
    ]
    small = _readout({t: 2 if t < 4 else 0 for t in range(8)})
    assert compare(before, small, min_change=2) == []
    with pytest.raises(BenchError, match=r"c{64}.*d{64}"):
        compare(before, _readout(dict.fromkeys(range(8), 0), digest="d" * 64), 2)
    with pytest.raises(BenchError, match="9"):
        compare(before, _readout(dict.fromkeys(range(1, 10), 0)), 2)


def test_suppressed_lists_the_moves_below_min_change() -> None:
    before = _readout({t: 2 if t < 3 else 0 for t in range(8)})
    assert compare(before, _readout({t: 2 if t < 4 else 0 for t in range(8)}), 4) == []
    small = suppressed(before, _readout({t: 2 if t < 4 else 0 for t in range(8)}), 4)
    assert [(c.category, c.before, c.after) for c in small] == [("aircraft-absent", 3, 4)]
    # A move that reaches min_change is reported by compare, not suppressed.
    assert suppressed(before, _readout({t: 2 if t < 7 else 0 for t in range(8)}), 4) == []
    assert suppressed(before, before, 4) == []


def test_suppressed_line_names_each_move_or_none() -> None:
    before = _readout({t: 2 if t < 3 else 0 for t in range(8)})
    after = _readout({t: 2 if t < 5 else 0 for t in range(8)})
    line = suppressed_line("ctry", suppressed(before, after, 4), 4)
    assert line == "below min_change (4): ctry aircraft-absent 3→5"
    assert suppressed_line("ctry", [], 4) == "below min_change (4): none"


def test_suppressed_line_truncates_with_a_count() -> None:
    moves = [Change(f"c{i}", 0, 1, (i,), ()) for i in range(13)]
    line = suppressed_line("ctry", moves, 4, limit=10)
    assert line.count("→") == 10
    assert line.endswith(", … and 3 more")
    assert "\n" not in line


@pytest.fixture
def run_inputs(tmp_path: Path, bench_fixture: Path) -> dict[str, Path]:
    report = tmp_path / "report.json"
    frames = [FrameReport(film_tick=t, ssim=0.9, iou=0.0, scored=True) for t in (10, 20)]
    write_report(report, _report(frames))
    taxonomy = tmp_path / "categories" / "error-categories.toml"
    taxonomy.parent.mkdir()
    shutil.copy(CATEGORIES, taxonomy)
    shutil.copytree(CATEGORIES.parent / "error-examples", taxonomy.parent / "error-examples")
    return {
        "capture": bench_fixture / "capture",
        "render": bench_fixture / "render",
        "report": report,
        "taxonomy": taxonomy,
        "out": tmp_path / "errors",
    }


def _make(paths: dict[str, Path], recapture: Path | None = None, render: Path | None = None) -> int:
    return make_run(
        "ctry",
        paths["capture"],
        recapture,
        render or paths["render"],
        paths["report"],
        paths["out"],
        paths["taxonomy"],
        seed=1,
        revision="abc",
    )


def test_make_then_score_roundtrip(run_inputs: dict[str, Path]) -> None:
    out = run_inputs["out"]
    assert _make(run_inputs) == 2
    ids = (out / "ids.txt").read_text(encoding="utf-8").split()
    assert sorted(p.name for p in out.iterdir()) == sorted(
        [*(f"{i}.png" for i in ids), "brief.md", "brief-2.md", "ids.txt", "run.json"]
    )
    run = json.loads((out / "run.json").read_text(encoding="utf-8"))
    assert run["ticks"] == [10, 20]
    assert run["revision"] == "abc"
    assert not any(i in (out / "run.json").read_text(encoding="utf-8") for i in ids)
    assert sorted(run["mismatch"]) == ["10", "20"]
    assert all(0.0 <= v <= 1.0 for v in run["mismatch"].values())
    assert run["route_mismatch"] == ROUTE_MISMATCH
    assert sorted(run["mismatch_classes"]) == ["10", "20"]
    for classes in run["mismatch_classes"].values():
        assert sorted(classes) == ["near_miss", "real", "shade_only"]
        assert all(n > 0 for layers in classes.values() for n in layers.values())
    taxonomy = load_categories(run_inputs["taxonomy"])
    (out / "grades.txt").write_text(
        "\n".join(_all_zero(taxonomy, i, aircraft_absent=2) for i in ids), encoding="utf-8"
    )
    result, comparison, calibration = score_run(
        out, run_inputs["render"], run_inputs["taxonomy"], None
    )
    assert result.ticks == (10, 20)
    assert result.mismatch_classes == {
        int(tick): classes for tick, classes in run["mismatch_classes"].items()
    }
    assert Readout.from_json(json.loads(json.dumps(result.to_json()))) == result
    assert comparison is None
    assert calibration is None
    assert (out / "readout.json").is_file()


def test_score_refuses_changed_render(tmp_path: Path, run_inputs: dict[str, Path]) -> None:
    _make(run_inputs)
    copy = tmp_path / "render-copy"
    rewrite_store(
        run_inputs["render"],
        copy,
        lambda tick, frame: (
            replace(frame, indices=flip_byte(frame.indices)) if tick == 10 else frame
        ),
    )
    (run_inputs["out"] / "grades.txt").write_text("", encoding="utf-8")
    before = planes_digest(run_inputs["render"], [10, 20])
    after = planes_digest(copy, [10, 20])
    with pytest.raises(BenchError, match=f"{before}.*{after}"):
        score_run(run_inputs["out"], copy, run_inputs["taxonomy"], None)


def test_make_run_empty_window(run_inputs: dict[str, Path]) -> None:
    path = run_inputs["taxonomy"]
    text = path.read_text(encoding="utf-8").replace("start = 0\nend = 990", "start = 5000")
    path.write_text(text, encoding="utf-8", newline="\n")
    with pytest.raises(BenchError, match=r"ctry.*5000"):
        _make(run_inputs)


def test_calibrate_run_picks_ticks_both_captures_hold(
    tmp_path: Path, run_inputs: dict[str, Path]
) -> None:
    recapture = tmp_path / "recapture"
    shutil.copytree(run_inputs["capture"], recapture)
    meta = json.loads((recapture / "meta.json").read_text(encoding="utf-8"))
    meta["frames"] = [f for f in meta["frames"] if f["film_tick"] == 10]
    (recapture / "meta.json").write_text(json.dumps(meta), encoding="utf-8")
    _make(run_inputs, recapture=recapture)
    run = json.loads((run_inputs["out"] / "run.json").read_text(encoding="utf-8"))
    assert run["ticks"] == [10]
    assert run["calibrate"] is True


def test_write_example_keeps_existing_file(run_inputs: dict[str, Path]) -> None:
    args = (run_inputs["capture"], run_inputs["render"], run_inputs["taxonomy"])
    path = write_example("ctry", 10, "aircraft-too-small", *args)
    assert path.name == "ctry-0010.png"
    assert path.parent == run_inputs["taxonomy"].parent / "error-examples"
    taxonomy = load_categories(run_inputs["taxonomy"])
    assert "ctry-0010" in taxonomy.categories[2].examples
    path.write_bytes(path.read_bytes() + b"kept")
    write_example("ctry", 10, "aircraft-misplaced", *args)
    assert path.read_bytes().endswith(b"kept")
    with pytest.raises(BenchError, match="zzz"):
        write_example("ctry", 20, "zzz", *args)
    assert not (path.parent / "ctry-0020.png").exists()


def test_brief_names_an_absolute_folder(
    tmp_path: Path, run_inputs: dict[str, Path], monkeypatch: pytest.MonkeyPatch
) -> None:
    monkeypatch.chdir(tmp_path)
    run_inputs["out"] = Path("relative")
    _make(run_inputs)
    brief = (tmp_path / "relative" / "brief.md").read_text(encoding="utf-8")
    assert f"`{(tmp_path / 'relative').resolve().as_posix()}/`" in brief


def test_parse_grades_strips_file_suffixes() -> None:
    taxonomy = load_categories(CATEGORIES)
    grades = parse_grades("aaa.png aircraft-absent=1\nbbb: aircraft-absent=2", taxonomy)
    assert set(grades) == {"aaa", "bbb"}


def test_readout_lists_every_category_when_nothing_matched() -> None:
    taxonomy = load_categories(CATEGORIES)
    sheets = _sheets(("a", "real", 1, None))
    result = readout({}, sheets, taxonomy.ids, "ctry", "c" * 64, "r" * 64)
    assert [c.category for c in result.categories] == list(taxonomy.ids)
    assert result.missing == 1


def test_compare_refuses_missing_sheets() -> None:
    taxonomy = load_categories(CATEGORIES)
    full = _readout(dict.fromkeys(range(4), 2))
    sheets = _sheets(*((f"s{t}", "real", t, None) for t in range(4)))
    lines = [_all_zero(taxonomy, f"s{t}", aircraft_absent=2) for t in range(3)]
    short = readout(
        parse_grades("\n".join(lines), taxonomy), sheets, taxonomy.ids, "ctry", "c" * 64, "r" * 64
    )
    with pytest.raises(BenchError, match="missing"):
        compare(full, short, 2)


def _grade_all(run_inputs: dict[str, Path], **grades: int) -> None:
    out = run_inputs["out"]
    taxonomy = load_categories(run_inputs["taxonomy"])
    ids = (out / "ids.txt").read_text(encoding="utf-8").split()
    lines = [_all_zero(taxonomy, i, "none", **grades) for i in ids]
    (out / "grades.txt").write_text("\n".join(lines), encoding="utf-8")


def test_score_run_against_an_earlier_readout(tmp_path: Path, run_inputs: dict[str, Path]) -> None:
    _make(run_inputs)
    _grade_all(run_inputs, aircraft_absent=2)
    score_run(run_inputs["out"], run_inputs["render"], run_inputs["taxonomy"], None)
    earlier = tmp_path / "earlier.json"
    shutil.copy(run_inputs["out"] / "readout.json", earlier)
    _grade_all(run_inputs)
    _, comparison, _ = score_run(
        run_inputs["out"], run_inputs["render"], run_inputs["taxonomy"], earlier
    )
    assert comparison is not None
    assert comparison.changes == []
    # Two frames left grade 2: below min_change, so reported apart.
    assert [(c.category, c.before, c.after) for c in comparison.suppressed] == [
        ("aircraft-absent", 2, 0)
    ]


def test_score_refuses_against_its_own_readout(run_inputs: dict[str, Path]) -> None:
    _make(run_inputs)
    _grade_all(run_inputs)
    own = run_inputs["out"] / "readout.json"
    score_run(run_inputs["out"], run_inputs["render"], run_inputs["taxonomy"], None)
    with pytest.raises(BenchError, match=r"readout.json"):
        score_run(run_inputs["out"], run_inputs["render"], run_inputs["taxonomy"], own)


def test_score_refuses_ids_that_match_no_sheet(run_inputs: dict[str, Path]) -> None:
    _make(run_inputs)
    _grade_all(run_inputs)
    grades = run_inputs["out"] / "grades.txt"
    taxonomy = load_categories(run_inputs["taxonomy"])
    grades.write_text(
        grades.read_text(encoding="utf-8") + "\n" + _all_zero(taxonomy, "deadbeef0000"),
        encoding="utf-8",
    )
    with pytest.raises(BenchError, match="deadbeef0000"):
        score_run(run_inputs["out"], run_inputs["render"], run_inputs["taxonomy"], None)


def test_make_run_grades_a_film_without_a_window_whole(run_inputs: dict[str, Path]) -> None:
    count = make_run(
        "vault-balloon",
        run_inputs["capture"],
        None,
        run_inputs["render"],
        run_inputs["report"],
        run_inputs["out"],
        run_inputs["taxonomy"],
        seed=1,
        revision="abc",
    )
    assert count == 2


def test_second_brief_writes_its_own_grades(run_inputs: dict[str, Path]) -> None:
    _make(run_inputs)
    out = run_inputs["out"].resolve().as_posix()
    second = (run_inputs["out"] / "brief-2.md").read_text(encoding="utf-8")
    assert f"`{out}/grades-2.txt`" in second
    assert "`ids.txt`" in second


def test_disputed_flags_a_change_across_clear() -> None:
    taxonomy = load_categories(CATEGORIES)
    first = parse_grades(
        "\n".join(
            [
                _all_zero(taxonomy, "a", aircraft_absent=3),
                _all_zero(taxonomy, "b", aircraft_absent=1),
                _all_zero(taxonomy, "c"),
            ]
        ),
        taxonomy,
    )
    second = parse_grades(
        "\n".join(
            [
                _all_zero(taxonomy, "a", aircraft_absent=2),
                _all_zero(taxonomy, "b", aircraft_absent=2),
            ]
        ),
        taxonomy,
    )
    assert disputed(first, second, ["c", "b", "a"]) == ["c", "b"]


def test_merge_grades_takes_the_tiebreak_on_disputes() -> None:
    taxonomy = load_categories(CATEGORIES)
    first = parse_grades(
        "\n".join([_all_zero(taxonomy, "a", aircraft_absent=3), _all_zero(taxonomy, "b")]),
        taxonomy,
    )
    tiebreak = parse_grades(_all_zero(taxonomy, "b", shadow_missing=1), taxonomy)
    merged = merge_grades(first, tiebreak, ["b"])
    assert merged["a"] == first["a"]
    assert merged["b"] == tiebreak["b"]
    with pytest.raises(BenchError, match="no tie-break grade for b"):
        merge_grades(first, {}, ["b"])


def _grade_second(run_inputs: dict[str, Path], **grades: int) -> None:
    out = run_inputs["out"]
    taxonomy = load_categories(run_inputs["taxonomy"])
    ids = (out / "ids.txt").read_text(encoding="utf-8").split()
    lines = [_all_zero(taxonomy, i, "none", **grades) for i in ids]
    (out / "grades-2.txt").write_text("\n".join(lines), encoding="utf-8")


def test_two_passes_and_a_tiebreak_score(run_inputs: dict[str, Path]) -> None:
    out = run_inputs["out"]
    _make(run_inputs)
    _grade_all(run_inputs, aircraft_absent=3)
    _grade_second(run_inputs, aircraft_absent=1)
    with pytest.raises(BenchError, match="errors-disputes"):
        score_run(out, run_inputs["render"], run_inputs["taxonomy"], None)
    assert write_disputes(out, run_inputs["taxonomy"]) == (2, 0)
    ids = (out / "ids-tiebreak.txt").read_text(encoding="utf-8").split()
    brief = (out / "brief-tiebreak.md").read_text(encoding="utf-8")
    assert "`ids-tiebreak.txt` lists 2 image ids" in brief
    assert f"`{out.resolve().as_posix()}/grades-tiebreak.txt`" in brief
    taxonomy = load_categories(run_inputs["taxonomy"])
    (out / "grades-tiebreak.txt").write_text(
        "\n".join(_all_zero(taxonomy, i, aircraft_absent=2) for i in ids), encoding="utf-8"
    )
    result, _, _ = score_run(out, run_inputs["render"], run_inputs["taxonomy"], None)
    absent = next(c for c in result.categories if c.category == "aircraft-absent")
    assert absent.mean == 2
    assert result.disputed == 2


def _grades(taxonomy: Taxonomy, *lines: str) -> dict[str, SheetGrades]:
    return parse_grades("\n".join(lines), taxonomy)


def test_routed_sends_quiet_or_noted_sheets_above_the_threshold() -> None:
    taxonomy = load_categories(CATEGORIES)
    first = _grades(
        taxonomy,
        _all_zero(taxonomy, "quiet"),
        _all_zero(taxonomy, "low"),
        _all_zero(taxonomy, "clear", aircraft_absent=2),
        _all_zero(taxonomy, "noted", other="a stray prop", aircraft_absent=2),
        _all_zero(taxonomy, "split"),
        _all_zero(taxonomy, "nomap"),
    )
    second = _grades(
        taxonomy,
        _all_zero(taxonomy, "quiet"),
        _all_zero(taxonomy, "low"),
        _all_zero(taxonomy, "clear", aircraft_absent=3),
        _all_zero(taxonomy, "noted", aircraft_absent=2),
        _all_zero(taxonomy, "split", aircraft_absent=2),
        _all_zero(taxonomy, "nomap"),
    )
    ids = ["quiet", "low", "clear", "noted", "split", "nomap", "absent"]
    mismatch = {"quiet": 0.5, "low": 0.01, "clear": 0.5, "noted": 0.5, "split": 0.5}
    assert routed(first, second, ids, mismatch, ROUTE_MISMATCH) == ["quiet", "noted"]
    quiet_note = _grades(taxonomy, _all_zero(taxonomy, "noted", other="a stray prop"))
    assert routed(quiet_note, quiet_note, ["noted"], {"noted": 0.5}, ROUTE_MISMATCH) == ["noted"]


def test_a_routed_sheet_takes_the_tiebreak_grade(run_inputs: dict[str, Path]) -> None:
    out = run_inputs["out"]
    _make(run_inputs)
    ids = (out / "ids.txt").read_text(encoding="utf-8").split()
    run = json.loads((out / "run.json").read_text(encoding="utf-8"))
    run["mismatch"] = {"10": 0.9, "20": 0.0}
    (out / "run.json").write_text(json.dumps(run), encoding="utf-8")
    _grade_all(run_inputs)
    _grade_second(run_inputs)
    assert write_disputes(out, run_inputs["taxonomy"]) == (0, 1)
    seed = run["seed"]
    assert (out / "ids-tiebreak.txt").read_text(encoding="utf-8").split() == [
        sheet_id(seed, "real", None, 10)
    ]
    assert sheet_id(seed, "real", None, 10) in ids
    with pytest.raises(BenchError, match="errors-disputes"):
        score_run(out, run_inputs["render"], run_inputs["taxonomy"], None)
    taxonomy = load_categories(run_inputs["taxonomy"])
    (out / "grades-tiebreak.txt").write_text(
        _all_zero(taxonomy, sheet_id(seed, "real", None, 10), aircraft_absent=3),
        encoding="utf-8",
    )
    result, _, _ = score_run(out, run_inputs["render"], run_inputs["taxonomy"], None)
    assert result.routed == 1
    assert result.disputed == 0
    absent = next(c for c in result.categories if c.category == "aircraft-absent")
    assert absent.ticks_2plus == (10,)


def test_a_run_without_mismatch_routes_nothing(run_inputs: dict[str, Path]) -> None:
    out = run_inputs["out"]
    _make(run_inputs)
    run = json.loads((out / "run.json").read_text(encoding="utf-8"))
    del run["mismatch"]
    (out / "run.json").write_text(json.dumps(run), encoding="utf-8")
    _grade_all(run_inputs)
    _grade_second(run_inputs)
    assert write_disputes(out, run_inputs["taxonomy"]) == (0, 0)


def test_a_calibrating_run_records_mismatch_for_real_ticks_only(
    run_inputs: dict[str, Path],
) -> None:
    out = run_inputs["out"]
    _make(run_inputs, recapture=run_inputs["capture"])
    run = json.loads((out / "run.json").read_text(encoding="utf-8"))
    assert sorted(run["mismatch"]) == sorted(str(t) for t in run["ticks"])


def test_agreeing_passes_need_no_tiebreak(run_inputs: dict[str, Path]) -> None:
    out = run_inputs["out"]
    _make(run_inputs)
    _grade_all(run_inputs, aircraft_absent=3)
    _grade_second(run_inputs, aircraft_absent=2)
    assert write_disputes(out, run_inputs["taxonomy"]) == (0, 0)
    result, _, _ = score_run(out, run_inputs["render"], run_inputs["taxonomy"], None)
    assert result.disputed == 0
    assert next(c for c in result.categories if c.category == "aircraft-absent").mean == 3


def test_score_counts_only_written_sheets(run_inputs: dict[str, Path]) -> None:
    out = run_inputs["out"]
    _make(run_inputs, recapture=run_inputs["capture"])
    ids = (out / "ids.txt").read_text(encoding="utf-8").split()
    planted = [i for i in ids if i in _planted_ids(run_inputs)]
    dropped = planted[0]
    kept = [i for i in ids if i != dropped]
    (out / "ids.txt").write_text("".join(f"{i}\n" for i in kept), encoding="utf-8")
    _grade_all(run_inputs)
    _, _, calibration = score_run(out, run_inputs["render"], run_inputs["taxonomy"], None)
    assert calibration is not None
    assert sum(n for _, n in calibration.faults.values()) == len(planted) - 1


def _planted_ids(run_inputs: dict[str, Path]) -> set[str]:
    run = json.loads((run_inputs["out"] / "run.json").read_text(encoding="utf-8"))
    taxonomy = load_categories(run_inputs["taxonomy"])
    tree = RenderTree(run_inputs["render"])
    sheets = plan_sheets(run["ticks"], tree, taxonomy, run["seed"], calibrate=True)
    return {s.id for s in sheets if s.kind == "planted"}


def test_score_refuses_an_against_file_that_is_not_json(
    tmp_path: Path, run_inputs: dict[str, Path]
) -> None:
    # parity_bench reports a BenchError in one line; a JSONDecodeError would end in a traceback.
    _make(run_inputs)
    _grade_all(run_inputs)
    garbled = tmp_path / "garbled.json"
    garbled.write_text("{not json", encoding="utf-8")
    with pytest.raises(BenchError, match="not a readout document"):
        score_run(run_inputs["out"], run_inputs["render"], run_inputs["taxonomy"], garbled)


def _table_readout() -> Readout:
    return Readout(
        film="vault-ctry",
        ticks=(4, 300, 700, 1001),
        categories_digest="c" * 64,
        render_digest="r" * 64,
        categories=(
            CategoryReadout("aircraft-absent", (4, 300), 1.5, 0),
            CategoryReadout("scenery-missing", (4, 300, 700), 2.0, 0),
            CategoryReadout("shadow-missing", (4,), 0.5, 0),
        ),
        other={300: "tents drawn as cones"},
        missing=1,
        unknown=(),
    )


def test_table_row_lists_the_leads_by_count_and_the_scored_ssim() -> None:
    report = Report(per_frame=(), reference_frames=0, mean_ssim_scored=0.7764, scored_frames=113)
    row = table_row(_table_readout(), report, lead=2)
    assert row == (
        "| `vault-ctry` | 4–1001 | 3 | `scenery-missing` 3, `aircraft-absent` 2 | 1 "  # noqa: RUF001
        "| 0.776 (113) |"
    )
    assert TABLE_HEADER.splitlines()[0].count("|") == row.count("|")


def test_table_row_says_none_and_n_a_when_nothing_qualifies() -> None:
    row = table_row(_table_readout(), None, lead=4)
    assert row.endswith("| 3 | none | 1 | n/a |")


def test_table_row_marks_categories_the_grader_left_ungraded() -> None:
    result = replace(
        _table_readout(),
        categories=(*_table_readout().categories, CategoryReadout("sun-missing", (), None, 3)),
    )
    row = table_row(result, None, lead=2)
    assert "`aircraft-absent` 2; ungraded `sun-missing` 3 |" in row


def test_table_header_names_no_fixed_frame_count() -> None:
    assert "of 12" not in TABLE_HEADER


def test_batch_row_reads_the_report_the_run_was_made_from(run_inputs: dict[str, Path]) -> None:
    _make(run_inputs)
    _grade_all(run_inputs)
    score_run(run_inputs["out"], run_inputs["render"], run_inputs["taxonomy"], None)
    assert batch_row(run_inputs["out"], run_inputs["report"]).endswith("| 0.900 (2) |")


def test_batch_row_refuses_a_report_replaced_after_the_run(run_inputs: dict[str, Path]) -> None:
    _make(run_inputs)
    _grade_all(run_inputs)
    score_run(run_inputs["out"], run_inputs["render"], run_inputs["taxonomy"], None)
    frames = [FrameReport(film_tick=t, ssim=0.5, iou=0.0, scored=True) for t in (10, 20)]
    write_report(run_inputs["report"], _report(frames))
    with pytest.raises(BenchError, match="changed since errors-make"):
        batch_row(run_inputs["out"], run_inputs["report"])


def test_batch_row_leaves_ssim_out_for_a_run_without_a_report_digest(
    run_inputs: dict[str, Path],
) -> None:
    _make(run_inputs)
    _grade_all(run_inputs)
    score_run(run_inputs["out"], run_inputs["render"], run_inputs["taxonomy"], None)
    run_path = run_inputs["out"] / "run.json"
    run = json.loads(run_path.read_text(encoding="utf-8"))
    del run["report_digest"]
    run_path.write_text(json.dumps(run), encoding="utf-8")
    assert batch_row(run_inputs["out"], run_inputs["report"]).endswith("| n/a |")


def test_batch_row_refuses_a_run_whose_report_is_gone(run_inputs: dict[str, Path]) -> None:
    _make(run_inputs)
    _grade_all(run_inputs)
    score_run(run_inputs["out"], run_inputs["render"], run_inputs["taxonomy"], None)
    run_inputs["report"].unlink()
    with pytest.raises(BenchError, match="is missing"):
        batch_row(run_inputs["out"], run_inputs["report"])


def _paired_capture(tmp_path: Path, bench_fixture: Path) -> Path:
    """The bench capture with film tick 10's page paired to render tick 20 (#1172).

    Its slot words name the slot pass before the one at tick 20: 20 - 1 + 1 = 20.
    """
    capture = tmp_path / "paired-capture"
    shutil.copytree(bench_fixture / "capture", capture)
    meta = json.loads((capture / "meta.json").read_text(encoding="utf-8"))
    meta["frames"][0].update(slot_clock=20, slot_ticks=1)
    (capture / "meta.json").write_text(json.dumps(meta), encoding="utf-8")
    return capture


def test_paired_render_ticks_follow_the_slot_words(tmp_path: Path, bench_fixture: Path) -> None:
    assert paired_render_ticks(bench_fixture / "capture") == {10: 10, 20: 20}
    assert paired_render_ticks(_paired_capture(tmp_path, bench_fixture)) == {10: 20, 20: 20}


def test_write_example_reads_the_render_at_the_paired_tick(
    tmp_path: Path, bench_fixture: Path, run_inputs: dict[str, Path]
) -> None:
    capture = _paired_capture(tmp_path, bench_fixture)
    render = run_inputs["render"]
    tree = RenderTree(render)
    # The fixture's two renders share their index planes; they differ in the credits flag.
    assert tree.load(10).credits != tree.load(20).credits
    path = write_example("ctry", 10, "aircraft-too-small", capture, render, run_inputs["taxonomy"])
    frame = load_capture(capture)[10]
    paired = tree.load(20)
    expected = tmp_path / "expected.png"
    build_sheet(frame, paired.rgb, paired.idx, paired.layer, credits_drawn=paired.credits).save(
        expected
    )
    assert path.read_bytes() == expected.read_bytes()


def test_make_run_records_the_pairing_it_used(
    tmp_path: Path, bench_fixture: Path, run_inputs: dict[str, Path]
) -> None:
    paths = {**run_inputs, "capture": _paired_capture(tmp_path, bench_fixture)}
    assert _make(paths) == 2
    run = json.loads((paths["out"] / "run.json").read_text(encoding="utf-8"))
    assert run["ticks"] == [10, 20]
    assert run["pairing"] == "render_tick"
    assert run["render_ticks"] == {"10": 20, "20": 20}


def test_score_refuses_a_baseline_made_at_the_tag_pairing(
    tmp_path: Path, bench_fixture: Path, run_inputs: dict[str, Path]
) -> None:
    _make(run_inputs)
    _grade_all(run_inputs)
    score_run(run_inputs["out"], run_inputs["render"], run_inputs["taxonomy"], None)
    earlier = tmp_path / "earlier.json"
    shutil.copy(run_inputs["out"] / "readout.json", earlier)
    paths = {
        **run_inputs,
        "capture": _paired_capture(tmp_path, bench_fixture),
        "out": tmp_path / "paired",
    }
    _make(paths)
    _grade_all(paths)
    with pytest.raises(BenchError, match="refresh the baseline"):
        score_run(paths["out"], paths["render"], paths["taxonomy"], earlier)
    document = json.loads((paths["out"] / "readout.json").read_text(encoding="utf-8"))
    assert document["pairing"] == "render_tick"
    assert Readout.from_json(json.loads(earlier.read_text(encoding="utf-8"))).pairing == "tag"


_FLASH = "opencode-go/deepseek-v4.1-flash#high"
_PROCEDURE = Procedure(_FLASH, _FLASH, SHEET_LAYOUT, "d" * 64)


@pytest.mark.parametrize("text", ["", "haiku", "a#", "#b", "a#b#c", "a b#c", 'a"#b'])
def test_a_grader_must_be_model_and_variant(text: str) -> None:
    with pytest.raises(BenchError, match="MODEL#VARIANT"):
        check_grader(text)


@pytest.mark.parametrize(
    "other",
    [
        replace(_PROCEDURE, grader="opencode-go/deepseek-v4.1-flash#max"),
        replace(_PROCEDURE, tiebreak_grader="claude-sonnet#default"),
        replace(_PROCEDURE, layout=SHEET_LAYOUT + 1),
        replace(_PROCEDURE, categories_digest="e" * 64),
    ],
)
def test_a_pass_covers_one_procedure(tmp_path: Path, other: Procedure) -> None:
    path = tmp_path / "calibrations.toml"
    path.write_text(entry_text(_PROCEDURE, "ctry", "2026-12-31", "r", "f"), encoding="utf-8")
    assert has_pass(path, _PROCEDURE)
    assert not has_pass(path, other)


def test_an_intro_pass_is_a_lead_and_does_not_count(tmp_path: Path) -> None:
    path = tmp_path / "calibrations.toml"
    path.write_text(entry_text(_PROCEDURE, "intro", "2026-12-31", "r", "f"), encoding="utf-8")
    assert "lead = true" in path.read_text(encoding="utf-8")
    assert not has_pass(path, _PROCEDURE)


def test_a_malformed_calibrations_file_is_refused(tmp_path: Path) -> None:
    path = tmp_path / "calibrations.toml"
    path.write_text("[[pass]]\ngrader = 'a#b'\n", encoding="utf-8")
    with pytest.raises(BenchError, match="not a calibrations file"):
        has_pass(path, _PROCEDURE)


class _StopError(Exception):
    pass


def _errors_make(monkeypatch: pytest.MonkeyPatch, tmp_path: Path, *extra: str) -> int:
    """``errors-make`` up to its first read of a capture, with no calibration recorded."""
    calibrations = tmp_path / "calibrations.toml"
    calibrations.write_text("pass = []\n", encoding="utf-8")

    def stop(*_: object) -> None:
        raise _StopError

    monkeypatch.setattr(parity_bench, "CALIBRATIONS", calibrations)
    monkeypatch.setattr(references, "open_reference", stop)
    return parity_bench.main(["errors-make", "--film", "ctry", *extra])


def test_errors_make_needs_a_grader(
    monkeypatch: pytest.MonkeyPatch, tmp_path: Path, capsys: pytest.CaptureFixture[str]
) -> None:
    with pytest.raises(SystemExit):
        _errors_make(monkeypatch, tmp_path)
    assert _errors_make(monkeypatch, tmp_path, "--grader", "flash") == 1
    assert "MODEL#VARIANT" in capsys.readouterr().err


def test_errors_make_refuses_an_uncalibrated_grader_but_lets_it_calibrate(
    monkeypatch: pytest.MonkeyPatch, tmp_path: Path, capsys: pytest.CaptureFixture[str]
) -> None:
    assert _errors_make(monkeypatch, tmp_path, "--grader", _FLASH) == 1
    error = capsys.readouterr().err
    assert "no calibration PASS" in error
    assert "--calibrate" in error
    with pytest.raises(_StopError):
        _errors_make(monkeypatch, tmp_path, "--grader", _FLASH, "--calibrate", "--recapture", "x")


def test_graders_carry_from_run_to_readout(run_inputs: dict[str, Path]) -> None:
    make_run(
        "ctry",
        run_inputs["capture"],
        None,
        run_inputs["render"],
        run_inputs["report"],
        run_inputs["out"],
        run_inputs["taxonomy"],
        1,
        "rev",
        _FLASH,
        "claude-sonnet#default",
    )
    _grade_all(run_inputs)
    result, _, _ = score_run(run_inputs["out"], run_inputs["render"], run_inputs["taxonomy"], None)
    assert (result.grader, result.tiebreak_grader, result.layout) == (
        _FLASH,
        "claude-sonnet#default",
        SHEET_LAYOUT,
    )
    assert Readout.from_json(result.to_json()) == result


def test_a_run_and_readout_without_graders_still_load(run_inputs: dict[str, Path]) -> None:
    _make(run_inputs)
    run_file = run_inputs["out"] / "run.json"
    run = json.loads(run_file.read_text(encoding="utf-8"))
    for name in ("grader", "tiebreak_grader", "layout"):
        del run[name]
    run_file.write_text(json.dumps(run), encoding="utf-8")
    _grade_all(run_inputs)
    result, _, _ = score_run(run_inputs["out"], run_inputs["render"], run_inputs["taxonomy"], None)
    assert result.grader is None
    assert "grader" not in result.to_json()
    assert Readout.from_json(result.to_json()) == result


def test_grader_note_names_a_difference_or_an_unknown() -> None:
    known = replace(_readout({1: 0}), grader=_FLASH, tiebreak_grader=_FLASH)
    assert grader_note(known, known) is None
    assert "unknown" in str(grader_note(_readout({1: 0}), known))
    assert "claude-haiku" in str(grader_note(replace(known, grader="claude-haiku#default"), known))


def test_the_committed_baseline_was_graded_by_calibrated_graders() -> None:
    readouts = REPO / "research" / "parity" / "readouts"
    baseline = tomllib.loads((readouts / "baseline.toml").read_text(encoding="utf-8"))
    named = (
        baseline["graders"],
        baseline["tiebreak_grader"],
        baseline["layout"],
        baseline["categories_digest"],
    )
    assert has_pass(readouts / "calibrations.toml", Procedure(*named))
    documents = sorted(readouts.glob("*.json"))
    assert documents
    for path in documents:
        found = Readout.from_json(json.loads(path.read_text(encoding="utf-8")))
        assert (
            found.grader,
            found.tiebreak_grader,
            found.layout,
            found.categories_digest,
        ) == named, path.name


def test_a_calibration_entry_needs_both_passes(
    tmp_path: Path, capsys: pytest.CaptureFixture[str]
) -> None:
    result = replace(_readout({1: 0}), grader=_FLASH, tiebreak_grader=_FLASH, layout=SHEET_LAYOUT)
    passed = _calibration_run(load_categories(CATEGORIES), 12, 12, 6, 6)
    (tmp_path / "run.json").write_text('{"revision": "rev"}', encoding="utf-8")
    parity_bench._print_calibration_entry(tmp_path, result, passed)
    assert "[[pass]]" not in capsys.readouterr().out
    (tmp_path / "grades-2.txt").write_text("", encoding="utf-8")
    parity_bench._print_calibration_entry(tmp_path, result, passed)
    assert "[[pass]]" in capsys.readouterr().out
