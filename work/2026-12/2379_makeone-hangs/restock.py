"""Copy a film with every drawn create's shape id at or above 0x1000 rewritten to one stock id.

usage: restock.py SRC.FLM DST.FLM 0x0105

Ran at 9e828d8, before flm_walk gained created_shape_ids: it patches a copy of walk_film's source
to record where each create's shape id sits.
"""

import inspect
import sys
import types
from pathlib import Path

from stunt_reel import flm_walk

source = inspect.getsource(flm_walk).replace(
    "                    if flags & SIF_DRAW:\n",
    "                    if flags & SIF_DRAW:\n                        SHAPE_POS.append(pos)\n",
    1,
)
module = types.ModuleType("flm_walk_rec")
module.__dict__["SHAPE_POS"] = []
exec(compile(source, "flm_walk_rec", "exec"), module.__dict__)  # noqa: S102 - our own module

src, dst, stock = Path(sys.argv[1]), Path(sys.argv[2]), int(sys.argv[3], 16)
data = bytearray(src.read_bytes())
module.walk_film(bytes(data))
count = 0
for pos in module.SHAPE_POS:
    if int.from_bytes(data[pos : pos + 2], "little") >= 0x1000:
        data[pos : pos + 2] = stock.to_bytes(2, "little")
        count += 1
dst.write_bytes(data)
print("rewrote", count, "of", len(module.SHAPE_POS))
