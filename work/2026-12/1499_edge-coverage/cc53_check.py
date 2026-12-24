"""Check the switch's `dbg_cc53` / `dbg_cc53_last` (`switches/DBG_SPAN.diff`) against a
register-level emulation of PLAYONE's backward POLYZ walk 0xCC53..0xCDAC, one edge from
(row0, col0) down to (row1, col1), no clipping: every edge with 1 to 60 rows and a column
change of -200 to 200.

Usage: cc53_check.py  (prints the number of rows compared and any that differ)
"""

M16 = 0xFFFF


def emulate(rows, col0, col1, bottom):
    """The columns 0xCC53's loops store for rows 0..rows-1, then the bottom row's if `bottom`."""
    out = []
    ax = (col0 - col1) & M16  # 0xCC9C: sub ax,[si+2] (bp = col0)
    bp = col0 & M16
    cx = rows
    if ax & 0x8000:  # js 0xCCA4: the column rises
        ax = (-ax) & M16  # neg ax
        if ax > cx:  # shallow, 0xCCAA
            bx = ax // cx; rem = ax % cx
            frac = ((rem << 16) // cx) & M16
            bp, ax = frac, bp  # xchg bp,ax
            out.append(ax)  # stosw: row 0 at col0
            step_i = bx
            dx = bp
            # sar bx,1; rcr dx,1: bx:dx = step / 2
            carry = bx & 1
            bx = bx >> 1
            dx = (dx >> 1) | (carry << 15)
            ax = (ax + bx) & M16  # add ax,bx (the low word dx keeps the half's fraction)
            bx = step_i  # pop bx
            cx -= 1  # dec cx
            while cx:
                out.append(ax)
                s = dx + bp; dx = s & M16; c = s >> 16
                ax = (ax + bx + c) & M16
                cx -= 1
            if bottom:
                out.append((col1 - (step_i >> 1)) & M16)  # 0xCCEC
        else:  # steep, 0xCCF5
            bx = cx; dx = 2 * cx; ax2 = 2 * ax
            bp, ax = ax2, col0 & M16
            for _ in range(cx):
                out.append(ax)
                if bx < bp:
                    bx = (bx - bp + dx) & M16; ax = (ax + 1) & M16
                else:
                    bx -= bp
            if bottom:
                out.append(col1 & M16)  # movsw
    else:  # 0xCD2E: the column falls or stays
        if ax > cx:  # shallow
            bx = ax // cx; rem = ax % cx
            frac = ((rem << 16) // cx) & M16
            bp, ax = frac, bp
            step_i = bx
            dx = bp
            carry = bx & 1
            bx = bx >> 1
            dx = (dx >> 1) | (carry << 15)
            # neg dx; sbb ax,bx
            borrow = 1 if dx else 0
            dx = (-dx) & M16
            ax = (ax - bx - borrow) & M16
            bx = step_i
            for _ in range(cx):
                out.append(ax)
                borrow = 1 if dx < bp else 0
                dx = (dx - bp) & M16
                ax = (ax - bx - borrow) & M16
            if bottom:
                out.append(col1 & M16)
        else:  # steep, 0xCD76
            bx = cx; dx = 2 * cx; ax2 = 2 * ax
            bp, ax = ax2, col0 & M16
            for _ in range(cx):
                out.append(ax)
                if bx < bp:
                    bx = (bx - bp + dx) & M16; ax = (ax - 1) & M16
                else:
                    bx -= bp
            if bottom:
                out.append(col1 & M16)
    return [v - 0x10000 if v & 0x8000 else v for v in out]


def edge_step(mag, rows):
    rest = (mag % rows) << 16
    return ((mag // rows) << 16) | (rest // rows)


def switch(v0, v1, rows, r):
    """`dbg_cc53` as the switch writes it."""
    d = v0 - v1
    mag = abs(d)
    if mag > rows:
        step = edge_step(mag, rows)
        half = step >> 1
        if d < 0:
            if r == 0:
                return v0
            return ((v0 << 16) + half + step * (r - 1)) >> 16
        return ((v0 << 16) - half - step * r) >> 16
    err, x = rows, v0
    for _ in range(r):
        err -= 2 * mag
        if err < 0:
            err += 2 * rows
            x += 1 if d < 0 else -1
    return x


def switch_last(v0, v1, rows):
    d = v0 - v1
    if d < 0 and -d > rows:
        return v1 - ((-d // rows) >> 1)
    return v1


if __name__ == "__main__":
    n = bad = 0
    col0 = 160
    for rows in range(1, 61):
        for dc in range(-200, 201):
            col1 = col0 + dc
            want = emulate(rows, col0, col1, True)
            got = [switch(col0, col1, rows, r) for r in range(rows)] + [switch_last(col0, col1, rows)]
            n += len(want)
            if want != got:
                bad += sum(a != b for a, b in zip(want, got))
                if bad < 10:
                    print("differ", rows, dc, want[:8], got[:8])
    print(f"rows compared {n}, differing {bad}")
