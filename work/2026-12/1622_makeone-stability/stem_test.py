"""#1622: does PLAYONE need the .ALL stem to equal the .FLM stem? One run per arm."""
import hashlib, json, sys
from pathlib import Path
from stunt_reel import dataroot
from stunt_reel.tac import staging, automation, luagen, playone, timeout_evidence as te

ENGINE = dataroot.data_root() / "builds" / "unpatched"
SRC = dataroot.corpus_root() / "stisldem" / "VAULT"
OUT = Path(sys.argv[1]); OUT.mkdir(parents=True, exist_ok=True)
layout = playone.layout_for(ENGINE / "PLAYONE.EXE")
DS = playone.IMAGE_PARAGRAPH + layout.dgroup_paragraph
# arm -> (staged .FLM name, staged .ALL name)
ARMS = {"control": ("CTRY.FLM", "CTRY.ALL"), "all-renamed": ("CTRY.FLM", "CTRX.ALL"),
        "pair-renamed": ("XTRY.FLM", "XTRY.ALL")}

def probe(at: int) -> str:
    return ("local out = dosbox.output\n"
            f"local function clk() local s = dosbox.mem_read({DS}, {layout.film_clock}, 2) "
            "return s:byte(1) + 256 * s:byte(2) end\n"
            f"while dosbox.frame() < {at} do dosbox.wait_frames(1) end\n"
            "out.clock_a = clk(); dosbox.wait_frames(140); out.clock_b = clk()\n"
            "local H = {}\n"
            'for i = 0, 255 do H[string.char(i)] = string.format("%02x", i) end\n'
            'out.page = "x" .. dosbox.mem_read(0xA000, 0, 64000):gsub(".", H)\n'
            "out.frame = dosbox.frame()\n")

results = {}
for arm, (flm, all_) in ARMS.items():
    staged = staging.stage_play(SRC / "CTRY.FLM", SRC / "CTRY.ALL", ENGINE, sound_samples="kept")
    vault = staged.mount / "VAULT"
    (vault / "CTRY.FLM").rename(vault / flm); (vault / "CTRY.ALL").rename(vault / all_)
    listing = sorted(p.name for p in vault.iterdir())
    try:
        with automation.launched(lambda port: staged.write_conf(port)) as client:
            client.run_script(luagen.keys_script(playone.film_selection_names(flm)), timeout=300)
            end = luagen.boot_end(3)
            out = client.run_script(probe(end + 700), timeout=300)
    finally:
        staging.unstage(staged)
    page = bytes.fromhex(out["page"][1:])
    (OUT / f"{arm}.png").write_bytes(te.page_png(page))
    results[arm] = {"vault": listing, "keys": playone.film_selection_names(flm),
                    "clock_at": [out["clock_a"], out["clock_b"]], "frame": out["frame"],
                    "distinct_indices": len(set(page)),
                    "page_sha256": hashlib.sha256(page).hexdigest()}
    print(arm, results[arm], flush=True)
(OUT / "results.json").write_text(json.dumps({"engine": layout.name, "arms": results}, indent=1))
