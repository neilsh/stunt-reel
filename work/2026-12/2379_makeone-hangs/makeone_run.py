"""Run MAKEONE once on a film with a chosen [cpu] core and cycles; print one RESULT line.

usage: makeone_run.py FILM GAME_ROOT CORE CYCLES TIMEOUT OUTDIR
Ran at 9e828d8: a later make_all refuses the films this was run on before the emulator starts.
"""
import sys, time
from pathlib import Path
from stunt_reel.tac import automation, makeone, staging
film, game, core, cycles, timeout, out = Path(sys.argv[1]), Path(sys.argv[2]), sys.argv[3], sys.argv[4], float(sys.argv[5]), Path(sys.argv[6])
out.mkdir(parents=True, exist_ok=True)
def launch(staged):
    def wc(port):
        p = staged.write_conf(port, program="makeone.exe", cpu="archive")
        t = p.read_text().replace("core = dynamic", f"core = {core}").replace("cpu_cycles = max", f"cpu_cycles = {cycles}")
        p.write_text(t); return p
    return automation.launched(wc)
t0 = time.monotonic()
try:
    data = makeone.make_all(film, game_root=game, timeout=timeout, launch=launch, progress=print, warn=print, evidence_dir=out)
    (out / (film.stem + ".ALL")).write_bytes(data)
    print(f"RESULT ok {len(data)} bytes in {time.monotonic()-t0:.0f}s")
except Exception as e:
    print(f"RESULT fail {type(e).__name__}: {e} after {time.monotonic()-t0:.0f}s")
