"""PLAYONE's Gouraud fill (`0xCA5D` span ends, `0x75DB` span stepping) ported from
`stunt_core::sod::gouraud::walk_value`, plus the coverage the span table gives.

`fill(corners)` returns {(x, y): 8.8 shade} for every pixel PLAYONE writes: each row from the
top corner's to the bottom corner's, columns from the column table's left end to its right end
inclusive, a row skipped when that width is not positive. `corners` is a list of
((x, y), shade) in stream order. Run as a script, it checks the port against
`gouraud_tests.rs`'s cases and exits non-zero on a miss.
"""
import sys

M16 = 0xFFFF
M32 = 0xFFFFFFFF


def s16(v):
    v &= M16
    return v - 0x10000 if v & 0x8000 else v


def high(acc):
    return (acc >> 16) & M16


class Edge:
    def __init__(self, v0, v1, rows):
        self.v0, self.v1, self.rows = v0, v1, max(abs(rows), 1)

    def diff(self):
        d = s16((self.v0 & M16) - (self.v1 & M16))
        return d, abs(d)

    def step(self, mag):
        q, rest = mag // self.rows, (mag % self.rows) << 16
        return ((q << 16) | (rest // self.rows)) & M32, rest % self.rows

    def start(self):
        return (self.v0 & M16) << 16

    def stepped(self, r):
        d, mag = self.diff()
        step, rem = self.step(mag)
        if d >= 0:
            step = (-step) & M32
        return high((self.start() + rem + step * abs(r)) & M32)

    def polyz(self, r):
        d, mag = self.diff()
        r = abs(r)
        if mag <= self.rows:
            units = (2 * mag * r + self.rows - 1) // (2 * self.rows)
            return self.v0 - units if d >= 0 else self.v0 + units
        step, _ = self.step(mag)
        half = step >> 1
        if d >= 0:
            if r == 0:
                return self.v0
            acc = self.start() - half - step * (r - 1)
        else:
            acc = self.start() + half + step * r
        return high(acc & M32)

    def polyz_last(self):
        d, mag = self.diff()
        if d >= 0 and mag > self.rows:
            return self.v1 + ((mag // self.rows) >> 1)
        return self.v1


def walk(points, start, side, row, bottom):
    """points: [(row, value)]; side 'L' (backward, stepper) or 'R' (forward, POLYZ)."""
    n = len(points)
    nxt = (lambda i: (i - 1) % n) if side == "L" else (lambda i: (i + 1) % n)
    frm = start
    for _ in range(2 * n + 1):
        y0, v0 = points[frm]
        to, level = nxt(frm), False
        for _ in range(n):
            y = points[to][0]
            if y == y0:
                level = True
                break
            if y > y0:
                break
            to = nxt(to)
        if level:
            frm = to
            continue
        y1, v1 = points[to]
        if y1 <= y0:
            return None
        e = Edge(v0, v1, y1 - y0)
        if row < y1:
            return e.stepped(row - y0) if side == "L" else e.polyz(row - y0)
        if y1 == bottom:
            return v1 if side == "L" else e.polyz_last()
        frm = to
    return None


def span_value(lx, rx, lv, rv, x):
    start = lv & M16
    width = rx - lx + 1
    if width <= 0:
        return start
    diff = s16((rv & M16) - start)
    step = int(diff / width)  # idiv truncates toward zero
    k = min(max(x - lx, 0), width - 1)
    return (start + k * step) & M16


def row_ends(corners, row):
    """(left_x, right_x, left_v, right_v) the two span tables hold at `row` (clamped)."""
    rows = [y for (_, y), _ in corners]
    top, bottom = min(rows), max(rows)
    row = min(max(row, top), bottom)
    if top == bottom:
        xs = [x for (x, _), _ in corners]
        return min(xs), max(xs), min(xs), max(xs)
    first = rows.index(top)
    last = len(rows) - 1 - rows[::-1].index(top)
    cols = [(y, x) for (x, y), _ in corners]
    shades = [(y, v) for (_, y), v in corners]
    return (walk(cols, first, "L", row, bottom), walk(cols, first, "R", row, bottom),
            walk(shades, last, "L", row, bottom), walk(shades, last, "R", row, bottom))


def walk_value(corners, pixel):
    ends = row_ends(corners, pixel[1])
    if None in ends:
        return None
    return span_value(*ends, pixel[0])


def fill(corners):
    """{(x, y): 8.8 shade} over the pixels PLAYONE's span table covers."""
    rows = [y for (_, y), _ in corners]
    out = {}
    for y in range(min(rows), max(rows) + 1):
        lx, rx, lv, rv = row_ends(corners, y)
        for x in range(lx, rx + 1):
            out[(x, y)] = span_value(lx, rx, lv, rv, x)
    return out


def _gate():
    rising = [((0, 0), 0x1000), ((4, 4), 0x1800), ((0, 4), 0x1000)]
    cases = [
        (rising, (2, 2), 0x1354),
        (rising, (0, 2), 0x1000),
        (rising, (4, 4), 0x1000 + 4 * 409),
        ([((0, 0), 0x2000), ((2, 2), 0x1000), ((0, 2), 0x2000)], (1, 1), 0x1E00),
        ([((0, 0), 0x2000), ((2, 2), 0x1000), ((0, 2), 0x2000)], (2, 2), 0x1800),
        ([((0, 0), 0x0300), ((3, 3), 0x0300), ((0, 3), 0x0001)], (0, 1), 0x0200),
        ([((0, 0), 0x0300), ((3, 3), 0x0300), ((0, 3), 0x0001)], (0, 2), 0x0100),
        ([((0, 0), 0x0300), ((3, 3), 0x0300), ((0, 3), 0x0001)], (0, 3), 0x0001),
        ([((0, 0), 0x1000), ((4, 0), 0x1000), ((4, 4), 0x1000), ((0, 4), 0x1800)], (3, 3),
         0x1600 - 3 * 307),
        ([((3, 5), 0x4080), ((10, 5), 0x4080), ((6, 5), 0x4080)], (7, 5), 3),
        (rising, (9, -3), walk_value(rising, (0, 0))),
        (rising, (-2, 9), walk_value(rising, (0, 4))),
        (rising, (9, 2), walk_value(rising, (2, 2))),
        ([((2, 0), 0x2000), ((4, 2), 0x3000), ((0, 2), 0x2000)], (2, 0), 0x2000),
    ]
    bad = 0
    for corners, px, want in cases:
        got = walk_value(corners, px)
        ok = got == want
        bad += not ok
        print(f"  {'ok  ' if ok else 'MISS'} {px} -> {got:#06x} want {want:#06x}")
    for args, want in (((0, 1, 0x0000, 0x9000, 1), 0xC800), ((5, 3, 0x1234, 0x2000, 4), 0x1234)):
        got = span_value(*args)
        bad += got != want
        print(f"  {'ok  ' if got == want else 'MISS'} span{args} -> {got:#06x} want {want:#06x}")
    ok = walk([(0, 0), (0, 1), (0, 2)], 0, "L", 0, 1) is None
    bad += not ok
    print(f"  {'ok  ' if ok else 'MISS'} a walk that never descends gives None")
    print(f"gate 1 (gouraud_tests.rs cases): {'PASS' if not bad else f'FAIL ({bad})'}")
    return bad


if __name__ == "__main__":
    sys.exit(1 if _gate() else 0)
