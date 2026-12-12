"""Generate the Lua a dosbox-automation run executes.

dosbox-automation cannot pause or step the guest, so a capture is a *plan*: one script boots
the film, then records per frame what the plan asks for ([`capture-dosbox-automation.md`]
§§ 4 and 6). Pass 1 is a trace (film clock, global clock, page-changed flag, plus any extra
words); Python picks frames from it; pass 2 repeats the trace and also dumps the page, the
working palette and any memory ranges at exactly those frames.

Lua runs on the emulation thread under an instruction limit, so nothing here loops per byte
over a page: hex encoding is ``raw:gsub(".", H)``, pages are compared as strings and diffed
offline, and every string output starts with a letter because ``dosbox.output`` coerces a
numeric-looking string into a number.
"""

from __future__ import annotations

import re
from dataclasses import dataclass
from typing import TYPE_CHECKING

from stunt_reel.tac.playone import BANK_WORD_12_OFFSET

if TYPE_CHECKING:
    from collections.abc import Sequence

    from stunt_reel.tac.playone import PlayoneLayout

__all__ = [
    "CLOCK_EVERY",
    "KEY_GAP",
    "KEY_HOLD",
    "MAX_DUMPS",
    "MAX_READ",
    "PALETTE_BANDS",
    "START_FRAME",
    "TRACE_CHANGED",
    "TRACE_COMPOSED",
    "TRACE_PALETTE",
    "TRACE_TORN",
    "WINDOW_LEAD",
    "WINDOW_SPAN",
    "MemRange",
    "VideoResume",
    "Window",
    "boot_end",
    "clock_script",
    "keys_script",
    "script",
    "segment_script",
    "video_script",
    "window_script",
]

#: Emulated frame at which the file dialog is up and keys can be sent.
START_FRAME: int = 1200
#: Frames between key presses, and frames a key stays down.
KEY_GAP: int = 20
KEY_HOLD: int = 5
#: One page sample is 128 KB of hex; 90 samples ran out of Lua memory (live, 2026-10-30), 40 fit.
MAX_DUMPS: int = 40
#: ``dosbox.mem_read`` returns at most one 64 KB segment.
MAX_READ: int = 65535
_PAGE_BYTES: int = 64000
_PALETTE_BYTES: int = 768
#: Bits of a trace entry's last field: the page changed, the page is torn between the two
#: composed pages, the working palette changed since the previous frame, and rows 0..191 equal
#: one composed page. The last is a check on the layout: a page that never equals either
#: composed page means the offsets are wrong, which would otherwise read as a film with no tears.
TRACE_CHANGED: int = 1
TRACE_TORN: int = 2
TRACE_PALETTE: int = 4
TRACE_COMPOSED: int = 8
#: Rows 0..191 of the page, the part copied from a composed page (192..199 are the button bar,
#: drawn on A000 directly), compared in bands of 8 rows: 192 row compares per frame exceeded
#: the instruction limit, 24 bands fit a whole film (tear-palette investigation § 1.1).
_COMPOSED_BYTES: int = 192 * 320
_BAND_BYTES: int = 8 * 320
#: The video script logs palette writes in this many equal bands (32 entries, 96 bytes each).
PALETTE_BANDS: int = 8
#: Emulated frames between film-clock samples in a clock script. A sample costs about 30 Lua
#: instructions, so the one-million budget holds about 33,000 samples, or 200,000 frames.
CLOCK_EVERY: int = 6
#: Frames a window reads past the latest frame its clock crossing can fall on, for unusable pages.
WINDOW_SLACK: int = 4
#: Frames one window reads: the clock crossing lies within CLOCK_EVERY frames of its start.
WINDOW_SPAN: int = CLOCK_EVERY + WINDOW_SLACK
#: Frames a window reads before its start: the palette two frames back and the page one back.
WINDOW_LEAD: int = 2
_KEY_NAME = re.compile(r"KBD_[a-z0-9_]+")
_TOKEN = re.compile(r"[A-Za-z0-9]+")
#: Frames a segment's skip waits in one call: a wait costs the same however long it is.
_SKIP_CHUNK: int = 500


@dataclass(frozen=True)
class MemRange:
    """A guest memory range to dump at each dump frame."""

    segment: int
    offset: int
    length: int

    def __post_init__(self) -> None:
        if not 0 < self.length <= MAX_READ:
            raise ValueError(f"a range reads 1 to {MAX_READ} bytes, got {self.length}")


def boot_end(key_count: int) -> int:
    """The first frame at which the boot keys have all been released."""
    return START_FRAME + key_count * (KEY_GAP + KEY_HOLD)


#: A relative mouse move far enough left and down to clamp the cursor to the bottom-left corner.
_PARK_DX: int = -2000
_PARK_DY: int = 2000


def _keys_lua(keys: Sequence[str]) -> str:
    for key in keys:
        if not _KEY_NAME.fullmatch(key):
            raise ValueError(f"key name {key!r} is not a KBD_ name")
    names = ", ".join(f'"{key}"' for key in keys)
    return (
        f"wait_until({START_FRAME})\n"
        f"for _, k in ipairs({{{names}}}) do\n"
        f"  dosbox.wait_frames({KEY_GAP}); dosbox.key(k, true); "
        f"dosbox.wait_frames({KEY_HOLD}); dosbox.key(k, false)\n"
        "end\n"
        # The cursor is drawn on the page; past the bottom-left edge it sits over the button bar,
        # below the 3D view (live 2026-10-31). No wait, so boot_end still holds.
        f"dosbox.mouse_move({_PARK_DX}, {_PARK_DY})\n"
    )


def keys_script(keys: Sequence[str]) -> str:
    """A script that only boots and presses *keys*, then ends (the caller watches the screen)."""
    return (
        "local out = dosbox.output\n"
        "local function wait_until(f) while dosbox.frame() < f do dosbox.wait_frames(1) end end\n"
        + _keys_lua(keys)
        + "out.done = true\n"
    )


def _check_frames(
    keys: Sequence[str],
    first: int,
    last: int,
    dump_frames: Sequence[int],
) -> None:
    if first < boot_end(len(keys)):
        raise ValueError(
            f"the trace starts at {first}, before the boot keys end at {boot_end(len(keys))}"
        )
    if last < first:
        raise ValueError(f"the trace window {first}..{last} is empty")
    if len(dump_frames) > MAX_DUMPS:
        raise ValueError(f"at most {MAX_DUMPS} dump frames per run, got {len(dump_frames)}")
    if list(dump_frames) != sorted(set(dump_frames)):
        raise ValueError("dump frames must ascend without repeats")
    if dump_frames and not (first <= dump_frames[0] and dump_frames[-1] <= last):
        raise ValueError(f"dump frames must lie inside the trace window {first}..{last}")


def script(
    *,
    keys: Sequence[str],
    first: int,
    last: int,
    dump_frames: Sequence[int] = (),
    ranges: Sequence[MemRange] = (),
    words: Sequence[tuple[int, int]] = (),
    end_hold: int | None = None,
    layout: PlayoneLayout,
) -> str:
    """The Lua for one run: boot with *keys*, trace frames *first* to *last*, dump *dump_frames*.

    The trace entry for frame *f* is ``film_tick:global_tick[:word...]:mask``, the mask the sum
    of :data:`TRACE_CHANGED`, :data:`TRACE_TORN`, :data:`TRACE_PALETTE` and
    :data:`TRACE_COMPOSED` (each defined beside its constant). Dumps are ``p<f>`` (page),
    ``c<f>`` (the DS working palette, 6-bit units) and ``m<f>_<n>`` per range, all hex.

    With *end_hold* the trace also stops once the film clock (above zero) has not moved for that
    many frames, so *last* is only a cap. *layout* gives the build's clock and palette offsets.
    Raises ValueError for bad frame numbers, *end_hold* below 1 or too many dump frames.
    """
    if end_hold is not None and end_hold < 1:
        raise ValueError(f"end_hold must be at least 1, got {end_hold}")
    _check_frames(keys, first, last, dump_frames)
    extra = "".join(
        f' .. ":" .. dosbox.mem_read_word(0x{seg:04X}, 0x{off:04X})' for seg, off in words
    )
    dump_block = ""
    if dump_frames:
        reads = [
            '    out["p" .. f] = "x" .. pg:gsub(".", H)',
            (
                f'    out["c" .. f] = "x" .. dosbox.mem_read(DS, 0x{layout.working_palette:X}, '
                f'{_PALETTE_BYTES}):gsub(".", H)'
            ),
        ]
        reads += [
            (
                f'    out["m" .. f .. "_{n}"] = "x" .. dosbox.mem_read(0x{r.segment:04X}, '
                f'0x{r.offset:X}, {r.length}):gsub(".", H)'
            )
            for n, r in enumerate(ranges, start=1)
        ]
        dump_block = "  if dumps[di] == f then\n" + "\n".join(reads) + "\n    di = di + 1\n  end\n"
    hold_block = (
        f"  if t > 0 and hold >= {end_hold} then break end\n" if end_hold is not None else ""
    )
    frames = ", ".join(str(f) for f in dump_frames)
    page_a, page_b = layout.composed_pages
    palette_read = f"dosbox.mem_read(DS, 0x{layout.working_palette:X}, {_PALETTE_BYTES})"
    tear_lua = (
        f"local ROWS, BAND = {_COMPOSED_BYTES}, {_BAND_BYTES}\n"
        "local function split(pg)\n"
        f"  local a = dosbox.mem_read(dosbox.mem_read_word(DS, 0x{page_a:04X}), 0, ROWS)\n"
        f"  local b = dosbox.mem_read(dosbox.mem_read_word(DS, 0x{page_b:04X}), 0, ROWS)\n"
        "  local top = pg:sub(1, ROWS)\n"
        f"  if top == a or top == b then return {TRACE_COMPOSED} end\n"
        "  local onlyA, onlyB = false, false\n"
        "  for o = 1, ROWS, BAND do\n"
        "    local s = top:sub(o, o + BAND - 1)\n"
        "    local ea, eb = s == a:sub(o, o + BAND - 1), s == b:sub(o, o + BAND - 1)\n"
        "    if ea and not eb then onlyA = true elseif eb and not ea then onlyB = true end\n"
        "  end\n"
        f"  return (onlyA and onlyB) and {TRACE_TORN} or 0\n"
        "end\n"
    )
    mask = (
        f"((pg ~= prev) and {TRACE_CHANGED} or 0) + split(pg)"
        f" + ((pal ~= ppal) and {TRACE_PALETTE} or 0)"
    )
    return (
        f"local DS = 0x{layout.ds:04X}\n"
        "local out = dosbox.output\n"
        "local function wait_until(f) while dosbox.frame() < f do dosbox.wait_frames(1) end end\n"
        "local H = {}\n"
        'for i = 0, 255 do H[string.char(i)] = string.format("%02x", i) end\n'
        + _keys_lua(keys)
        + tear_lua
        + f"local dumps = {{{frames}}}\n"
        "local di = 1\n"
        "local tr = {}\n"
        "local lt, hold = -1, 0\n"
        f"local prev = dosbox.mem_read(0xA000, 0, {_PAGE_BYTES})\n"
        f"local ppal = {palette_read}\n"
        f"for f = {first}, {last} do\n"
        "  wait_until(f)\n"
        f"  local t = dosbox.mem_read_word(DS, 0x{layout.film_clock:04X})\n"
        f"  local g = dosbox.mem_read_word(DS, 0x{layout.global_tick:04X})\n"
        f"  local pg = dosbox.mem_read(0xA000, 0, {_PAGE_BYTES})\n"
        f"  local pal = {palette_read}\n"
        "  if t == lt then hold = hold + 1 else hold = 0; lt = t end\n"
        f'  tr[#tr + 1] = t .. ":" .. g{extra} .. ":" .. ({mask})\n'
        "  prev = pg\n"
        "  ppal = pal\n" + dump_block + hold_block + "end\n"
        'out.trace = "x" .. table.concat(tr, ",")\n'
        "out.done = true\n"
    )


def _prelude(keys: Sequence[str], layout: PlayoneLayout) -> str:
    # wait_until takes one wait_frames call per gap, not one per frame: its cost is per call.
    return (
        f"local DS = 0x{layout.ds:04X}\n"
        "local out = dosbox.output\n"
        "local function wait_until(f)\n"
        "  local d = f - dosbox.frame()\n"
        "  while d > 0 do dosbox.wait_frames(d); d = f - dosbox.frame() end\n"
        "end\n" + _keys_lua(keys)
    )


def clock_script(
    *,
    keys: Sequence[str],
    first: int,
    last: int,
    every: int = CLOCK_EVERY,
    end_hold: int,
    stop_tick: int | None = None,
    layout: PlayoneLayout,
) -> str:
    """The Lua for a clock pass: boot with *keys*, then sample the film clock every *every* frames.

    Samples are taken at frames *first*, *first* + *every*, ... up to *last*; the output ``clock``
    is ``x<tick>,<tick>,...``. The pass ends early once the clock (above zero) has held for
    *end_hold* samples, or has reached *stop_tick*. Nothing per frame runs in Lua between
    samples, so a pass costs about 30 instructions per sample however long the film is.
    """
    if every < 1:
        raise ValueError(f"every must be at least 1, got {every}")
    if end_hold < 1:
        raise ValueError(f"end_hold must be at least 1, got {end_hold}")
    _check_frames(keys, first, last, ())
    stop = f" or t >= {stop_tick}" if stop_tick is not None else ""
    return (
        _prelude(keys, layout) + "local tr, lt, hold = {}, -1, 0\n"
        f"for f = {first}, {last}, {every} do\n"
        "  wait_until(f)\n"
        f"  local t = dosbox.mem_read_word(DS, 0x{layout.film_clock:04X})\n"
        "  tr[#tr + 1] = t\n"
        "  if t == lt then hold = hold + 1 else hold = 0; lt = t end\n"
        f"  if t > 0 and (hold >= {end_hold}{stop}) then break end\n"
        "end\n"
        'out.clock = "x" .. table.concat(tr, ",")\n'
        "out.done = true\n"
    )


@dataclass(frozen=True)
class Window:
    """Frames *start* to *start* + WINDOW_SPAN - 1, searched for a page at film clock *goal* or later."""

    start: int
    goal: int


def window_script(
    *,
    keys: Sequence[str],
    windows: Sequence[Window],
    layout: PlayoneLayout,
) -> str:
    """The Lua for a window pass: boot with *keys*, then dump one usable page per window.

    From each window's ``start`` the script reads frames until one is usable: film clock at
    least the window's goal, page changed, rows 0..191 equal a composed page, and the working
    palette changed neither at that frame nor the one before (:func:`~stunt_reel.tac.plan.usable`'s
    rule). That frame's page and palette are dumped as ``p<f>`` and ``c<f>``, and the slot pass's
    clock and ticks word, read in the same step, as ``s<f>`` (``x<clock>:<ticks>:<prev clock>:<prev
    ticks>``, the last two read at frame ``f - 1``). Every frame read is
    logged in ``trace`` as ``frame:film_tick:global_tick:mask``; a page equal to no composed page
    carries :data:`TRACE_TORN` (no band test is run). Each window also reads :data:`WINDOW_LEAD`
    frames before ``start``, and windows must ascend without overlapping, lead frames included.
    Raises ValueError for no windows, more than :data:`MAX_DUMPS`, a window starting before the
    boot keys plus lead, or a goal below 1.
    """
    if not windows:
        raise ValueError("a window pass needs at least one window")
    if len(windows) > MAX_DUMPS:
        raise ValueError(f"at most {MAX_DUMPS} windows per run, got {len(windows)}")
    floor = boot_end(len(keys)) + WINDOW_LEAD
    for window in windows:
        if window.start < floor:
            raise ValueError(
                f"window {window.start} starts before frame {floor}, the boot keys plus its lead"
            )
        if window.goal < 1:
            raise ValueError(
                f"window {window.start} has goal {window.goal}; film clocks start at 1"
            )
        floor = window.start + WINDOW_SPAN + WINDOW_LEAD
    page_a, page_b = layout.composed_pages
    palette_read = f"dosbox.mem_read(DS, 0x{layout.working_palette:X}, {_PALETTE_BYTES})"
    starts = ", ".join(str(w.start) for w in windows)
    goals = ", ".join(str(w.goal) for w in windows)
    return (
        _prelude(keys, layout) + "local H = {}\n"
        'for i = 0, 255 do H[string.char(i)] = string.format("%02x", i) end\n'
        f"local ROWS = {_COMPOSED_BYTES}\n"
        "local function composed(pg)\n"
        "  local top = pg:sub(1, ROWS)\n"
        f"  return top == dosbox.mem_read(dosbox.mem_read_word(DS, 0x{page_a:04X}), 0, ROWS)\n"
        f"    or top == dosbox.mem_read(dosbox.mem_read_word(DS, 0x{page_b:04X}), 0, ROWS)\n"
        "end\n"
        f"local starts, goals = {{{starts}}}, {{{goals}}}\n"
        "local tr = {}\n"
        "for i = 1, #starts do\n"
        "  local c, goal = starts[i], goals[i]\n"
        f"  wait_until(c - {WINDOW_LEAD})\n"
        f"  local ppal = {palette_read}\n"
        "  wait_until(c - 1)\n"
        f"  local prev, pal1 = dosbox.mem_read(0xA000, 0, {_PAGE_BYTES}), {palette_read}\n"
        f"  local psc = dosbox.mem_read_word(DS, 0x{layout.slot_clock:04X}); local pst = dosbox.mem_read_word(DS, 0x{layout.slot_ticks:04X})\n"
        "  local pstep = pal1 ~= ppal\n"
        "  ppal = pal1\n"
        f"  for f = c, c + {WINDOW_SPAN - 1} do\n"
        "    wait_until(f)\n"
        f"    local t = dosbox.mem_read_word(DS, 0x{layout.film_clock:04X})\n"
        f"    local g = dosbox.mem_read_word(DS, 0x{layout.global_tick:04X})\n"
        f"    local sc = dosbox.mem_read_word(DS, 0x{layout.slot_clock:04X})\n"
        f"    local st = dosbox.mem_read_word(DS, 0x{layout.slot_ticks:04X})\n"
        f"    local pg, pal = dosbox.mem_read(0xA000, 0, {_PAGE_BYTES}), {palette_read}\n"
        "    local changed, step, comp = pg ~= prev, pal ~= ppal, composed(pg)\n"
        f"    local mask = (changed and {TRACE_CHANGED} or 0) + (step and {TRACE_PALETTE} or 0)"
        f" + (comp and {TRACE_COMPOSED} or {TRACE_TORN})\n"
        '    tr[#tr + 1] = f .. ":" .. t .. ":" .. g .. ":" .. mask\n'
        "    if t >= goal and changed and comp and not step and not pstep then\n"
        '      out["p" .. f] = "x" .. pg:gsub(".", H)\n'
        '      out["c" .. f] = "x" .. pal:gsub(".", H)\n'
        '      out["s" .. f] = "x" .. sc .. ":" .. st .. ":" .. psc .. ":" .. pst\n'
        "      break\n"
        "    end\n"
        "    prev, ppal, pstep, psc, pst = pg, pal, step, sc, st\n"
        "  end\n"
        "end\n"
        'out.trace = "x" .. table.concat(tr, ",")\n'
        "out.done = true\n"
    )


def _stream_frame(layout: PlayoneLayout) -> str:
    """The Lua that logs the composed picture of frame ``f`` as ``p<f>:<flags>:<hex>``.

    It runs inside a per-frame loop with ``f`` the frame just waited to and ``H`` the hex table.
    """
    page_a, page_b = layout.composed_pages
    return (
        f"  local w0 = dosbox.mem_read_word(DS, 0x{page_a:04X}); "
        f"local w1 = dosbox.mem_read_word(DS, 0x{page_b:04X})\n"
        f"  local b0 = dosbox.mem_read(w0, 0, {_COMPOSED_BYTES}); "
        f"local b1 = dosbox.mem_read(w1, 0, {_COMPOSED_BYTES})\n"
        f"  local a = dosbox.mem_read(0xA000, 0, {_COMPOSED_BYTES})\n"
        "  local fl = (a == b0 and 1 or 0) + (a == b1 and 2 or 0)\n"
        '  dosbox.debugmsg("p" .. f .. ":" .. fl .. ":" .. '
        '(fl == 1 and b0 or b1):gsub(".", H))\n'
    )


@dataclass(frozen=True)
class VideoResume:
    """Where a video recording's next segment picks up: the frame the last segment logged last.

    ``last_tick`` and ``hold`` are that frame's film clock and how many frames it had held, so the
    end test carries across the segments.
    """

    frame: int
    last_tick: int
    hold: int


def video_script(
    *,
    keys: Sequence[str],
    cap: int,
    end_hold: int,
    layout: PlayoneLayout,
    stream_token: str | None = None,
    resume: VideoResume | None = None,
) -> str:
    """The Lua for a video capture: boot with *keys*, record the screen, log clocks and palette.

    The AVI starts once the boot keys are done. For at most *cap* frames the script logs
    ``frame:film_tick:global_tick:slot_clock:slot_ticks:bank_word_12:previous_var10`` (bank word
    0x12 read in the layout's work segment) and, when the working palette changed, ``frame:band:hex``
    for each of the :data:`PALETTE_BANDS` bands that differ; it stops early once the film clock
    (above zero) has held for *end_hold* frames. Outputs: ``cs`` (the frame recording began),
    ``pal0`` (the palette then), ``log``, ``pal``, ``end`` (``hold`` or ``capped``) and ``ws`` (the
    work segment the program points at, read after the loop), each string behind an ``x`` so it
    stays a string. With *stream_token* (hex or letters) each frame
    also goes through ``dosbox.debugmsg``: ``h<token>`` opens the stream (the script's first statement, so the emulator's log carries it near the top), ``p<f>:<flags>:<hex>``
    is the composed picture (flags 1: A000 equals the first buffer only, which is logged; 2: the
    second only; 3: both; 0: neither, the second is logged) and ``e<end>`` closes it (``exhold`` or
    ``excapped``, the ``x`` prefix included).

    With *resume* the script is a later segment of one recording: after the keys it waits, without
    per-frame work, to ``resume.frame``, logs that frame's row as ``sh`` (the previous segment's
    last row, to check the replay against), then starts the AVI and logs from the next frame on,
    its end test continuing from ``resume``. ``bad`` (``x<frame>``) is set, and nothing recorded,
    if the wait arrives elsewhere.

    The per-frame loop calls the API through locals and builds each row in one concatenation, as a
    script runs one million Lua instructions in all (``research/playone-exe/video-capture.md``).
    Raises ValueError if *cap* or *end_hold* is below 1, the token is not alphanumeric, or
    *resume* comes with a token.
    """
    if cap < 1:
        raise ValueError(f"cap must be at least 1, got {cap}")
    if end_hold < 1:
        raise ValueError(f"end_hold must be at least 1, got {end_hold}")
    if stream_token is not None and not _TOKEN.fullmatch(stream_token):
        raise ValueError(f"stream_token must be alphanumeric, got {stream_token!r}")
    if resume is not None and stream_token is not None:
        raise ValueError("a resumed segment logs no stream")
    palette_read = f"rd(DS, 0x{layout.working_palette:X}, {_PALETTE_BYTES})"
    band = _PALETTE_BYTES // PALETTE_BANDS
    row = 'f .. ":" .. t .. ":" .. ' + ' .. ":" .. '.join(
        f"rw({segment}, 0x{offset:04X})"
        for segment, offset in (
            ("DS", layout.global_tick),
            ("DS", layout.slot_clock),
            ("DS", layout.slot_ticks),
            ("WS", BANK_WORD_12_OFFSET),
            ("DS", layout.previous_var10),
        )
    )
    read_tick = f"rw(DS, 0x{layout.film_clock:04X})"
    stream_start = stream_frame = stream_end = ""
    if stream_token is not None:
        stream_start = f'dosbox.debugmsg("h{stream_token}:{layout.name}:1")\n'
        stream_frame = _stream_frame(layout)
        stream_end = 'dosbox.debugmsg("e" .. out["end"])\n'
    if resume is None:
        begin = "local lt, hold = -1, 0\n"
    else:
        skip = resume.frame - 1
        begin = (
            f"while fr() < {skip} do wf(math.min({skip} - fr(), {_SKIP_CHUNK})) end\n"
            "wf(1)\n"
            "local f = fr()\n"
            f'if f ~= {resume.frame} then out.bad = "x" .. f; out.done = true; return end\n'
            f"local t = {read_tick}\n"
            f'out.sh = "x" .. {row}\n'
            f"local lt, hold = {resume.last_tick}, {resume.hold}\n"
        )
    return (
        stream_start + f"local DS = 0x{layout.ds:04X}\n"
        f"local WS = 0x{layout.work_segment:04X}\n"
        "local out = dosbox.output\n"
        "local rw, rd, wf, fr = dosbox.mem_read_word, dosbox.mem_read, dosbox.wait_frames, "
        "dosbox.frame\n"
        "local function wait_until(f) while dosbox.frame() < f do dosbox.wait_frames(1) end end\n"
        "local H = {}\n"
        'for i = 0, 255 do H[string.char(i)] = string.format("%02x", i) end\n'
        + _keys_lua(keys)
        + begin
        + "dosbox.capture_start()\n"
        'out.cs = "x" .. fr()\n'
        f'out.pal0 = "x" .. {palette_read}:gsub(".", H)\n'
        f"local tr, pl, ppal = {{}}, {{}}, {palette_read}\n"
        'out["end"] = "xcapped"\n' + f"for i = 1, {cap} do\n"
        "  wf(1)\n"
        f"  local f, t = fr(), {read_tick}\n" + stream_frame + f"  tr[i] = {row}\n"
        f"  local pal = {palette_read}\n"
        "  if pal ~= ppal then\n"
        f"    for b = 0, {PALETTE_BANDS - 1} do\n"
        f"      local s = pal:sub(b * {band} + 1, b * {band} + {band})\n"
        f"      if s ~= ppal:sub(b * {band} + 1, b * {band} + {band}) then "
        'pl[#pl + 1] = f .. ":" .. b .. ":" .. s:gsub(".", H) end\n'
        "    end\n"
        "    ppal = pal\n"
        "  end\n"
        "  if t == lt then hold = hold + 1 else hold = 0; lt = t end\n"
        f'  if t > 0 and hold >= {end_hold} then out["end"] = "xhold"; break end\n'
        "end\n" + stream_end + "dosbox.capture_stop()\n"
        'out.log = "x" .. table.concat(tr, ",")\n'
        'out.pal = "x" .. table.concat(pl, ",")\n'
        f'out.ws = "x" .. rw(DS, 0x{layout.work_segment_pointer:04X})\n'
        "out.done = true\n"
    )


def segment_script(
    *,
    keys: Sequence[str],
    layout: PlayoneLayout,
    first: int,
    last: int,
    stream_token: str,
) -> str:
    """The Lua for one segment of a streamed video: boot with *keys*, then log frames *first*..*last*.

    It boots as :func:`video_script` does and starts the capture, then waits (in calls of at most
    :data:`_SKIP_CHUNK` frames, without per-frame work) to just before *first*. Each frame from
    *first* to *last* logs its composed picture through ``debugmsg`` as :func:`video_script` does
    (``h<token>`` opens the stream, the first statement). The ``out`` table holds ``cs`` (the frame
    the capture started on, as ``x<frame>``) and ``bad`` (``x<frame>``, set and the loop left at the
    first frame that is not the one expected), and ``done``. Each segment ends its stream with
    ``exseg``, which merging drops. Raises ValueError for *first* below 1, *last* below *first*,
    or a token that is not alphanumeric.
    """
    if first < 1:
        raise ValueError(f"first must be at least 1, got {first}")
    if last < first:
        raise ValueError(f"the segment {first}..{last} is empty")
    if not _TOKEN.fullmatch(stream_token):
        raise ValueError(f"stream_token must be alphanumeric, got {stream_token!r}")
    skip = first - 1
    return (
        f'dosbox.debugmsg("h{stream_token}:{layout.name}:1")\n'
        f"local DS = 0x{layout.ds:04X}\n"
        "local out = dosbox.output\n"
        "local function wait_until(f) while dosbox.frame() < f do dosbox.wait_frames(1) end end\n"
        "local H = {}\n"
        'for i = 0, 255 do H[string.char(i)] = string.format("%02x", i) end\n'
        + _keys_lua(keys)
        + "dosbox.capture_start()\n"
        'out.cs = "x" .. dosbox.frame()\n'
        f"while dosbox.frame() < {skip} do "
        f"dosbox.wait_frames(math.min({skip} - dosbox.frame(), {_SKIP_CHUNK})) end\n"
        f"for e = {first}, {last} do\n"
        "  dosbox.wait_frames(1)\n"
        "  local f = dosbox.frame()\n"
        '  if f ~= e then out.bad = "x" .. f; break end\n' + _stream_frame(layout) + "end\n"
        'dosbox.debugmsg("exseg")\n'
        "dosbox.capture_stop()\n"
        "out.done = true\n"
    )
