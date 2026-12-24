"""Summarise a `bank-copy-location` debug-x JSONL per call of the per-frame routine (#1679).

Usage: python calls.py <run.jsonl>. Prints the probe-to-probe transitions, the ticks words, whether
each call's bank write saw its own slot clock, whether every copy swapped the composed-page words,
and how word 0x12 sits against the ticks word.
"""

import collections
import json
import sys


def words(hit: dict, key: str) -> list[int]:
    raw = bytes.fromhex(hit["mem"][key])
    return [int.from_bytes(raw[i : i + 2], "little") for i in range(0, len(raw), 2)]


hits = [r for r in map(json.loads, open(sys.argv[1])) if r["type"] == "hit"]
order = [h["probe"] for h in hits]
print("transitions", sorted(collections.Counter(zip(order, order[1:])).items()))
calls, cur = [], None
for h in hits:
    clock, pages = words(h, "mem:DS:0x489A:2")[0], words(h, "mem:DS:0x22CA:4")
    if h["probe"] == "slot":
        cur = {"tick": h["film_tick"], "clock": clock, "ticks": words(h, "mem:DS:0x22DC:2")[0]}
    elif cur is None:
        continue
    elif h["probe"] == "bank":
        cur["bank_clock"], cur["w12"] = clock, words(h, "mem:ES:0x811E:12")[1]
    elif h["probe"] == "copy-in":
        cur["in"] = pages
    elif h["probe"] == "copy-out":
        cur["out"] = pages
        calls.append(cur)
        cur = None
print("calls", len(calls), "film ticks", calls[0]["tick"], "..", calls[-1]["tick"])
print("ticks word", sorted(collections.Counter(c["ticks"] for c in calls).items()))
print("bank write at the call's own slot clock", sum(c["bank_clock"] == c["clock"] for c in calls))
print("copy swapped the page words", sum(c["out"] == c["in"][::-1] for c in calls))
print("(ticks word, word 0x12 == 0)", sorted(collections.Counter((c["ticks"], c["w12"] == 0) for c in calls).items()))
