"""SP_LIST census of SCENERY.scn: does the word after a child-list terminator add placements?

Usage: mise exec -- uv run python -I work/2026-11/1318_sp-list-terminator/census.py <SCENERY.scn>

Mirrors walk_chain in crates/stunt-core/src/world/scenery/mod.rs: words are 4-byte little-endian
i32, a pointer p addresses word p // 2, the walk starts at word 1, SP_LIST children run to a 0 word
and the walk continues at the word after that 0 (the walker before #1318's fix). The census runs
twice: continuing after the terminator (the old walker, "continuing") and ending the branch there
(the walker now, "terminating"). It also checks that the word after each terminator is one of its
own list's children, and that every placement key of the continuing walk is a placement key of the
terminating walk.
Placements are counted per walk path with the accumulated position of SP_POS / SP_POSXZ
(low 16 bits, signed). Not applied: level-of-detail gating (every SP_1NODE obj counts) and the
shape-archive filter the Rust walker applies (place() checks the shape set).
"""

import struct
import sys
from collections import Counter

sys.setrecursionlimit(100000)
data = open(sys.argv[1], "rb").read()
words = list(struct.unpack_from("<%di" % (len(data) // 4), data))
N = len(words)


def ptr(v):
    return (v & 0xFFFFFFFF) // 2


def i16(v):
    x = v & 0xFFFF
    return x - 0x10000 if x & 0x8000 else x


def census(continue_after_list):
    out = Counter()
    after_ops = Counter()
    after_node = {}
    own_child = {}
    on_path = set()

    def visit(ni, pos, depth):
        if depth > 2000:
            raise RuntimeError("depth")
        entered = []
        try:
            while ni and 0 <= ni < N and ni not in on_path:
                on_path.add(ni)
                entered.append(ni)
                op = words[ni]
                w = lambda k: words[ni + k] if ni + k < N else 0
                x, y, z = pos
                if op == 0:
                    pos = (x + i16(w(1)), y + i16(w(2)), z + i16(w(3)))
                    ni = ptr(w(4))
                elif op == 22:
                    pos = (x + i16(w(1)), y, z + i16(w(2)))
                    ni = ptr(w(3))
                elif op == 2:
                    if w(1):
                        out[("1NODE", w(1), ni, pos)] += 1
                    ni = ptr(w(4))
                elif op in (4, 6, 8, 16, 18):
                    if w(1):
                        visit(ptr(w(1)), pos, depth + 1)
                    ni = ptr(w(2))
                elif op == 10:
                    if w(1):
                        out[("LEAF", w(1), ni, pos)] += 1
                    ni = 0
                elif op == 12:
                    if w(6):
                        visit(ptr(w(6)), pos, depth + 1)
                    ni = ptr(w(7))
                elif op == 14:
                    ni = ptr(w(1))
                elif op == 20:
                    cur = ni + 1
                    kids = set()
                    while cur < N and words[cur] != 0:
                        kids.add(ptr(words[cur]))
                        visit(ptr(words[cur]), pos, depth + 1)
                        cur += 1
                    after = cur + 1
                    after_ops[words[after] if after < N else None] += 1
                    after_node[ni] = words[after] if after < N else None
                    own_child[ni] = after < N and after in kids
                    ni = after if continue_after_list and after < N else 0
                else:
                    out[("BAD%d" % op, 0, ni, pos)] += 1
                    ni = 0
        finally:
            for e in entered:
                on_path.discard(e)

    visit(1, (0, 0, 0), 0)
    return out, after_ops, after_node, own_child


current, after_ops, after_node, own_child = census(True)
proposed, _, _, _ = census(False)
extra = current - proposed
print("words", N)
print("word after each reached terminator, per walk path:", dict(after_ops))
print("word after each terminator, per distinct SP_LIST node:", dict(Counter(after_node.values())),
      "over", len(after_node), "nodes")
print("SP_LIST nodes whose word after the terminator is one of their own children:",
      sum(own_child.values()), "of", len(own_child))
print("occurrences: continuing", sum(current.values()), "terminating", sum(proposed.values()))
print("distinct placement keys: continuing", len(current), "terminating", len(proposed))
print("distinct keys only in the continuing walk:", len(set(current) - set(proposed)))
print("distinct keys only in the terminating walk:", len(set(proposed) - set(current)))
for kind in ("LEAF", "1NODE"):
    e = {k: v for k, v in extra.items() if k[0] == kind}
    print(kind, "occurrences only by continuing (count difference):", sum(e.values()),
          "distinct objs", len({k[1] for k in e}))
