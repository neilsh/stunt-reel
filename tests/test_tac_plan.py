"""Plans: decoding a trace, picking frames, chunking dumps and running both passes offline."""

from __future__ import annotations

import importlib.util
import inspect
import re
import threading
import time
from contextlib import contextmanager
from pathlib import Path
from typing import TYPE_CHECKING, Any

import pytest

from stunt_reel.tac import framebuffer, luagen, plan, playone
from stunt_reel.tac.automation import MockAutomation, ServerError

if TYPE_CHECKING:
    from collections.abc import Callable, Iterator, Sequence

KEYS = ["KBD_c", "KBD_down", "KBD_enter"]
FIRST = 1300
PAGE = b"\x07" * plan.FRAME_BYTES


@pytest.mark.parametrize("fn", [luagen.script, plan.run_plan, framebuffer.capture])
def test_every_capture_entry_point_requires_a_layout(fn: Callable[..., object]) -> None:
    # A default would read a Patch #3 build at unpatched offsets without a word.
    assert inspect.signature(fn).parameters["layout"].default is inspect.Parameter.empty


def _trace_text(entries: list[tuple[int, int, int]]) -> str:
    return "x" + ",".join(f"{t}:{g}:{c}" for t, g, c in entries)


def test_decode_trace_reads_clocks_changed_flags_and_extra_words() -> None:
    trace = plan.decode_trace("x5:100:1,6:101:0,6:102:1", FIRST)
    assert trace.first == FIRST
    assert [e.film_tick for e in trace.entries] == [5, 6, 6]
    assert [e.global_tick for e in trace.entries] == [100, 101, 102]
    assert [e.changed for e in trace.entries] == [True, False, True]
    assert trace.entry(FIRST + 2).global_tick == 102
    assert trace.frames == range(FIRST, FIRST + 3)

    wide = plan.decode_trace("x5:100:77:0", FIRST)
    assert wide.entries[0].words == (77,)
    assert wide.entries[0].changed is False


def test_trace_decodes_the_flag_mask() -> None:
    trace = plan.decode_trace("x5:7:3,6:8:4", FIRST)

    torn, palette = trace.entries
    assert (torn.changed, torn.torn, torn.palette_changed) == (True, True, False)
    assert (palette.changed, palette.torn, palette.palette_changed) == (False, False, True)


def test_trace_decodes_the_composed_flag() -> None:
    trace = plan.decode_trace("x5:7:9,6:8:1", FIRST)

    composed, plain = trace.entries
    assert (composed.changed, composed.composed, composed.torn) == (True, True, False)
    assert plain.composed is False


def test_trace_refuses_a_mask_above_fifteen() -> None:
    plan.decode_trace("x5:7:15", FIRST)
    with pytest.raises(plan.PlanError):
        plan.decode_trace("x5:7:16", FIRST)


def test_decode_trace_requires_the_letter_prefix() -> None:
    with pytest.raises(plan.PlanError, match="prefix"):
        plan.decode_trace("5:100:1", FIRST)
    with pytest.raises(plan.PlanError, match="malformed"):
        plan.decode_trace("x5:abc:1", FIRST)


def test_chunk_splits_a_frame_list_into_runs_of_at_most_the_dump_limit() -> None:
    chunks = plan.chunk(list(range(200)))

    assert [len(c) for c in chunks] == [40, 40, 40, 40, 40]
    assert [f for c in chunks for f in c] == list(range(200))
    assert plan.chunk([]) == []


def test_chunk_balances_the_passes() -> None:
    """Passes run side by side, so a one-frame last pass would cost a whole replay for nothing."""
    chunks = plan.chunk(list(range(121)))

    assert [len(c) for c in chunks] == [31, 30, 30, 30]
    assert [f for c in chunks for f in c] == list(range(121))


def test_pick_ticks_takes_the_first_frame_at_or_after_each_requested_tick() -> None:
    entries = [(5, 0, 1), (9, 1, 1), (12, 2, 1), (30, 3, 1)]
    trace = plan.decode_trace(_trace_text(entries), FIRST)

    assert plan.pick_ticks(trace, [6, 12, 25, 99]) == [FIRST + 1, FIRST + 2, FIRST + 3]


CHANGED, TORN, PALETTE = luagen.TRACE_CHANGED, luagen.TRACE_TORN, luagen.TRACE_PALETTE


def test_a_palette_step_spoils_its_frame_and_the_next() -> None:
    """The DAC shows W(f-1) low and W(f-2) high, so a step at c spoils c and c + 1."""
    entries = [(1, 0, CHANGED), (2, 1, CHANGED | PALETTE), (3, 2, CHANGED), (4, 3, CHANGED)]
    trace = plan.decode_trace(_trace_text(entries), FIRST)

    assert [plan.usable(trace, FIRST + i) for i in range(4)] == [True, False, False, True]


def test_pick_ticks_moves_past_an_unusable_frame() -> None:
    entries = [(5, 0, CHANGED), (10, 1, CHANGED | TORN), (11, 2, CHANGED)]
    trace = plan.decode_trace(_trace_text(entries), FIRST)

    assert plan.pick_ticks(trace, [10]) == [FIRST + 2]


def test_a_palette_step_at_the_first_frame_spares_nothing_before_it() -> None:
    entries = [(1, 0, CHANGED | PALETTE), (2, 1, CHANGED), (3, 2, CHANGED)]
    trace = plan.decode_trace(_trace_text(entries), FIRST)

    assert plan.usable(trace, FIRST) is False
    assert plan.usable(trace, FIRST + 1) is False
    assert plan.usable(trace, FIRST + 2) is True


def test_a_dump_pass_that_reads_a_torn_page_drops_it() -> None:
    """Jitter (COUNT.FLM) can move a tear onto a picked frame: drop that page, keep the rest."""
    torn_at_pick = [(t, g, c | (TORN if i == 3 else 0)) for i, (t, g, c) in enumerate(ENTRIES)]
    mock = _runner(ENTRIES, dump_entries=torn_at_pick)
    lines: list[str] = []

    result = plan.run_plan(
        _open(mock),
        keys=KEYS,
        layout=playone.UNPATCHED,
        first=FIRST,
        last=FIRST + 50,
        pick=lambda trace: [trace.first + 3, trace.first + 5],
        timeout=5,
        progress=lines.append,
    )

    assert sorted(result.dumps) == [FIRST + 5]
    assert result.dropped == (FIRST + 3,)
    assert any(f"unusable page at frame {FIRST + 3}" in line for line in lines)


def test_pick_ticks_can_keep_unusable_frames_for_a_memory_probe() -> None:
    """A probe that reads memory, not the page, wants the first frame at the tick, torn or not."""
    entries = [(5, 0, CHANGED), (10, 1, CHANGED | TORN), (11, 2, CHANGED | PALETTE)]
    trace = plan.decode_trace(_trace_text(entries), FIRST)

    assert plan.pick_ticks(trace, [10, 11], skip_unusable=False) == [FIRST + 1, FIRST + 2]


def test_a_plan_that_reads_no_page_keeps_a_torn_dump() -> None:
    torn_at_pick = [(t, g, c | (TORN if i == 3 else 0)) for i, (t, g, c) in enumerate(ENTRIES)]
    mock = _runner(ENTRIES, dump_entries=torn_at_pick)

    result = plan.run_plan(
        _open(mock),
        keys=KEYS,
        layout=playone.UNPATCHED,
        first=FIRST,
        last=FIRST + 50,
        pick=lambda trace: [trace.first + 3, trace.first + 5],
        timeout=5,
        skip_unusable=False,
    )

    assert sorted(result.dumps) == [FIRST + 3, FIRST + 5]
    assert result.dropped == ()


def test_the_light_probe_samples_torn_frames(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    """probe_playone_light reads the work and DGROUP segments, which a torn page does not spoil."""
    path = Path(__file__).resolve().parent.parent / "python" / "scripts" / "probe_playone_light.py"
    spec = importlib.util.spec_from_file_location("probe_playone_light", path)
    assert spec is not None
    assert spec.loader is not None
    probe = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(probe)
    entries = [(5, 0, CHANGED), (10, 1, CHANGED | TORN), (11, 2, CHANGED)]
    trace = plan.decode_trace(_trace_text(entries), FIRST)
    seen: dict[str, Any] = {}

    def run_plan(_open_runner: object, **kwargs: Any) -> plan.PlanResult:
        seen.update(kwargs, picked=list(kwargs["pick"](trace)))
        return plan.PlanResult(trace, {})

    monkeypatch.setattr(plan, "run_plan", run_plan)
    probe.probe(
        _open(_runner(ENTRIES)), KEYS, [10], tmp_path, dump_all=False, layout=playone.UNPATCHED
    )

    assert seen["picked"] == [FIRST + 1]
    assert seen["skip_unusable"] is False


def _dump_output(frames: list[int], trace: str) -> dict[str, Any]:
    out: dict[str, Any] = {"trace": trace, "done": True}
    for f in frames:
        out[f"p{f}"] = "x" + PAGE.hex()
        out[f"c{f}"] = "x" + bytes(range(64)).hex() * 12
        out[f"m{f}_1"] = "x" + b"\x01\x02".hex()
    return out


def _runner(
    entries: list[tuple[int, int, int]],
    *,
    dump_entries: list[tuple[int, int, int]] | None = None,
) -> MockAutomation:
    """A film whose dump passes trace *dump_entries* (default: the same as the trace pass)."""
    text = _trace_text(entries)
    dump_text = text if dump_entries is None else _trace_text(dump_entries)

    def handler(lua: str) -> dict[str, Any]:
        match = re.search(r"local dumps = \{([^}]*)\}", lua)
        frames = [int(x) for x in match.group(1).split(",")] if match and match.group(1) else []
        return _dump_output(frames, dump_text if frames else text)

    return MockAutomation(handler)


def _open(mock: MockAutomation) -> Any:
    @contextmanager
    def opener() -> Iterator[MockAutomation]:
        yield mock

    return opener


ENTRIES = [(t, t + 100, 1) for t in range(0, 400, 2)]
FILM_TICKS = [t for t, _, _ in ENTRIES if t > 0]  # tick 0 is not a film frame


def test_run_plan_traces_picks_then_dumps_in_chunks() -> None:
    mock = _runner(ENTRIES)

    result = plan.run_plan(
        _open(mock),
        keys=KEYS,
        layout=playone.UNPATCHED,
        first=FIRST,
        last=FIRST + len(ENTRIES) - 1,
        pick=lambda trace: plan.pick_ticks(trace, FILM_TICKS),
        ranges=[luagen.MemRange(0x17C9, 0, 2)],
        timeout=5,
    )

    picked = sorted(result.dumps)
    assert len(picked) == len(ENTRIES) - 1  # tick 0 is not a film frame
    # One trace pass, then ceil(199 / 39) = 6 dump passes: the 2-byte range trims 40 to 39.
    assert len(mock.scripts) == 1 + 6
    assert all('out["p"' not in s for s in mock.scripts[:1])
    dump = result.dumps[picked[0]]
    assert dump.page == PAGE
    assert dump.ranges == (b"\x01\x02",)
    assert len(dump.palette6) == 768
    assert result.trace.entry(picked[0]).film_tick == 2


class _FlakyRunner:
    """Answers HTTP 500 on its first *failures* scripts, then runs them on *mock*."""

    def __init__(self, mock: MockAutomation, failures: int) -> None:
        self.mock = mock
        self.failures = failures
        self.lock = threading.Lock()

    def run_script(self, text: str, *, timeout: float) -> dict[str, Any]:
        with self.lock:
            failing = self.failures > 0
            self.failures -= failing
        if failing:
            raise ServerError(500, "HTTP 500 Internal Server Error on GET /script/status: busy")
        return self.mock.run_script(text, timeout=timeout)


def _run_flaky(failures: int, lines: list[str]) -> plan.PlanResult:
    flaky = _FlakyRunner(_runner(ENTRIES), failures)

    @contextmanager
    def opener() -> Iterator[_FlakyRunner]:
        yield flaky

    return plan.run_plan(
        opener,
        keys=KEYS,
        layout=playone.UNPATCHED,
        first=FIRST,
        last=FIRST + len(ENTRIES) - 1,
        pick=lambda trace: plan.pick_ticks(trace, FILM_TICKS),
        timeout=5,
        progress=lines.append,
        parallel=1,
    )


def test_a_pass_that_gets_an_http_error_runs_again_on_a_fresh_emulator() -> None:
    lines: list[str] = []

    result = _run_flaky(plan.PASS_RETRIES, lines)

    assert len(result.dumps) == len(ENTRIES) - 1
    retries = [line for line in lines if "retry" in line]
    assert retries == [
        f"pass 1: HTTP 500 Internal Server Error on GET /script/status: busy; retry {n}/"
        f"{plan.PASS_RETRIES} on a fresh emulator"
        for n in range(1, plan.PASS_RETRIES + 1)
    ]


def test_a_pass_that_keeps_getting_http_errors_fails_with_the_last() -> None:
    with pytest.raises(ServerError, match="busy"):
        _run_flaky(plan.PASS_RETRIES + 1, [])


def test_dump_passes_run_side_by_side_up_to_the_limit() -> None:
    """A long film needs many replays (INTRO: 8 passes, 17 min one after another)."""
    mock = _runner(ENTRIES)
    lock = threading.Lock()
    state = {"open": 0, "most": 0}

    @contextmanager
    def opener() -> Iterator[MockAutomation]:
        with lock:
            state["open"] += 1
            state["most"] = max(state["most"], state["open"])
        try:
            time.sleep(0.05)
            yield mock
        finally:
            with lock:
                state["open"] -= 1

    result = plan.run_plan(
        opener,
        keys=KEYS,
        layout=playone.UNPATCHED,
        first=FIRST,
        last=FIRST + len(ENTRIES) - 1,
        pick=lambda trace: plan.pick_ticks(trace, FILM_TICKS),
        timeout=5,
        parallel=3,
    )

    assert len(result.dumps) == len(ENTRIES) - 1
    assert state["most"] == 3


def test_extra_ranges_shrink_each_pass_to_the_measured_byte_budget() -> None:
    """40 page-only dumps fit Lua's memory; 40 pages plus a 60 KiB segment each would not."""
    mock = _runner(ENTRIES)
    probe_ranges = [luagen.MemRange(0x17C9, 0, 0xF000)]

    plan.run_plan(
        _open(mock),
        keys=KEYS,
        layout=playone.UNPATCHED,
        first=FIRST,
        last=FIRST + len(ENTRIES) - 1,
        pick=lambda trace: plan.pick_ticks(trace, FILM_TICKS)[:40],
        ranges=probe_ranges,
        timeout=5,
    )

    per_pass = [
        len(re.findall(r"\d+", m.group(1)))
        for s in mock.scripts[1:]
        if (m := re.search(r"local dumps = \{([^}]*)\}", s))
    ]
    page_only = plan.FRAME_BYTES + plan.PALETTE_BYTES
    assert max(per_pass) <= page_only * luagen.MAX_DUMPS // (page_only + 0xF000) < luagen.MAX_DUMPS
    assert sum(per_pass) == 40


def test_run_plan_with_nothing_picked_runs_only_the_trace() -> None:
    mock = _runner(ENTRIES)

    result = plan.run_plan(
        _open(mock),
        keys=KEYS,
        layout=playone.UNPATCHED,
        first=FIRST,
        last=FIRST + 10,
        pick=lambda _trace: [],
        timeout=5,
    )

    assert result.dumps == {}
    assert len(mock.scripts) == 1


def test_a_dump_keeps_the_tick_its_own_pass_read_when_the_film_jitters() -> None:
    """A tick of jitter between passes (live on COUNT.FLM) labels the page with its own tick."""
    lagging = [(max(t - 1, 0), g - 1, c) for t, g, c in ENTRIES]
    mock = _runner(ENTRIES, dump_entries=lagging)
    lines: list[str] = []

    result = plan.run_plan(
        _open(mock),
        keys=KEYS,
        layout=playone.UNPATCHED,
        first=FIRST,
        last=FIRST + 50,
        pick=lambda trace: [trace.first + 3, trace.first + 5],
        timeout=5,
        progress=lines.append,
    )

    assert result.trace.entry(FIRST + 3).film_tick == 6
    assert result.dumps[FIRST + 3].entry.film_tick == 5
    assert result.dumps[FIRST + 3].entry.global_tick == 105
    assert "2 of 2 dumped frames read another tick than the trace pass (at most 1)" in lines


def test_a_dump_pass_that_drifts_past_the_skew_is_a_divergence() -> None:
    far = [(t + plan.MAX_SKEW_TICKS + 1, g, c) for t, g, c in ENTRIES]
    mock = _runner(ENTRIES, dump_entries=far)

    with pytest.raises(plan.PlanDivergence, match="frame"):
        plan.run_plan(
            _open(mock),
            keys=KEYS,
            layout=playone.UNPATCHED,
            first=FIRST,
            last=FIRST + 50,
            pick=lambda trace: [trace.first + 3],
            timeout=5,
        )


def test_a_dump_pass_that_ends_before_a_picked_frame_is_a_divergence() -> None:
    mock = _runner(ENTRIES, dump_entries=ENTRIES[:3])

    with pytest.raises(plan.PlanDivergence, match="traced only"):
        plan.run_plan(
            _open(mock),
            keys=KEYS,
            layout=playone.UNPATCHED,
            first=FIRST,
            last=FIRST + 50,
            pick=lambda trace: [trace.first + 3],
            timeout=5,
        )


def test_the_palette_scales_six_bit_levels_like_the_video_dac() -> None:
    palette6 = bytes([0, 31, 63] + [0] * 765)

    rgb = plan.palette_rgb(palette6)

    assert rgb[0] == (0, 125, 255)  # 31 * 255 / 63 is 125.48, rounded to 125
    assert len(rgb) == 256


def test_ranges_may_depend_on_the_trace_and_the_picked_frames() -> None:
    mock = _runner(ENTRIES)
    seen: list[tuple[int, list[int]]] = []

    def ranges(trace: plan.Trace, frames: Sequence[int]) -> list[luagen.MemRange]:
        seen.append((len(trace.entries), list(frames)))
        return [luagen.MemRange(0x17C9, 0, 2)]

    result = plan.run_plan(
        _open(mock),
        keys=KEYS,
        layout=playone.UNPATCHED,
        first=FIRST,
        last=FIRST + len(ENTRIES) - 1,
        pick=lambda trace: [trace.first + 5],
        ranges=ranges,
        timeout=5,
    )

    assert seen == [(len(ENTRIES), [FIRST + 5])]
    assert result.dumps[FIRST + 5].ranges == (b"\x01\x02",)
    assert "0x17C9" in mock.scripts[-1]


# ==============================================================================
# Stride plans
# ==============================================================================


def test_decode_clock_numbers_samples_by_frame() -> None:
    assert plan.decode_clock("x0,3,9", 1300, 6) == ((1300, 0), (1306, 3), (1312, 9))
    assert plan.decode_clock("x", 1300, 6) == ()
    with pytest.raises(plan.PlanError, match="letter prefix"):
        plan.decode_clock("0,3", 1300, 6)


def test_decode_window_trace_keeps_each_entrys_own_frame() -> None:
    mask = luagen.TRACE_CHANGED | luagen.TRACE_COMPOSED
    trace = plan.decode_window_trace(f"x1400:1:101:{mask},1401:2:102:{luagen.TRACE_TORN}")

    assert list(trace.frames) == [1400, 1401]
    assert trace.entry(1401).film_tick == 2
    assert trace.entry(1401).torn
    assert trace.entry(1400).composed


def test_choose_windows_places_one_window_per_goal_where_the_clock_reaches_it() -> None:
    clock = [(1300, 0), (1306, 0), (1312, 4), (1318, 8), (1324, 13), (1330, 17), (1336, 40)]

    windows = plan.choose_windows(clock, stride=10, limit=10, floor=1302)

    # Goal 1 is reached between 1306 and 1312, goal 11 between 1318 and 1324, goal 21 between
    # 1330 and 1336; the clock jumps past 31 to 40 there, so no window is placed for 31.
    assert windows == [luagen.Window(1307, 1), luagen.Window(1319, 11), luagen.Window(1331, 21)]
    assert plan.choose_windows(clock, stride=10, limit=1, floor=1302) == [luagen.Window(1307, 1)]


def test_choose_windows_leaves_out_a_window_that_would_overlap_the_last() -> None:
    clock = [(1300, 0), (1306, 4), (1312, 8)]

    # Goal 1 starts at 1301, below the floor; goal 5's window at 1307 overlaps nothing.
    assert plan.choose_windows(clock, stride=4, limit=10, floor=1302) == [luagen.Window(1307, 5)]


def test_choose_windows_leaves_out_a_window_that_starts_inside_the_last() -> None:
    clock = [(1300, 0), (1306, 4), (1312, 8), (1318, 12)]

    # The window for goal 1 at 1301 pushes the floor to 1301 + WINDOW_SPAN + WINDOW_LEAD = 1313,
    # so goal 5's window at 1307 is left out and goal 9's at 1313 is the next one placed.
    assert plan.choose_windows(clock, stride=4, limit=10, floor=1300) == [
        luagen.Window(1301, 1),
        luagen.Window(1313, 9),
    ]


def test_run_stride_plan_rejects_a_clock_sparser_than_a_window() -> None:
    def never_opened() -> Any:
        raise AssertionError("no pass may run")

    # With clock samples further apart than a window, a window can hold none, and its drift
    # would go unchecked.
    with pytest.raises(ValueError, match="every must be at most WINDOW_SPAN"):
        plan.run_stride_plan(
            never_opened,
            keys=KEYS,
            first=1300,
            last=2000,
            stride=10,
            limit=10,
            end_hold=10,
            layout=playone.UNPATCHED,
            every=luagen.WINDOW_SPAN + 1,
        )


def _stride_clock() -> tuple[tuple[int, int], ...]:
    """Clock samples every CLOCK_EVERY frames, two film ticks per frame."""
    return tuple((FIRST + luagen.CLOCK_EVERY * n, 12 * n) for n in range(20))


class _StrideScripts:
    """A stride plan's fake film: answers its clock and window scripts and logs each pass."""

    def __init__(
        self,
        clock: Sequence[tuple[int, int]],
        *,
        empty: Sequence[int] = (),
        skew_at: int | None = None,
        block_start: int | None = None,
    ) -> None:
        self.clock = clock
        self.empty = set(empty)
        self.skew_at = skew_at
        self.block_start = block_start
        #: ("run"|"return", window start) per pass and ("done", pass number) per reported pass.
        self.events: list[tuple[str, int]] = []
        self.release = threading.Event()

    def run_script(self, text: str, *, timeout: float) -> dict[str, Any]:  # noqa: ARG002
        if "out.clock" in text:
            return {"clock": "x" + ",".join(str(tick) for _, tick in self.clock)}
        listed = re.search(r"local starts, goals = \{([^}]*)\}, \{[^}]*\}", text)
        assert listed is not None
        starts = [int(value) for value in listed.group(1).split(", ")]
        first_frame = self.clock[0][0]
        self.events.append(("run", starts[0]))
        if starts[0] == self.block_start:
            # Held until a later pass reports: the output must show completion order.
            assert self.release.wait(5), "the delayed pass never saw another finish"
        out: dict[str, Any] = {}
        entries: list[str] = []
        for start in starts:
            for frame in range(start, start + luagen.WINDOW_SPAN):
                tick = 2 * (frame - first_frame)
                if start == self.skew_at:
                    tick += plan.MAX_WINDOW_SKEW_TICKS + 1
                mask = luagen.TRACE_CHANGED | luagen.TRACE_COMPOSED
                entries.append(f"{frame}:{tick}:{tick + 100}:{mask}")
            if start not in self.empty:
                dumped = start + luagen.CLOCK_EVERY
                out[f"p{dumped}"] = "x" + PAGE.hex()
                out[f"c{dumped}"] = "x" + (bytes(range(64)) * 12).hex()
        out["trace"] = "x" + ",".join(entries)
        self.events.append(("return", starts[0]))
        return out


def _stride_opener(scripts: _StrideScripts) -> Callable[[], Any]:
    @contextmanager
    def opener() -> Iterator[_StrideScripts]:
        yield scripts

    return opener


def test_run_stride_plan_reports_each_window_pass_from_its_worker(
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    """A pass that finishes first reports first; collecting in submit order would lag it."""
    clock = _stride_clock()
    windows = plan.choose_windows(clock, stride=10, limit=3, floor=FIRST + luagen.WINDOW_LEAD)
    assert len(windows) == 3
    # One window per pass, so a "done" line's pass number names one runner call.
    monkeypatch.setattr(plan, "chunk", lambda frames: [[window] for window in frames])
    scripts = _StrideScripts(clock, empty=[windows[2].start], block_start=windows[0].start)
    lines: list[str] = []

    def report(line: str) -> None:
        lines.append(line)
        done = re.fullmatch(r"window pass (\d+)/(\d+) done: (\d+) frames", line)
        if done is not None:
            scripts.events.append(("done", int(done.group(1))))
            if int(done.group(1)) == 2:
                scripts.release.set()

    result = plan.run_stride_plan(
        _stride_opener(scripts),
        keys=KEYS,
        first=FIRST,
        last=FIRST + 400,
        stride=10,
        limit=3,
        end_hold=10,
        layout=playone.UNPATCHED,
        progress=report,
        parallel=3,
    )

    assert result.clock == clock  # the clock pass is unchanged
    assert sorted(result.dumps) == [window.start + luagen.CLOCK_EVERY for window in windows[:2]]
    done = [line for line in lines if " done: " in line]
    assert len(done) == 3
    assert set(done) == {
        "window pass 1/3 done: 1 frames",
        "window pass 2/3 done: 1 frames",
        "window pass 3/3 done: 0 frames",
    }
    # The first pass was held until the second reported, so it cannot have been said at submit.
    assert scripts.events.index(("done", 2)) < scripts.events.index(("done", 1))
    for number, window in enumerate(windows, start=1):
        assert scripts.events.index(("return", window.start)) < scripts.events.index(
            ("done", number)
        )


def test_a_window_pass_that_diverges_reports_no_done_line(
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    clock = _stride_clock()
    windows = plan.choose_windows(clock, stride=10, limit=2, floor=FIRST + luagen.WINDOW_LEAD)
    monkeypatch.setattr(plan, "chunk", lambda frames: [[window] for window in frames])
    scripts = _StrideScripts(clock, skew_at=windows[1].start)
    lines: list[str] = []

    with pytest.raises(plan.PlanDivergence, match="window pass disagrees"):
        plan.run_stride_plan(
            _stride_opener(scripts),
            keys=KEYS,
            first=FIRST,
            last=FIRST + 400,
            stride=10,
            limit=2,
            end_hold=10,
            layout=playone.UNPATCHED,
            progress=lines.append,
            parallel=2,
        )

    assert [line for line in lines if " done: " in line] == ["window pass 1/2 done: 1 frames"]


def test_decode_dumps_reads_the_slot_words_a_window_pass_logs() -> None:
    trace = plan.decode_trace("x5:100:1", FIRST)
    page, palette = "x" + "00" * plan.FRAME_BYTES, "x" + "00" * plan.PALETTE_BYTES
    output = {f"p{FIRST}": page, f"c{FIRST}": palette, f"s{FIRST}": "x9:1:8:1"}
    dump = plan.decode_dumps(output, [FIRST], 0, trace)[FIRST]
    assert dump.slot_words == (9, 1)
    assert dump.prev_slot_words == (8, 1)
    # A dump pass that logs only the page's own words leaves the previous ones unset.
    output[f"s{FIRST}"] = "x9:1"
    dump = plan.decode_dumps(output, [FIRST], 0, trace)[FIRST]
    assert dump.slot_words == (9, 1)
    assert dump.prev_slot_words is None
    # A dump pass that does not log them leaves both unset.
    del output[f"s{FIRST}"]
    dump = plan.decode_dumps(output, [FIRST], 0, trace)[FIRST]
    assert dump.slot_words is None
    assert dump.prev_slot_words is None
    for malformed in ("x9", "x9:1:8"):
        output[f"s{FIRST}"] = malformed
        with pytest.raises(plan.PlanError, match="<clock>:<ticks>"):
            plan.decode_dumps(output, [FIRST], 0, trace)
