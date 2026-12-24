"""Runs `parity_probe.py edges` on every readout tick of each reference film, plus LAND 540 and BOMB 2971 (#1638 journal)."""
import argparse, json, sys
from pathlib import Path
sys.path.insert(0, "python/scripts")
import parity_probe
from stunt_reel import references, dataroot
EXTRA = {"land": [540], "bomb": [2971]}
for film in "ctry,intro,land,balloon,traintnl,bomb,location".split(","):
    ticks = json.load(open(f"research/parity/readouts/{film}.json", encoding="utf-8"))["ticks"] + EXTRA.get(film, [])
    with references.open_reference(dataroot.data_root(), film) as ref:
        print(f"== {film}", flush=True)
        parity_probe.cmd_edges(argparse.Namespace(ours=Path(f"build/parity/ours/{film}_current"), reference=ref, ticks=",".join(map(str, ticks)), reach=2, offset=0))
